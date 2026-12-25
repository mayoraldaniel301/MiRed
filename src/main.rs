use mired::api::{self, AppState};
use mired::db::Db;
use mired::{alerts, demo, instance, now_ts};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;

const HELP: &str = "MiRed — mira quién está en tu Wi-Fi, en local y sin nube

Uso:
  mired [opciones]

Opciones:
  --port <puerto>       Puerto local (por defecto 18082). Siempre escucha en 127.0.0.1.
  --data-dir <carpeta>  Carpeta de datos (por defecto ./datos o la variable MIRED_DATA_DIR).
  --abrir               Abre el panel en el navegador al arrancar.
  --oculto              Modo silencioso (lo usa el inicio automático; no abre el navegador).

Si el puerto ya está ocupado por otro MiRed: si es igual o más nuevo, abre su panel y no
arranca otra copia; si es más antiguo, lo cierra y arranca este. Si lo ocupa otro programa,
lo explica y sugiere usar --port.
  --sembrar-demo        Crea datos de ejemplo (solo para capturas/pruebas) y arranca.
  --version             Muestra la versión.
  --help                Muestra esta ayuda.
";

/// Intenta abrir el puerto varias veces (espera a que el proceso anterior termine de soltarlo).
async fn bind_with_retry(addr: SocketAddr, attempts: u32, delay_ms: u64) -> Result<TcpListener, std::io::Error> {
    let mut last: Option<std::io::Error> = None;
    for i in 0..attempts.max(1) {
        match TcpListener::bind(addr).await {
            Ok(l) => return Ok(l),
            Err(e) => {
                last = Some(e);
                if i + 1 < attempts {
                    tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                }
            }
        }
    }
    Err(last.unwrap_or_else(|| std::io::Error::new(std::io::ErrorKind::AddrInUse, "puerto ocupado")))
}

enum BusyOutcome {
    /// Puerto libre: listener listo y, si se cerró una instancia anterior, su versión.
    Start { listener: TcpListener, replaced: Option<String> },
    /// Ya hay un MiRed igual o más nuevo: se usa esa instancia.
    AlreadyRunning { version: String },
    /// No se pudo liberar el puerto; el texto es el mensaje para el usuario.
    Unrecoverable(String),
}

fn suggested_port(port: u16) -> u16 {
    if port == 65535 {
        18082
    } else {
        port + 1
    }
}

/// Decide qué hacer cuando el puerto está ocupado. Nunca cierra un proceso que no sea mired.exe.
async fn resolve_busy(port: u16, current: &str) -> BusyOutcome {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let alt = suggested_port(port);

    // 1. ¿Responde un MiRed en ese puerto?
    let probed = tokio::task::spawn_blocking(move || instance::probe(port)).await.unwrap_or(None);
    if let Some(running) = probed {
        if !instance::is_newer(current, &running.version) {
            return BusyOutcome::AlreadyRunning { version: running.version };
        }
        // 2. Instancia más antigua: primero cierre ordenado (v2+ tiene /api/shutdown).
        let _ = tokio::task::spawn_blocking(move || instance::request_shutdown(port)).await;
        if let Ok(listener) = bind_with_retry(addr, 8, 250).await {
            return BusyOutcome::Start { listener, replaced: Some(running.version.clone()) };
        }
        // 3. La antigua no tiene cierre ordenado (v0.1.0): se termina su proceso si es mired.exe.
        let pid = match running.pid {
            Some(p) => Some(p),
            None => tokio::task::spawn_blocking(move || instance::find_listening_pid(port)).await.unwrap_or(None),
        };
        if let Some(pid) = pid {
            let es_mired = tokio::task::spawn_blocking(move || instance::is_mired_process(pid)).await.unwrap_or(None);
            if es_mired == Some(true) {
                let killed = tokio::task::spawn_blocking(move || instance::terminate(pid)).await.unwrap_or(false);
                if killed {
                    if let Ok(listener) = bind_with_retry(addr, 24, 250).await {
                        return BusyOutcome::Start { listener, replaced: Some(running.version.clone()) };
                    }
                }
            }
        }
        return BusyOutcome::Unrecoverable(format!(
            "Había un MiRed {} abierto en el puerto {port} y no pude cerrarlo automáticamente. Ciérralo desde el Administrador de tareas (mired.exe) y vuelve a intentarlo, o arranca MiRed en otro puerto: mired --port {alt}",
            running.version
        ));
    }

    // 4. No responde MiRed: mirar quién tiene el puerto.
    let pid = tokio::task::spawn_blocking(move || instance::find_listening_pid(port)).await.unwrap_or(None);
    if let Some(pid) = pid {
        let es_mired = tokio::task::spawn_blocking(move || instance::is_mired_process(pid)).await.unwrap_or(None);
        if es_mired == Some(true) {
            let killed = tokio::task::spawn_blocking(move || instance::terminate(pid)).await.unwrap_or(false);
            if killed {
                if let Ok(listener) = bind_with_retry(addr, 24, 250).await {
                    return BusyOutcome::Start { listener, replaced: Some("anterior, sin respuesta".to_string()) };
                }
            }
            return BusyOutcome::Unrecoverable(format!(
                "El puerto {port} está ocupado por un MiRed anterior que no responde y no pude cerrarlo. Termínalo desde el Administrador de tareas (mired.exe) o usa otro puerto: mired --port {alt}"
            ));
        }
        let name = tokio::task::spawn_blocking(move || instance::process_name(pid)).await.unwrap_or_else(|_| "otro programa".to_string());
        return BusyOutcome::Unrecoverable(format!(
            "El puerto {port} está ocupado por otro programa: {name} (PID {pid}). No es MiRed, así que no lo cierro. Ciérralo tú o arranca MiRed en otro puerto: mired --port {alt}"
        ));
    }
    BusyOutcome::Unrecoverable(format!(
        "El puerto {port} está ocupado y no pude averiguar por qué programa. Ciérralo o arranca MiRed en otro puerto: mired --port {alt}"
    ))
}

fn open_browser(url: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(0x0800_0000)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut port: u16 = 18082;
    let mut data_dir: Option<PathBuf> = None;
    let mut seed_demo = false;
    let mut open = false;
    let mut hidden = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--port" => {
                i += 1;
                match args.get(i).and_then(|v| v.parse::<u16>().ok()) {
                    Some(p) if p > 0 => port = p,
                    _ => {
                        eprintln!("ERROR: --port necesita un número de puerto válido.");
                        std::process::exit(2);
                    }
                }
            }
            "--data-dir" => {
                i += 1;
                match args.get(i) {
                    Some(v) => data_dir = Some(PathBuf::from(v)),
                    None => {
                        eprintln!("ERROR: --data-dir necesita una carpeta.");
                        std::process::exit(2);
                    }
                }
            }
            "--abrir" => open = true,
            "--oculto" => hidden = true,
            "--sembrar-demo" => seed_demo = true,
            "--version" | "-V" => {
                println!("MiRed {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "--help" | "-h" => {
                print!("{HELP}");
                return;
            }
            other => {
                eprintln!("ERROR: opción no reconocida: {other}\n");
                print!("{HELP}");
                std::process::exit(2);
            }
        }
        i += 1;
    }

    let current = env!("CARGO_PKG_VERSION");
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let url = format!("http://127.0.0.1:{port}");
    let mut replaced: Option<String> = None;

    // Si el puerto está ocupado, decide qué hacer antes de tocar datos ni arrancar el servidor.
    let listener = match TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => match resolve_busy(port, current).await {
            BusyOutcome::Start { listener, replaced: prev } => {
                replaced = prev;
                listener
            }
            BusyOutcome::AlreadyRunning { version } => {
                println!();
                if instance::is_newer(&version, current) {
                    println!("  Hay un MiRed más nuevo ({version}) abierto en {url}.");
                } else {
                    println!("  MiRed {version} ya está abierto en {url}.");
                }
                println!("  No arranco otra copia: uso la que ya está en marcha.");
                if hidden {
                    println!("  Modo oculto: no abro el navegador.");
                } else {
                    println!("  Abriendo el panel en tu navegador…");
                    open_browser(&url);
                }
                return;
            }
            BusyOutcome::Unrecoverable(msg) => {
                eprintln!("ERROR: {msg}");
                std::process::exit(1);
            }
        },
        Err(e) => {
            eprintln!("ERROR: no se pudo abrir el puerto {port} en 127.0.0.1: {e}");
            std::process::exit(1);
        }
    };

    let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let data_dir = data_dir
        .or_else(|| std::env::var("MIRED_DATA_DIR").ok().filter(|v| !v.trim().is_empty()).map(PathBuf::from))
        .unwrap_or_else(|| root.join("datos"));

    let db = match Db::open(&data_dir.join("mired.db")) {
        Ok(db) => Arc::new(db),
        Err(e) => {
            eprintln!("ERROR: no se pudo abrir la base de datos en {}: {e}", data_dir.display());
            std::process::exit(1);
        }
    };

    if seed_demo {
        demo::seed(&db);
        println!("Datos de ejemplo listos en {}", data_dir.join("mired.db").display());
    }

    let state = AppState::new(Arc::clone(&db), root);
    let app = api::router(Arc::clone(&state));

    // Bucle del resumen diario (comprueba cada 45 s si toca enviarlo)
    {
        let st = Arc::clone(&state);
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(45));
            loop {
                tick.tick().await;
                let settings = st.db.settings();
                if let Some(alert) = alerts::maybe_daily_summary(&st.db, &settings, now_ts()) {
                    api::dispatch_alert(&st, &settings, &alert);
                }
            }
        });
    }

    let listener = listener;

    println!();
    println!("  MiRed {} — tu red, en local y sin nube", current);
    println!("  ------------------------------------------------");
    println!("  Panel en este PC : http://127.0.0.1:{port}");
    println!("  Desde el movil   : tailscale serve --bg {port}   (y abre tu direccion .ts.net)");
    println!("  Datos guardados  : {}", data_dir.join("mired.db").display());
    println!("  Solo escucha en 127.0.0.1. Pulsa Ctrl+C para cerrar.");
    if let Some(prev) = &replaced {
        println!();
        println!("  Cerré la instancia anterior de MiRed ({prev}) que ocupaba el puerto {port}.");
        println!("  Si tenías el panel abierto en el navegador, recárgalo para ver la versión nueva.");
    }
    println!();

    // Con --abrir, o cuando se reemplazó a una instancia anterior, se abre el panel (salvo --oculto).
    if open || (!hidden && replaced.is_some()) {
        let url = url.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(600)).await;
            open_browser(&url);
        });
    }

    if let Err(e) = axum::serve(listener, app).await {
        eprintln!("ERROR: el servidor se detuvo: {e}");
        std::process::exit(1);
    }
}
