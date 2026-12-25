use serde::{Deserialize, Serialize};

/// Tipos de dispositivo que entiende la app.
pub const KINDS: [&str; 7] = [
    "movil",
    "pc",
    "tv",
    "router",
    "consola",
    "impresora",
    "desconocido",
];

/// Estados de confianza de un dispositivo.
pub const TRUSTS: [&str; 3] = ["unknown", "trusted", "suspicious"];

/// Acentos de color disponibles en la interfaz.
pub const ACCENTS: [&str; 5] = ["cyan", "violet", "emerald", "amber", "rose"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PortResult {
    pub port: u16,
    pub open: bool,
    pub service: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Device {
    pub id: i64,
    pub mac: String,
    pub ip: String,
    pub hostname: Option<String>,
    pub vendor: String,
    pub kind: String,
    pub type_locked: bool,
    pub custom_name: Option<String>,
    pub trust: String,
    pub first_seen: i64,
    pub last_seen: i64,
    pub online: bool,
    pub is_local: bool,
    pub guest_until: Option<i64>,
    pub notes: Option<String>,
    pub ports: Option<Vec<PortResult>>,
    pub ports_at: Option<i64>,
    #[serde(skip)]
    pub missing_notified: bool,
}

impl Device {
    pub fn new(mac: &str, ip: &str) -> Device {
        Device {
            id: 0,
            mac: mac.to_string(),
            ip: ip.to_string(),
            hostname: None,
            vendor: String::new(),
            kind: "desconocido".to_string(),
            type_locked: false,
            custom_name: None,
            trust: "unknown".to_string(),
            first_seen: 0,
            last_seen: 0,
            online: false,
            is_local: false,
            guest_until: None,
            notes: None,
            ports: None,
            ports_at: None,
            missing_notified: false,
        }
    }

    /// Nombre para mostrar: el puesto por el usuario, si no el hostname, si no el fabricante, si no la IP.
    pub fn display_name(&self) -> String {
        if let Some(n) = self.custom_name.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
            return n.to_string();
        }
        if let Some(h) = self.hostname.as_deref().map(str::trim).filter(|h| !h.is_empty()) {
            return h.to_string();
        }
        if self.is_local {
            return "Este PC".to_string();
        }
        if !self.vendor.trim().is_empty() && self.vendor != "Desconocido" {
            return format!("{} ({})", self.vendor, short_mac(&self.mac));
        }
        if !self.ip.is_empty() {
            return format!("Dispositivo {}", self.ip);
        }
        format!("Dispositivo {}", short_mac(&self.mac))
    }

    /// Un invitado activo no genera alertas.
    pub fn is_guest(&self, now: i64) -> bool {
        self.guest_until.map(|g| g > now).unwrap_or(false)
    }
}

pub fn short_mac(mac: &str) -> String {
    let parts: Vec<&str> = mac.split(':').collect();
    if parts.len() == 6 {
        format!("{}{}", parts[4], parts[5])
    } else {
        mac.to_string()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Alert {
    pub id: i64,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub mac: Option<String>,
    pub ts: i64,
    pub read: bool,
}

impl Alert {
    pub fn new(kind: &str, title: &str, body: &str, mac: Option<String>, ts: i64) -> Alert {
        Alert {
            id: 0,
            kind: kind.to_string(),
            title: title.to_string(),
            body: body.to_string(),
            mac,
            ts,
            read: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub id: i64,
    pub mac: String,
    pub ip: String,
    pub kind: String,
    pub detail: String,
    pub ts: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScanRecord {
    pub started_at: i64,
    pub finished_at: Option<i64>,
    pub found: i64,
    pub online: i64,
    pub new_count: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub user_name: String,
    pub webhook_url: String,
    pub daily_summary: bool,
    pub summary_hour: u32,
    pub offline_hours: u32,
    pub accent: String,
    pub network_name: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            user_name: String::new(),
            webhook_url: String::new(),
            daily_summary: false,
            summary_hour: 20,
            offline_hours: 24,
            accent: "cyan".to_string(),
            network_name: String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_name_prefers_custom_name() {
        let mut d = Device::new("AA:BB:CC:DD:EE:FF", "192.168.1.20");
        d.vendor = "Apple".into();
        d.hostname = Some("iPhone.local".into());
        assert_eq!(d.display_name(), "iPhone.local");
        d.custom_name = Some("Móvil de Ana".into());
        assert_eq!(d.display_name(), "Móvil de Ana");
        d.custom_name = None;
        d.hostname = None;
        assert_eq!(d.display_name(), "Apple (EEFF)");
    }

    #[test]
    fn guest_is_active_until_expiry() {
        let mut d = Device::new("AA:BB:CC:DD:EE:FF", "192.168.1.20");
        assert!(!d.is_guest(100));
        d.guest_until = Some(200);
        assert!(d.is_guest(100));
        assert!(!d.is_guest(200));
    }
}
