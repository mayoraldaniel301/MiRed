use mired::api::{self, AppState};
use mired::db::Db;
use mired::{alerts, demo, now_ts};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const HELP: &str = "MiRed — mira quién está en tu Wi-Fi, en local y sin nube

Uso:
  mired [opciones]

Opciones:
  --port <puerto>       Puerto local (por defecto 18082). Siempre escucha en 127.0.0.1.
  --data-dir <carpeta>  Carpeta de datos (por defecto ./datos o la variable MIRED_DATA_DIR).
  --abrir               Abre el panel en el navegador al arrancar.
  --oculto              Modo silencioso (lo usa el inicio automático; no abre el navegador).
  --sembrar-demo        Crea datos de ejemplo (solo para capturas/pruebas) y arranca.
  --version             Muestra la versión.
  --help                Muestra esta ayuda.
";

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
            "--oculto" => {}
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

    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("ERROR: no se pudo abrir el puerto {port} en 127.0.0.1: {e}");
            eprintln!("Puede que MiRed ya esté abierto. Prueba a entrar en http://127.0.0.1:{port}");
            std::process::exit(1);
        }
    };

    println!();
    println!("  MiRed {} — tu red, en local y sin nube", env!("CARGO_PKG_VERSION"));
    println!("  ------------------------------------------------");
    println!("  Panel en este PC : http://127.0.0.1:{port}");
    println!("  Desde el movil   : tailscale serve --bg {port}   (y abre tu direccion .ts.net)");
    println!("  Datos guardados  : {}", data_dir.join("mired.db").display());
    println!("  Solo escucha en 127.0.0.1. Pulsa Ctrl+C para cerrar.");
    println!();

    if open {
        let url = format!("http://127.0.0.1:{port}");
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
