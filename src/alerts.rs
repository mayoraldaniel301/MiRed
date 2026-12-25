//! Lógica de alertas: dispositivo nuevo, sospechoso conectado, conocido desaparecido y resumen diario.
//! Es lógica pura sobre la base de datos: las notificaciones y webhooks los lanza quien llama.

use crate::db::Db;
use crate::models::{Alert, Device, Settings};
use crate::net::ScannedDevice;
use chrono::{Local, TimeZone, Timelike};

pub struct ProcessOutcome {
    pub alerts: Vec<Alert>,
    pub online: usize,
    pub new_count: usize,
}

/// Aplica el resultado de un escaneo a la base de datos y devuelve las alertas nuevas.
pub fn process_scan(db: &Db, scanned: &[ScannedDevice], settings: &Settings, now: i64) -> ProcessOutcome {
    let mut new_alerts: Vec<Alert> = Vec::new();
    let mut seen_macs: Vec<String> = Vec::new();
    let mut new_count = 0usize;

    for s in scanned.iter().filter(|s| s.online) {
        if seen_macs.contains(&s.mac) {
            continue;
        }
        seen_macs.push(s.mac.clone());
        match db.get_device_by_mac(&s.mac) {
            None => {
                new_count += 1;
                let mut d = Device::new(&s.mac, &s.ip);
                d.hostname = s.hostname.clone();
                d.vendor = s.vendor.clone();
                d.kind = s.kind.clone();
                d.trust = "unknown".to_string();
                d.first_seen = now;
                d.last_seen = now;
                d.online = true;
                d.is_local = s.is_local;
                db.upsert_device(&d);
                db.add_event(&d.mac, &d.ip, "new", &format!("Primera vez visto: {}", d.display_name()), now);
                db.add_event(&d.mac, &d.ip, "online", "Se conectó por primera vez", now);
                new_alerts.push(Alert::new(
                    "new",
                    "Dispositivo nuevo en tu red",
                    &format!("{} · {} · {}", d.display_name(), s.ip, s.vendor),
                    Some(d.mac.clone()),
                    now,
                ));
            }
            Some(mut d) => {
                let was_online = d.online;
                let was_guest = d.is_guest(now);
                if !was_online {
                    db.add_event(&d.mac, &d.ip, "online", &format!("Se conectó · {}", s.ip), now);
                    if d.trust == "suspicious" && !was_guest {
                        new_alerts.push(Alert::new(
                            "suspicious",
                            "Dispositivo sospechoso conectado",
                            &format!("{} ({}) está conectado ahora mismo.", d.display_name(), s.ip),
                            Some(d.mac.clone()),
                            now,
                        ));
                    }
                }
                d.ip = s.ip.clone();
                if s.hostname.is_some() {
                    d.hostname = s.hostname.clone();
                }
                if !s.vendor.is_empty() && !s.vendor.starts_with("Desconocido") {
                    d.vendor = s.vendor.clone();
                }
                if !d.type_locked && !s.kind.is_empty() {
                    d.kind = s.kind.clone();
                }
                d.online = true;
                d.last_seen = now;
                d.missing_notified = false;
                d.is_local = d.is_local || s.is_local;
                db.upsert_device(&d);
            }
        }
    }

    // Dispositivos que no aparecieron en este escaneo: pasan a offline.
    for mut d in db.list_devices() {
        if d.is_local || seen_macs.contains(&d.mac) {
            continue;
        }
        if d.online {
            d.online = false;
            db.add_event(&d.mac, &d.ip, "offline", "Se desconectó", now);
            db.upsert_device(&d);
        }
        let threshold = settings.offline_hours.max(1) as i64 * 3600;
        if d.trust == "trusted" && !d.missing_notified && d.first_seen > 0 && now - d.last_seen >= threshold {
            d.missing_notified = true;
            db.upsert_device(&d);
            new_alerts.push(Alert::new(
                "missing",
                "Un dispositivo conocido lleva tiempo desaparecido",
                &format!(
                    "{} no aparece por tu red desde hace más de {} h.",
                    d.display_name(),
                    settings.offline_hours.max(1)
                ),
                Some(d.mac.clone()),
                now,
            ));
        }
    }

    for a in new_alerts.iter_mut() {
        a.id = db.add_alert(a);
    }

    let online = seen_macs.len();
    let known_total = db.list_devices().len() as i64;
    db.add_snapshot(now, online as i64, known_total);
    db.record_scan(now, now, online as i64, online as i64, new_count as i64);

    ProcessOutcome { alerts: new_alerts, online, new_count }
}

/// Devuelve el resumen diario si toca ahora mismo (hora configurada y aún no enviado hoy).
pub fn maybe_daily_summary(db: &Db, settings: &Settings, now: i64) -> Option<Alert> {
    if !settings.daily_summary {
        return None;
    }
    let local = Local.timestamp_opt(now, 0).earliest()?;
    if local.hour() != settings.summary_hour.min(23) {
        return None;
    }
    let date = local.date_naive();
    let today = date.format("%Y-%m-%d").to_string();
    if db.meta_get("last_summary_date").as_deref() == Some(today.as_str()) {
        return None;
    }
    db.meta_set("last_summary_date", &today);

    let midnight = date
        .and_hms_opt(0, 0, 0)
        .and_then(|n| n.and_local_timezone(Local).earliest())
        .map(|d| d.timestamp())
        .unwrap_or(now - 86400);
    let devices = db.list_devices();
    let online = devices.iter().filter(|d| d.online).count();
    let known = devices.len();
    let new_today = db.count_events_since("new", midnight);
    let suspicious = devices.iter().filter(|d| d.online && d.trust == "suspicious").count();
    let guests = devices.iter().filter(|d| d.is_guest(now)).count();
    let body = format!(
        "Ahora hay {online} dispositivos conectados de {known} conocidos. Hoy se vieron {new_today} nuevos. Sospechosos conectados: {suspicious}. Invitados activos: {guests}."
    );
    let a = Alert::new("summary", "Resumen diario de tu red", &body, None, now);
    let id = db.add_alert(&a);
    let mut a = a;
    a.id = id;
    Some(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scanned(mac: &str, ip: &str, online: bool) -> ScannedDevice {
        ScannedDevice {
            ip: ip.into(),
            mac: mac.into(),
            hostname: None,
            vendor: "Apple".into(),
            kind: "movil".into(),
            is_local: false,
            online,
        }
    }

    #[test]
    fn new_device_alerts_only_the_first_time() {
        let db = Db::open_in_memory().unwrap();
        let settings = Settings::default();
        let first = process_scan(&db, &[scanned("A4:5E:60:00:00:01", "192.168.1.50", true)], &settings, 1_000);
        assert_eq!(first.new_count, 1);
        assert_eq!(first.alerts.len(), 1);
        assert_eq!(first.alerts[0].kind, "new");

        let second = process_scan(&db, &[scanned("A4:5E:60:00:00:01", "192.168.1.50", true)], &settings, 1_100);
        assert_eq!(second.new_count, 0);
        assert!(second.alerts.is_empty());
        assert_eq!(db.list_devices().len(), 1);
        assert_eq!(db.list_alerts(10).len(), 1);
    }

    #[test]
    fn device_that_disappears_is_marked_offline() {
        let db = Db::open_in_memory().unwrap();
        let settings = Settings::default();
        process_scan(&db, &[scanned("A4:5E:60:00:00:01", "192.168.1.50", true)], &settings, 1_000);
        process_scan(&db, &[], &settings, 2_000);
        let d = db.get_device_by_mac("A4:5E:60:00:00:01").unwrap();
        assert!(!d.online);
        assert_eq!(d.first_seen, 1_000);
        assert_eq!(d.last_seen, 1_000);
        assert!(db.recent_events(10).iter().any(|e| e.kind == "offline"));
    }

    #[test]
    fn trusted_device_missing_long_time_alerts_once() {
        let db = Db::open_in_memory().unwrap();
        let settings = Settings { offline_hours: 2, ..Settings::default() };
        process_scan(&db, &[scanned("A4:5E:60:00:00:01", "192.168.1.50", true)], &settings, 1_000);
        let mut d = db.get_device_by_mac("A4:5E:60:00:00:01").unwrap();
        d.trust = "trusted".into();
        db.upsert_device(&d);

        // 1 hora después: aún no avisa
        let early = process_scan(&db, &[], &settings, 1_000 + 3_600);
        assert!(early.alerts.iter().all(|a| a.kind != "missing"));
        // 3 horas después: avisa una vez
        let late = process_scan(&db, &[], &settings, 1_000 + 3 * 3_600);
        assert_eq!(late.alerts.iter().filter(|a| a.kind == "missing").count(), 1);
        // 4 horas después: no repite
        let later = process_scan(&db, &[], &settings, 1_000 + 4 * 3_600);
        assert!(later.alerts.iter().all(|a| a.kind != "missing"));
        // Vuelve: se resetea y más tarde puede volver a avisar
        process_scan(&db, &[scanned("A4:5E:60:00:00:01", "192.168.1.50", true)], &settings, 1_000 + 5 * 3_600);
        let again = process_scan(&db, &[], &settings, 1_000 + 9 * 3_600);
        assert_eq!(again.alerts.iter().filter(|a| a.kind == "missing").count(), 1);
    }

    #[test]
    fn suspicious_device_alerts_when_it_connects() {
        let db = Db::open_in_memory().unwrap();
        let settings = Settings::default();
        process_scan(&db, &[scanned("EC:FA:BC:00:00:01", "192.168.1.60", true)], &settings, 1_000);
        let mut d = db.get_device_by_mac("EC:FA:BC:00:00:01").unwrap();
        d.trust = "suspicious".into();
        db.upsert_device(&d);
        process_scan(&db, &[], &settings, 2_000);
        let back = process_scan(&db, &[scanned("EC:FA:BC:00:00:01", "192.168.1.60", true)], &settings, 3_000);
        assert_eq!(back.alerts.iter().filter(|a| a.kind == "suspicious").count(), 1);
    }

    #[test]
    fn unknown_device_becomes_known_and_keeps_custom_name_and_type() {
        let db = Db::open_in_memory().unwrap();
        let settings = Settings::default();
        process_scan(&db, &[scanned("A4:5E:60:00:00:01", "192.168.1.50", true)], &settings, 1_000);
        let mut d = db.get_device_by_mac("A4:5E:60:00:00:01").unwrap();
        d.custom_name = Some("Móvil de Ana".into());
        d.kind = "tv".into();
        d.type_locked = true;
        d.trust = "trusted".into();
        db.upsert_device(&d);

        process_scan(&db, &[], &settings, 2_000);
        let again = process_scan(&db, &[scanned("A4:5E:60:00:00:01", "192.168.1.51", true)], &settings, 3_000);
        assert!(again.alerts.is_empty());
        let got = db.get_device_by_mac("A4:5E:60:00:00:01").unwrap();
        assert_eq!(got.custom_name.as_deref(), Some("Móvil de Ana"));
        assert_eq!(got.kind, "tv");
        assert_eq!(got.trust, "trusted");
        assert_eq!(got.ip, "192.168.1.51");
        assert_eq!(got.first_seen, 1_000);
        assert_eq!(got.last_seen, 3_000);
    }

    #[test]
    fn records_snapshots_for_history() {
        let db = Db::open_in_memory().unwrap();
        let settings = Settings::default();
        process_scan(&db, &[scanned("A4:5E:60:00:00:01", "192.168.1.50", true), scanned("A4:5E:60:00:00:02", "192.168.1.51", true)], &settings, 1_000);
        let snaps = db.snapshots_since(0);
        assert_eq!(snaps.len(), 1);
        assert_eq!(snaps[0], (1_000, 2, 2));
    }
}
