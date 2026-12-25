//! Análisis del Wi-Fi para mejorarlo: canales, bandas, ancho, ubicación del router,
//! saturación (bufferbloat) y comparación antes/después.
//!
//! Todo sale de datos que Windows da de verdad (`netsh wlan`), de pings y de pruebas de carga
//! que el usuario lanza a mano. Cuando algo no se puede medir, se dice en vez de inventarlo.

use crate::health;
use crate::net;
use crate::now_ts;
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

// ---------- modelos ----------

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct WifiCurrent {
    pub connected: bool,
    pub ssid: Option<String>,
    pub bssid: Option<String>,
    /// "2.4", "5", "6" o "" si no se pudo saber.
    pub band: String,
    pub channel: Option<u32>,
    /// Solo si el controlador lo expone en `netsh wlan show interfaces`.
    pub width_mhz: Option<u32>,
    pub radio: Option<String>,
    pub signal_pct: Option<u32>,
    pub rssi_dbm: Option<i32>,
    pub rx_mbps: Option<u32>,
    pub tx_mbps: Option<u32>,
    pub security: Option<String>,
    pub iface: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WifiBss {
    pub ssid: String,
    pub bssid: String,
    pub signal_pct: Option<u32>,
    pub radio: Option<String>,
    pub band: String,
    pub channel: Option<u32>,
    pub utilization_pct: Option<u32>,
    pub stations: Option<u32>,
    pub security: Option<String>,
    pub own: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct DriverInfo {
    pub radio_types: Vec<String>,
    pub bands_supported: Option<u32>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ChannelSlot {
    pub channel: u32,
    pub label: String,
    /// 0..1, ocupación relativa del canal según las redes cercanas.
    pub level: f64,
    pub count: u32,
    pub networks: Vec<String>,
    pub own: bool,
    pub recommended: bool,
    pub current: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct BandChannels {
    pub band: String,
    pub slots: Vec<ChannelSlot>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AltPlan {
    pub channel: u32,
    pub width_mhz: u32,
    pub score: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BandRecommendation {
    pub band: String,
    pub label: String,
    pub available: bool,
    pub networks: usize,
    pub best_channel: Option<u32>,
    pub best_width_mhz: Option<u32>,
    pub best_score: Option<f64>,
    pub current_channel: Option<u32>,
    pub score_now: Option<f64>,
    pub current_ok: bool,
    pub reason: String,
    pub usage: String,
    pub alternatives: Vec<AltPlan>,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TopRecommendation {
    pub band: String,
    pub title: String,
    pub detail: String,
    pub channel: Option<u32>,
    pub width_mhz: Option<u32>,
    pub current_band: Option<String>,
    pub current_channel: Option<u32>,
    pub current_ok: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Placement {
    pub level: String,
    pub headline: String,
    pub detail: String,
    pub signal_pct: Option<u32>,
    pub rssi_dbm: Option<i32>,
    pub link_mbps: Option<u32>,
    pub tips: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tip {
    pub id: String,
    pub level: String,
    pub title: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct WifiReport {
    pub networks_note: String,
    pub current: WifiCurrent,
    pub networks: Vec<WifiBss>,
    pub channels: Vec<BandChannels>,
    pub bands: Vec<BandRecommendation>,
    pub recommendation: TopRecommendation,
    pub placement: Placement,
    pub tips: Vec<Tip>,
    pub driver: DriverInfo,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bufferbloat {
    pub idle_router_ms: Option<f64>,
    pub loaded_router_ms: Option<f64>,
    pub idle_internet_ms: Option<f64>,
    pub loaded_internet_ms: Option<f64>,
    pub added_ms: Option<f64>,
    pub loss_pct: Option<f64>,
    pub grade: String,
    pub verdict: String,
    pub down_mbps: Option<f64>,
    pub at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Measurement {
    pub id: i64,
    pub ts: i64,
    pub band: String,
    pub channel: Option<u32>,
    pub width_mhz: Option<u32>,
    pub signal_pct: Option<u32>,
    pub rssi_dbm: Option<i32>,
    pub utilization_pct: Option<u32>,
    pub stations: Option<u32>,
    pub router_ms: Option<f64>,
    pub internet_ms: Option<f64>,
    pub loss_pct: Option<f64>,
    pub loaded_router_ms: Option<f64>,
    pub loaded_internet_ms: Option<f64>,
    pub added_ms: Option<f64>,
    pub down_mbps: Option<f64>,
    pub up_mbps: Option<f64>,
}

// ---------- utilidades de parseo ----------

fn ikey(k: &str) -> String {
    k.trim().to_lowercase()
}

fn is_key(k: &str, names: &[&str]) -> bool {
    let k = ikey(k);
    names.iter().any(|n| k == *n)
}

fn starts_key(k: &str, names: &[&str]) -> bool {
    let k = ikey(k);
    names.iter().any(|n| k.starts_with(n))
}

fn first_u32(value: &str) -> Option<u32> {
    let digits: String = value.chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

fn first_f64(value: &str) -> Option<f64> {
    let cleaned: String = value.chars().filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
    if cleaned.is_empty() || cleaned == "-" {
        return None;
    }
    cleaned.parse().ok()
}

fn percent_value(value: &str) -> Option<u32> {
    // "75%" o "46 (18 %)" -> porcentaje antes del signo %.
    let idx = value.find('%')?;
    let before = &value[..idx];
    let digits: String = before.chars().rev().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
    digits.chars().rev().collect::<String>().parse().ok()
}

/// Normaliza la banda a "2.4", "5" o "6". Si no viene en el texto, se deduce del canal.
pub fn normalize_band(value: &str, channel: Option<u32>) -> String {
    let l = value.to_lowercase();
    if l.contains('6') {
        return "6".to_string();
    }
    if l.contains('5') {
        return "5".to_string();
    }
    if l.contains('2') {
        return "2.4".to_string();
    }
    match channel {
        Some(c) if (1..=14).contains(&c) => "2.4".to_string(),
        Some(c) if (32..=177).contains(&c) => "5".to_string(),
        _ => String::new(),
    }
}

/// Lee la salida de `netsh wlan show interfaces` (español o inglés).
pub fn parse_interface(out: &str) -> WifiCurrent {
    let mut cur = WifiCurrent::default();
    let mut state: Option<String> = None;
    for line in out.lines() {
        let Some((k, v)) = line.split_once(':') else { continue };
        let k = k.trim();
        let v = v.trim();
        if is_key(k, &["nombre", "name"]) {
            if cur.iface.is_none() && !v.is_empty() {
                cur.iface = Some(v.to_string());
            }
        } else if is_key(k, &["estado", "state"]) {
            state = Some(v.to_lowercase());
        } else if is_key(k, &["ssid"]) {
            if cur.ssid.is_none() && !v.is_empty() {
                cur.ssid = Some(v.to_string());
            }
        } else if is_key(k, &["ap bssid", "bssid"]) {
            if cur.bssid.is_none() && !v.is_empty() {
                cur.bssid = Some(v.to_lowercase());
            }
        } else if is_key(k, &["banda", "band"]) {
            if cur.band.is_empty() && !v.is_empty() {
                cur.band = normalize_band(v, None);
            }
        } else if is_key(k, &["canal", "channel"]) {
            if cur.channel.is_none() {
                cur.channel = first_u32(v);
            }
        } else if starts_key(k, &["ancho de banda del canal", "channel width"]) {
            if cur.width_mhz.is_none() {
                cur.width_mhz = first_u32(v);
            }
        } else if is_key(k, &["tipo de radio", "radio type"]) {
            if cur.radio.is_none() && !v.is_empty() {
                cur.radio = Some(v.to_string());
            }
        } else if is_key(k, &["autenticación", "authentication"]) {
            if cur.security.is_none() && !v.is_empty() {
                cur.security = Some(v.to_string());
            }
        } else if is_key(k, &["señal", "signal"]) {
            if cur.signal_pct.is_none() {
                cur.signal_pct = percent_value(v);
            }
        } else if is_key(k, &["rssi"]) {
            if cur.rssi_dbm.is_none() {
                cur.rssi_dbm = first_f64(v).map(|x| x.round() as i32);
            }
        } else if starts_key(k, &["velocidad de recepción", "receive rate"]) && cur.rx_mbps.is_none() {
            cur.rx_mbps = first_u32(v);
        } else if starts_key(k, &["velocidad de transmisión", "transmit rate"]) && cur.tx_mbps.is_none() {
            cur.tx_mbps = first_u32(v);
        }
    }
    cur.connected = match state {
        Some(s) => s.starts_with("conectado") || s.starts_with("connected"),
        None => cur.ssid.is_some(),
    };
    if cur.band.is_empty() {
        cur.band = normalize_band("", cur.channel);
    }
    cur
}

/// Lee la salida de `netsh wlan show networks mode=bssid` (español o inglés).
pub fn parse_networks(out: &str) -> Vec<WifiBss> {
    let mut list: Vec<WifiBss> = Vec::new();
    let mut ssid = String::new();
    let mut security: Option<String> = None;
    let mut bssid_seen = false;
    let mut bss: Option<WifiBss> = None;

    let flush = |bss: &mut Option<WifiBss>, list: &mut Vec<WifiBss>| {
        if let Some(b) = bss.take() {
            if !b.bssid.is_empty() {
                list.push(b);
            }
        }
    };

    for line in out.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some((k, v)) = line.split_once(':') else { continue };
        let k_trim = k.trim();
        let v_trim = v.trim();
        let kl = ikey(k_trim);

        // Cabecera de red: "SSID 1 : Nombre"
        if kl.starts_with("ssid") && !kl.starts_with("bssid") {
            flush(&mut bss, &mut list);
            ssid = v_trim.to_string();
            security = None;
            bssid_seen = false;
            continue;
        }
        // Cabecera de punto de acceso: "BSSID 1 : aa:bb:..."
        if kl.starts_with("bssid") {
            flush(&mut bss, &mut list);
            bssid_seen = true;
            bss = Some(WifiBss {
                ssid: ssid.clone(),
                bssid: v_trim.to_lowercase(),
                signal_pct: None,
                radio: None,
                band: String::new(),
                channel: None,
                utilization_pct: None,
                stations: None,
                security: security.clone(),
                own: false,
            });
            continue;
        }
        if !bssid_seen {
            if is_key(k_trim, &["autenticación", "authentication"]) && !v_trim.is_empty() {
                security = Some(v_trim.to_string());
            }
            continue;
        }
        let Some(b) = bss.as_mut() else { continue };
        if is_key(k_trim, &["señal", "signal"]) {
            b.signal_pct = percent_value(v_trim);
        } else if is_key(k_trim, &["tipo de radio", "radio type"]) {
            b.radio = Some(v_trim.to_string());
        } else if is_key(k_trim, &["banda", "band"]) {
            b.band = normalize_band(v_trim, b.channel);
        } else if is_key(k_trim, &["canal", "channel"]) {
            b.channel = first_u32(v_trim);
            if b.band.is_empty() {
                b.band = normalize_band("", b.channel);
            }
        } else if is_key(k_trim, &["estaciones conectadas", "connected stations"]) {
            b.stations = first_u32(v_trim);
        } else if is_key(k_trim, &["uso del canal", "channel utilization"]) {
            b.utilization_pct = percent_value(v_trim).or_else(|| first_u32(v_trim));
        }
    }
    flush(&mut bss, &mut list);
    list
}

/// Lee la salida de `netsh wlan show drivers`: tipos de radio y número de bandas.
pub fn parse_drivers(out: &str) -> DriverInfo {
    let mut info = DriverInfo::default();
    for line in out.lines() {
        let Some((k, v)) = line.split_once(':') else { continue };
        let k = k.trim();
        if is_key(k, &["tipos de radio admitidos", "radio types supported"]) {
            info.radio_types = v.split_whitespace().map(|s| s.to_string()).collect();
        } else if is_key(k, &["número de bandas admitidas", "number of bands supported"]) {
            info.bands_supported = first_u32(v);
        }
    }
    info
}

// ---------- análisis ----------

fn weight(b: &WifiBss) -> f64 {
    let sig = (b.signal_pct.unwrap_or(15) as f64 / 100.0).clamp(0.15, 1.0);
    let util = b.utilization_pct.unwrap_or(0) as f64 / 100.0;
    sig * (1.0 + util)
}

fn same_own(b: &WifiBss, current: &WifiCurrent) -> bool {
    match (current.bssid.as_deref(), current.ssid.as_deref()) {
        (Some(cb), _) if !cb.is_empty() => b.bssid.eq_ignore_ascii_case(cb),
        (_, Some(cs)) if !cs.is_empty() => b.ssid == cs && (!b.band.is_empty() && !current.band.is_empty() && b.band == current.band),
        _ => false,
    }
}

fn overlap_24(dist: i64) -> f64 {
    match dist {
        0 => 1.0,
        1 => 0.75,
        2 => 0.5,
        3 => 0.3,
        4 => 0.12,
        _ => 0.0,
    }
}

fn dist_to_span(ch: u32, lo: u32, hi: u32) -> i64 {
    if ch < lo {
        (lo - ch) as i64
    } else if ch > hi {
        (ch - hi) as i64
    } else {
        0
    }
}

fn span_factor(dist: i64) -> f64 {
    match dist {
        0 => 1.0,
        1..=4 => 0.55,
        5..=8 => 0.2,
        _ => 0.0,
    }
}

fn plan_span(primary: u32, width: u32) -> (u32, u32) {
    let half = match width {
        160 => 14,
        80 => 6,
        40 => 2,
        _ => 0,
    };
    (primary.saturating_sub(half), primary + half)
}

fn score_24(channel: u32, bss: &[WifiBss], current: &WifiCurrent) -> f64 {
    let mut s = 0.0;
    for b in bss.iter().filter(|b| b.band == "2.4" && !same_own(b, current)) {
        if let Some(c) = b.channel {
            let d = (c as i64 - channel as i64).abs();
            s += overlap_24(d) * weight(b);
        }
    }
    s
}

fn plan_score(primary: u32, width: u32, band: &str, bss: &[WifiBss], current: &WifiCurrent) -> f64 {
    let (lo, hi) = plan_span(primary, width);
    let mut s = 0.0;
    for b in bss.iter().filter(|b| b.band == band && !same_own(b, current)) {
        if let Some(c) = b.channel {
            s += span_factor(dist_to_span(c, lo, hi)) * weight(b);
        }
    }
    let width_penalty = match width {
        20 => 0.35,
        40 => 0.15,
        _ => 0.0,
    };
    // En 5 GHz, los canales 52-64 y 100-144 son DFS (radar): el router puede cambiar solo.
    let dfs = band == "5" && ((52..=144).contains(&lo) || (52..=144).contains(&hi));
    s + width_penalty + if dfs { 0.5 } else { 0.0 }
}

fn available_bands(current: &WifiCurrent, bss: &[WifiBss], driver: &DriverInfo) -> (bool, bool, bool) {
    let bands = driver.bands_supported.unwrap_or(0);
    let radios = driver.radio_types.join(" ").to_lowercase();
    let modern = radios.contains("802.11ac") || radios.contains("802.11ax") || radios.contains("802.11be") || radios.is_empty();
    let any = |band: &str| bss.iter().any(|b| b.band == band);
    let b24 = bands == 0 || bands >= 1 || any("2.4");
    let b5 = bands >= 2 || modern || any("5") || current.band == "5";
    let b6 = bands >= 3 || any("6") || current.band == "6";
    (b24, b5, b6)
}

fn band_usage(band: &str) -> &'static str {
    match band {
        "2.4" => "Llega más lejos y atraviesa mejor las paredes, pero es más lenta y suele estar más saturada. Úsala lejos del router o para aparatos que no necesitan velocidad.",
        "5" => "Más rápida y con más canales. Pierde alcance con las paredes. Suele ser la mejor opción si estás cerca o a media distancia del router.",
        "6" => "La banda más limpia y rápida, solo disponible en routers y equipos Wi-Fi 6E o Wi-Fi 7. Alcanza menos distancia.",
        _ => "",
    }
}

fn band_label(band: &str) -> String {
    match band {
        "2.4" => "2,4 GHz".to_string(),
        "5" => "5 GHz".to_string(),
        "6" => "6 GHz".to_string(),
        _ => band.to_string(),
    }
}

fn band_recommendation(band: &str, available: bool, bss: &[WifiBss], current: &WifiCurrent) -> BandRecommendation {
    let networks = bss.iter().filter(|b| b.band == band).count();
    let cur_ch = if current.band == band { current.channel } else { None };
    let mut base = BandRecommendation {
        band: band.to_string(),
        label: band_label(band),
        available,
        networks,
        best_channel: None,
        best_width_mhz: None,
        best_score: None,
        current_channel: cur_ch,
        score_now: None,
        current_ok: false,
        reason: String::new(),
        usage: band_usage(band).to_string(),
        alternatives: Vec::new(),
        note: String::new(),
    };
    if !available {
        base.reason = format!(
            "Tu adaptador no muestra la banda de {}. Para usarla haría falta un router y un equipo compatibles.",
            base.label
        );
        return base;
    }
    match band {
        "2.4" => {
            let mut plans: Vec<AltPlan> = (1..=13u32)
                .map(|ch| AltPlan { channel: ch, width_mhz: 20, score: score_24(ch, bss, current) })
                .collect();
            plans.sort_by(|a, b| {
                let pa = if [1, 6, 11].contains(&a.channel) { 0 } else { 1 };
                let pb = if [1, 6, 11].contains(&b.channel) { 0 } else { 1 };
                a.score.partial_cmp(&b.score).unwrap_or(std::cmp::Ordering::Equal).then(pa.cmp(&pb)).then(a.channel.cmp(&b.channel))
            });
            let best = &plans[0];
            base.best_channel = Some(best.channel);
            base.best_width_mhz = Some(20);
            base.best_score = Some(round2(best.score));
            base.alternatives = plans.iter().take(3).skip(1).cloned().collect();
            if let Some(c) = cur_ch {
                let now_score = score_24(c, bss, current);
                base.score_now = Some(round2(now_score));
                base.current_ok = now_score <= best.score + 0.2;
                if base.current_ok {
                    base.reason = format!(
                        "Tu canal actual ({c}) ya está entre los más limpios de 2,4 GHz. No hace falta cambiarlo."
                    );
                } else {
                    base.reason = format!(
                        "El canal {c} tiene más interferencia que el {}. Cambiar a {} MHz en 2,4 GHz suele reducir cortes y lentitud en horas punta; no aumentará tu velocidad máxima de internet.",
                        best.channel, 20
                    );
                }
            } else {
                base.reason = format!(
                    "El canal {} es el que menos se solapa con las redes cercanas. Usa 20 MHz en 2,4 GHz: 40 MHz aquí suele empeorar por la interferencia.",
                    best.channel
                );
            }
            base.note = "En 2,4 GHz solo los canales 1, 6 y 11 no se solapan entre sí. Los demás comparten frecuencia con los vecinos.".to_string();
        }
        "5" => {
            let others5 = bss.iter().filter(|b| b.band == "5" && !same_own(b, current)).count();
            if others5 == 0 {
                if let Some(c) = cur_ch {
                    let width = current.width_mhz.filter(|w| [20, 40, 80, 160].contains(w)).unwrap_or(80);
                    base.best_channel = Some(c);
                    base.best_width_mhz = Some(width);
                    base.best_score = Some(0.0);
                    base.score_now = Some(0.0);
                    base.current_ok = true;
                    base.reason = format!(
                        "No veo otras redes de 5 GHz cerca, así que tu canal actual ({c}) está limpio. No hay nada que cambiar por interferencia. Si tu router sufre cortes por radar en canales DFS (52-64 o 100-144), el bloque 36-48 con 80 MHz es la alternativa sin radar."
                    );
                    base.note = "En España, 5 GHz usa los canales 36-64 (52-64 pueden sufrir radar) y 100-144 (DFS). Windows no siempre dice el ancho de canal actual; compruébalo en tu router.".to_string();
                    return base;
                }
            }
            let mut plans: Vec<AltPlan> = Vec::new();
            for (ch, w) in (36..=64u32).step_by(4).map(|c| (c, 20)) {
                plans.push(AltPlan { channel: ch, width_mhz: w, score: plan_score(ch, w, "5", bss, current) });
            }
            for ch in (100..=140u32).step_by(4) {
                plans.push(AltPlan { channel: ch, width_mhz: 20, score: plan_score(ch, 20, "5", bss, current) });
            }
            for ch in [36u32, 44, 52, 60, 100, 108, 116, 124, 132, 140] {
                plans.push(AltPlan { channel: ch, width_mhz: 40, score: plan_score(ch, 40, "5", bss, current) });
            }
            for ch in [36u32, 52, 100, 116, 132] {
                plans.push(AltPlan { channel: ch, width_mhz: 80, score: plan_score(ch, 80, "5", bss, current) });
            }
            plans.sort_by(|a, b| a.score.partial_cmp(&b.score).unwrap_or(std::cmp::Ordering::Equal).then(b.width_mhz.cmp(&a.width_mhz)).then(a.channel.cmp(&b.channel)));
            let best = plans[0].clone();
            base.best_channel = Some(best.channel);
            base.best_width_mhz = Some(best.width_mhz);
            base.best_score = Some(round2(best.score));
            base.alternatives = plans.iter().filter(|p| p.channel != best.channel || p.width_mhz != best.width_mhz).take(3).cloned().collect();
            let (lo, hi) = plan_span(best.channel, best.width_mhz);
            if let Some(c) = cur_ch {
                let now_score = match current.width_mhz {
                    Some(w) if w >= 20 => Some(plan_score(c, w, "5", bss, current)),
                    _ => plans.iter().filter(|p| c >= plan_span(p.channel, p.width_mhz).0 && c <= plan_span(p.channel, p.width_mhz).1).map(|p| p.score).fold(None, |acc: Option<f64>, s| Some(acc.map_or(s, |a| a.min(s)))),
                };
                base.score_now = now_score.map(round2);
                base.current_ok = c >= lo && c <= hi;
                if base.current_ok {
                    base.reason = format!(
                        "Tu canal actual ({c}) está dentro del mejor bloque de 5 GHz (canales {lo}-{hi}, {} MHz). No hace falta cambiarlo.",
                        best.width_mhz
                    );
                } else {
                    base.reason = format!(
                        "El bloque {} MHz que empieza en el canal {} (canales {lo}-{hi}) es el que menos choca con las redes de 5 GHz cercanas. Ahora estás en el canal {c}.",
                        best.width_mhz, best.channel
                    );
                }
            } else {
                base.reason = format!(
                    "El mejor bloque es {} MHz desde el canal {} (canales {lo}-{hi}), con menos interferencia cercana. Si tu router no deja elegir el bloque, elige un canal primario dentro de {} a {}.",
                    best.width_mhz, best.channel, lo, hi
                );
            }
            base.note = "En España, 5 GHz usa los canales 36-64 (52-64 pueden sufrir radar) y 100-144 (DFS). Windows no siempre dice el ancho de canal actual; compruébalo en tu router.".to_string();
        }
        "6" => {
            let mut plans: Vec<AltPlan> = Vec::new();
            for psc in [5u32, 21, 37, 53, 69, 85] {
                plans.push(AltPlan { channel: psc, width_mhz: 80, score: plan_score(psc, 80, "6", bss, current) });
                plans.push(AltPlan { channel: psc, width_mhz: 40, score: plan_score(psc, 40, "6", bss, current) });
            }
            plans.sort_by(|a, b| a.score.partial_cmp(&b.score).unwrap_or(std::cmp::Ordering::Equal).then(b.width_mhz.cmp(&a.width_mhz)).then(a.channel.cmp(&b.channel)));
            let best = plans[0].clone();
            base.best_channel = Some(best.channel);
            base.best_width_mhz = Some(best.width_mhz);
            base.best_score = Some(round2(best.score));
            base.alternatives = plans.iter().filter(|p| p.channel != best.channel || p.width_mhz != best.width_mhz).take(3).cloned().collect();
            let (lo, hi) = plan_span(best.channel, best.width_mhz);
            if let Some(c) = cur_ch {
                base.current_ok = c >= lo && c <= hi;
                base.reason = if base.current_ok {
                    format!("Tu canal actual ({c}) está en el mejor bloque de 6 GHz (canales {lo}-{hi}).")
                } else {
                    format!("Prueba el canal PSC {} con {} MHz (bloque {lo}-{hi}), el más libre de 6 GHz cerca de ti.", best.channel, best.width_mhz)
                };
            } else {
                base.reason = format!(
                    "Prueba el canal PSC {} con {} MHz. En 6 GHz los canales PSC son los que mejor funcionan con varios puntos de acceso. Si tu router no muestra este número, usa la configuración automática de 6 GHz.",
                    best.channel, best.width_mhz
                );
            }
            base.note = "En Europa, 6 GHz solo existe en la parte baja (canales 1-93) y necesita Wi-Fi 6E o Wi-Fi 7 en el router y en el equipo.".to_string();
        }
        _ => {}
    }
    base
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn build_slots_24(bss: &[WifiBss], current: &WifiCurrent, best: Option<u32>) -> Vec<ChannelSlot> {
    let mut raw: Vec<(u32, f64, u32, Vec<String>, bool)> = Vec::new();
    for ch in 1..=13u32 {
        let mut score = 0.0;
        let mut count = 0;
        let mut names: Vec<String> = Vec::new();
        let mut own = false;
        for b in bss.iter().filter(|b| b.band == "2.4") {
            if let Some(c) = b.channel {
                let f = overlap_24((c as i64 - ch as i64).abs());
                if f > 0.0 {
                    score += f * weight(b);
                    if c == ch {
                        count += 1;
                        if names.len() < 4 {
                            names.push(if b.ssid.is_empty() { "(red oculta)".to_string() } else { b.ssid.clone() });
                        }
                        if same_own(b, current) {
                            own = true;
                        }
                    }
                }
            }
        }
        raw.push((ch, score, count, names, own));
    }
    let max = raw.iter().map(|r| r.1).fold(0.0f64, f64::max).max(0.3);
    raw.into_iter()
        .map(|(ch, score, count, networks, own)| ChannelSlot {
            channel: ch,
            label: ch.to_string(),
            level: round2((score / max).clamp(0.0, 1.0)),
            count,
            networks,
            own,
            recommended: best == Some(ch),
            current: current.band == "2.4" && current.channel == Some(ch),
        })
        .collect()
}

fn build_slots_5(bss: &[WifiBss], current: &WifiCurrent, best: Option<u32>) -> Vec<ChannelSlot> {
    let channels: Vec<u32> = (36..=64u32).step_by(4).chain((100..=144u32).step_by(4)).collect();
    let mut raw: Vec<(u32, f64, u32, Vec<String>, bool)> = Vec::new();
    for ch in channels {
        let mut score = 0.0;
        let mut count = 0;
        let mut names: Vec<String> = Vec::new();
        let mut own = false;
        for b in bss.iter().filter(|b| b.band == "5") {
            if let Some(c) = b.channel {
                let f = span_factor((c as i64 - ch as i64).abs());
                if f > 0.0 {
                    score += f * weight(b);
                    if c == ch {
                        count += 1;
                        if names.len() < 4 {
                            names.push(if b.ssid.is_empty() { "(red oculta)".to_string() } else { b.ssid.clone() });
                        }
                        if same_own(b, current) {
                            own = true;
                        }
                    }
                }
            }
        }
        raw.push((ch, score, count, names, own));
    }
    let max = raw.iter().map(|r| r.1).fold(0.0f64, f64::max).max(0.3);
    raw.into_iter()
        .map(|(ch, score, count, networks, own)| ChannelSlot {
            channel: ch,
            label: ch.to_string(),
            level: round2((score / max).clamp(0.0, 1.0)),
            count,
            networks,
            own,
            recommended: best == Some(ch),
            current: current.band == "5" && current.channel == Some(ch),
        })
        .collect()
}

fn build_slots_6(bss: &[WifiBss], current: &WifiCurrent, best: Option<u32>) -> Vec<ChannelSlot> {
    let channels: Vec<u32> = vec![5, 21, 37, 53, 69, 85];
    let mut raw: Vec<(u32, f64, u32, Vec<String>, bool)> = Vec::new();
    for ch in channels {
        let mut score = 0.0;
        let mut count = 0;
        let mut names: Vec<String> = Vec::new();
        let mut own = false;
        for b in bss.iter().filter(|b| b.band == "6") {
            if let Some(c) = b.channel {
                let d = (c as i64 - ch as i64).abs();
                let f = if d <= 8 { 1.0 - (d as f64 / 10.0) } else { 0.0 };
                if f > 0.0 {
                    score += f * weight(b);
                    if d <= 8 {
                        count += 1;
                        if names.len() < 4 {
                            names.push(if b.ssid.is_empty() { "(red oculta)".to_string() } else { b.ssid.clone() });
                        }
                        if same_own(b, current) {
                            own = true;
                        }
                    }
                }
            }
        }
        raw.push((ch, score, count, names, own));
    }
    let max = raw.iter().map(|r| r.1).fold(0.0f64, f64::max).max(0.3);
    raw.into_iter()
        .map(|(ch, score, count, networks, own)| ChannelSlot {
            channel: ch,
            label: ch.to_string(),
            level: round2((score / max).clamp(0.0, 1.0)),
            count,
            networks,
            own,
            recommended: best == Some(ch),
            current: current.band == "6" && current.channel == Some(ch),
        })
        .collect()
}

fn build_placement(current: &WifiCurrent) -> Placement {
    let rssi = current.rssi_dbm;
    let sig = current.signal_pct;
    let link = current.rx_mbps.max(current.tx_mbps);
    let (level, headline, detail) = match rssi {
        Some(r) if r >= -55 => ("excelente", "La señal que llega desde donde estás es excelente", "Estás cerca del router o hay pocas paredes de por medio. Aquí no ganarás nada moviéndolo."),
        Some(r) if r >= -67 => ("buena", "La señal donde estás es buena", "Se puede usar sin problemas. Si notas cortes en habitaciones lejanas, el router está algo descentrado."),
        Some(r) if r >= -75 => ("regular", "La señal donde estás es regular", "Hay pérdida por distancia o paredes. Recolocar el router más cerca del centro de la casa suele notarse más que cambiar el canal."),
        Some(r) if r >= -85 => ("mala", "La señal donde estás es débil", "A esta distancia el Wi-Fi pierde velocidad y puede cortarse. Acércate al router o usa un repetidor o PLC con Wi-Fi."),
        Some(_) => ("muy mala", "La señal donde estás es muy débil", "Casi no llega. El router está lejos o hay demasiados obstáculos: un repetidor, PLC o malla (mesh) es la solución real."),
        None => ("sin datos", "No pude leer la fuerza de la señal", "Puede pasar si no estás conectado por Wi-Fi o si Windows no da el dato RSSI."),
    };
    let rssi_txt = rssi.map(|r| format!(" RSSI {r} dBm.")).unwrap_or_default();
    let sig_txt = sig.map(|s| format!(" Intensidad {s} %.")).unwrap_or_default();
    let link_txt = match link {
        Some(l) => format!(" Velocidad de enlace de este PC: {l} Mbps."),
        None => String::new(),
    };
    let detail = format!("{detail}{sig_txt}{rssi_txt}{link_txt} MiRed mide la señal en este PC; no busca físicamente el router.");
    Placement {
        level: level.to_string(),
        headline: headline.to_string(),
        detail,
        signal_pct: sig,
        rssi_dbm: rssi,
        link_mbps: link,
        tips: vec![
            "Centro de la casa, lo más alto posible y despejado: no dentro de un armario ni detrás de la tele.".to_string(),
            "Lejos de microondas, horno, frigorífico, acuario, espejos y muebles metálicos: el agua y el metal se comen la señal.".to_string(),
            "Las antenas, mejor verticales y separadas entre sí si el router tiene varias.".to_string(),
            "Mide antes y después desde el mismo sitio: así sabes si el cambio sirvió de algo.".to_string(),
        ],
    }
}

fn build_tips(
    current: &WifiCurrent,
    bss: &[WifiBss],
    bands: &[BandRecommendation],
    recommendation: &TopRecommendation,
    bloat: Option<&Bufferbloat>,
) -> Vec<Tip> {
    let mut tips: Vec<Tip> = Vec::new();
    let mut push = |id: &str, level: &str, title: &str, detail: String| {
        tips.push(Tip { id: id.to_string(), level: level.to_string(), title: title.to_string(), detail });
    };

    let own_5 = current.ssid.as_deref().map(|s| bss.iter().any(|b| b.band == "5" && b.ssid == s)).unwrap_or(false);
    let own_24 = current.ssid.as_deref().map(|s| bss.iter().any(|b| b.band == "2.4" && b.ssid == s)).unwrap_or(false);

    if current.connected {
        let band_rec = bands.iter().find(|b| b.band == recommendation.band);
        if let (Some(rec), Some(bch), Some(w)) = (band_rec, recommendation.channel, recommendation.width_mhz) {
            if !rec.current_ok || current.band != recommendation.band {
                let now_txt = match (current.band.as_str(), current.channel) {
                    ("", _) => "Ahora mismo no tengo tu banda actual.".to_string(),
                    (b, Some(c)) => format!("Ahora estás en {} GHz, canal {c}.", if b == "2.4" { "2,4" } else { b }),
                    (b, None) => format!("Ahora estás en {} GHz.", if b == "2.4" { "2,4" } else { b }),
                };
                push(
                    "canal",
                    "media",
                    &format!("Cambia tu Wi-Fi a {} GHz, canal {bch} con {w} MHz", if recommendation.band == "2.4" { "2,4" } else { &recommendation.band }),
                    format!(
                        "{now_txt} Entra en el panel de tu router (suele estar en http://{}), abre Wi-Fi y elige ese canal y ancho en la banda correspondiente. {}. MiRed no toca tu router: el cambio lo haces tú. Si tu router no deja elegir el número exacto, elige el más cercano dentro del mismo bloque. Al guardar se cortará el Wi-Fi unos segundos.",
                        if current.iface.is_some() { "192.168.1.1 o la IP de tu router" } else { "la IP de tu router" },
                        band_rec.map(|b| b.reason.as_str()).unwrap_or("")
                    ),
                );
            } else {
                push(
                    "canal_ok",
                    "info",
                    "Tu canal ya es de los mejores",
                    format!("Estás en {} GHz, canal {}. {} No hay nada que cambiar aquí por ahora; si notas cortes, repite el análisis en otro momento porque los vecinos también cambian de canal.", if current.band == "2.4" { "2,4" } else { &current.band }, current.channel.map(|c| c.to_string()).unwrap_or_else(|| "?".into()), band_rec.map(|b| b.reason.as_str()).unwrap_or("")),
                );
            }
        }

        if current.band == "2.4" && own_5 {
            push(
                "usa_5ghz",
                "media",
                "Tu router también emite en 5 GHz: úsala si estás cerca",
                format!(
                    "Estás conectado a «{}» en 2,4 GHz y tu misma red aparece en 5 GHz. En 5 GHz tendrás más velocidad y menos interferencias si no estás muy lejos del router. Si el móvil no cambia solo, conéctalo a mano a la red de 5 GHz.",
                    current.ssid.clone().unwrap_or_default()
                ),
            );
        } else if current.band == "5" && !own_24 && current.signal_pct.unwrap_or(0) < 40 {
            push(
                "prueba_24",
                "baja",
                "Estás lejos del router en 5 GHz",
                "Con la señal baja, 2,4 GHz puede llegar mejor aunque sea más lenta. Si tu router anuncia la misma red en 2,4 GHz, pruébala en las habitaciones lejanas.".to_string(),
            );
        }

        if let Some(b) = bss.iter().find(|b| b.own) {
            if let Some(u) = b.utilization_pct {
                if u >= 40 {
                    push(
                        "canal_ocupado",
                        "media",
                        &format!("Tu canal está bastante ocupado ({u} % de uso)"),
                        "Ese porcentaje es la carga que el propio router anuncia por el aire. Si coincide con lentitud, cambiar de canal o pasar a 5 GHz ayuda. No es un dato de tu contrato de internet.".to_string(),
                    );
                }
            }
            if let Some(st) = b.stations {
                if st > 20 {
                    push(
                        "muchas_estaciones",
                        "baja",
                        &format!("El router dice tener {st} equipos conectados en esta banda"),
                        "Muchos equipos a la vez se reparten el tiempo de antena del router. Si puedes, reparte los aparatos fijos entre 2,4 y 5 GHz, o apaga los que no uses.".to_string(),
                    );
                }
            }
        }

        if current.width_mhz.is_none() {
            push(
                "ancho",
                "baja",
                "Ancho de canal: elígelo tú en el router",
                format!(
                    "Windows no expone el ancho de canal actual en este equipo, así que MiRed no puede medirlo. En el router, pon 20 MHz en 2,4 GHz y {} MHz en 5 GHz (160 MHz solo si estás muy cerca y tu router lo admite; a veces da más problemas que ventajas).",
                    recommendation.width_mhz.map(|w| w.to_string()).unwrap_or_else(|| "80".to_string())
                ),
            );
        }

        if let Some(p) = current.signal_pct {
            if p < 50 {
                push(
                    "senal_baja",
                    "media",
                    "La señal que llega a este PC es justa",
                    format!("Tienes un {p} % de señal. Antes de tocar canales, acerca el router al centro de la casa o quita obstáculos: es lo que más se nota cuando la señal es baja. Un repetidor solo ayuda si lo pones donde aún llega buena señal."),
                );
            }
        }
    } else {
        push(
            "sin_wifi",
            "info",
            "Ahora mismo no estás conectado por Wi-Fi",
            "Si usas cable, el análisis de canales sigue valiendo para los móviles y la tele. Para medir tu conexión Wi-Fi, conéctate a tu red y vuelve a pulsar «Analizar».".to_string(),
        );
    }

    if let Some(bl) = bloat {
        if matches!(bl.grade.as_str(), "C" | "D" | "F") {
            push(
                "saturacion",
                "media",
                "Tu red se atasca cuando hay carga",
                format!(
                    "Con la línea ocupada, la latencia a internet sube {} ms (de {} a {} ms). Esto se llama bufferbloat y se nota como videollamadas o juegos que van a saltos cuando alguien descarga o ve vídeo. Si tu router tiene «QoS», «SQM» o «control de congestión», actívalo. Si no, no es algo que se arregle desde el PC.",
                    bl.added_ms.map(|v| v.round().to_string()).unwrap_or_else(|| "?".into()),
                    bl.idle_internet_ms.map(|v| v.to_string()).unwrap_or_else(|| "?".into()),
                    bl.loaded_internet_ms.map(|v| v.to_string()).unwrap_or_else(|| "?".into())
                ),
            );
        }
    }

    push(
        "expectativas",
        "info",
        "Sin milagros: qué puede y qué no puede mejorar el Wi-Fi",
        "Cambiar de canal o de banda reduce interferencias y cortes si los hay. No sube la velocidad que contrataste ni arregla una señal que no llega. Los límites reales los ponen tu router, tu operador y la distancia.".to_string(),
    );

    tips
}

/// Recalcula los consejos incluyendo el último test de saturación (si existe).
pub fn tips_for(report: &WifiReport, bloat: Option<&Bufferbloat>) -> Vec<Tip> {
    build_tips(&report.current, &report.networks, &report.bands, &report.recommendation, bloat)
}

/// Construye el análisis completo a partir de lo que Windows contesta.
pub fn analyze(current: WifiCurrent, mut bss: Vec<WifiBss>, driver: DriverInfo) -> WifiReport {
    for b in bss.iter_mut() {
        b.own = same_own(b, &current);
    }
    // Redes primero las de tu red y luego por banda/canal/senal.
    bss.sort_by(|a, b| {
        b.own
            .cmp(&a.own)
            .then(a.band.cmp(&b.band))
            .then(a.channel.unwrap_or(999).cmp(&b.channel.unwrap_or(999)))
            .then(b.signal_pct.unwrap_or(0).cmp(&a.signal_pct.unwrap_or(0)))
            .then(a.ssid.cmp(&b.ssid))
    });

    let (av24, av5, av6) = available_bands(&current, &bss, &driver);
    let bands = vec![
        band_recommendation("2.4", av24, &bss, &current),
        band_recommendation("5", av5, &bss, &current),
        band_recommendation("6", av6, &bss, &current),
    ];

    // Banda sugerida: 6 si está disponible y tu red aparece ahí; si no 5 si está disponible; si no 2,4.
    let own_in = |band: &str| current.ssid.as_deref().map(|s| bss.iter().any(|b| b.band == band && b.ssid == s && !s.is_empty())).unwrap_or(false);
    let preferred_band = if av6 && (own_in("6") || current.band == "6") {
        "6"
    } else if av5 {
        "5"
    } else if av24 {
        "2.4"
    } else {
        ""
    };
    let chosen = bands.iter().find(|b| b.band == preferred_band && b.available).or_else(|| bands.iter().find(|b| b.available));
    let (band, channel, width, current_ok) = match chosen {
        Some(b) => (b.band.clone(), b.best_channel, b.best_width_mhz, b.current_ok && current.band == b.band),
        None => (String::new(), None, None, false),
    };
    let label = if band == "2.4" { "2,4 GHz".to_string() } else { band_label(&band) };
    let (title, detail) = if band.is_empty() {
        (
            "No hay datos suficientes para recomendar un canal".to_string(),
            "Windows no me dio redes Wi-Fi visibles. Comprueba que el Wi-Fi está encendido y vuelve a analizar.".to_string(),
        )
    } else {
        let cur_txt = if current.connected {
            match (current.band.as_str(), current.channel) {
                (cb, Some(cc)) if !cb.is_empty() => format!("Estás en {} GHz, canal {cc}.", if cb == "2.4" { "2,4" } else { cb }),
                (cb, None) if !cb.is_empty() => format!("Estás en {} GHz.", if cb == "2.4" { "2,4" } else { cb }),
                _ => "No pude leer tu canal actual.".to_string(),
            }
        } else {
            "No estás conectado por Wi-Fi ahora mismo.".to_string()
        };
        let ch_txt = channel.map(|c| format!("canal {c}")).unwrap_or_default();
        let w_txt = width.map(|w| format!(" y {w} MHz")).unwrap_or_default();
        let head = format!("Usa {label} en {ch_txt}{w_txt}");
        let body = if current_ok {
            format!("{cur_txt} Ya estás en el mejor bloque para tu caso. Repite el análisis si notas cambios: los vecinos también mueven sus canales.")
        } else {
            format!("{cur_txt} {head} es la mejor opción según las redes que veo cerca y tu señal actual. {}. Cambia el canal en tu router; MiRed no lo hace por ti.", chosen.map(|b| b.reason.as_str()).unwrap_or(""))
        };
        (head, body)
    };
    let recommendation = TopRecommendation {
        band: band.clone(),
        title,
        detail,
        channel,
        width_mhz: width,
        current_band: if current.connected { Some(current.band.clone()) } else { None },
        current_channel: current.channel,
        current_ok,
    };

    let channels = vec![
        BandChannels { band: "2.4".into(), slots: build_slots_24(&bss, &current, bands.iter().find(|b| b.band == "2.4").and_then(|b| b.best_channel)) },
        BandChannels { band: "5".into(), slots: build_slots_5(&bss, &current, bands.iter().find(|b| b.band == "5").and_then(|b| b.best_channel)) },
        BandChannels { band: "6".into(), slots: build_slots_6(&bss, &current, bands.iter().find(|b| b.band == "6").and_then(|b| b.best_channel)) },
    ];

    let placement = build_placement(&current);
    let tips = build_tips(&current, &bss, &bands, &recommendation, None);
    let networks_note = if bss.len() <= 2 {
        format!(
            "Windows solo me muestra {} red(es) cercana(s) ahora mismo. Windows refresca la lista de redes cada cierto tiempo: si acabas de abrir MiRed, espera unos segundos y pulsa «Analizar» otra vez. La recomendación se basa solo en las redes que aparecen, así que con tan pocas es menos fiable.",
            bss.len()
        )
    } else {
        String::new()
    };
    WifiReport { networks_note, current, networks: bss, channels, bands, recommendation, placement, tips, driver }
}

/// Lee el estado real del Wi-Fi de este PC con `netsh wlan` y lo analiza.
pub fn collect_report() -> Result<WifiReport, String> {
    let iface = net::run_sync("netsh", &["wlan", "show", "interfaces"]).unwrap_or_default();
    let nets = net::run_sync("netsh", &["wlan", "show", "networks", "mode=bssid"]).unwrap_or_default();
    let drv = net::run_sync("netsh", &["wlan", "show", "drivers"]).unwrap_or_default();
    let current = parse_interface(&iface);
    let bss = parse_networks(&nets);
    let driver = parse_drivers(&drv);
    if !current.connected && bss.is_empty() {
        return Err("Windows no me dio datos del Wi-Fi. Comprueba que el Wi-Fi está encendido y que el servicio WLAN funciona.".to_string());
    }
    Ok(analyze(current, bss, driver))
}

// ---------- bufferbloat y medición ----------

/// Traduce la latencia añadida bajo carga a una nota y un veredicto sencillo.
pub fn bloat_grade(added_ms: f64) -> (&'static str, &'static str) {
    if added_ms <= 5.0 {
        ("A", "Sin saturación apreciable: la latencia apenas cambia con la línea ocupada.")
    } else if added_ms <= 20.0 {
        ("B", "Saturación leve: con carga la latencia sube algo, pero sigue siendo usable.")
    } else if added_ms <= 45.0 {
        ("C", "Saturación notable: con la línea ocupada se notan esperas en videollamadas o juegos.")
    } else if added_ms <= 90.0 {
        ("D", "Saturación alta: cuando alguien descarga o ve vídeo, la red va a saltos.")
    } else {
        ("F", "Saturación muy alta: la latencia se dispara con carga. Es el clásico bufferbloat.")
    }
}

fn ping_ms(host: &str, count: u32) -> Option<f64> {
    if host.is_empty() {
        return None;
    }
    health::ping_stats(host, count).avg_ms
}

fn mean(v: &[f64]) -> Option<f64> {
    if v.is_empty() {
        None
    } else {
        Some((v.iter().sum::<f64>() / v.len() as f64 * 10.0).round() / 10.0)
    }
}

fn max_of(v: &[f64]) -> Option<f64> {
    v.iter().cloned().fold(None, |acc: Option<f64>, x| Some(acc.map_or(x, |a| a.max(x))))
}

fn upload_mbps() -> Option<f64> {
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(30)).build();
    let payload = vec![0u8; 3_000_000];
    let t0 = Instant::now();
    agent.post("https://speed.cloudflare.com/__up").set("Content-Type", "application/octet-stream").send_bytes(&payload).ok()?;
    let secs = t0.elapsed().as_secs_f64().max(0.001);
    Some((payload.len() as f64 * 8.0 / 1_000_000.0 / secs * 10.0).round() / 10.0)
}

/// Mide la latencia en reposo y con la línea ocupada descargando 60 MB de Cloudflare.
/// Devuelve también la velocidad de bajada medida durante esa descarga.
pub fn bufferbloat_test(gateway: &str) -> Result<Bufferbloat, String> {
    let idle_router = ping_ms(gateway, 4);
    let idle_ping = health::ping_stats("1.1.1.1", 4);
    let idle_internet = idle_ping.avg_ms;

    let done = Arc::new(AtomicBool::new(false));
    let done_dl = Arc::clone(&done);
    let dl = std::thread::spawn(move || -> Result<f64, String> {
        let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(40)).build();
        let t0 = Instant::now();
        let resp = agent
            .get("https://speed.cloudflare.com/__down?bytes=60000000")
            .call()
            .map_err(|e| format!("No se pudo descargar la prueba: {e}"))?;
        let mut buf: Vec<u8> = Vec::new();
        resp.into_reader().read_to_end(&mut buf).map_err(|e| format!("Se cortó la descarga: {e}"))?;
        let secs = t0.elapsed().as_secs_f64().max(0.001);
        done_dl.store(true, Ordering::SeqCst);
        if buf.len() < 100_000 {
            return Err("La descarga fue demasiado corta para medirla.".to_string());
        }
        Ok((buf.len() as f64 * 8.0 / 1_000_000.0 / secs * 10.0).round() / 10.0)
    });

    let mut loaded_inet: Vec<f64> = Vec::new();
    let mut loaded_router: Vec<f64> = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(40);
    while !done.load(Ordering::SeqCst) && Instant::now() < deadline {
        if let Some(ms) = ping_ms("1.1.1.1", 1) {
            loaded_inet.push(ms);
        }
        if let Some(ms) = ping_ms(gateway, 1) {
            loaded_router.push(ms);
        }
    }
    done.store(true, Ordering::SeqCst);
    let down = dl.join().map_err(|_| "La prueba de descarga se detuvo de forma inesperada.".to_string())??;

    let loaded_internet = mean(&loaded_inet);
    let added = match (loaded_internet, idle_internet) {
        (Some(l), Some(i)) => Some(((l - i).max(0.0) * 10.0).round() / 10.0),
        _ => None,
    };
    let (grade, verdict) = match added {
        Some(a) => bloat_grade(a),
        None => ("?", "La descarga terminó antes de poder medir la latencia con carga. Prueba otra vez."),
    };
    Ok(Bufferbloat {
        idle_router_ms: idle_router,
        loaded_router_ms: max_of(&loaded_router),
        idle_internet_ms: idle_internet,
        loaded_internet_ms: loaded_internet,
        added_ms: added,
        loss_pct: Some(idle_ping.loss_pct),
        grade: grade.to_string(),
        verdict: verdict.to_string(),
        down_mbps: Some(down),
        at: now_ts(),
    })
}

/// Hace una medición completa (canales + latencia + saturación + velocidad) y la devuelve lista para guardar.
pub fn measure_now(gateway: &str) -> Result<Measurement, String> {
    let report = collect_report()?;
    let bloat = bufferbloat_test(gateway)?;
    let up = upload_mbps();
    let own = report.networks.iter().find(|b| b.own);
    Ok(Measurement {
        id: 0,
        ts: now_ts(),
        band: report.current.band.clone(),
        channel: report.current.channel,
        width_mhz: report.current.width_mhz,
        signal_pct: report.current.signal_pct,
        rssi_dbm: report.current.rssi_dbm,
        utilization_pct: own.and_then(|b| b.utilization_pct),
        stations: own.and_then(|b| b.stations),
        router_ms: bloat.idle_router_ms,
        internet_ms: bloat.idle_internet_ms,
        loss_pct: bloat.loss_pct,
        loaded_router_ms: bloat.loaded_router_ms,
        loaded_internet_ms: bloat.loaded_internet_ms,
        added_ms: bloat.added_ms,
        down_mbps: bloat.down_mbps,
        up_mbps: up,
    })
}

// ---------- datos de demostración (solo con --sembrar-demo) ----------

fn demo_bss(ssid: &str, bssid: &str, band: &str, channel: u32, signal: u32, util: Option<u32>, radio: &str) -> WifiBss {
    WifiBss {
        ssid: ssid.to_string(),
        bssid: bssid.to_string(),
        signal_pct: Some(signal),
        radio: Some(radio.to_string()),
        band: band.to_string(),
        channel: Some(channel),
        utilization_pct: util,
        stations: util.map(|_| 6),
        security: Some("WPA2-Personal".to_string()),
        own: false,
    }
}

pub fn demo_current() -> WifiCurrent {
    WifiCurrent {
        connected: true,
        ssid: Some("MiCasa-5G".into()),
        bssid: Some("d4:61:95:ed:e9:6a".into()),
        band: "5".into(),
        channel: Some(64),
        width_mhz: None,
        radio: Some("802.11ax".into()),
        signal_pct: Some(72),
        rssi_dbm: Some(-62),
        rx_mbps: Some(288),
        tx_mbps: Some(649),
        security: Some("WPA2-Personal".into()),
        iface: Some("Wi-Fi".into()),
    }
}

pub fn demo_networks() -> Vec<WifiBss> {
    vec![
        demo_bss("MiCasa-5G", "d4:61:95:ed:e9:6a", "5", 64, 72, None, "802.11ax"),
        demo_bss("MiCasa-2.4", "d4:61:95:ed:e9:69", "2.4", 6, 54, Some(36), "802.11ax"),
        demo_bss("MOVISTAR_9F2A", "a4:5e:60:11:22:33", "2.4", 1, 48, Some(52), "802.11n"),
        demo_bss("MOVISTAR_9F2A", "a4:5e:60:11:22:34", "5", 100, 30, Some(12), "802.11ac"),
        demo_bss("Vodafone-1B2C", "b0:4e:26:32:44:55", "2.4", 11, 38, Some(44), "802.11n"),
        demo_bss("Vodafone-1B2C", "b0:4e:26:32:44:56", "5", 44, 28, Some(18), "802.11ac"),
        demo_bss("Casa_Invitados", "34:ce:00:de:ad:02", "5", 60, 36, Some(15), "802.11ax"),
        demo_bss("MOVISTAR_9F2A", "a4:5e:60:11:22:35", "5", 108, 32, Some(20), "802.11ac"),
        demo_bss("Orange-4471", "ec:fa:bc:10:20:32", "5", 116, 44, Some(30), "802.11ac"),
        demo_bss("Vodafone-1B2C", "b0:4e:26:32:44:57", "5", 124, 30, Some(25), "802.11ac"),
        demo_bss("MiVecino", "5a:4b:bc:18:c7:20", "5", 132, 40, Some(20), "802.11ax"),
        demo_bss("WLAN-9F2A", "f0:18:98:77:88:9a", "5", 140, 35, Some(15), "802.11n"),
        demo_bss("Orange-4471", "ec:fa:bc:10:20:30", "2.4", 3, 24, Some(28), "802.11n"),
        demo_bss("Orange-4471", "ec:fa:bc:10:20:31", "5", 36, 22, Some(40), "802.11ac"),
        demo_bss("WLAN-9F2A", "f0:18:98:77:88:99", "2.4", 9, 18, Some(20), "802.11n"),
        demo_bss("Casa_Invitados", "34:ce:00:de:ad:01", "5", 52, 26, Some(9), "802.11ax"),
    ]
}

pub fn demo_driver() -> DriverInfo {
    DriverInfo { radio_types: vec!["802.11b".into(), "802.11g".into(), "802.11n".into(), "802.11a".into(), "802.11ac".into(), "802.11ax".into()], bands_supported: Some(2) }
}

pub fn demo_bufferbloat() -> Bufferbloat {
    Bufferbloat {
        idle_router_ms: Some(3.2),
        loaded_router_ms: Some(18.4),
        idle_internet_ms: Some(14.6),
        loaded_internet_ms: Some(38.2),
        added_ms: Some(23.6),
        loss_pct: Some(0.0),
        grade: "C".into(),
        verdict: bloat_grade(23.6).1.to_string(),
        down_mbps: Some(312.4),
        at: now_ts(),
    }
}

pub fn demo_report() -> WifiReport {
    analyze(demo_current(), demo_networks(), demo_driver())
}

pub fn demo_measurements() -> Vec<Measurement> {
    let now = now_ts();
    vec![
        Measurement {
            id: 0, ts: now - 2 * 86_400, band: "2.4".into(), channel: Some(6), width_mhz: None, signal_pct: Some(58), rssi_dbm: Some(-68),
            utilization_pct: Some(62), stations: Some(6), router_ms: Some(9.4), internet_ms: Some(31.2), loss_pct: Some(2.5),
            loaded_router_ms: Some(86.0), loaded_internet_ms: Some(142.4), added_ms: Some(111.2), down_mbps: Some(84.2), up_mbps: Some(38.6),
        },
        Measurement {
            id: 0, ts: now - 86_400, band: "5".into(), channel: Some(100), width_mhz: None, signal_pct: Some(68), rssi_dbm: Some(-64),
            utilization_pct: Some(22), stations: Some(6), router_ms: Some(4.1), internet_ms: Some(18.9), loss_pct: Some(0.0),
            loaded_router_ms: Some(34.0), loaded_internet_ms: Some(52.6), added_ms: Some(33.7), down_mbps: Some(268.5), up_mbps: Some(94.1),
        },
        Measurement {
            id: 0, ts: now - 3_600, band: "5".into(), channel: Some(64), width_mhz: None, signal_pct: Some(72), rssi_dbm: Some(-62),
            utilization_pct: Some(14), stations: Some(6), router_ms: Some(3.2), internet_ms: Some(14.6), loss_pct: Some(0.0),
            loaded_router_ms: Some(18.4), loaded_internet_ms: Some(38.2), added_ms: Some(23.6), down_mbps: Some(312.4), up_mbps: Some(96.8),
        },
    ]
}

// ---------- tests ----------

#[cfg(test)]
mod tests {
    use super::*;

    const IFACE_ES: &str = "Hay 1 interfaz en el sistema:\r\n\r\n    Nombre                   : Wi-Fi\r\n    Descripción            : Intel(R) Wi-Fi 6 AX201 160MHz\r\n    Estado                  : conectado\r\n    SSID                   : MiCasa-5G\r\n    AP BSSID               : d4:61:95:ed:e9:6a\r\n    Banda                 : 5 GHz\r\n    Canal: 64\r\n    Tipo de radio          : 802.11ax\r\n    Autenticación          : WPA2-Personal\r\n    Velocidad de recepción (Mbps)   : 288\r\n    Velocidad de transmisión (Mbps) : 649\r\n    Señal                           : 75% \r\n    Rssi           : -70\r\n";

    const IFACE_EN: &str = "    Name                   : Wi-Fi\n    State                  : connected\n    SSID                   : HomeNet\n    BSSID                  : aa:bb:cc:dd:ee:ff\n    Band                   : 2.4 GHz\n    Channel                : 6\n    Radio type             : 802.11n\n    Authentication         : WPA2-Personal\n    Receive rate (Mbps)    : 144\n    Transmit rate (Mbps)   : 144\n    Signal                 : 80%\n    Rssi                   : -58\n";

    const NETS_ES: &str = "Actualmente hay 2 redes visibles.\r\n\r\nSSID 1 : MiVecino\r\n    Tipo de red             : Infraestructura\r\n    Autenticación           : WPA2-Personal\r\n    Cifrado                 : CCMP \r\n    BSSID 1                 : 5a:4b:bc:18:c7:18\r\n         Señal             : 43%  \r\n         Tipo de radio         : 802.11be\r\n         Banda               : 2,4 GHz\r\n         Canal            : 8 \r\n         Carga Bss:\r\n             Estaciones conectadas:          3\r\n             Uso del canal:          46 (18 %)\r\n         Asignación de QoS admitida: 0\r\n    BSSID 2                 : 5a:4b:bc:18:c7:19\r\n         Señal             : 20%  \r\n         Tipo de radio         : 802.11be\r\n         Banda               : 5 GHz\r\n         Canal            : 56 \r\n\r\nSSID 2 : MiCasa-5G\r\n    Autenticación           : WPA2-Personal\r\n    BSSID 1                 : d4:61:95:ed:e9:6a\r\n         Señal             : 72%  \r\n         Tipo de radio         : 802.11ax\r\n         Banda               : 5 GHz\r\n         Canal            : 64 \r\n";

    const NETS_EN: &str = "SSID 1 : Neighbor\n    Authentication          : WPA2-Personal\n    BSSID 1                 : 11:22:33:44:55:66\n         Signal             : 55%\n         Radio type         : 802.11ac\n         Band               : 5 GHz\n         Channel            : 36\n         BSS Load:\n             Connected Stations: 2\n             Channel Utilization: 30 (12 %)\n";

    #[test]
    fn parses_spanish_interface() {
        let c = parse_interface(IFACE_ES);
        assert!(c.connected);
        assert_eq!(c.ssid.as_deref(), Some("MiCasa-5G"));
        assert_eq!(c.bssid.as_deref(), Some("d4:61:95:ed:e9:6a"));
        assert_eq!(c.band, "5");
        assert_eq!(c.channel, Some(64));
        assert_eq!(c.radio.as_deref(), Some("802.11ax"));
        assert_eq!(c.signal_pct, Some(75));
        assert_eq!(c.rssi_dbm, Some(-70));
        assert_eq!(c.rx_mbps, Some(288));
        assert_eq!(c.tx_mbps, Some(649));
        assert_eq!(c.security.as_deref(), Some("WPA2-Personal"));
        assert_eq!(c.width_mhz, None);
    }

    #[test]
    fn parses_english_interface_with_24_band() {
        let c = parse_interface(IFACE_EN);
        assert!(c.connected);
        assert_eq!(c.band, "2.4");
        assert_eq!(c.channel, Some(6));
        assert_eq!(c.rssi_dbm, Some(-58));
        assert_eq!(c.signal_pct, Some(80));
    }

    #[test]
    fn parses_disconnected_interface() {
        let c = parse_interface("    Nombre : Wi-Fi\r\n    Estado : desconectado\r\n");
        assert!(!c.connected);
        assert!(c.ssid.is_none());
    }

    #[test]
    fn parses_spanish_networks_with_two_bssids_one_ssid() {
        let list = parse_networks(NETS_ES);
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].ssid, "MiVecino");
        assert_eq!(list[0].band, "2.4");
        assert_eq!(list[0].channel, Some(8));
        assert_eq!(list[0].signal_pct, Some(43));
        assert_eq!(list[0].utilization_pct, Some(18));
        assert_eq!(list[0].stations, Some(3));
        assert_eq!(list[0].security.as_deref(), Some("WPA2-Personal"));
        assert_eq!(list[1].ssid, "MiVecino");
        assert_eq!(list[1].band, "5");
        assert_eq!(list[1].channel, Some(56));
        assert_eq!(list[2].ssid, "MiCasa-5G");
        assert_eq!(list[2].channel, Some(64));
    }

    #[test]
    fn parses_english_networks() {
        let list = parse_networks(NETS_EN);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].band, "5");
        assert_eq!(list[0].channel, Some(36));
        assert_eq!(list[0].utilization_pct, Some(12));
        assert_eq!(list[0].stations, Some(2));
    }

    #[test]
    fn parses_drivers_bands() {
        let out = "    Tipos de radio admitidos    : 802.11b 802.11g 802.11n 802.11a 802.11ac 802.11ax\n    Número de bandas admitidas: 2\n";
        let d = parse_drivers(out);
        assert_eq!(d.bands_supported, Some(2));
        assert_eq!(d.radio_types.len(), 6);
    }

    #[test]
    fn normalizes_bands() {
        assert_eq!(normalize_band("2,4 GHz", None), "2.4");
        assert_eq!(normalize_band("5 GHz", None), "5");
        assert_eq!(normalize_band("6 GHz", None), "6");
        assert_eq!(normalize_band("", Some(6)), "2.4");
        assert_eq!(normalize_band("", Some(44)), "5");
        assert_eq!(normalize_band("", Some(300)), "");
    }

    #[test]
    fn marks_own_network_and_recommends_cleaner_channel() {
        let cur = parse_interface(IFACE_ES);
        let bss = parse_networks(NETS_ES);
        let report = analyze(cur, bss, DriverInfo::default());
        assert_eq!(report.networks.iter().filter(|b| b.own).count(), 1);
        let b5 = report.bands.iter().find(|b| b.band == "5").unwrap();
        assert_eq!(b5.best_channel, Some(36));
        assert_eq!(b5.best_width_mhz, Some(80));
        assert!(!b5.current_ok);
        assert!(report.channels.iter().find(|c| c.band == "5").unwrap().slots.iter().any(|s| s.recommended && s.channel == 36));
    }

    #[test]
    fn keeps_current_channel_when_it_is_already_clean() {
        let cur = WifiCurrent { connected: true, ssid: Some("Solo".into()), bssid: Some("aa:aa:aa:aa:aa:aa".into()), band: "5".into(), channel: Some(36), security: Some("WPA3-Personal".into()), signal_pct: Some(80), ..Default::default() };
        let bss = vec![WifiBss { ssid: "Solo".into(), bssid: "aa:aa:aa:aa:aa:aa".into(), signal_pct: Some(80), radio: Some("802.11ax".into()), band: "5".into(), channel: Some(36), utilization_pct: None, stations: None, security: None, own: false }];
        let report = analyze(cur, bss, DriverInfo::default());
        let b5 = report.bands.iter().find(|b| b.band == "5").unwrap();
        assert_eq!(b5.best_channel, Some(36));
        assert!(b5.current_ok);
        assert!(report.recommendation.current_ok);
    }

    #[test]
    fn avoids_dfs_and_crowded_24_channels() {
        let cur = WifiCurrent { connected: false, ..Default::default() };
        let mut bss = Vec::new();
        for ch in [1u32, 6, 11] {
            bss.push(WifiBss { ssid: format!("V{ch}"), bssid: format!("00:00:00:00:00:{ch:02}"), signal_pct: Some(85), radio: None, band: "2.4".into(), channel: Some(ch), utilization_pct: Some(50), stations: None, security: None, own: false });
        }
        let report = analyze(cur, bss, DriverInfo::default());
        let b24 = report.bands.iter().find(|b| b.band == "2.4").unwrap();
        let best = b24.best_channel.unwrap();
        assert!(best <= 13 && ![1, 6, 11].contains(&best), "canal inesperado: {best}");
        assert_eq!(b24.best_width_mhz, Some(20));
    }

    #[test]
    fn six_ghz_requires_compatible_driver() {
        let cur = WifiCurrent { connected: true, band: "5".into(), channel: Some(36), ..Default::default() };
        let report = analyze(cur, vec![], DriverInfo { bands_supported: Some(2), radio_types: vec!["802.11ax".into()] });
        let b6 = report.bands.iter().find(|b| b.band == "6").unwrap();
        assert!(!b6.available);
        assert!(b6.reason.contains("no muestra"));
        let quiet = analyze(WifiCurrent { connected: true, ssid: Some("Solo".into()), bssid: Some("aa:aa:aa:aa:aa:aa".into()), band: "5".into(), channel: Some(64), ..Default::default() }, vec![], DriverInfo::default());
        let q5 = quiet.bands.iter().find(|b| b.band == "5").unwrap();
        assert!(q5.current_ok, "sin vecinos no se recomienda cambiar de canal");
        assert_eq!(q5.best_channel, Some(64));
        assert!(quiet.recommendation.current_ok);
        assert!(quiet.networks_note.contains("solo me muestra"));
        let report6 = analyze(WifiCurrent::default(), vec![], DriverInfo { bands_supported: Some(3), radio_types: vec!["802.11be".into()] });
        let b6 = report6.bands.iter().find(|b| b.band == "6").unwrap();
        assert!(b6.available);
        assert_eq!(b6.best_width_mhz, Some(80));
        assert!([5, 21, 37, 53, 69, 85].contains(&b6.best_channel.unwrap()));
    }

    #[test]
    fn placement_reads_rssi_honestly() {
        let good = build_placement(&WifiCurrent { rssi_dbm: Some(-50), signal_pct: Some(90), ..Default::default() });
        assert_eq!(good.level, "excelente");
        let bad = build_placement(&WifiCurrent { rssi_dbm: Some(-88), signal_pct: Some(15), ..Default::default() });
        assert_eq!(bad.level, "muy mala");
        assert!(good.detail.contains("no busca físicamente"));
        let none = build_placement(&WifiCurrent::default());
        assert_eq!(none.level, "sin datos");
    }

    #[test]
    fn bloat_grades_are_ordered() {
        assert_eq!(bloat_grade(2.0).0, "A");
        assert_eq!(bloat_grade(12.0).0, "B");
        assert_eq!(bloat_grade(30.0).0, "C");
        assert_eq!(bloat_grade(60.0).0, "D");
        assert_eq!(bloat_grade(150.0).0, "F");
    }

    #[test]
    fn demo_report_is_consistent() {
        let r = demo_report();
        assert_eq!(r.recommendation.band, "5");
        assert_eq!(r.recommendation.channel, Some(36));
        assert_eq!(r.recommendation.width_mhz, Some(80));
        assert!(!r.recommendation.current_ok);
        assert!(r.tips.iter().any(|t| t.id == "canal"));
        assert!(r.tips.iter().any(|t| t.id == "expectativas"));
        assert!(r.placement.tips.len() >= 4);
        let m = demo_measurements();
        assert_eq!(m.len(), 3);
        assert!(m[0].added_ms.unwrap() > m[2].added_ms.unwrap());
    }

    #[test]
    fn tips_mention_saturation_when_bufferbloat_is_bad() {
        let report = demo_report();
        let bands = report.bands.clone();
        let cur = demo_current();
        let bloat = demo_bufferbloat();
        let tips = build_tips(&cur, &report.networks, &bands, &report.recommendation, Some(&bloat));
        assert!(tips.iter().any(|t| t.id == "saturacion"));
        assert!(tips.iter().any(|t| t.id == "usa_5ghz" || t.id == "canal"));
    }
}
