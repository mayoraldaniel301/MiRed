//! Copia de seguridad y restauración de la configuración. Nunca incluye secretos (webhook de Discord).

use crate::db::Db;
use crate::models::{Device, Settings, ACCENTS, KINDS, TRUSTS};
use crate::oui;
use serde::{Deserialize, Serialize};

fn default_hour() -> u32 {
    20
}
fn default_offline() -> u32 {
    24
}
fn default_accent() -> String {
    "cyan".to_string()
}
fn default_kind() -> String {
    "desconocido".to_string()
}
fn default_trust() -> String {
    "unknown".to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackupSettings {
    pub user_name: String,
    #[serde(default)]
    pub daily_summary: bool,
    #[serde(default = "default_hour")]
    pub summary_hour: u32,
    #[serde(default = "default_offline")]
    pub offline_hours: u32,
    #[serde(default = "default_accent")]
    pub accent: String,
    #[serde(default)]
    pub network_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackupDevice {
    pub mac: String,
    #[serde(default)]
    pub ip: String,
    #[serde(default)]
    pub hostname: Option<String>,
    #[serde(default)]
    pub vendor: String,
    #[serde(default = "default_kind")]
    pub kind: String,
    #[serde(default)]
    pub type_locked: bool,
    #[serde(default)]
    pub custom_name: Option<String>,
    #[serde(default = "default_trust")]
    pub trust: String,
    #[serde(default)]
    pub guest_until: Option<i64>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub first_seen: i64,
    #[serde(default)]
    pub last_seen: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Backup {
    pub app: String,
    pub version: u32,
    pub exported_at: i64,
    pub settings: BackupSettings,
    pub devices: Vec<BackupDevice>,
}

/// Construye la copia de seguridad (sin webhook_url: es un secreto).
pub fn export_backup(db: &Db, now: i64) -> Backup {
    let s = db.settings();
    let devices = db
        .list_devices()
        .into_iter()
        .map(|d| BackupDevice {
            mac: d.mac,
            ip: d.ip,
            hostname: d.hostname,
            vendor: d.vendor,
            kind: d.kind,
            type_locked: d.type_locked,
            custom_name: d.custom_name,
            trust: d.trust,
            guest_until: d.guest_until,
            notes: d.notes,
            first_seen: d.first_seen,
            last_seen: d.last_seen,
        })
        .collect();
    Backup {
        app: "MiRed".to_string(),
        version: 1,
        exported_at: now,
        settings: BackupSettings {
            user_name: s.user_name,
            daily_summary: s.daily_summary,
            summary_hour: s.summary_hour,
            offline_hours: s.offline_hours,
            accent: s.accent,
            network_name: s.network_name,
        },
        devices,
    }
}

/// Aplica una copia de seguridad. No toca el webhook ni las alertas. Devuelve (dispositivos, ajustes aplicados).
pub fn restore_backup(db: &Db, b: &Backup) -> Result<(usize, usize), String> {
    if b.app != "MiRed" {
        return Err("Este archivo no es una copia de seguridad de MiRed.".to_string());
    }
    if b.version > 1 {
        return Err(format!("La copia es de una versión más nueva de MiRed (formato {}).", b.version));
    }

    let mut s: Settings = db.settings();
    s.user_name = b.settings.user_name.chars().take(60).collect();
    s.daily_summary = b.settings.daily_summary;
    s.summary_hour = b.settings.summary_hour.min(23);
    s.offline_hours = b.settings.offline_hours.clamp(1, 720);
    if ACCENTS.contains(&b.settings.accent.as_str()) {
        s.accent = b.settings.accent.clone();
    }
    s.network_name = b.settings.network_name.chars().take(64).collect();
    db.save_settings(&s);

    let mut count = 0usize;
    for bd in &b.devices {
        let Some(mac) = oui::normalize_mac(&bd.mac) else { continue };
        let kind = if KINDS.contains(&bd.kind.as_str()) { bd.kind.clone() } else { "desconocido".to_string() };
        let trust = if TRUSTS.contains(&bd.trust.as_str()) { bd.trust.clone() } else { "unknown".to_string() };
        let mut d = match db.get_device_by_mac(&mac) {
            Some(existing) => existing,
            None => {
                let mut n = Device::new(&mac, &bd.ip);
                n.hostname = bd.hostname.clone();
                n.vendor = bd.vendor.clone();
                n.first_seen = bd.first_seen;
                n.last_seen = bd.last_seen;
                n.online = false;
                n
            }
        };
        d.custom_name = bd.custom_name.clone().map(|n| n.chars().take(80).collect());
        d.kind = kind;
        d.type_locked = bd.type_locked;
        d.trust = trust;
        d.guest_until = bd.guest_until;
        d.notes = bd.notes.clone().map(|n| n.chars().take(500).collect());
        if bd.first_seen > 0 && (d.first_seen == 0 || bd.first_seen < d.first_seen) {
            d.first_seen = bd.first_seen;
        }
        if bd.last_seen > d.last_seen {
            d.last_seen = bd.last_seen;
        }
        db.upsert_device(&d);
        count += 1;
    }
    Ok((count, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_excludes_webhook_secret() {
        let db = Db::open_in_memory().unwrap();
        let mut s = db.settings();
        s.user_name = "Ana".into();
        s.webhook_url = "https://discord.com/api/webhooks/123456789012345678/secreto".into();
        s.accent = "violet".into();
        db.save_settings(&s);
        let mut d = Device::new("A4:5E:60:00:00:01", "192.168.1.50");
        d.custom_name = Some("Móvil".into());
        d.trust = "trusted".into();
        db.upsert_device(&d);

        let backup = export_backup(&db, 1_000);
        let json = serde_json::to_string(&backup).unwrap();
        assert!(!json.contains("webhook"));
        assert!(!json.contains("secreto"));
        assert_eq!(backup.settings.user_name, "Ana");
        assert_eq!(backup.devices.len(), 1);
    }

    #[test]
    fn restore_applies_settings_and_devices_without_touching_webhook() {
        let db = Db::open_in_memory().unwrap();
        let mut s = db.settings();
        s.webhook_url = "https://discord.com/api/webhooks/123456789012345678/secreto".into();
        db.save_settings(&s);

        let backup = Backup {
            app: "MiRed".into(),
            version: 1,
            exported_at: 1_000,
            settings: BackupSettings {
                user_name: "Ana".into(),
                daily_summary: true,
                summary_hour: 21,
                offline_hours: 12,
                accent: "emerald".into(),
                network_name: "Casa de Ana".into(),
            },
            devices: vec![
                BackupDevice {
                    mac: "a4-5e-60-00-00-01".into(),
                    ip: "192.168.1.50".into(),
                    hostname: Some("iPhone".into()),
                    vendor: "Apple".into(),
                    kind: "movil".into(),
                    type_locked: true,
                    custom_name: Some("Móvil de Ana".into()),
                    trust: "trusted".into(),
                    guest_until: None,
                    notes: None,
                    first_seen: 500,
                    last_seen: 900,
                },
                BackupDevice {
                    mac: "no-es-mac".into(),
                    ip: String::new(),
                    hostname: None,
                    vendor: String::new(),
                    kind: "inventado".into(),
                    type_locked: false,
                    custom_name: None,
                    trust: "inventado".into(),
                    guest_until: None,
                    notes: None,
                    first_seen: 0,
                    last_seen: 0,
                },
            ],
        };
        let (devices, settings) = restore_backup(&db, &backup).unwrap();
        assert_eq!(devices, 1);
        assert_eq!(settings, 1);
        let got = db.settings();
        assert_eq!(got.user_name, "Ana");
        assert_eq!(got.accent, "emerald");
        assert!(got.daily_summary);
        assert_eq!(got.webhook_url, "https://discord.com/api/webhooks/123456789012345678/secreto");
        let dev = db.get_device_by_mac("A4:5E:60:00:00:01").unwrap();
        assert_eq!(dev.custom_name.as_deref(), Some("Móvil de Ana"));
        assert_eq!(dev.trust, "trusted");
        assert_eq!(dev.kind, "movil");
        assert_eq!(dev.first_seen, 500);

        let mut bad = backup.clone();
        bad.app = "Otra".into();
        assert!(restore_backup(&db, &bad).is_err());
    }
}
