//! API HTTP local (axum) + SSE para progreso en vivo. Escucha solo en 127.0.0.1.

use crate::alerts;
use crate::backup;
use crate::db::Db;
use crate::health::{self, PingStats, ScoreInput, SpeedResult};
use crate::models::{Alert, Device, PortResult, Settings, ACCENTS, KINDS, TRUSTS};
use crate::net::{self, NetInfo};
use crate::notify;
use crate::now_ts;
use crate::stats;
use crate::webhook;
use crate::wifi::{self, Bufferbloat};
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};
use chrono::DateTime;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::task::JoinSet;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;
use tower_http::services::{ServeDir, ServeFile};

pub struct AppState {
    pub db: Arc<Db>,
    pub events: tokio::sync::broadcast::Sender<String>,
    pub scanning: AtomicBool,
    pub net_cache: Mutex<Option<(i64, NetInfo)>>,
    pub public_ip_cache: Mutex<Option<(i64, Option<String>)>>,
    pub root_dir: PathBuf,
}

impl AppState {
    pub fn new(db: Arc<Db>, root_dir: PathBuf) -> Arc<AppState> {
        let (events, _) = tokio::sync::broadcast::channel::<String>(256);
        Arc::new(AppState {
            db,
            events,
            scanning: AtomicBool::new(false),
            net_cache: Mutex::new(None),
            public_ip_cache: Mutex::new(None),
            root_dir,
        })
    }
}

pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> ApiError {
        ApiError { status, message: message.into() }
    }
    fn bad_request(message: impl Into<String>) -> ApiError {
        Self::new(StatusCode::BAD_REQUEST, message)
    }
    fn not_found(message: impl Into<String>) -> ApiError {
        Self::new(StatusCode::NOT_FOUND, message)
    }
    fn internal(message: impl Into<String>) -> ApiError {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, message)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}

fn emit(st: &AppState, event: Value) {
    if let Ok(text) = serde_json::to_string(&event) {
        let _ = st.events.send(text);
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// ---------- counts ----------

#[derive(Clone, Copy, Default, serde::Serialize)]
struct Counts {
    total: usize,
    online: usize,
    unknown_online: usize,
    suspicious_online: usize,
    trusted: usize,
    guests: usize,
}

impl Counts {
    fn from(devices: &[Device], now: i64) -> Counts {
        let mut c = Counts { total: devices.len(), ..Counts::default() };
        for d in devices {
            if d.online {
                c.online += 1;
                if d.trust == "unknown" && !d.is_guest(now) {
                    c.unknown_online += 1;
                }
                if d.trust == "suspicious" {
                    c.suspicious_online += 1;
                }
            }
            if d.trust == "trusted" {
                c.trusted += 1;
            }
            if d.is_guest(now) {
                c.guests += 1;
            }
        }
        c
    }
}

// ---------- autostart (Windows, HKCU Run) ----------

#[cfg(windows)]
fn autostart_enabled() -> bool {
    net::run_ok("reg", &["query", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run", "/v", "MiRed"])
}

#[cfg(not(windows))]
fn autostart_enabled() -> bool {
    false
}

#[cfg(windows)]
fn autostart_apply(enabled: bool, root: &std::path::Path) -> Result<(), String> {
    const RUN_KEY: &str = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    if enabled {
        let script = root.join("scripts").join("iniciar-oculto.ps1");
        if !script.exists() {
            return Err("Falta scripts\\iniciar-oculto.ps1 en la carpeta de MiRed. Usa el ZIP completo de la release.".to_string());
        }
        let cmd = format!(
            "powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File \"{}\"",
            script.display()
        );
        if !net::run_ok("reg", &["add", RUN_KEY, "/v", "MiRed", "/t", "REG_SZ", "/d", &cmd, "/f"]) {
            return Err("Windows no dejó escribir el inicio automático.".to_string());
        }
    } else {
        let _ = net::run_ok("reg", &["delete", RUN_KEY, "/v", "MiRed", "/f"]);
    }
    Ok(())
}

#[cfg(not(windows))]
fn autostart_apply(_enabled: bool, _root: &std::path::Path) -> Result<(), String> {
    Err("El inicio automático solo está disponible en Windows.".to_string())
}

// ---------- alerts dispatch ----------

fn alert_emoji(kind: &str) -> &'static str {
    match kind {
        "new" => "🟢",
        "suspicious" => "🔴",
        "missing" => "🟠",
        "summary" => "📊",
        _ => "🔔",
    }
}

/// Lanza notificación del PC y webhook (si está configurado) sin bloquear, y avisa a la interfaz.
pub fn dispatch_alert(st: &Arc<AppState>, settings: &Settings, alert: &Alert) {
    let title = format!("MiRed · {}", alert.title);
    let body = alert.body.clone();
    let webhook_url = settings.webhook_url.clone();
    let content = format!("{} **{}**\n{}", alert_emoji(&alert.kind), alert.title, alert.body);
    tokio::task::spawn_blocking(move || {
        notify::notify(&title, &body);
        if !webhook_url.is_empty() {
            if let Err(e) = webhook::send_discord(&webhook_url, &content) {
                eprintln!("[webhook] {e}");
            }
        }
    });
    emit(st, json!({ "type": "alert", "alert": alert }));
}

// ---------- scan task ----------

async fn run_scan_task(st: Arc<AppState>) -> Result<(), String> {
    let st_progress = Arc::clone(&st);
    let progress: net::ProgressFn = Arc::new(move |p: net::ScanProgress| {
        emit(
            &st_progress,
            json!({
                "type": "progress", "phase": p.phase, "done": p.done, "total": p.total,
                "percent": p.percent, "message": p.message
            }),
        );
    });

    let outcome = net::scan_network(progress).await?;
    if let Ok(json_net) = serde_json::to_string(&outcome.network) {
        st.db.meta_set("last_network", &json_net);
    }
    *lock(&st.net_cache) = Some((now_ts(), outcome.network.clone()));

    let mut settings = st.db.settings();
    if settings.network_name.trim().is_empty() {
        if let Some(ssid) = outcome.network.ssid.clone() {
            settings.network_name = ssid;
            st.db.save_settings(&settings);
        }
    }

    let now = now_ts();
    let processed = alerts::process_scan(&st.db, &outcome.devices, &settings, now);
    for a in &processed.alerts {
        dispatch_alert(&st, &settings, a);
    }
    eprintln!(
        "[escaneo] red {} · {} en línea · {} nuevos · {} alertas",
        outcome.network.subnet,
        processed.online,
        processed.new_count,
        processed.alerts.len()
    );
    emit(
        &st,
        json!({
            "type": "scan_done", "online": processed.online,
            "new_count": processed.new_count, "alerts": processed.alerts.len()
        }),
    );
    emit(&st, json!({ "type": "devices_changed" }));
    Ok(())
}

// ---------- network helper ----------

async fn get_network(st: &Arc<AppState>, max_age_secs: i64) -> Result<NetInfo, ApiError> {
    if max_age_secs > 0 {
        if let Some((ts, info)) = lock(&st.net_cache).clone() {
            if now_ts() - ts < max_age_secs {
                return Ok(info);
            }
        }
    }
    let res = tokio::task::spawn_blocking(net::detect_network)
        .await
        .map_err(|e| ApiError::internal(format!("No se pudo detectar la red: {e}")))?;
    match res {
        Ok(info) => {
            *lock(&st.net_cache) = Some((now_ts(), info.clone()));
            Ok(info)
        }
        Err(e) => Err(ApiError::new(StatusCode::SERVICE_UNAVAILABLE, e)),
    }
}

async fn public_ip_cached(st: &Arc<AppState>) -> Option<String> {
    if let Some((ts, ip)) = lock(&st.public_ip_cache).clone() {
        if now_ts() - ts < 900 {
            return ip;
        }
    }
    let ip = tokio::task::spawn_blocking(health::public_ip).await.ok().flatten();
    *lock(&st.public_ip_cache) = Some((now_ts(), ip.clone()));
    ip
}

// ---------- handlers: status / settings / onboarding ----------

async fn status(State(st): State<Arc<AppState>>) -> Json<Value> {
    let settings = st.db.settings();
    let now = now_ts();
    let devices = st.db.list_devices();
    let counts = Counts::from(&devices, now);
    let network: Option<NetInfo> = st.db.meta_get("last_network").and_then(|s| serde_json::from_str(&s).ok());
    Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "onboarded": !settings.user_name.trim().is_empty(),
        "settings": settings,
        "scanning": st.scanning.load(Ordering::SeqCst),
        "network": network,
        "last_scan": st.db.last_scan(),
        "counts": counts,
        "unread_alerts": st.db.unread_alerts(),
        "autostart": { "supported": cfg!(windows), "enabled": autostart_enabled() },
        "now": now,
    }))
}

async fn network_info(State(st): State<Arc<AppState>>) -> Result<Json<Value>, ApiError> {
    let info = get_network(&st, 0).await?;
    let default_ssid = info.ssid.as_deref().map(health::is_default_ssid).unwrap_or(false);
    Ok(Json(json!({ "network": info, "default_ssid": default_ssid })))
}

#[derive(Deserialize)]
struct OnboardingBody {
    name: String,
}

async fn onboarding(State(st): State<Arc<AppState>>, Json(body): Json<OnboardingBody>) -> Result<Json<Value>, ApiError> {
    let name: String = body.name.trim().chars().take(60).collect();
    if name.is_empty() {
        return Err(ApiError::bad_request("Escribe tu nombre para continuar."));
    }
    let mut s = st.db.settings();
    s.user_name = name;
    st.db.save_settings(&s);
    emit(&st, json!({ "type": "settings_changed" }));
    Ok(Json(json!({ "settings": s })))
}

#[derive(Deserialize, Default)]
struct SettingsPatch {
    user_name: Option<String>,
    webhook_url: Option<String>,
    daily_summary: Option<bool>,
    summary_hour: Option<u32>,
    offline_hours: Option<u32>,
    accent: Option<String>,
    network_name: Option<String>,
}

async fn patch_settings(State(st): State<Arc<AppState>>, Json(p): Json<SettingsPatch>) -> Result<Json<Value>, ApiError> {
    let mut s = st.db.settings();
    if let Some(v) = p.user_name {
        s.user_name = v.trim().chars().take(60).collect();
    }
    if let Some(v) = p.webhook_url {
        let u = v.trim().to_string();
        if !u.is_empty() && !webhook::is_valid_discord_url(&u) {
            return Err(ApiError::bad_request("La URL debe ser un webhook de Discord (https://discord.com/api/webhooks/…)."));
        }
        s.webhook_url = u;
    }
    if let Some(v) = p.daily_summary {
        s.daily_summary = v;
    }
    if let Some(v) = p.summary_hour {
        if v > 23 {
            return Err(ApiError::bad_request("La hora del resumen debe estar entre 0 y 23."));
        }
        s.summary_hour = v;
    }
    if let Some(v) = p.offline_hours {
        if !(1..=720).contains(&v) {
            return Err(ApiError::bad_request("El aviso de desaparición debe estar entre 1 y 720 horas."));
        }
        s.offline_hours = v;
    }
    if let Some(v) = p.accent {
        if !ACCENTS.contains(&v.as_str()) {
            return Err(ApiError::bad_request("Acento de color no válido."));
        }
        s.accent = v;
    }
    if let Some(v) = p.network_name {
        s.network_name = v.trim().chars().take(64).collect();
    }
    st.db.save_settings(&s);
    emit(&st, json!({ "type": "settings_changed" }));
    Ok(Json(json!({ "settings": s })))
}

// ---------- handlers: scan ----------

async fn start_scan(State(st): State<Arc<AppState>>) -> Json<Value> {
    if st.scanning.swap(true, Ordering::SeqCst) {
        return Json(json!({ "started": false, "reason": "already_running" }));
    }
    let st2 = Arc::clone(&st);
    tokio::spawn(async move {
        let res = run_scan_task(Arc::clone(&st2)).await;
        st2.scanning.store(false, Ordering::SeqCst);
        if let Err(e) = res {
            eprintln!("[escaneo] error: {e}");
            emit(&st2, json!({ "type": "scan_error", "message": e }));
        }
    });
    Json(json!({ "started": true }))
}

// ---------- handlers: devices ----------

async fn list_devices(State(st): State<Arc<AppState>>) -> Json<Value> {
    let now = now_ts();
    let devices = st.db.list_devices();
    let counts = Counts::from(&devices, now);
    Json(json!({ "devices": devices, "counts": counts, "now": now }))
}

#[derive(Deserialize, Default)]
struct DevicePatch {
    custom_name: Option<String>,
    kind: Option<String>,
    trust: Option<String>,
    guest_hours: Option<i64>,
    notes: Option<String>,
}

async fn patch_device(State(st): State<Arc<AppState>>, Path(id): Path<i64>, Json(p): Json<DevicePatch>) -> Result<Json<Value>, ApiError> {
    let mut d = st.db.get_device(id).ok_or_else(|| ApiError::not_found("Dispositivo no encontrado."))?;
    let now = now_ts();
    if let Some(name) = p.custom_name {
        let t: String = name.trim().chars().take(80).collect();
        d.custom_name = if t.is_empty() { None } else { Some(t) };
    }
    if let Some(kind) = p.kind {
        if !KINDS.contains(&kind.as_str()) {
            return Err(ApiError::bad_request("Tipo de dispositivo no válido."));
        }
        d.kind = kind;
        d.type_locked = true;
    }
    if let Some(trust) = p.trust {
        if !TRUSTS.contains(&trust.as_str()) {
            return Err(ApiError::bad_request("Estado de confianza no válido."));
        }
        d.trust = trust;
    }
    if let Some(hours) = p.guest_hours {
        if hours <= 0 {
            d.guest_until = None;
        } else {
            d.guest_until = Some(now + hours.clamp(1, 720) * 3600);
        }
    }
    if let Some(notes) = p.notes {
        let t: String = notes.trim().chars().take(500).collect();
        d.notes = if t.is_empty() { None } else { Some(t) };
    }
    st.db.upsert_device(&d);
    let d = st.db.get_device(id).unwrap_or(d);
    emit(&st, json!({ "type": "devices_changed" }));
    Ok(Json(json!({ "device": d })))
}

const SCAN_PORTS: &[(u16, &str)] = &[
    (22, "SSH"),
    (53, "DNS"),
    (80, "HTTP"),
    (139, "NetBIOS"),
    (443, "HTTPS"),
    (445, "SMB (archivos)"),
    (515, "Impresora (LPD)"),
    (554, "RTSP (cámara)"),
    (631, "Impresora (IPP)"),
    (3389, "Escritorio remoto"),
    (8008, "Chromecast"),
    (8080, "HTTP alternativo"),
    (9100, "Impresora (JetDirect)"),
    (62078, "iPhone (sincronización)"),
];

async fn scan_ports(ip: &str) -> Vec<PortResult> {
    let mut set = JoinSet::new();
    for (port, service) in SCAN_PORTS {
        let ip = ip.to_string();
        let port = *port;
        let service = service.to_string();
        set.spawn(async move {
            let open = matches!(
                tokio::time::timeout(Duration::from_millis(350), tokio::net::TcpStream::connect((ip.as_str(), port))).await,
                Ok(Ok(_))
            );
            PortResult { port, open, service }
        });
    }
    let mut out = Vec::new();
    while let Some(res) = set.join_next().await {
        if let Ok(p) = res {
            out.push(p);
        }
    }
    out.sort_by_key(|p| p.port);
    out
}

#[derive(Deserialize, Default)]
struct PortScanBody {
    confirm: Option<bool>,
}

async fn port_scan(State(st): State<Arc<AppState>>, Path(id): Path<i64>, Json(body): Json<PortScanBody>) -> Result<Json<Value>, ApiError> {
    let mut d = st.db.get_device(id).ok_or_else(|| ApiError::not_found("Dispositivo no encontrado."))?;
    if body.confirm != Some(true) {
        return Err(ApiError::bad_request("Debes confirmar que es tu dispositivo antes de analizarlo."));
    }
    if d.trust != "trusted" {
        return Err(ApiError::bad_request("Solo analizo dispositivos marcados como 'De confianza'. Marca este como tuyo primero."));
    }
    if !d.online {
        return Err(ApiError::bad_request("Este dispositivo no está conectado ahora mismo."));
    }
    if d.ip.parse::<std::net::Ipv4Addr>().is_err() {
        return Err(ApiError::bad_request("La IP del dispositivo no es válida."));
    }
    let found = scan_ports(&d.ip).await;
    d.ports = Some(found);
    d.ports_at = Some(now_ts());
    st.db.upsert_device(&d);
    let d = st.db.get_device(id).unwrap_or(d);
    Ok(Json(json!({ "device": d })))
}

// ---------- handlers: alerts ----------

#[derive(Deserialize)]
struct AlertsQuery {
    limit: Option<i64>,
}

async fn list_alerts(State(st): State<Arc<AppState>>, Query(q): Query<AlertsQuery>) -> Json<Value> {
    let limit = q.limit.unwrap_or(60).clamp(1, 300);
    Json(json!({ "alerts": st.db.list_alerts(limit), "unread": st.db.unread_alerts() }))
}

#[derive(Deserialize, Default)]
struct ReadBody {
    ids: Option<Vec<i64>>,
}

async fn read_alerts(State(st): State<Arc<AppState>>, Json(body): Json<ReadBody>) -> Json<Value> {
    st.db.mark_alerts_read(body.ids.as_deref());
    Json(json!({ "unread": st.db.unread_alerts() }))
}

// ---------- handlers: history ----------

#[derive(Deserialize)]
struct HistoryQuery {
    days: Option<i64>,
}

async fn history(State(st): State<Arc<AppState>>, Query(q): Query<HistoryQuery>) -> Json<Value> {
    let now = now_ts();
    let days = q.days.unwrap_or(14).clamp(1, 30);
    let snaps = st.db.snapshots_since(now - (days + 1) * 86_400 - 7_200);
    let hourly = stats::bucket_hourly(&snaps, now);
    let daily = stats::bucket_daily(&snaps, now, days);
    let events = st.db.recent_events(300);
    let devices = st.db.list_devices();
    let mut names: HashMap<String, String> = HashMap::new();
    for d in &devices {
        names.insert(d.mac.clone(), d.display_name());
    }
    Json(json!({ "events": events, "hourly": hourly, "daily": daily, "names": names, "now": now }))
}

// ---------- handlers: health / security ----------

async fn health_network(State(st): State<Arc<AppState>>) -> Result<Json<Value>, ApiError> {
    let net = get_network(&st, 60).await.ok();
    let gateway = net.as_ref().map(|n| n.gateway.clone()).unwrap_or_default();
    // Todo a la vez: router, internet, DNS e IP pública en paralelo (la medición baja de ~6 s a ~2 s).
    let gateway_for_ping = gateway.clone();
    let router_fut = async {
        if gateway_for_ping.is_empty() {
            None
        } else {
            tokio::task::spawn_blocking(move || health::ping_stats(&gateway_for_ping, 3)).await.ok()
        }
    };
    let inet_fut = async { tokio::task::spawn_blocking(|| health::ping_stats("1.1.1.1", 4)).await.ok() };
    let dns_fut = async { tokio::task::spawn_blocking(health::dns_servers).await.unwrap_or_default() };
    let ip_fut = public_ip_cached(&st);
    let (router, inet, dns, public_ip): (Option<PingStats>, Option<PingStats>, Vec<String>, Option<String>) =
        tokio::join!(router_fut, inet_fut, dns_fut, ip_fut);
    let speed: Option<SpeedResult> = st.db.meta_get("speed").and_then(|s| serde_json::from_str(&s).ok());

    let now = now_ts();
    let devices = st.db.list_devices();
    let counts = Counts::from(&devices, now);
    let input = ScoreInput {
        router_ms: router.as_ref().and_then(|r| r.avg_ms),
        internet_ms: inet.as_ref().and_then(|r| r.avg_ms),
        loss_pct: inet.as_ref().map(|r| r.loss_pct),
        down_mbps: speed.as_ref().map(|s| s.down_mbps),
        unknown_online: counts.unknown_online,
        suspicious_online: counts.suspicious_online,
        ssid: net.as_ref().and_then(|n| n.ssid.clone()),
        security: net.as_ref().and_then(|n| n.security.clone()),
    };
    let (score, parts) = health::compute_score(&input);
    Ok(Json(json!({
        "score": score,
        "summary": health::score_summary(score),
        "parts": parts,
        "router_ms": input.router_ms,
        "internet_ms": input.internet_ms,
        "loss_pct": input.loss_pct,
        "dns": dns,
        "public_ip": public_ip,
        "speed": speed,
        "ssid": input.ssid,
        "security": input.security,
        "gateway": gateway,
        "tested_at": now,
    })))
}

async fn health_speed(State(st): State<Arc<AppState>>) -> Result<Json<Value>, ApiError> {
    let res = tokio::task::spawn_blocking(health::speed_test)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;
    match res {
        Ok(speed) => {
            if let Ok(text) = serde_json::to_string(&speed) {
                st.db.meta_set("speed", &text);
            }
            emit(&st, json!({ "type": "speed_done", "speed": speed }));
            Ok(Json(json!({ "speed": speed })))
        }
        Err(e) => Err(ApiError::new(StatusCode::BAD_GATEWAY, format!("El test de velocidad falló: {e}"))),
    }
}

fn advice(id: &str, level: &str, title: &str, detail: String) -> Value {
    json!({ "id": id, "level": level, "title": title, "detail": detail })
}

fn build_advice(devices: &[Device], now: i64, net: Option<&NetInfo>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let online: Vec<&Device> = devices.iter().filter(|d| d.online).collect();
    let unknown: Vec<&&Device> = online.iter().filter(|d| d.trust == "unknown" && !d.is_guest(now)).collect();
    let suspicious: Vec<&&Device> = online.iter().filter(|d| d.trust == "suspicious").collect();
    let trusted_count = devices.iter().filter(|d| d.trust == "trusted").count();
    let guests = devices.iter().filter(|d| d.is_guest(now)).count();
    let missing: Vec<&Device> = devices.iter().filter(|d| d.trust == "trusted" && !d.online && d.first_seen > 0).collect();

    if let Some(d) = suspicious.first() {
        out.push(advice(
            "sospechoso",
            "alta",
            &format!("Revisa «{}»: lo marcaste como sospechoso", d.display_name()),
            format!(
                "Está conectado ahora en {}. Si no lo reconoces, cambia la contraseña del Wi-Fi y expúlsalo desde tu router. Si eras tú, cámbialo a «Conocido».",
                d.ip
            ),
        ));
    }

    if unknown.is_empty() && !online.is_empty() {
        out.push(advice(
            "sin_desconocidos",
            "info",
            "Todos los dispositivos conectados están reconocidos",
            "No hay dispositivos sin identificar conectados ahora mismo. Buen trabajo.".to_string(),
        ));
    } else if !unknown.is_empty() {
        let names: Vec<String> = unknown.iter().take(4).map(|d| format!("{} ({})", d.display_name(), d.ip)).collect();
        let extra = if unknown.len() > 4 { format!(" y {} más", unknown.len() - 4) } else { String::new() };
        out.push(advice(
            "desconocidos",
            "media",
            &format!("Tienes {} dispositivo(s) conectados sin reconocer", unknown.len()),
            format!(
                "{}{} . Entra en Dispositivos y ponles nombre: «Conocido» si son tuyos, «Sospechoso» si no lo son, o «Invitado» si es una visita temporal.",
                names.join(", "),
                extra
            ),
        ));
    }

    if let Some(n) = net {
        if let Some(ssid) = n.ssid.as_deref() {
            if health::is_default_ssid(ssid) {
                out.push(advice(
                    "ssid_defecto",
                    "media",
                    "El nombre de tu Wi-Fi parece el de fábrica",
                    format!(
                        "Tu red se llama «{ssid}». Ese nombre suele venir por defecto en el router o el operador, y dice a cualquiera qué equipo tienes. Entra en tu router y cámbialo por uno que solo conozcas tú. La contraseña también conviene cambiarla si nunca lo has hecho."
                    ),
                ));
            }
        }
        if let Some(sec) = n.security.as_deref() {
            let up = sec.to_ascii_uppercase();
            if up.contains("WPA") {
                out.push(advice(
                    "cifrado_ok",
                    "info",
                    &format!("Tu Wi-Fi usa cifrado {sec}"),
                    "El cifrado es moderno y correcto. No hay nada que arreglar aquí.".to_string(),
                ));
            } else if up.contains("WEP") {
                out.push(advice(
                    "cifrado_wep",
                    "alta",
                    "Tu Wi-Fi usa cifrado WEP, que es antiguo",
                    "WEP se rompe en minutos. Entra en tu router y elige WPA2 o WPA3. Si el router es muy viejo y no lo permite, es el primer equipo que conviene cambiar.".to_string(),
                ));
            } else if up.contains("OPEN") || up.contains("ABIERTA") || up.contains("NONE") {
                out.push(advice(
                    "cifrado_abierto",
                    "alta",
                    "Tu Wi-Fi está abierta, sin contraseña",
                    "Cualquiera cerca puede entrar. Entra en tu router y activa WPA2 o WPA3 con una contraseña larga.".to_string(),
                ));
            }
        }
    } else {
        out.push(advice(
            "sin_wifi",
            "info",
            "No pude leer el nombre de tu Wi-Fi",
            "Puede pasar si usas cable, si el Wi-Fi está desconectado o si `netsh wlan` no está disponible. La lectura de red funciona igual.".to_string(),
        ));
    }

    if devices.len() > 25 {
        out.push(advice(
            "muchos_dispositivos",
            "media",
            &format!("Tienes {} dispositivos guardados", devices.len()),
            "En una casa normal suele haber entre 5 y 20. Si hay muchos más, revisa cuáles no reconoces y borra los que ya no uses desde «Reconocimiento».".to_string(),
        ));
    } else if devices.len() > 15 {
        out.push(advice(
            "varios_dispositivos",
            "baja",
            &format!("Tienes {} dispositivos guardados", devices.len()),
            "Es normal en casas con muchos aparatos, pero cada dispositivo de más es una puerta que conviene conocer. Revisa de vez en cuando la lista.".to_string(),
        ));
    }

    if trusted_count == 0 && !devices.is_empty() {
        out.push(advice(
            "sin_confianza",
            "baja",
            "Marca tus dispositivos de confianza",
            "Así MiRed sabe cuáles son tuyos, te avisa si uno desaparece mucho tiempo y puede analizar sus puertos si se lo pides.".to_string(),
        ));
    }

    if !missing.is_empty() {
        let names: Vec<String> = missing.iter().take(3).map(|d| d.display_name()).collect();
        out.push(advice(
            "desaparecidos",
            "info",
            &format!("{} dispositivo(s) de confianza no están conectados", missing.len()),
            format!("{} . Si alguno ya no lo usas, cámbialo a «Desconocido» o «Sospechoso» para que deje de avisarte.", names.join(", ")),
        ));
    }

    if guests > 0 {
        out.push(advice(
            "invitados",
            "info",
            &format!("Tienes {} invitado(s) temporales activos", guests),
            "Los invitados no generan alertas mientras su acceso esté vigente. Cuando caduca, vuelven a tratarse como un dispositivo normal.".to_string(),
        ));
    }

    if devices.is_empty() {
        out.push(advice(
            "sin_datos",
            "info",
            "Todavía no hay datos de tu red",
            "Pulsa «Escanear ahora» para descubrir los dispositivos conectados. Los consejos aparecerán aquí según lo que se detecte.".to_string(),
        ));
    }

    out
}

async fn security(State(st): State<Arc<AppState>>) -> Result<Json<Value>, ApiError> {
    let net = get_network(&st, 60).await.ok();
    let devices = st.db.list_devices();
    let now = now_ts();
    let advice = build_advice(&devices, now, net.as_ref());
    Ok(Json(json!({
        "advice": advice,
        "ssid": net.as_ref().and_then(|n| n.ssid.clone()),
        "security": net.as_ref().and_then(|n| n.security.clone()),
    })))
}

// ---------- handlers: wifi (v2.0) ----------

fn is_demo(st: &AppState) -> bool {
    st.db.meta_get("demo_seeded").is_some()
}

fn stored_bufferbloat(st: &AppState) -> Option<Bufferbloat> {
    st.db.meta_get("bufferbloat").and_then(|s| serde_json::from_str::<Bufferbloat>(&s).ok())
}

fn kind_text(k: &str) -> &'static str {
    match k {
        "tv" => "TV",
        "consola" => "Consola",
        "pc" => "PC",
        "movil" => "Móvil",
        "router" => "Router",
        "impresora" => "Impresora",
        _ => "Otro",
    }
}

fn wifi_response(st: &AppState, mut report: wifi::WifiReport, demo: bool) -> Value {
    let bloat = if demo { Some(wifi::demo_bufferbloat()) } else { stored_bufferbloat(st) };
    report.tips = wifi::tips_for(&report, bloat.as_ref());
    let own = report.networks.iter().find(|b| b.own);

    // Candidatos a saturar: solo por tipo de aparato, nunca por tráfico medido (MiRed no ve el tráfico de cada uno).
    let devices = st.db.list_devices();
    let mut candidates: Vec<Value> = devices
        .iter()
        .filter(|d| d.online && matches!(d.kind.as_str(), "tv" | "consola" | "pc"))
        .map(|d| json!({ "name": d.display_name(), "kind": d.kind, "kind_label": kind_text(&d.kind), "ip": d.ip }))
        .collect();
    candidates.truncate(6);

    let measurements = st.db.list_wifi_measurements(40);
    let report_json = serde_json::to_value(&report).unwrap_or_else(|_| json!({}));
    json!({
        "demo": demo,
        "tested_at": now_ts(),
        "report": report_json,
        "saturation": {
            "stations": own.and_then(|b| b.stations),
            "utilization_pct": own.and_then(|b| b.utilization_pct),
            "candidates": candidates,
            "note": "MiRed no puede leer el tráfico de cada aparato desde este PC: tu router no se lo cuenta. Lo que sí mide es si la red se atasca con carga (abajo). Los aparatos de la lista son candidatos por su tipo, no porque hayan gastado más datos.",
        },
        "measurements": measurements,
        "bufferbloat": bloat,
    })
}

async fn wifi_analysis(State(st): State<Arc<AppState>>) -> Result<Json<Value>, ApiError> {
    if is_demo(&st) {
        return Ok(Json(wifi_response(&st, wifi::demo_report(), true)));
    }
    let report = tokio::task::spawn_blocking(wifi::collect_report)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .map_err(|e| ApiError::new(StatusCode::SERVICE_UNAVAILABLE, e))?;
    Ok(Json(wifi_response(&st, report, false)))
}

async fn wifi_bufferbloat(State(st): State<Arc<AppState>>) -> Result<Json<Value>, ApiError> {
    if is_demo(&st) {
        return Ok(Json(json!({ "bufferbloat": wifi::demo_bufferbloat() })));
    }
    let gateway = get_network(&st, 300).await?.gateway;
    if gateway.is_empty() {
        return Err(ApiError::bad_request("No encontré tu router para medir la latencia. Comprueba la conexión."));
    }
    let bloat = tokio::task::spawn_blocking(move || wifi::bufferbloat_test(&gateway))
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .map_err(|e| ApiError::new(StatusCode::BAD_GATEWAY, format!("La prueba de saturación falló: {e}")))?;
    if let Ok(text) = serde_json::to_string(&bloat) {
        st.db.meta_set("bufferbloat", &text);
    }
    Ok(Json(json!({ "bufferbloat": bloat })))
}

async fn wifi_measure(State(st): State<Arc<AppState>>) -> Result<Json<Value>, ApiError> {
    if is_demo(&st) {
        return Err(ApiError::bad_request("Estás en el modo de demostración (--sembrar-demo): no mido datos reales sobre datos de ejemplo."));
    }
    if st.scanning.load(Ordering::SeqCst) {
        return Err(ApiError::bad_request("Hay un escaneo en marcha. Espera a que termine y vuelve a medir."));
    }
    let gateway = get_network(&st, 300).await?.gateway;
    if gateway.is_empty() {
        return Err(ApiError::bad_request("No encontré tu router para medir la latencia. Comprueba la conexión."));
    }
    let mut m = tokio::task::spawn_blocking(move || wifi::measure_now(&gateway))
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .map_err(|e| ApiError::new(StatusCode::BAD_GATEWAY, format!("No se pudo medir: {e}")))?;
    m.id = st.db.add_wifi_measurement(&m);
    if let Ok(bl) = serde_json::to_string(&Bufferbloat {
        idle_router_ms: m.router_ms,
        loaded_router_ms: m.loaded_router_ms,
        idle_internet_ms: m.internet_ms,
        loaded_internet_ms: m.loaded_internet_ms,
        added_ms: m.added_ms,
        loss_pct: m.loss_pct,
        grade: m.added_ms.map(|a| wifi::bloat_grade(a).0.to_string()).unwrap_or_else(|| "?".into()),
        verdict: m.added_ms.map(|a| wifi::bloat_grade(a).1.to_string()).unwrap_or_default(),
        down_mbps: m.down_mbps,
        at: m.ts,
    }) {
        st.db.meta_set("bufferbloat", &bl);
    }
    emit(&st, json!({ "type": "wifi_measured", "measurement": m }));
    Ok(Json(json!({ "measurement": m })))
}

async fn wifi_measurements(State(st): State<Arc<AppState>>) -> Json<Value> {
    Json(json!({ "measurements": st.db.list_wifi_measurements(40) }))
}

async fn wifi_measurement_delete(State(st): State<Arc<AppState>>, Path(id): Path<i64>) -> Result<Json<Value>, ApiError> {
    if !st.db.delete_wifi_measurement(id) {
        return Err(ApiError::not_found("Medición no encontrada."));
    }
    Ok(Json(json!({ "ok": true })))
}

// ---------- handlers: shutdown (lo usa una versión nueva para cerrar una anterior) ----------

async fn shutdown() -> Json<Value> {
    tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(300)).await;
        std::process::exit(0);
    });
    Json(json!({ "ok": true, "message": "MiRed se está cerrando." }))
}

// ---------- handlers: exports ----------

fn iso(ts: i64) -> String {
    DateTime::from_timestamp(ts, 0).map(|d| d.to_rfc3339()).unwrap_or_default()
}

fn iso_opt(ts: Option<i64>) -> String {
    ts.map(iso).unwrap_or_default()
}

fn trust_label(t: &str) -> &'static str {
    match t {
        "trusted" => "de confianza",
        "suspicious" => "sospechoso",
        _ => "sin reconocer",
    }
}

fn kind_label(k: &str) -> &'static str {
    match k {
        "movil" => "Móvil",
        "pc" => "PC",
        "tv" => "TV",
        "router" => "Router",
        "consola" => "Consola",
        "impresora" => "Impresora",
        _ => "Desconocido",
    }
}

fn csv_escape(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn text_response(body: String, content_type: &str, filename: &str) -> Response {
    (
        [
            (header::CONTENT_TYPE, content_type.to_string()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{filename}\"")),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        body,
    )
        .into_response()
}

async fn export_devices_csv(State(st): State<Arc<AppState>>) -> Response {
    let devices = st.db.list_devices();
    let mut out = String::from("\u{feff}nombre,ip,mac,fabricante,tipo,confianza,estado,invitado_hasta,primera_vez,ultima_vez,hostname,notas\r\n");
    for d in &devices {
        let row = [
            d.display_name(),
            d.ip.clone(),
            d.mac.clone(),
            d.vendor.clone(),
            kind_label(&d.kind).to_string(),
            trust_label(&d.trust).to_string(),
            if d.online { "conectado".to_string() } else { "desconectado".to_string() },
            iso_opt(d.guest_until),
            iso(d.first_seen),
            iso(d.last_seen),
            d.hostname.clone().unwrap_or_default(),
            d.notes.clone().unwrap_or_default(),
        ];
        let line: Vec<String> = row.iter().map(|c| csv_escape(c)).collect();
        out.push_str(&line.join(","));
        out.push_str("\r\n");
    }
    text_response(out, "text/csv; charset=utf-8", "mired-dispositivos.csv")
}

async fn export_devices_json(State(st): State<Arc<AppState>>) -> Response {
    let devices = st.db.list_devices();
    let body = serde_json::to_string_pretty(&json!({ "exported_at": now_ts(), "devices": devices })).unwrap_or_else(|_| "{}".into());
    text_response(body, "application/json; charset=utf-8", "mired-dispositivos.json")
}

async fn export_history_csv(State(st): State<Arc<AppState>>) -> Response {
    let events = st.db.recent_events(5000);
    let devices = st.db.list_devices();
    let mut names: HashMap<String, String> = HashMap::new();
    for d in &devices {
        names.insert(d.mac.clone(), d.display_name());
    }
    let mut out = String::from("\u{feff}fecha,dispositivo,mac,ip,evento,detalle\r\n");
    for e in &events {
        let name = names.get(&e.mac).cloned().unwrap_or_else(|| e.mac.clone());
        let row = [
            iso(e.ts),
            name,
            e.mac.clone(),
            e.ip.clone(),
            e.kind.clone(),
            e.detail.clone(),
        ];
        let line: Vec<String> = row.iter().map(|c| csv_escape(c)).collect();
        out.push_str(&line.join(","));
        out.push_str("\r\n");
    }
    text_response(out, "text/csv; charset=utf-8", "mired-historial.csv")
}

async fn export_history_json(State(st): State<Arc<AppState>>) -> Response {
    let events = st.db.recent_events(5000);
    let body = serde_json::to_string_pretty(&json!({ "exported_at": now_ts(), "events": events })).unwrap_or_else(|_| "{}".into());
    text_response(body, "application/json; charset=utf-8", "mired-historial.json")
}

// ---------- handlers: backup ----------

async fn get_backup(State(st): State<Arc<AppState>>) -> Response {
    let b = backup::export_backup(&st.db, now_ts());
    let body = serde_json::to_string_pretty(&b).unwrap_or_else(|_| "{}".into());
    text_response(body, "application/json; charset=utf-8", "mired-copia.json")
}

async fn post_backup(State(st): State<Arc<AppState>>, Json(b): Json<backup::Backup>) -> Result<Json<Value>, ApiError> {
    let (devices, settings) = backup::restore_backup(&st.db, &b).map_err(ApiError::bad_request)?;
    emit(&st, json!({ "type": "devices_changed" }));
    emit(&st, json!({ "type": "settings_changed" }));
    Ok(Json(json!({ "ok": true, "devices": devices, "settings": settings })))
}

// ---------- handlers: autostart / webhook test ----------

async fn get_autostart(State(_st): State<Arc<AppState>>) -> Json<Value> {
    Json(json!({ "supported": cfg!(windows), "enabled": autostart_enabled() }))
}

#[derive(Deserialize)]
struct AutostartBody {
    enabled: bool,
}

async fn post_autostart(State(st): State<Arc<AppState>>, Json(body): Json<AutostartBody>) -> Result<Json<Value>, ApiError> {
    let root = st.root_dir.clone();
    let enabled = body.enabled;
    tokio::task::spawn_blocking(move || autostart_apply(enabled, &root))
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .map_err(ApiError::bad_request)?;
    Ok(Json(json!({ "supported": cfg!(windows), "enabled": autostart_enabled() })))
}

#[derive(Deserialize, Default)]
struct WebhookTestBody {
    url: Option<String>,
}

async fn webhook_test(State(st): State<Arc<AppState>>, Json(body): Json<WebhookTestBody>) -> Result<Json<Value>, ApiError> {
    let url = body.url.unwrap_or_else(|| st.db.settings().webhook_url);
    if url.trim().is_empty() {
        return Err(ApiError::bad_request("Guarda primero la URL del webhook."));
    }
    if !webhook::is_valid_discord_url(&url) {
        return Err(ApiError::bad_request("La URL no parece un webhook de Discord válido."));
    }
    let res = tokio::task::spawn_blocking(move || {
        webhook::send_discord(&url, "✅ MiRed: prueba de webhook correcta. Tus alertas de red llegarán aquí.")
    })
    .await
    .map_err(|e| ApiError::internal(e.to_string()))?;
    match res {
        Ok(()) => Ok(Json(json!({ "ok": true }))),
        Err(e) => Err(ApiError::new(StatusCode::BAD_GATEWAY, e)),
    }
}

// ---------- SSE ----------

async fn events_stream(State(st): State<Arc<AppState>>) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let rx = st.events.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|res| match res {
        Ok(msg) => Some(Ok(Event::default().data(msg))),
        Err(_) => None,
    });
    Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)).text("ping"))
}

// ---------- router ----------

pub fn router(state: Arc<AppState>) -> Router {
    let api = Router::new()
        .route("/status", get(status))
        .route("/network", get(network_info))
        .route("/onboarding", post(onboarding))
        .route("/settings", patch(patch_settings))
        .route("/scan", post(start_scan))
        .route("/devices", get(list_devices))
        .route("/devices/{id}", patch(patch_device))
        .route("/devices/{id}/portscan", post(port_scan))
        .route("/alerts", get(list_alerts))
        .route("/alerts/read", post(read_alerts))
        .route("/history", get(history))
        .route("/health/network", get(health_network))
        .route("/health/speed", post(health_speed))
        .route("/security", get(security))
        .route("/export/devices.csv", get(export_devices_csv))
        .route("/export/devices.json", get(export_devices_json))
        .route("/export/history.csv", get(export_history_csv))
        .route("/export/history.json", get(export_history_json))
        .route("/backup", get(get_backup).post(post_backup))
        .route("/autostart", get(get_autostart).post(post_autostart))
        .route("/webhook/test", post(webhook_test))
        .route("/wifi", get(wifi_analysis))
        .route("/wifi/bufferbloat", post(wifi_bufferbloat))
        .route("/wifi/measure", post(wifi_measure))
        .route("/wifi/measurements", get(wifi_measurements))
        .route("/wifi/measurements/{id}", delete(wifi_measurement_delete))
        .route("/shutdown", post(shutdown))
        .route("/events", get(events_stream));

    let dist = state.root_dir.join("frontend").join("dist");
    let index = dist.join("index.html");
    Router::new()
        .nest("/api", api)
        .fallback_service(ServeDir::new(dist).not_found_service(ServeFile::new(index)))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_escapes_commas_quotes_and_newlines() {
        assert_eq!(csv_escape("simple"), "simple");
        assert_eq!(csv_escape("Móvil, de Ana"), "\"Móvil, de Ana\"");
        assert_eq!(csv_escape("dice \"hola\""), "\"dice \"\"hola\"\"\"");
        assert_eq!(csv_escape("dos\nlineas"), "\"dos\nlineas\"");
    }

    #[test]
    fn counts_ignore_active_guests_as_unknown() {
        let now = 1_000;
        let mut a = Device::new("AA:BB:CC:DD:EE:01", "192.168.1.10");
        a.online = true;
        let mut b = Device::new("AA:BB:CC:DD:EE:02", "192.168.1.11");
        b.online = true;
        b.guest_until = Some(now + 100);
        let mut c = Device::new("AA:BB:CC:DD:EE:03", "192.168.1.12");
        c.online = true;
        c.trust = "suspicious".into();
        let mut d = Device::new("AA:BB:CC:DD:EE:04", "192.168.1.13");
        d.online = false;
        d.trust = "trusted".into();
        let c = Counts::from(&[a, b, c, d], now);
        assert_eq!(c.total, 4);
        assert_eq!(c.online, 3);
        assert_eq!(c.unknown_online, 1);
        assert_eq!(c.suspicious_online, 1);
        assert_eq!(c.guests, 1);
        assert_eq!(c.trusted, 1);
    }

    #[test]
    fn advice_uses_real_data_without_inventing_vulnerabilities() {
        let now = 1_000;
        let mut unknown = Device::new("AA:BB:CC:DD:EE:01", "192.168.1.10");
        unknown.online = true;
        unknown.custom_name = Some("Cámara".into());
        let mut trusted = Device::new("AA:BB:CC:DD:EE:02", "192.168.1.11");
        trusted.trust = "trusted".into();
        trusted.online = false;
        trusted.first_seen = 10;
        trusted.last_seen = 10;
        let net = NetInfo {
            ssid: Some("DIGIFIBRA-MLO-zCAx".into()),
            security: Some("WPA2-Personal".into()),
            local_ip: "192.168.1.20".into(),
            prefix: 24,
            gateway: "192.168.1.1".into(),
            subnet: "192.168.1.0/24".into(),
            iface: "Wi-Fi".into(),
        };
        let list = build_advice(&[unknown, trusted], now, Some(&net));
        let ids: Vec<&str> = list.iter().filter_map(|a| a["id"].as_str()).collect();
        assert!(ids.contains(&"desconocidos"));
        assert!(ids.contains(&"ssid_defecto"));
        assert!(ids.contains(&"cifrado_ok"));
        assert!(ids.contains(&"desaparecidos"));
        assert!(!ids.contains(&"invitados"));
        let json = serde_json::to_string(&list).unwrap();
        assert!(!json.contains("puerto abierto"));
    }
}
