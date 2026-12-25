use crate::models::{Alert, Device, Event, PortResult, ScanRecord, Settings};
use crate::wifi::Measurement;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::Mutex;

const SCHEMA: &str = "
PRAGMA journal_mode=WAL;
CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS devices (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  mac TEXT NOT NULL UNIQUE,
  ip TEXT NOT NULL DEFAULT '',
  hostname TEXT,
  vendor TEXT NOT NULL DEFAULT '',
  kind TEXT NOT NULL DEFAULT 'desconocido',
  type_locked INTEGER NOT NULL DEFAULT 0,
  custom_name TEXT,
  trust TEXT NOT NULL DEFAULT 'unknown',
  first_seen INTEGER NOT NULL DEFAULT 0,
  last_seen INTEGER NOT NULL DEFAULT 0,
  online INTEGER NOT NULL DEFAULT 0,
  is_local INTEGER NOT NULL DEFAULT 0,
  guest_until INTEGER,
  notes TEXT,
  ports TEXT,
  ports_at INTEGER,
  missing_notified INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS events (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  mac TEXT NOT NULL,
  ip TEXT NOT NULL DEFAULT '',
  kind TEXT NOT NULL,
  detail TEXT NOT NULL DEFAULT '',
  ts INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_events_ts ON events(ts);
CREATE TABLE IF NOT EXISTS alerts (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  kind TEXT NOT NULL,
  title TEXT NOT NULL,
  body TEXT NOT NULL,
  mac TEXT,
  ts INTEGER NOT NULL,
  read INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS scans (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  started_at INTEGER NOT NULL,
  finished_at INTEGER,
  found INTEGER NOT NULL DEFAULT 0,
  online INTEGER NOT NULL DEFAULT 0,
  new_count INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS snapshots (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  ts INTEGER NOT NULL,
  online INTEGER NOT NULL,
  total INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_snapshots_ts ON snapshots(ts);
CREATE TABLE IF NOT EXISTS wifi_measurements (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  ts INTEGER NOT NULL,
  band TEXT NOT NULL DEFAULT '',
  channel INTEGER,
  width_mhz INTEGER,
  signal_pct INTEGER,
  rssi_dbm INTEGER,
  utilization_pct INTEGER,
  stations INTEGER,
  router_ms REAL,
  internet_ms REAL,
  loss_pct REAL,
  loaded_router_ms REAL,
  loaded_internet_ms REAL,
  added_ms REAL,
  down_mbps REAL,
  up_mbps REAL
);
";

const DEVICE_COLS: &str = "id, mac, ip, hostname, vendor, kind, type_locked, custom_name, trust, first_seen, last_seen, online, is_local, guest_until, notes, ports, ports_at, missing_notified";

pub struct Db {
    conn: Mutex<Connection>,
}

fn map_err(e: rusqlite::Error) -> String {
    format!("Error de base de datos: {e}")
}

fn row_to_device(row: &rusqlite::Row<'_>) -> rusqlite::Result<Device> {
    let ports_json: Option<String> = row.get(15)?;
    let ports: Option<Vec<PortResult>> = ports_json.and_then(|s| serde_json::from_str(&s).ok());
    Ok(Device {
        id: row.get(0)?,
        mac: row.get(1)?,
        ip: row.get(2)?,
        hostname: row.get(3)?,
        vendor: row.get(4)?,
        kind: row.get(5)?,
        type_locked: row.get::<_, i64>(6)? != 0,
        custom_name: row.get(7)?,
        trust: row.get(8)?,
        first_seen: row.get(9)?,
        last_seen: row.get(10)?,
        online: row.get::<_, i64>(11)? != 0,
        is_local: row.get::<_, i64>(12)? != 0,
        guest_until: row.get(13)?,
        notes: row.get(14)?,
        ports,
        ports_at: row.get(16)?,
        missing_notified: row.get::<_, i64>(17)? != 0,
    })
}

impl Db {
    pub fn open(path: &Path) -> Result<Db, String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| format!("No se pudo crear la carpeta de datos: {e}"))?;
            }
        }
        let conn = Connection::open(path).map_err(map_err)?;
        Self::init(conn)
    }

    pub fn open_in_memory() -> Result<Db, String> {
        let conn = Connection::open_in_memory().map_err(map_err)?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Db, String> {
        conn.execute_batch(SCHEMA).map_err(map_err)?;
        Ok(Db { conn: Mutex::new(conn) })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    // ---------- meta / settings ----------

    pub fn meta_get(&self, key: &str) -> Option<String> {
        self.lock()
            .query_row("SELECT value FROM meta WHERE key = ?1", params![key], |r| r.get(0))
            .optional()
            .ok()
            .flatten()
    }

    pub fn meta_set(&self, key: &str, value: &str) {
        let _ = self.lock().execute(
            "INSERT INTO meta (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        );
    }

    pub fn settings(&self) -> Settings {
        self.meta_get("settings")
            .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_settings(&self, s: &Settings) {
        if let Ok(json) = serde_json::to_string(s) {
            self.meta_set("settings", &json);
        }
    }

    // ---------- devices ----------

    /// Inserta o actualiza un dispositivo (clave: MAC). Devuelve el id interno.
    pub fn upsert_device(&self, d: &Device) -> i64 {
        let ports_json = d.ports.as_ref().and_then(|p| serde_json::to_string(p).ok());
        let conn = self.lock();
        let _ = conn.execute(
            "INSERT INTO devices (mac, ip, hostname, vendor, kind, type_locked, custom_name, trust, first_seen, last_seen, online, is_local, guest_until, notes, ports, ports_at, missing_notified)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17)
             ON CONFLICT(mac) DO UPDATE SET
               ip=excluded.ip, hostname=excluded.hostname, vendor=excluded.vendor, kind=excluded.kind,
               type_locked=excluded.type_locked, custom_name=excluded.custom_name, trust=excluded.trust,
               last_seen=excluded.last_seen, online=excluded.online, is_local=excluded.is_local,
               guest_until=excluded.guest_until, notes=excluded.notes, ports=excluded.ports,
               ports_at=excluded.ports_at, missing_notified=excluded.missing_notified",
            params![
                d.mac, d.ip, d.hostname, d.vendor, d.kind, d.type_locked as i64, d.custom_name, d.trust,
                d.first_seen, d.last_seen, d.online as i64, d.is_local as i64, d.guest_until, d.notes,
                ports_json, d.ports_at, d.missing_notified as i64
            ],
        );
        conn.query_row("SELECT id FROM devices WHERE mac = ?1", params![d.mac], |r| r.get(0))
            .optional()
            .ok()
            .flatten()
            .unwrap_or(0)
    }

    pub fn get_device(&self, id: i64) -> Option<Device> {
        self.lock()
            .query_row(
                &format!("SELECT {DEVICE_COLS} FROM devices WHERE id = ?1"),
                params![id],
                row_to_device,
            )
            .optional()
            .ok()
            .flatten()
    }

    pub fn get_device_by_mac(&self, mac: &str) -> Option<Device> {
        self.lock()
            .query_row(
                &format!("SELECT {DEVICE_COLS} FROM devices WHERE mac = ?1"),
                params![mac],
                row_to_device,
            )
            .optional()
            .ok()
            .flatten()
    }

    pub fn list_devices(&self) -> Vec<Device> {
        let conn = self.lock();
        let mut stmt = match conn.prepare(&format!(
            "SELECT {DEVICE_COLS} FROM devices ORDER BY online DESC, last_seen DESC"
        )) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], row_to_device);
        match rows {
            Ok(it) => it.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn delete_device(&self, id: i64) -> bool {
        self.lock().execute("DELETE FROM devices WHERE id = ?1", params![id]).unwrap_or(0) > 0
    }

    // ---------- events ----------

    pub fn add_event(&self, mac: &str, ip: &str, kind: &str, detail: &str, ts: i64) -> i64 {
        let conn = self.lock();
        let _ = conn.execute(
            "INSERT INTO events (mac, ip, kind, detail, ts) VALUES (?1,?2,?3,?4,?5)",
            params![mac, ip, kind, detail, ts],
        );
        conn.last_insert_rowid()
    }

    pub fn recent_events(&self, limit: i64) -> Vec<Event> {
        let conn = self.lock();
        let mut stmt = match conn.prepare(
            "SELECT id, mac, ip, kind, detail, ts FROM events ORDER BY ts DESC, id DESC LIMIT ?1",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(params![limit], |r| {
            Ok(Event { id: r.get(0)?, mac: r.get(1)?, ip: r.get(2)?, kind: r.get(3)?, detail: r.get(4)?, ts: r.get(5)? })
        });
        match rows {
            Ok(it) => it.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn count_events_since(&self, kind: &str, since: i64) -> i64 {
        self.lock()
            .query_row(
                "SELECT COUNT(*) FROM events WHERE kind = ?1 AND ts >= ?2",
                params![kind, since],
                |r| r.get(0),
            )
            .unwrap_or(0)
    }

    // ---------- alerts ----------

    pub fn add_alert(&self, a: &Alert) -> i64 {
        let conn = self.lock();
        let _ = conn.execute(
            "INSERT INTO alerts (kind, title, body, mac, ts, read) VALUES (?1,?2,?3,?4,?5,?6)",
            params![a.kind, a.title, a.body, a.mac, a.ts, a.read as i64],
        );
        conn.last_insert_rowid()
    }

    pub fn list_alerts(&self, limit: i64) -> Vec<Alert> {
        let conn = self.lock();
        let mut stmt = match conn.prepare(
            "SELECT id, kind, title, body, mac, ts, read FROM alerts ORDER BY ts DESC, id DESC LIMIT ?1",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(params![limit], |r| {
            Ok(Alert {
                id: r.get(0)?,
                kind: r.get(1)?,
                title: r.get(2)?,
                body: r.get(3)?,
                mac: r.get(4)?,
                ts: r.get(5)?,
                read: r.get::<_, i64>(6)? != 0,
            })
        });
        match rows {
            Ok(it) => it.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn unread_alerts(&self) -> i64 {
        self.lock()
            .query_row("SELECT COUNT(*) FROM alerts WHERE read = 0", [], |r| r.get(0))
            .unwrap_or(0)
    }

    /// Marca como leídas unas alertas concretas, o todas si `ids` es None.
    pub fn mark_alerts_read(&self, ids: Option<&[i64]>) {
        let conn = self.lock();
        match ids {
            None => {
                let _ = conn.execute("UPDATE alerts SET read = 1 WHERE read = 0", []);
            }
            Some(list) => {
                for id in list {
                    let _ = conn.execute("UPDATE alerts SET read = 1 WHERE id = ?1", params![id]);
                }
            }
        }
    }

    // ---------- scans / snapshots ----------

    pub fn record_scan(&self, started_at: i64, finished_at: i64, found: i64, online: i64, new_count: i64) {
        let _ = self.lock().execute(
            "INSERT INTO scans (started_at, finished_at, found, online, new_count) VALUES (?1,?2,?3,?4,?5)",
            params![started_at, finished_at, found, online, new_count],
        );
    }

    pub fn last_scan(&self) -> Option<ScanRecord> {
        self.lock()
            .query_row(
                "SELECT started_at, finished_at, found, online, new_count FROM scans ORDER BY id DESC LIMIT 1",
                [],
                |r| {
                    Ok(ScanRecord {
                        started_at: r.get(0)?,
                        finished_at: r.get(1)?,
                        found: r.get(2)?,
                        online: r.get(3)?,
                        new_count: r.get(4)?,
                    })
                },
            )
            .optional()
            .ok()
            .flatten()
    }

    pub fn add_snapshot(&self, ts: i64, online: i64, total: i64) {
        let _ = self
            .lock()
            .execute("INSERT INTO snapshots (ts, online, total) VALUES (?1,?2,?3)", params![ts, online, total]);
    }

    /// Devuelve (ts, online, total) desde `since` en adelante.
    pub fn snapshots_since(&self, since: i64) -> Vec<(i64, i64, i64)> {
        let conn = self.lock();
        let mut stmt = match conn.prepare("SELECT ts, online, total FROM snapshots WHERE ts >= ?1 ORDER BY ts ASC") {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(params![since], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)));
        match rows {
            Ok(it) => it.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    // ---------- mediciones de Wi-Fi (antes / después) ----------

    const WIFI_COLS: &'static str = "id, ts, band, channel, width_mhz, signal_pct, rssi_dbm, utilization_pct, stations, router_ms, internet_ms, loss_pct, loaded_router_ms, loaded_internet_ms, added_ms, down_mbps, up_mbps";

    fn row_to_measurement(r: &rusqlite::Row<'_>) -> rusqlite::Result<Measurement> {
        Ok(Measurement {
            id: r.get(0)?,
            ts: r.get(1)?,
            band: r.get(2)?,
            channel: r.get(3)?,
            width_mhz: r.get(4)?,
            signal_pct: r.get(5)?,
            rssi_dbm: r.get(6)?,
            utilization_pct: r.get(7)?,
            stations: r.get(8)?,
            router_ms: r.get(9)?,
            internet_ms: r.get(10)?,
            loss_pct: r.get(11)?,
            loaded_router_ms: r.get(12)?,
            loaded_internet_ms: r.get(13)?,
            added_ms: r.get(14)?,
            down_mbps: r.get(15)?,
            up_mbps: r.get(16)?,
        })
    }

    pub fn add_wifi_measurement(&self, m: &Measurement) -> i64 {
        let conn = self.lock();
        let _ = conn.execute(
            "INSERT INTO wifi_measurements (ts, band, channel, width_mhz, signal_pct, rssi_dbm, utilization_pct, stations, router_ms, internet_ms, loss_pct, loaded_router_ms, loaded_internet_ms, added_ms, down_mbps, up_mbps)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16)",
            params![
                m.ts, m.band, m.channel, m.width_mhz, m.signal_pct, m.rssi_dbm, m.utilization_pct, m.stations,
                m.router_ms, m.internet_ms, m.loss_pct, m.loaded_router_ms, m.loaded_internet_ms, m.added_ms, m.down_mbps, m.up_mbps
            ],
        );
        conn.last_insert_rowid()
    }

    /// Mediciones de Wi-Fi, de la más reciente a la más antigua.
    pub fn list_wifi_measurements(&self, limit: i64) -> Vec<Measurement> {
        let conn = self.lock();
        let mut stmt = match conn.prepare(&format!(
            "SELECT {} FROM wifi_measurements ORDER BY ts DESC, id DESC LIMIT ?1",
            Self::WIFI_COLS
        )) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(params![limit], Self::row_to_measurement);
        match rows {
            Ok(it) => it.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn delete_wifi_measurement(&self, id: i64) -> bool {
        self.lock().execute("DELETE FROM wifi_measurements WHERE id = ?1", params![id]).unwrap_or(0) > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upsert_keeps_first_seen_and_updates_fields() {
        let db = Db::open_in_memory().unwrap();
        let mut d = Device::new("AA:BB:CC:DD:EE:01", "192.168.1.10");
        d.first_seen = 100;
        d.last_seen = 100;
        d.online = true;
        let id = db.upsert_device(&d);
        assert!(id > 0);
        d.first_seen = 999;
        d.last_seen = 200;
        d.online = false;
        d.custom_name = Some("Móvil".into());
        let id2 = db.upsert_device(&d);
        assert_eq!(id, id2);
        let got = db.get_device(id).unwrap();
        assert_eq!(got.first_seen, 100);
        assert_eq!(got.last_seen, 200);
        assert!(!got.online);
        assert_eq!(got.custom_name.as_deref(), Some("Móvil"));
        assert_eq!(db.list_devices().len(), 1);
    }

    #[test]
    fn settings_roundtrip_and_defaults() {
        let db = Db::open_in_memory().unwrap();
        assert_eq!(db.settings().offline_hours, 24);
        let mut s = db.settings();
        s.user_name = "Ana".into();
        s.daily_summary = true;
        db.save_settings(&s);
        let got = db.settings();
        assert_eq!(got.user_name, "Ana");
        assert!(got.daily_summary);
    }

    #[test]
    fn wifi_measurements_roundtrip() {
        let db = Db::open_in_memory().unwrap();
        let m = Measurement {
            id: 0, ts: 100, band: "5".into(), channel: Some(36), width_mhz: Some(80), signal_pct: Some(80), rssi_dbm: Some(-55),
            utilization_pct: Some(12), stations: Some(4), router_ms: Some(3.0), internet_ms: Some(15.0), loss_pct: Some(0.0),
            loaded_router_ms: Some(10.0), loaded_internet_ms: Some(25.0), added_ms: Some(10.0), down_mbps: Some(300.0), up_mbps: Some(100.0),
        };
        let id = db.add_wifi_measurement(&m);
        assert!(id > 0);
        let list = db.list_wifi_measurements(10);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].channel, Some(36));
        assert_eq!(list[0].added_ms, Some(10.0));
        assert!(db.delete_wifi_measurement(id));
        assert!(db.list_wifi_measurements(10).is_empty());
    }

    #[test]
    fn alerts_can_be_marked_read() {
        let db = Db::open_in_memory().unwrap();
        let a = Alert::new("new", "Nuevo", "Cuerpo", None, 10);
        let id = db.add_alert(&a);
        assert_eq!(db.unread_alerts(), 1);
        db.mark_alerts_read(Some(&[id]));
        assert_eq!(db.unread_alerts(), 0);
        db.add_alert(&a);
        db.mark_alerts_read(None);
        assert_eq!(db.unread_alerts(), 0);
    }
}
