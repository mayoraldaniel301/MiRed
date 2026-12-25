//! Buckets de tiempo para las gráficas de historial (por hora y por día, en hora local).

use chrono::{Local, TimeZone, Timelike};
use serde::Serialize;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Bucket {
    pub label: String,
    pub start: i64,
    pub value: Option<f64>,
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

/// Inicio de la hora local que contiene `ts`.
pub fn floor_hour(ts: i64) -> i64 {
    match Local.timestamp_opt(ts, 0).earliest() {
        Some(dt) => dt
            .date_naive()
            .and_hms_opt(dt.hour(), 0, 0)
            .and_then(|n| n.and_local_timezone(Local).earliest())
            .map(|d| d.timestamp())
            .unwrap_or(ts),
        None => ts - ts.rem_euclid(3600),
    }
}

/// Medianoche local del día que contiene `ts`.
pub fn floor_day(ts: i64) -> i64 {
    match Local.timestamp_opt(ts, 0).earliest() {
        Some(dt) => dt
            .date_naive()
            .and_hms_opt(0, 0, 0)
            .and_then(|n| n.and_local_timezone(Local).earliest())
            .map(|d| d.timestamp())
            .unwrap_or(ts - ts.rem_euclid(86400)),
        None => ts - ts.rem_euclid(86400),
    }
}

fn average(snaps: &[(i64, i64, i64)], start: i64, end: i64) -> Option<f64> {
    let vals: Vec<f64> = snaps
        .iter()
        .filter(|(ts, _, _)| *ts >= start && *ts < end)
        .map(|(_, online, _)| *online as f64)
        .collect();
    if vals.is_empty() {
        None
    } else {
        Some(round1(vals.iter().sum::<f64>() / vals.len() as f64))
    }
}

/// Media de dispositivos conectados en cada una de las últimas 24 horas (de más antigua a más reciente).
pub fn bucket_hourly(snaps: &[(i64, i64, i64)], now: i64) -> Vec<Bucket> {
    let current = floor_hour(now);
    let mut out = Vec::with_capacity(24);
    for i in (0..24i64).rev() {
        let start = current - i * 3600;
        let end = start + 3600;
        let label = Local
            .timestamp_opt(start, 0)
            .earliest()
            .map(|d| d.format("%H:00").to_string())
            .unwrap_or_default();
        let value = average(snaps, start, end);
        out.push(Bucket { label, start, value });
    }
    out
}

/// Media de dispositivos conectados en cada uno de los últimos `days` días (de más antiguo a hoy).
pub fn bucket_daily(snaps: &[(i64, i64, i64)], now: i64, days: i64) -> Vec<Bucket> {
    let days = days.clamp(1, 60);
    let today = floor_day(now);
    let mut out = Vec::with_capacity(days as usize);
    for i in (0..days).rev() {
        // Restar días de calendario respetando cambios de horario: se usa el mediodía como ancla.
        let anchor = today - i * 86400 + 12 * 3600;
        let start = floor_day(anchor);
        let end = floor_day(start + 36 * 3600);
        let label = Local
            .timestamp_opt(start, 0)
            .earliest()
            .map(|d| d.format("%d/%m").to_string())
            .unwrap_or_default();
        let value = average(snaps, start, end);
        out.push(Bucket { label, start, value });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hourly_buckets_have_24_entries_and_average() {
        let now = 1_800_000_000i64;
        let h = floor_hour(now);
        let snaps = vec![(h - 3600 + 10, 4, 10), (h - 3600 + 20, 6, 10), (h + 5, 7, 10)];
        let buckets = bucket_hourly(&snaps, now);
        assert_eq!(buckets.len(), 24);
        assert_eq!(buckets[23].value, Some(7.0));
        assert_eq!(buckets[22].value, Some(5.0));
        assert_eq!(buckets[21].value, None);
        assert_eq!(buckets[23].start, h);
    }

    #[test]
    fn daily_buckets_cover_requested_days() {
        let now = 1_800_000_000i64;
        let d = floor_day(now);
        let snaps = vec![(d + 100, 3, 10), (d - 86400 + 100, 5, 10)];
        let buckets = bucket_daily(&snaps, now, 14);
        assert_eq!(buckets.len(), 14);
        assert_eq!(buckets[13].value, Some(3.0));
        assert_eq!(buckets[12].value, Some(5.0));
        assert_eq!(buckets[0].value, None);
    }
}
