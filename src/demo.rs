//! Dataset de ejemplo SOLO para capturas y pruebas visuales (`mired --sembrar-demo`).
//! No se usa en el uso normal: la app real siempre parte de tu propia red.

use crate::db::Db;
use crate::models::{Alert, Device, Settings};
use crate::now_ts;
use crate::stats::{floor_day, floor_hour};
use serde_json::json;

struct Seed {
    mac: &'static str,
    ip: &'static str,
    hostname: Option<&'static str>,
    vendor: &'static str,
    kind: &'static str,
    name: Option<&'static str>,
    trust: &'static str,
    online: bool,
    local: bool,
    guest_in_hours: Option<i64>,
    notes: Option<&'static str>,
    first_ago: i64,
    last_ago: i64,
    locked: bool,
}

pub fn seed(db: &Db) {
    if db.meta_get("demo_seeded").is_some() {
        return;
    }
    let now = now_ts();
    let hour = 3_600i64;
    let day = 86_400i64;

    let settings = Settings {
        user_name: "Daniel".into(),
        daily_summary: true,
        summary_hour: 20,
        offline_hours: 24,
        accent: "cyan".into(),
        network_name: "MiCasa-5G".into(),
        ..Settings::default()
    };
    db.save_settings(&settings);
    db.meta_set(
        "last_network",
        &json!({
            "ssid": "MiCasa-5G", "security": "WPA2-Personal", "local_ip": "192.168.1.20",
            "prefix": 24, "gateway": "192.168.1.1", "subnet": "192.168.1.0/24", "iface": "Wi-Fi"
        })
        .to_string(),
    );

    let seeds = [
        Seed { mac: "18:A6:F7:10:20:30", ip: "192.168.1.1", hostname: None, vendor: "TP-Link", kind: "router", name: Some("Router principal"), trust: "trusted", online: true, local: false, guest_in_hours: None, notes: None, first_ago: 14 * day, last_ago: 40, locked: true },
        Seed { mac: "3C:A9:F4:11:22:33", ip: "192.168.1.20", hostname: None, vendor: "Intel", kind: "pc", name: None, trust: "trusted", online: true, local: true, guest_in_hours: None, notes: None, first_ago: 14 * day, last_ago: 15, locked: true },
        Seed { mac: "A4:5E:60:12:34:56", ip: "192.168.1.34", hostname: Some("iPhone-de-Daniel"), vendor: "Apple", kind: "movil", name: Some("iPhone de Daniel"), trust: "trusted", online: true, local: false, guest_in_hours: None, notes: None, first_ago: 14 * day, last_ago: 60, locked: true },
        Seed { mac: "BC:14:85:65:43:21", ip: "192.168.1.41", hostname: Some("Galaxy-A54"), vendor: "Samsung", kind: "movil", name: Some("Móvil de Ana"), trust: "trusted", online: true, local: false, guest_in_hours: None, notes: None, first_ago: 12 * day, last_ago: 95, locked: true },
        Seed { mac: "8C:77:12:AA:11:22", ip: "192.168.1.52", hostname: None, vendor: "Samsung", kind: "tv", name: Some("TV del salón"), trust: "trusted", online: true, local: false, guest_in_hours: None, notes: None, first_ago: 14 * day, last_ago: 120, locked: true },
        Seed { mac: "84:17:15:00:AA:BB", ip: "192.168.1.63", hostname: None, vendor: "Sony Interactive Entertainment", kind: "consola", name: Some("PlayStation 5"), trust: "trusted", online: false, local: false, guest_in_hours: None, notes: None, first_ago: 10 * day, last_ago: 3 * hour, locked: true },
        Seed { mac: "3C:A9:F4:44:55:66", ip: "192.168.1.71", hostname: Some("LAPTOP-TRABAJO"), vendor: "Intel", kind: "pc", name: Some("Portátil del trabajo"), trust: "trusted", online: false, local: false, guest_in_hours: None, notes: None, first_ago: 9 * day, last_ago: 31 * hour, locked: true },
        Seed { mac: "9C:AE:D3:01:02:03", ip: "192.168.1.84", hostname: None, vendor: "Epson", kind: "impresora", name: Some("Impresora del estudio"), trust: "unknown", online: true, local: false, guest_in_hours: None, notes: None, first_ago: 2 * day, last_ago: 50, locked: true },
        Seed { mac: "EC:FA:BC:10:20:30", ip: "192.168.1.92", hostname: Some("cam-salon"), vendor: "Espressif", kind: "desconocido", name: None, trust: "suspicious", online: true, local: false, guest_in_hours: None, notes: Some("No recuerdo haberla conectado."), first_ago: 2 * hour, last_ago: 30, locked: false },
        Seed { mac: "F0:18:98:77:88:99", ip: "192.168.1.105", hostname: None, vendor: "Apple", kind: "movil", name: Some("Tablet de visita"), trust: "unknown", online: true, local: false, guest_in_hours: Some(6), notes: Some("Primo, se queda a cenar."), first_ago: 3 * hour, last_ago: 70, locked: true },
        Seed { mac: "34:CE:00:DE:AD:01", ip: "192.168.1.117", hostname: Some("xiaomi-vacuum"), vendor: "Xiaomi", kind: "desconocido", name: Some("Robot aspirador"), trust: "unknown", online: false, local: false, guest_in_hours: None, notes: None, first_ago: 6 * day, last_ago: 2 * day, locked: false },
    ];

    for s in &seeds {
        let mut d = Device::new(s.mac, s.ip);
        d.hostname = s.hostname.map(|h| h.to_string());
        d.vendor = s.vendor.to_string();
        d.kind = s.kind.to_string();
        d.type_locked = s.locked;
        d.custom_name = s.name.map(|n| n.to_string());
        d.trust = s.trust.to_string();
        d.first_seen = now - s.first_ago;
        d.last_seen = now - s.last_ago;
        d.online = s.online;
        d.is_local = s.local;
        d.guest_until = s.guest_in_hours.map(|h| now + h * hour);
        d.notes = s.notes.map(|n| n.to_string());
        d.missing_notified = s.trust == "trusted" && !s.online && (now - d.last_seen) >= 24 * hour;
        db.upsert_device(&d);
    }

    // Eventos recientes (de más antiguo a más reciente)
    let ev = |mac: &str, ip: &str, kind: &str, detail: &str, ago: i64| {
        db.add_event(mac, ip, kind, detail, now - ago);
    };
    ev("EC:FA:BC:10:20:30", "192.168.1.92", "new", "Primera vez visto: cam-salon", 2 * hour + 20);
    ev("EC:FA:BC:10:20:30", "192.168.1.92", "online", "Se conectó por primera vez", 2 * hour + 20);
    ev("9C:AE:D3:01:02:03", "192.168.1.84", "online", "Se conectó · 192.168.1.84", 50 * 60);
    ev("3C:A9:F4:44:55:66", "192.168.1.71", "offline", "Se desconectó", 31 * hour);
    ev("F0:18:98:77:88:99", "192.168.1.105", "new", "Primera vez visto: Tablet de visita", 3 * hour + 10);
    ev("F0:18:98:77:88:99", "192.168.1.105", "online", "Se conectó por primera vez", 3 * hour + 10);
    ev("84:17:15:00:AA:BB", "192.168.1.63", "offline", "Se desconectó", 3 * hour);
    ev("A4:5E:60:12:34:56", "192.168.1.34", "online", "Se conectó · 192.168.1.34", 5 * hour);
    ev("8C:77:12:AA:11:22", "192.168.1.52", "online", "Se conectó · 192.168.1.52", 6 * hour);
    ev("BC:14:85:65:43:21", "192.168.1.41", "online", "Se conectó · 192.168.1.41", 7 * hour);
    ev("34:CE:00:DE:AD:01", "192.168.1.117", "offline", "Se desconectó", 2 * day);
    ev("A4:5E:60:12:34:56", "192.168.1.34", "offline", "Se desconectó", 26 * hour);
    ev("9C:AE:D3:01:02:03", "192.168.1.84", "new", "Primera vez visto: Impresora del estudio", 2 * day + 3 * hour);
    ev("9C:AE:D3:01:02:03", "192.168.1.84", "online", "Se conectó por primera vez", 2 * day + 3 * hour);
    ev("34:CE:00:DE:AD:01", "192.168.1.117", "online", "Se conectó · 192.168.1.117", 2 * day + 8 * hour);
    ev("8C:77:12:AA:11:22", "192.168.1.52", "offline", "Se desconectó", 3 * day);
    ev("BC:14:85:65:43:21", "192.168.1.41", "offline", "Se desconectó", 3 * day + 2 * hour);

    // Alertas
    let alert = |kind: &str, title: &str, body: &str, mac: Option<&str>, ago: i64, read: bool| {
        db.add_alert(&Alert {
            id: 0,
            kind: kind.into(),
            title: title.into(),
            body: body.into(),
            mac: mac.map(|m| m.to_string()),
            ts: now - ago,
            read,
        });
    };
    alert("suspicious", "Dispositivo sospechoso conectado", "cam-salon (192.168.1.92) está conectado ahora mismo.", Some("EC:FA:BC:10:20:30"), 28 * 60, false);
    alert("missing", "Un dispositivo conocido lleva tiempo desaparecido", "Portátil del trabajo no aparece por tu red desde hace más de 24 h.", Some("3C:A9:F4:44:55:66"), 60 * 60, false);
    alert("new", "Dispositivo nuevo en tu red", "cam-salon · 192.168.1.92 · Espressif", Some("EC:FA:BC:10:20:30"), 2 * hour + 20, true);
    alert("new", "Dispositivo nuevo en tu red", "Tablet de visita · 192.168.1.105 · Apple", Some("F0:18:98:77:88:99"), 3 * hour + 10, true);
    alert("new", "Dispositivo nuevo en tu red", "Impresora del estudio · 192.168.1.84 · Epson", Some("9C:AE:D3:01:02:03"), 2 * day + 3 * hour, true);
    alert("summary", "Resumen diario de tu red", "Ahora hay 8 dispositivos conectados de 11 conocidos. Hoy se vieron 1 nuevos. Sospechosos conectados: 1. Invitados activos: 1.", None, 23 * hour, true);

    // Historial de 14 días: muestras por hora (dispositivos conectados)
    for day_i in (0..14i64).rev() {
        let base = floor_day(now - day_i * day);
        for h in 0..24i64 {
            let ts = base + h * hour + 5 * 60;
            if ts > now {
                continue;
            }
            let evening = if (19..=22).contains(&h) && day_i > 0 { 2 } else { 0 };
            let morning = if (2..=7).contains(&h) { -1 } else { 0 };
            let online = 7 + evening + morning + ((day_i + h) % 2) - if day_i == 0 && h > 0 { 1 } else { 0 };
            db.add_snapshot(ts, online.max(3), 11);
        }
    }
    // Muestra de hace un momento (para la hora actual)
    db.add_snapshot(now - 60, 8, 11);

    db.record_scan(now - 3_600, now - 3_580, 8, 8, 0);
    db.record_scan(now - 20, now - 18, 8, 8, 0);
    let _ = floor_hour(now);

    // Wi-Fi v2.0: mediciones de ejemplo (antes / después) para capturas y pruebas visuales.
    if db.list_wifi_measurements(1).is_empty() {
        for mut m in crate::wifi::demo_measurements() {
            m.id = db.add_wifi_measurement(&m);
        }
    }
    if let Ok(bl) = serde_json::to_string(&crate::wifi::demo_bufferbloat()) {
        db.meta_set("bufferbloat", &bl);
    }

    db.meta_set("demo_seeded", "1");
}
