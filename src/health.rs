//! Salud de la red: latencia, pérdida, DNS, IP pública, test de velocidad y puntuación explicada.

use crate::net;
use crate::now_ts;
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::net::{IpAddr, Ipv4Addr};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PingStats {
    pub sent: u32,
    pub replies: u32,
    pub avg_ms: Option<f64>,
    pub loss_pct: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpeedResult {
    pub down_mbps: f64,
    pub up_mbps: f64,
    pub at: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct ScorePart {
    pub key: String,
    pub label: String,
    pub points: f64,
    pub max: f64,
    pub detail: String,
}

pub struct ScoreInput {
    pub router_ms: Option<f64>,
    pub internet_ms: Option<f64>,
    pub loss_pct: Option<f64>,
    pub down_mbps: Option<f64>,
    pub unknown_online: usize,
    pub suspicious_online: usize,
    pub ssid: Option<String>,
    pub security: Option<String>,
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn parse_reply_time_ms(line: &str) -> Option<f64> {
    let lower = line.to_ascii_lowercase();
    let idx = lower.find("ms")?;
    let before = lower[..idx].trim_end();
    let number: String = before.chars().rev().take_while(|c| c.is_ascii_digit() || *c == '.').collect::<String>().chars().rev().collect();
    if number.is_empty() {
        return None;
    }
    let value: f64 = number.parse().ok()?;
    let prefix = before[..before.len() - number.len()].trim_end();
    if prefix.ends_with('<') {
        Some(0.5)
    } else {
        Some(value)
    }
}

/// Interpreta la salida de `ping` (Windows o Linux, en cualquier idioma).
pub fn parse_ping_output(text: &str, sent: u32) -> PingStats {
    let mut replies = 0u32;
    let mut times: Vec<f64> = Vec::new();
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        if !lower.contains("ttl=") {
            continue;
        }
        replies += 1;
        if let Some(ms) = parse_reply_time_ms(line) {
            times.push(ms);
        }
    }
    let avg_ms = if times.is_empty() {
        None
    } else {
        Some(round1(times.iter().sum::<f64>() / times.len() as f64))
    };
    let loss_pct = if sent == 0 {
        0.0
    } else {
        round1(((sent.saturating_sub(replies)) as f64 / sent as f64) * 100.0)
    };
    PingStats { sent, replies, avg_ms, loss_pct }
}

/// Hace `count` pings y devuelve latencia media y pérdida.
pub fn ping_stats(host: &str, count: u32) -> PingStats {
    let count_s = count.to_string();
    let out = if cfg!(windows) {
        net::run_sync("ping", &["-n", &count_s, "-w", "1000", host])
    } else {
        net::run_sync("ping", &["-c", &count_s, "-W", "1", host])
    }
    .unwrap_or_default();
    parse_ping_output(&out, count)
}

/// Servidores DNS que usa el equipo ahora mismo.
pub fn dns_servers() -> Vec<String> {
    #[cfg(windows)]
    {
        let ps = "Get-DnsClientServerAddress -AddressFamily IPv4 | Where-Object { $_.ServerAddresses } | ForEach-Object { $_.ServerAddresses } | Select-Object -Unique";
        if let Some(out) = net::run_sync("powershell", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", ps]) {
            let list: Vec<String> = out
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| l.parse::<Ipv4Addr>().is_ok())
                .collect();
            if !list.is_empty() {
                return list;
            }
        }
    }
    if let Ok(text) = std::fs::read_to_string("/etc/resolv.conf") {
        let list: Vec<String> = text
            .lines()
            .filter_map(|l| l.split_whitespace().nth(1).map(|s| s.to_string()))
            .filter(|l| l.parse::<IpAddr>().is_ok())
            .collect();
        if !list.is_empty() {
            return list;
        }
    }
    Vec::new()
}

/// IP pública (consulta api.ipify.org; es la única llamada externa fuera del test de velocidad y Discord).
pub fn public_ip() -> Option<String> {
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(4)).build();
    let text = agent.get("https://api.ipify.org").call().ok()?.into_string().ok()?;
    let ip = text.trim().to_string();
    if ip.parse::<IpAddr>().is_ok() {
        Some(ip)
    } else {
        None
    }
}

/// Test de velocidad honesto con el endpoint público de Cloudflare: 10 MB de bajada y 3 MB de subida.
pub fn speed_test() -> Result<SpeedResult, String> {
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(40)).build();

    let t0 = Instant::now();
    let resp = agent
        .get("https://speed.cloudflare.com/__down?bytes=10000000")
        .call()
        .map_err(|e| format!("No se pudo medir la bajada: {e}"))?;
    let mut buf: Vec<u8> = Vec::new();
    resp.into_reader().read_to_end(&mut buf).map_err(|e| format!("Se cortó la descarga: {e}"))?;
    let secs_down = t0.elapsed().as_secs_f64().max(0.001);
    if buf.len() < 100_000 {
        return Err("La descarga de prueba fue demasiado corta para medirla.".to_string());
    }
    let down_mbps = buf.len() as f64 * 8.0 / 1_000_000.0 / secs_down;

    let payload = vec![0u8; 3_000_000];
    let t1 = Instant::now();
    agent
        .post("https://speed.cloudflare.com/__up")
        .set("Content-Type", "application/octet-stream")
        .send_bytes(&payload)
        .map_err(|e| format!("No se pudo medir la subida: {e}"))?;
    let secs_up = t1.elapsed().as_secs_f64().max(0.001);
    let up_mbps = payload.len() as f64 * 8.0 / 1_000_000.0 / secs_up;

    Ok(SpeedResult { down_mbps: round1(down_mbps), up_mbps: round1(up_mbps), at: now_ts() })
}

/// Heurística: ¿el nombre de la Wi-Fi parece el de fábrica del router o del operador?
pub fn is_default_ssid(ssid: &str) -> bool {
    let s = ssid.trim().to_ascii_lowercase();
    if s.is_empty() {
        return false;
    }
    const PATTERNS: &[&str] = &[
        "movistar", "vodafone", "orange-", "orange_", "jazztel", "livebox", "digifibra", "tp-link", "tplink", "tp_link",
        "netgear", "d-link", "dlink", "linksys", "wlan-", "wifi-", "mi wifi", "miwifi", "huawei-", "router-", "default",
        "mired", "wifimadrid", "mi fibra", "ono-", "lowi", "simyo", "pepephone", "finetwork", "masmovil", "telecable",
    ];
    PATTERNS.iter().any(|p| s.starts_with(p))
}

fn band(value: f64, bands: &[(f64, f64, &str)]) -> (f64, String) {
    for (limit, points, text) in bands {
        if value <= *limit {
            return (*points, (*text).to_string());
        }
    }
    let last = bands.last().copied().unwrap_or((0.0, 0.0, ""));
    (last.1, last.2.to_string())
}

/// Calcula la puntuación 0-100 y la explicación de cada parte. Las partes sin datos no restan.
pub fn compute_score(input: &ScoreInput) -> (u8, Vec<ScorePart>) {
    let mut parts: Vec<ScorePart> = Vec::new();
    let mut push = |key: &str, label: &str, points: f64, max: f64, detail: String| {
        parts.push(ScorePart { key: key.to_string(), label: label.to_string(), points: round1(points), max, detail });
    };

    if let Some(ms) = input.router_ms {
        let (p, d) = band(
            ms,
            &[
                (5.0, 20.0, "El router responde muy rápido. La conexión con él es excelente."),
                (15.0, 16.0, "El router responde bien. No deberías notar retraso."),
                (30.0, 10.0, "El router tarda algo más de lo normal. Puede ser el Wi-Fi o que esté saturado."),
                (60.0, 5.0, "El router responde lento. Acércate a él o revisa si hay muchas cosas usándolo."),
                (f64::MAX, 2.0, "El router responde muy lento. Revisa el Wi-Fi o reinícialo."),
            ],
        );
        push("latencia_router", "Latencia al router", p, 20.0, format!("{ms} ms. {d}"));
    }

    if let Some(ms) = input.internet_ms {
        let (p, d) = band(
            ms,
            &[
                (20.0, 20.0, "Tu internet responde muy rápido."),
                (40.0, 16.0, "Tu internet responde bien."),
                (80.0, 10.0, "Tu internet responde algo lento. Puede ser normal si hay mucha gente conectada."),
                (150.0, 5.0, "Tu internet responde lento. Si notas esperas al abrir páginas, habla con tu operador."),
                (f64::MAX, 2.0, "Tu internet responde muy lento ahora mismo."),
            ],
        );
        push("latencia_internet", "Latencia a internet", p, 20.0, format!("{ms} ms. {d}"));
    }

    if let Some(loss) = input.loss_pct {
        let (p, d) = band(
            loss,
            &[
                (0.0, 20.0, "No se perdió ningún paquete. La conexión es estable."),
                (5.0, 12.0, "Se pierden algunos paquetes. Puede haber microcortes."),
                (20.0, 6.0, "Se pierden bastantes paquetes. Notarás cortes o lentitud."),
                (f64::MAX, 0.0, "Se pierde casi todo. La conexión está fallando."),
            ],
        );
        push("perdida", "Pérdida de paquetes", p, 20.0, format!("{loss} % de paquetes perdidos. {d}"));
    }

    if let Some(down) = input.down_mbps {
        let (p, d) = if down >= 300.0 {
            (20.0, "La velocidad de bajada es excelente.")
        } else if down >= 100.0 {
            (18.0, "La velocidad de bajada es muy buena.")
        } else if down >= 50.0 {
            (15.0, "La velocidad de bajada es buena para varios equipos a la vez.")
        } else if down >= 20.0 {
            (10.0, "La velocidad de bajada da para navegar y ver vídeo en HD.")
        } else if down >= 5.0 {
            (5.0, "La velocidad de bajada es baja para uso moderno.")
        } else {
            (2.0, "La velocidad de bajada es muy baja.")
        };
        push("velocidad", "Velocidad de bajada", p, 20.0, format!("{down} Mbps medidos en el último test. {d}"));
    }

    let (p, d) = if input.suspicious_online > 0 {
        (2.0, format!("Hay {} dispositivo(s) marcados como sospechosos conectados ahora. Revísalos.", input.suspicious_online))
    } else if input.unknown_online == 0 {
        (20.0, "Todos los dispositivos conectados están reconocidos. Bien.".to_string())
    } else if input.unknown_online <= 2 {
        (13.0, format!("Hay {} dispositivo(s) conectados sin reconocer. Márcalos como conocidos si son tuyos.", input.unknown_online))
    } else {
        (5.0, format!("Hay {} dispositivos conectados sin reconocer. Dedica un minuto a identificarlos.", input.unknown_online))
    };
    push("dispositivos", "Dispositivos reconocidos", p, 20.0, d);

    let mut sec_points = 20.0f64;
    let mut notes: Vec<String> = Vec::new();
    match input.ssid.as_deref() {
        Some(ssid) if is_default_ssid(ssid) => {
            sec_points -= 8.0;
            notes.push("El nombre de tu Wi-Fi parece el de fábrica.".to_string());
        }
        Some(_) => {}
        None => {
            sec_points -= 4.0;
            notes.push("No se pudo leer el nombre del Wi-Fi.".to_string());
        }
    }
    match input.security.as_deref() {
        Some(sec) => {
            let up = sec.to_ascii_uppercase();
            if up.contains("WPA") {
                notes.push(format!("Cifrado {sec}: correcto."));
            } else if up.contains("WEP") {
                sec_points -= 12.0;
                notes.push(format!("Cifrado {sec}: es antiguo y fácil de romper. Cambia el router a WPA2 o WPA3."));
            } else if up.contains("OPEN") || up.contains("ABIERTA") || up.contains("NONE") {
                sec_points -= 14.0;
                notes.push("La Wi-Fi está abierta, sin contraseña.".to_string());
            } else {
                notes.push(format!("Cifrado detectado: {sec}."));
            }
        }
        None => {
            sec_points -= 4.0;
            notes.push("No se pudo leer el cifrado de la Wi-Fi.".to_string());
        }
    }
    push("seguridad", "Seguridad de la Wi-Fi", sec_points.max(0.0), 20.0, notes.join(" "));

    let earned: f64 = parts.iter().map(|p| p.points).sum();
    let max: f64 = parts.iter().map(|p| p.max).sum();
    let score = if max > 0.0 { ((earned / max) * 100.0).round().clamp(0.0, 100.0) as u8 } else { 0 };
    (score, parts)
}

/// Texto sencillo que resume la puntuación.
pub fn score_summary(score: u8) -> &'static str {
    match score {
        85..=100 => "Tu red está muy sana. Todo responde bien y no hay nada raro a la vista.",
        70..=84 => "Tu red está bastante sana. Hay algún detalle pequeño que puedes mejorar.",
        50..=69 => "Tu red funciona, pero hay varias cosas que conviene revisar.",
        30..=49 => "Tu red tiene problemas. Mira los consejos y las barras rojas.",
        _ => "Tu red tiene problemas serios ahora mismo. Empieza por lo que está en rojo.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_spanish_ping_replies() {
        let out = "Haciendo ping a 1.1.1.1 con 32 bytes de datos:\r\nRespuesta desde 1.1.1.1: bytes=32 tiempo=12ms TTL=57\r\nRespuesta desde 1.1.1.1: bytes=32 tiempo=14ms TTL=57\r\nRespuesta desde 1.1.1.1: bytes=32 tiempo<1ms TTL=57\r\nTiempo de espera agotado para esta solicitud.\r\n\r\nEstadísticas del ping para 1.1.1.1:\r\n    Paquetes: enviados = 4, recibidos = 3, perdidos = 1 (25% perdidos),\r\nTiempo aproximado de ida y vuelta en milisegundos:\r\n    Mínimo = 0ms, Máximo = 14ms, Media = 8ms\r\n";
        let stats = parse_ping_output(out, 4);
        assert_eq!(stats.replies, 3);
        assert_eq!(stats.avg_ms, Some(8.8));
        assert_eq!(stats.loss_pct, 25.0);
    }

    #[test]
    fn parses_linux_ping_replies() {
        let out = "64 bytes from 1.1.1.1: icmp_seq=1 ttl=57 time=9.42 ms\n64 bytes from 1.1.1.1: icmp_seq=2 ttl=57 time=10.5 ms\n\n2 packets transmitted, 2 received, 0% packet loss\n";
        let stats = parse_ping_output(out, 2);
        assert_eq!(stats.replies, 2);
        assert_eq!(stats.loss_pct, 0.0);
        assert_eq!(stats.avg_ms, Some(10.0));
    }

    #[test]
    fn total_loss_gives_none_latency() {
        let stats = parse_ping_output("Tiempo de espera agotado.\n", 4);
        assert_eq!(stats.replies, 0);
        assert_eq!(stats.avg_ms, None);
        assert_eq!(stats.loss_pct, 100.0);
    }

    #[test]
    fn detects_default_ssids() {
        assert!(is_default_ssid("DIGIFIBRA-MLO-zCAx"));
        assert!(is_default_ssid("Movistar_1234"));
        assert!(is_default_ssid("Vodafone-A1B2"));
        assert!(is_default_ssid("TP-Link_2.4GHz"));
        assert!(is_default_ssid("WLAN-9F2A"));
        assert!(!is_default_ssid("MiCasa-5G"));
        assert!(!is_default_ssid("El Wi-Fi de Daniel"));
        assert!(!is_default_ssid(""));
    }

    #[test]
    fn perfect_network_scores_100() {
        let input = ScoreInput {
            router_ms: Some(3.0),
            internet_ms: Some(15.0),
            loss_pct: Some(0.0),
            down_mbps: Some(400.0),
            unknown_online: 0,
            suspicious_online: 0,
            ssid: Some("MiCasa-5G".into()),
            security: Some("WPA2-Personal".into()),
        };
        let (score, parts) = compute_score(&input);
        assert_eq!(score, 100);
        assert_eq!(parts.len(), 6);
        assert!(parts.iter().all(|p| p.points <= p.max));
    }

    #[test]
    fn bad_network_scores_low_and_explains() {
        let input = ScoreInput {
            router_ms: Some(120.0),
            internet_ms: Some(300.0),
            loss_pct: Some(40.0),
            down_mbps: Some(2.0),
            unknown_online: 6,
            suspicious_online: 1,
            ssid: Some("DIGIFIBRA-MLO-zCAx".into()),
            security: Some("Open".into()),
        };
        let (score, parts) = compute_score(&input);
        assert!(score < 25, "score inesperado: {score}");
        let sec = parts.iter().find(|p| p.key == "seguridad").unwrap();
        assert_eq!(sec.points, 0.0);
        assert!(sec.detail.contains("abierta"));
        let dev = parts.iter().find(|p| p.key == "dispositivos").unwrap();
        assert_eq!(dev.points, 2.0);
    }

    #[test]
    fn missing_parts_do_not_penalize() {
        let input = ScoreInput {
            router_ms: None,
            internet_ms: None,
            loss_pct: None,
            down_mbps: None,
            unknown_online: 0,
            suspicious_online: 0,
            ssid: Some("MiCasa".into()),
            security: Some("WPA3-Personal".into()),
        };
        let (score, parts) = compute_score(&input);
        assert_eq!(parts.len(), 2);
        assert_eq!(score, 100);
        assert!(score_summary(score).contains("muy sana"));
    }
}
