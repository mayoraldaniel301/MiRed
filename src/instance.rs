//! Detección y cierre de otra instancia de MiRed que ya ocupa el puerto local.
//!
//! Al arrancar, MiRed mira si el puerto está ocupado. Si lo ocupa otra copia de MiRed:
//! - Si es igual o más nueva, no arranca otra: reutiliza la que hay y abre el panel.
//! - Si es más antigua (por ejemplo la v0.1.0), le pide que se cierre con /api/shutdown
//!   y, si no lo tiene, termina su proceso (solo si es mired.exe) para dejar el paso libre.
//!
//! Si lo ocupa otro programa, no se toca: se explica quién es y se sugiere otro puerto.

use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub struct RunningInstance {
    pub version: String,
    pub pid: Option<u32>,
}

/// "2.0.1" -> (2, 0, 1). Acepta "v2.0.1" y sufijos como "-beta".
pub fn parse_version(v: &str) -> (u32, u32, u32) {
    let core = v.trim().trim_start_matches('v').split(['-', '+']).next().unwrap_or("");
    let mut it = core.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0))
}

/// ¿`candidate` es más nueva que `current`?
pub fn is_newer(candidate: &str, current: &str) -> bool {
    parse_version(candidate) > parse_version(current)
}

/// Saca la versión de la respuesta JSON de `/api/status`.
pub fn status_version(body: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(body).ok()?;
    let ver = v.get("version")?.as_str()?.trim();
    if ver.is_empty() || parse_version(ver) == (0, 0, 0) {
        return None;
    }
    Some(ver.to_string())
}

/// Pide a otra instancia de MiRed que se cierre mediante `POST /api/shutdown`.
/// Las versiones antiguas (v0.1.0) no tienen esa ruta y devuelven 405: en ese caso es `false`.
pub fn request_shutdown(port: u16) -> bool {
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_millis(900)).build();
    match agent.post(&format!("http://127.0.0.1:{port}/api/shutdown")).call() {
        Ok(resp) => resp.status() == 200,
        Err(ureq::Error::Status(code, _)) => code == 200,
        Err(_) => false,
    }
}

/// Consulta `/api/status` en el puerto y devuelve la instancia de MiRed si responde.
/// Si responde otro programa, o no responde nada, devuelve `None`.
pub fn probe(port: u16) -> Option<RunningInstance> {
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_millis(900)).build();
    let resp = agent.get(&format!("http://127.0.0.1:{port}/api/status")).call().ok()?;
    let body = resp.into_string().ok()?;
    let version = status_version(&body)?;
    Some(RunningInstance { version, pid: find_listening_pid(port) })
}

/// Busca el PID que escucha en `port` en la salida de `netstat -ano -p tcp`.
/// Solo cuenta la conexión en escucha (dirección remota 0.0.0.0:0 o [::]:0), no las conexiones de clientes.
pub fn parse_netstat_pid(output: &str, port: u16) -> Option<u32> {
    let suffix = format!(":{port}");
    for line in output.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 5 || !cols[0].eq_ignore_ascii_case("tcp") {
            continue;
        }
        let (local, remote) = (cols[1], cols[2]);
        if !local.ends_with(&suffix) {
            continue;
        }
        if !(remote == "0.0.0.0:0" || remote == "[::]:0" || remote == "*:*") {
            continue;
        }
        if let Ok(pid) = cols[cols.len() - 1].parse::<u32>() {
            return Some(pid);
        }
    }
    None
}

/// ¿La salida de `tasklist /FI "PID eq N" /FO CSV /NH` (o `ps`) es mired.exe?
pub fn tasklist_is_mired(output: &str) -> Option<bool> {
    let first = output.lines().find(|l| l.contains('"'))?;
    let name = first.split('"').nth(1)?.trim();
    if name.is_empty() {
        return None;
    }
    Some(name.eq_ignore_ascii_case("mired.exe") || name.eq_ignore_ascii_case("mired"))
}

/// PID del proceso que escucha en `port`, si se puede saber.
pub fn find_listening_pid(port: u16) -> Option<u32> {
    #[cfg(windows)]
    let out = crate::net::run_sync("netstat", &["-ano", "-p", "tcp"])?;
    #[cfg(not(windows))]
    let out = crate::net::run_sync("lsof", &["-t", &format!("-iTCP:{port}"), "-sTCP:LISTEN"])
        .or_else(|| crate::net::run_sync("ss", &["-ltnp"]))?;

    #[cfg(windows)]
    let pid = parse_netstat_pid(&out, port);
    #[cfg(not(windows))]
    let pid = out
        .lines()
        .find_map(|l| l.trim().parse::<u32>().ok())
        .or_else(|| parse_netstat_pid(&out, port));

    pid.filter(|p| *p != std::process::id())
}

fn csv_name(output: &str) -> Option<String> {
    let first = output.lines().find(|l| l.contains('"'))?;
    let name = first.split('"').nth(1)?.trim().to_string();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// Nombre del proceso del PID, para mensajes de error claros.
pub fn process_name(pid: u32) -> String {
    #[cfg(windows)]
    if let Some(out) = crate::net::run_sync("tasklist", &["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"]) {
        if let Some(name) = csv_name(&out) {
            return name;
        }
    }
    #[cfg(not(windows))]
    if let Some(out) = crate::net::run_sync("ps", &["-p", &pid.to_string(), "-o", "comm="]) {
        let name = out.trim();
        if !name.is_empty() {
            return name.to_string();
        }
    }
    "otro programa".to_string()
}

/// ¿El PID es un mired.exe? `None` si no se pudo comprobar.
pub fn is_mired_process(pid: u32) -> Option<bool> {
    #[cfg(windows)]
    {
        let out = crate::net::run_sync("tasklist", &["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])?;
        tasklist_is_mired(&out)
    }
    #[cfg(not(windows))]
    {
        let out = crate::net::run_sync("ps", &["-p", &pid.to_string(), "-o", "comm="])?;
        tasklist_is_mired(&format!("\"{}\"", out.trim()))
    }
}

/// Termina el proceso indicado. Solo se llama después de comprobar que es mired.exe.
pub fn terminate(pid: u32) -> bool {
    #[cfg(windows)]
    {
        crate::net::run_ok("taskkill", &["/PID", &pid.to_string(), "/F"])
    }
    #[cfg(not(windows))]
    {
        crate::net::run_ok("kill", &["-TERM", &pid.to_string()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_compares_versions() {
        assert_eq!(parse_version("2.0.1"), (2, 0, 1));
        assert_eq!(parse_version("v0.1.0"), (0, 1, 0));
        assert_eq!(parse_version("2.1.0-beta"), (2, 1, 0));
        assert!(is_newer("2.0.1", "0.1.0"));
        assert!(is_newer("2.0.1", "2.0.0"));
        assert!(!is_newer("2.0.1", "2.0.1"));
        assert!(!is_newer("2.0.0", "2.0.1"));
        assert!(!is_newer("0.1.0", "2.0.1"));
    }

    #[test]
    fn reads_version_from_status_json() {
        assert_eq!(status_version(r#"{"version":"0.1.0","onboarded":true}"#).as_deref(), Some("0.1.0"));
        assert_eq!(status_version(r#"{"version":"2.0.1"}"#).as_deref(), Some("2.0.1"));
        assert_eq!(status_version(r#"{"otra":"cosa"}"#), None);
        assert_eq!(status_version("no es json"), None);
        assert_eq!(status_version(r#"{"version":""}"#), None);
    }

    #[test]
    fn finds_listening_pid_and_ignores_client_connections() {
        let sample = "  Proto  Dirección local          Dirección remota        Estado           PID\r\n  TCP    127.0.0.1:4192         127.0.0.1:18082        ESTABLISHED     16160\r\n  TCP    127.0.0.1:18082        0.0.0.0:0              LISTENING       21020\r\n  TCP    127.0.0.1:18082        127.0.0.1:4192         ESTABLISHED     21020\r\n  TCP    127.0.0.1:18082        0.0.0.0:0              LISTENING       11111\r\n";
        assert_eq!(parse_netstat_pid(sample, 18082), Some(21020));
        assert_eq!(parse_netstat_pid(sample, 18083), None);
        let empty = "  TCP    0.0.0.0:8080           0.0.0.0:0              LISTENING       4\r\n";
        assert_eq!(parse_netstat_pid(empty, 8080), Some(4));
    }

    #[test]
    fn recognizes_mired_in_tasklist_csv() {
        assert_eq!(tasklist_is_mired("\"mired.exe\",\"21020\",\"Console\",\"1\",\"8.604 KB\"\r\n"), Some(true));
        assert_eq!(tasklist_is_mired("\"chrome.exe\",\"1234\",\"Console\",\"1\",\"100.000 KB\"\r\n"), Some(false));
        assert_eq!(tasklist_is_mired("INFO: No tasks are running which match the specified criteria.\r\n"), None);
        assert_eq!(tasklist_is_mired(""), None);
    }
}
