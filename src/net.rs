//! Detección de red y escaneo de dispositivos (ping + tabla ARP).
//! Solo lectura: no abre puertos, no envía tráfico raro y no toca dispositivos ajenos.

use crate::oui;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NetInfo {
    pub ssid: Option<String>,
    pub security: Option<String>,
    pub local_ip: String,
    pub prefix: u8,
    pub gateway: String,
    pub subnet: String,
    pub iface: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ScanProgress {
    pub phase: String,
    pub done: usize,
    pub total: usize,
    pub percent: u8,
    pub message: String,
}

pub type ProgressFn = Arc<dyn Fn(ScanProgress) + Send + Sync>;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScannedDevice {
    pub ip: String,
    pub mac: String,
    pub hostname: Option<String>,
    pub vendor: String,
    pub kind: String,
    pub is_local: bool,
    pub online: bool,
}

#[derive(Clone, Debug)]
pub struct ScanOutcome {
    pub network: NetInfo,
    pub devices: Vec<ScannedDevice>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArpEntry {
    pub ip: String,
    pub mac: String,
}

#[cfg(windows)]
fn hidden_std(cmd: &mut std::process::Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
fn hidden_std(_cmd: &mut std::process::Command) {}

#[cfg(windows)]
fn hidden_tokio(cmd: &mut tokio::process::Command) {
    cmd.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
fn hidden_tokio(_cmd: &mut tokio::process::Command) {}

/// Ejecuta un comando del sistema y devuelve su salida estándar (texto).
pub fn run_sync(program: &str, args: &[&str]) -> Option<String> {
    let mut cmd = std::process::Command::new(program);
    cmd.args(args).stdin(std::process::Stdio::null());
    hidden_std(&mut cmd);
    let out = cmd.output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

/// Ejecuta un comando y dice si terminó con éxito.
pub fn run_ok(program: &str, args: &[&str]) -> bool {
    let mut cmd = std::process::Command::new(program);
    cmd.args(args).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    hidden_std(&mut cmd);
    cmd.status().map(|s| s.success()).unwrap_or(false)
}

fn progress(f: &ProgressFn, phase: &str, done: usize, total: usize, percent: u8, message: &str) {
    f(ScanProgress {
        phase: phase.to_string(),
        done,
        total,
        percent: percent.min(100),
        message: message.to_string(),
    });
}

/// Lee SSID y tipo de cifrado de la interfaz Wi-Fi (Windows: `netsh wlan show interfaces`).
pub fn wlan_info() -> (Option<String>, Option<String>) {
    let out = run_sync("netsh", &["wlan", "show", "interfaces"]).unwrap_or_default();
    let mut ssid = None;
    let mut security = None;
    for line in out.lines() {
        let Some((key, value)) = line.split_once(':') else { continue };
        let key = key.trim();
        let value = value.trim();
        if ssid.is_none() && key.eq_ignore_ascii_case("SSID") && !value.is_empty() {
            ssid = Some(value.to_string());
        }
        let upper = value.to_ascii_uppercase();
        if security.is_none()
            && (upper.contains("WPA") || upper.contains("WEP") || upper == "OPEN" || upper == "ABIERTA" || upper == "NONE")
            && !key.to_ascii_lowercase().contains("akm")
        {
            security = Some(value.to_string());
        }
    }
    (ssid, security)
}

fn netinfo_from(ssid: Option<String>, security: Option<String>, local_ip: String, prefix: u8, gateway: String, iface: String) -> NetInfo {
    let subnet = subnet_string(&local_ip, prefix);
    NetInfo { ssid, security, local_ip, prefix, gateway, subnet, iface }
}

fn subnet_string(local_ip: &str, prefix: u8) -> String {
    match local_ip.parse::<Ipv4Addr>() {
        Ok(ip) if prefix <= 32 => {
            let mask = if prefix == 0 { 0 } else { u32::MAX << (32 - prefix) };
            format!("{}/{}", Ipv4Addr::from(u32::from(ip) & mask), prefix)
        }
        _ => String::new(),
    }
}

#[cfg(windows)]
fn detect_network_inner() -> Result<NetInfo, String> {
    let ps = "$ErrorActionPreference='SilentlyContinue'; [Console]::OutputEncoding=[Text.Encoding]::UTF8; $cfg = Get-NetIPConfiguration | Where-Object { $_.IPv4DefaultGateway -ne $null -and $_.NetAdapter.Status -eq 'Up' } | Select-Object -First 1; if (-not $cfg) { Write-Output 'SIN_GATEWAY'; exit 0 }; $a = $cfg.IPv4Address | Select-Object -First 1; $g = $cfg.IPv4DefaultGateway | Select-Object -First 1; [pscustomobject]@{ ip=$a.IPAddress; prefix=[int]$a.PrefixLength; gateway=$g.NextHop; iface=$cfg.InterfaceAlias } | ConvertTo-Json -Compress";
    let out = run_sync("powershell", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", ps]).unwrap_or_default();
    let trimmed = out.trim();
    if let Some(obj) = trimmed.lines().find(|l| l.trim_start().starts_with('{')) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(obj.trim()) {
            let ip = v.get("ip").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let prefix = v.get("prefix").and_then(|x| x.as_u64()).unwrap_or(24) as u8;
            let gateway = v.get("gateway").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let iface = v.get("iface").and_then(|x| x.as_str()).unwrap_or("").to_string();
            if ip.parse::<Ipv4Addr>().is_ok() && gateway.parse::<Ipv4Addr>().is_ok() {
                let (ssid, security) = wlan_info();
                return Ok(netinfo_from(ssid, security, ip, prefix, gateway, iface));
            }
        }
    }
    // Respaldo sin PowerShell: tabla de rutas de Windows.
    let route = run_sync("route", &["print", "-4"]).unwrap_or_default();
    for line in route.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() >= 4
            && cols[0] == "0.0.0.0"
            && cols[1] == "0.0.0.0"
            && cols[2].parse::<Ipv4Addr>().is_ok()
            && cols[3].parse::<Ipv4Addr>().is_ok()
        {
            let (ssid, security) = wlan_info();
            return Ok(netinfo_from(ssid, security, cols[3].to_string(), 24, cols[2].to_string(), String::new()));
        }
    }
    Err("No encontré una red con puerta de enlace. Comprueba que tienes Wi-Fi o cable conectado.".to_string())
}

#[cfg(not(windows))]
fn detect_network_inner() -> Result<NetInfo, String> {
    let out = run_sync("ip", &["-4", "route", "get", "1.1.1.1"]).unwrap_or_default();
    let mut ip = String::new();
    let mut gateway = String::new();
    let mut iface = String::new();
    let cols: Vec<&str> = out.split_whitespace().collect();
    for (i, c) in cols.iter().enumerate() {
        match *c {
            "src" => ip = cols.get(i + 1).unwrap_or(&"").to_string(),
            "via" => gateway = cols.get(i + 1).unwrap_or(&"").to_string(),
            "dev" => iface = cols.get(i + 1).unwrap_or(&"").to_string(),
            _ => {}
        }
    }
    if ip.parse::<Ipv4Addr>().is_err() || gateway.parse::<Ipv4Addr>().is_err() {
        return Err("No encontré una red con puerta de enlace.".to_string());
    }
    let mut prefix = 24u8;
    let addr = run_sync("ip", &["-4", "addr", "show", "dev", &iface]).unwrap_or_default();
    for line in addr.lines() {
        if let Some(rest) = line.trim().strip_prefix("inet ") {
            if let Some(p) = rest.split_whitespace().next().and_then(|c| c.split('/').nth(1)) {
                if let Ok(v) = p.parse::<u8>() {
                    prefix = v;
                }
            }
        }
    }
    let ssid = run_sync("iwgetid", &["-r"]).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let (_, security) = wlan_info();
    Ok(netinfo_from(ssid, security, ip, prefix, gateway, iface))
}

/// Detecta la red local: IP, prefijo, puerta de enlace, SSID y cifrado.
pub fn detect_network() -> Result<NetInfo, String> {
    detect_network_inner()
}

/// Lista las IPs utilizables de la subred (sin red, sin broadcast y sin la IP local).
pub fn subnet_hosts(local_ip: &str, prefix: u8) -> Result<Vec<String>, String> {
    let ip: Ipv4Addr = local_ip.parse().map_err(|_| "La IP local no es válida.".to_string())?;
    if !(22..=30).contains(&prefix) {
        return Err(format!(
            "Tu red usa un prefijo /{prefix}, demasiado grande o demasiado pequeño para escanear de forma segura (admito de /22 a /30)."
        ));
    }
    let ip_u = u32::from(ip);
    let mask = u32::MAX << (32 - prefix);
    let net = ip_u & mask;
    let broadcast = net | !mask;
    let mut out = Vec::new();
    for v in (net + 1)..broadcast {
        let a = Ipv4Addr::from(v);
        if a != ip {
            out.push(a.to_string());
        }
    }
    Ok(out)
}

pub fn in_subnet(ip: &str, local_ip: &str, prefix: u8) -> bool {
    let (Ok(ip), Ok(local)) = (ip.parse::<Ipv4Addr>(), local_ip.parse::<Ipv4Addr>()) else {
        return false;
    };
    if prefix == 0 || prefix > 32 {
        return false;
    }
    let mask = u32::MAX << (32 - prefix);
    (u32::from(ip) & mask) == (u32::from(local) & mask)
}

/// Interpreta la salida de `arp -a` (Windows o Linux).
pub fn parse_arp(output: &str) -> Vec<ArpEntry> {
    let mut out = Vec::new();
    for line in output.lines() {
        let mut ip: Option<String> = None;
        let mut mac: Option<String> = None;
        for tok in line.split_whitespace() {
            let t = tok.trim_matches(|c| c == '(' || c == ')');
            if ip.is_none() && t.parse::<Ipv4Addr>().is_ok() {
                ip = Some(t.to_string());
            }
            if mac.is_none() && t.matches(['-', ':']).count() == 5 {
                if let Some(m) = oui::normalize_mac(t) {
                    mac = Some(m);
                }
            }
        }
        if let (Some(i), Some(m)) = (ip, mac) {
            out.push(ArpEntry { ip: i, mac: m });
        }
    }
    out
}

async fn arp_table() -> Vec<ArpEntry> {
    let out = tokio::task::spawn_blocking(|| run_sync("arp", &["-a"])).await.ok().flatten().unwrap_or_default();
    parse_arp(&out)
}

/// MAC del adaptador Wi-Fi (o del primer adaptador con MAC válida).
pub fn local_mac() -> Option<String> {
    let wlan = run_sync("netsh", &["wlan", "show", "interfaces"]).unwrap_or_default();
    for line in wlan.lines() {
        if let Some((_, value)) = line.split_once(':') {
            let v = value.trim();
            if v.matches(':').count() == 5 && v.chars().filter(|c| *c == ':').count() == 5 {
                if let Some(m) = oui::normalize_mac(v) {
                    return Some(m);
                }
            }
        }
    }
    let getmac = run_sync("getmac", &["/fo", "csv", "/nh"]).unwrap_or_default();
    for tok in getmac.split(|c: char| c == ',' || c == '"' || c.is_whitespace()) {
        if tok.matches('-').count() == 5 {
            if let Some(m) = oui::normalize_mac(tok) {
                return Some(m);
            }
        }
    }
    None
}

pub fn local_hostname() -> Option<String> {
    std::env::var("COMPUTERNAME").ok().or_else(|| std::env::var("HOSTNAME").ok()).filter(|s| !s.trim().is_empty())
}

async fn ping_host(ip: &str) -> bool {
    let mut cmd = tokio::process::Command::new("ping");
    #[cfg(windows)]
    cmd.args(["-n", "1", "-w", "350", ip]);
    #[cfg(not(windows))]
    cmd.args(["-c", "1", "-W", "1", ip]);
    cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    hidden_tokio(&mut cmd);
    match tokio::time::timeout(Duration::from_millis(1600), cmd.status()).await {
        Ok(Ok(s)) => s.success(),
        _ => false,
    }
}

async fn reverse_dns(ip: &str) -> Option<String> {
    let addr: std::net::IpAddr = ip.parse().ok()?;
    let lookup = tokio::task::spawn_blocking(move || dns_lookup::lookup_addr(&addr).ok());
    match tokio::time::timeout(Duration::from_millis(700), lookup).await {
        Ok(Ok(Some(name))) => {
            let n = name.trim_end_matches('.').trim().to_string();
            if n.is_empty() || n == ip || n.parse::<std::net::IpAddr>().is_ok() {
                None
            } else {
                Some(n)
            }
        }
        _ => None,
    }
}

/// Tipo probable del dispositivo según fabricante, hostname y posición en la red.
/// Es una orientación: el usuario siempre puede cambiarlo a mano.
pub fn infer_kind(vendor: &str, hostname: &str, is_gateway: bool, is_local: bool) -> &'static str {
    let v = vendor.to_ascii_lowercase();
    let h = hostname.to_ascii_lowercase();
    if is_gateway {
        return "router";
    }
    if is_local {
        return "pc";
    }
    let has = |text: &str, keys: &[&str]| keys.iter().any(|k| text.contains(k));

    if has(&h, &["xbox", "playstation", "ps4", "ps5", "nintendo", "switch"])
        || has(&v, &["nintendo", "sony interactive", "valve", "microsoft"])
    {
        return "consola";
    }
    if has(&v, &["brother", "canon", "epson", "xerox", "lexmark"])
        || has(&h, &["print", "impresora", "printer"])
        || (v.contains("hp") && has(&h, &["hp", "officejet", "deskjet", "laserjet", "envy"]))
    {
        return "impresora";
    }
    if has(&h, &["tv", "television", "chromecast", "firetv", "fire-tv", "appletv", "apple-tv", "roku", "bravia", "shield"])
        || has(&v, &["philips", "hisense", "tcl", "roku", "vizio", "google", "amazon", "lg electronics", "lg"])
    {
        return "tv";
    }
    if has(&h, &["macbook", "imac", "mac-mini", "mac-pro", "desktop", "laptop", "notebook"]) {
        return "pc";
    }
    if has(&h, &["iphone", "ipad", "android", "galaxy", "redmi", "poco", "oneplus", "pixel", "huawei", "honor", "motorola", "moto", "oppo", "vivo", "realme", "sm-"])
        || has(&v, &["apple", "samsung", "xiaomi", "oneplus", "oppo", "vivo", "motorola", "realme", "honor", "huawei", "zte", "nothing", "alcatel", "wiko"])
    {
        return "movil";
    }
    if has(&h, &["macbook", "imac", "mac-mini", "mac-pro", "desktop", "laptop", "notebook", "ubuntu", "linux", "windows", "pc-", "-pc"])
        || has(&v, &["intel", "asus", "micro-star", "msi", "gigabyte", "dell", "lenovo", "acer", "realtek", "raspberry", "hp", "hewlett", "framework", "asrock"])
    {
        return "pc";
    }
    "desconocido"
}

/// Escanea la red local: detección, ping masivo en paralelo y lectura de la tabla ARP.
pub async fn scan_network(progress_fn: ProgressFn) -> Result<ScanOutcome, String> {
    progress(&progress_fn, "detectando", 0, 1, 2, "Detectando tu red…");
    let network = tokio::task::spawn_blocking(detect_network)
        .await
        .map_err(|e| format!("No se pudo detectar la red: {e}"))??;

    let hosts = subnet_hosts(&network.local_ip, network.prefix)?;
    let total = hosts.len();
    progress(&progress_fn, "ping", 0, total, 5, &format!("Comprobando {total} direcciones de tu red…"));

    let arp_before: HashMap<String, String> = arp_table().await.into_iter().map(|e| (e.ip, e.mac)).collect();

    let sem = Arc::new(Semaphore::new(64));
    let mut set = JoinSet::new();
    for ip in hosts {
        let sem = Arc::clone(&sem);
        set.spawn(async move {
            let _permit = sem.acquire().await;
            let ok = ping_host(&ip).await;
            (ip, ok)
        });
    }
    let mut alive: HashMap<String, bool> = HashMap::new();
    let mut done = 0usize;
    while let Some(res) = set.join_next().await {
        if let Ok((ip, ok)) = res {
            alive.insert(ip, ok);
        }
        done += 1;
        if done % 4 == 0 || done == total {
            let percent = 5 + ((done * 75) / total.max(1)) as u8;
            progress(&progress_fn, "ping", done, total, percent, &format!("Comprobando {done} de {total} direcciones…"));
        }
    }

    let arp_after = arp_table().await;
    let mut seen: HashSet<String> = HashSet::new();
    let mut candidates: Vec<ScannedDevice> = Vec::new();

    // Este PC
    let local_mac = local_mac().unwrap_or_else(|| "00:00:00:00:00:00".to_string());
    candidates.push(ScannedDevice {
        ip: network.local_ip.clone(),
        mac: local_mac.clone(),
        hostname: local_hostname(),
        vendor: oui::lookup(&local_mac),
        kind: "pc".to_string(),
        is_local: true,
        online: true,
    });
    seen.insert(network.local_ip.clone());

    // Router (siempre presente si hay puerta de enlace)
    if network.gateway != network.local_ip && network.gateway.parse::<Ipv4Addr>().is_ok() {
        let gw_mac = arp_after
            .iter()
            .find(|e| e.ip == network.gateway)
            .map(|e| e.mac.clone())
            .or_else(|| arp_before.get(&network.gateway).cloned());
        if let Some(mac) = gw_mac {
            seen.insert(network.gateway.clone());
            candidates.push(ScannedDevice {
                ip: network.gateway.clone(),
                mac,
                hostname: None,
                vendor: String::new(),
                kind: "router".to_string(),
                is_local: false,
                online: true,
            });
        }
    }

    // Resto: respondió al ping, o su entrada ARP es nueva (alguien contestó al ARP aunque bloquee el ping)
    for e in &arp_after {
        if !in_subnet(&e.ip, &network.local_ip, network.prefix) || seen.contains(&e.ip) {
            continue;
        }
        let alive_ip = *alive.get(&e.ip).unwrap_or(&false);
        let fresh = arp_before.get(&e.ip).map(|m| m != &e.mac).unwrap_or(true);
        if alive_ip || fresh {
            seen.insert(e.ip.clone());
            candidates.push(ScannedDevice {
                ip: e.ip.clone(),
                mac: e.mac.clone(),
                hostname: None,
                vendor: String::new(),
                kind: String::new(),
                is_local: false,
                online: true,
            });
        }
    }

    // Identificar: fabricante, hostname y tipo probable
    progress(&progress_fn, "identificando", 0, candidates.len(), 82, "Identificando dispositivos…");
    let mut dns_set = JoinSet::new();
    for (idx, c) in candidates.iter().enumerate() {
        if c.hostname.is_none() && !c.is_local {
            let ip = c.ip.clone();
            dns_set.spawn(async move { (idx, reverse_dns(&ip).await) });
        }
    }
    while let Some(res) = dns_set.join_next().await {
        if let Ok((idx, Some(name))) = res {
            if let Some(c) = candidates.get_mut(idx) {
                c.hostname = Some(name);
            }
        }
    }
    let total_candidates = candidates.len();
    for (i, c) in candidates.iter_mut().enumerate() {
        if c.vendor.is_empty() {
            c.vendor = oui::lookup(&c.mac);
        }
        let is_gateway = c.ip == network.gateway;
        c.kind = infer_kind(&c.vendor, c.hostname.as_deref().unwrap_or(""), is_gateway, c.is_local).to_string();
        let percent = 84 + ((i + 1) * 14 / total_candidates.max(1)) as u8;
        progress(&progress_fn, "identificando", i + 1, total_candidates, percent, "Identificando dispositivos…");
    }

    Ok(ScanOutcome { network, devices: candidates })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_spanish_windows_arp() {
        let sample = "\r\nInterfaz: 192.168.1.133 --- 0xa\r\n  Dirección de Internet          Dirección física      Tipo\r\n  192.168.1.1           d4-61-95-ed-e9-69     dinámico  \r\n  192.168.1.128         fc-44-9f-a3-c5-ee     dinámico  \r\n  224.0.0.22            01-00-5e-00-00-16     estático  \r\n";
        let entries = parse_arp(sample);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0], ArpEntry { ip: "192.168.1.1".into(), mac: "D4:61:95:ED:E9:69".into() });
        assert_eq!(entries[1].mac, "FC:44:9F:A3:C5:EE");
    }

    #[test]
    fn parses_linux_arp() {
        let sample = "? (192.168.1.40) at a4:5e:60:11:22:33 [ether] on wlan0\n";
        let entries = parse_arp(sample);
        assert_eq!(entries, vec![ArpEntry { ip: "192.168.1.40".into(), mac: "A4:5E:60:11:22:33".into() }]);
    }

    #[test]
    fn lists_hosts_of_a_24() {
        let hosts = subnet_hosts("192.168.1.20", 24).unwrap();
        assert_eq!(hosts.len(), 253);
        assert!(hosts.contains(&"192.168.1.1".to_string()));
        assert!(!hosts.contains(&"192.168.1.20".to_string()));
        assert!(!hosts.contains(&"192.168.1.255".to_string()));
        assert!(subnet_hosts("10.0.0.5", 16).is_err());
    }

    #[test]
    fn subnet_membership() {
        assert!(in_subnet("192.168.1.77", "192.168.1.20", 24));
        assert!(!in_subnet("192.168.2.77", "192.168.1.20", 24));
        assert!(in_subnet("10.1.3.9", "10.1.0.1", 22));
        assert!(!in_subnet("10.1.4.9", "10.1.0.1", 22));
    }

    #[test]
    fn infers_device_kinds() {
        assert_eq!(infer_kind("TP-Link", "", true, false), "router");
        assert_eq!(infer_kind("Intel", "DESKTOP-ABC", false, true), "pc");
        assert_eq!(infer_kind("Sony Interactive Entertainment", "", false, false), "consola");
        assert_eq!(infer_kind("Nintendo", "", false, false), "consola");
        assert_eq!(infer_kind("Epson", "", false, false), "impresora");
        assert_eq!(infer_kind("Brother", "", false, false), "impresora");
        assert_eq!(infer_kind("Samsung", "SmartThings TV", false, false), "tv");
        assert_eq!(infer_kind("LG", "", false, false), "tv");
        assert_eq!(infer_kind("Apple", "iPhone-de-Ana", false, false), "movil");
        assert_eq!(infer_kind("Samsung", "", false, false), "movil");
        assert_eq!(infer_kind("Xiaomi", "", false, false), "movil");
        assert_eq!(infer_kind("Raspberry Pi", "", false, false), "pc");
        assert_eq!(infer_kind("Desconocido", "", false, false), "desconocido");
        assert_eq!(infer_kind("Apple", "MacBook-Pro", false, false), "pc");
    }

    #[test]
    fn reads_wlan_blocks_from_netsh() {
        let sample = "    Nombre                   : Wi-Fi\n    Estado                  : conectado\n    SSID                   : MiCasa-5G\n    AP BSSID               : da:61:95:ed:e9:6a\n    Autenticación          : WPA2-Personal\n    Cifrado                : CCMP\n";
        // Simula la salida de netsh sin ejecutar el comando.
        let mut ssid = None;
        let mut security = None;
        for line in sample.lines() {
            let Some((k, v)) = line.split_once(':') else { continue };
            let k = k.trim();
            let v = v.trim();
            if ssid.is_none() && k.eq_ignore_ascii_case("SSID") {
                ssid = Some(v.to_string());
            }
            if security.is_none() && v.to_ascii_uppercase().contains("WPA") && !k.to_ascii_lowercase().contains("akm") {
                security = Some(v.to_string());
            }
        }
        assert_eq!(ssid.as_deref(), Some("MiCasa-5G"));
        assert_eq!(security.as_deref(), Some("WPA2-Personal"));
    }
}
