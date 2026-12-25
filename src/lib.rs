pub mod alerts;
pub mod api;
pub mod backup;
pub mod db;
pub mod demo;
pub mod health;
pub mod instance;
pub mod models;
pub mod net;
pub mod notify;
pub mod oui;
pub mod stats;
pub mod webhook;
pub mod wifi;

use std::time::{SystemTime, UNIX_EPOCH};

/// Segundos desde 1970 (UTC).
pub fn now_ts() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}
