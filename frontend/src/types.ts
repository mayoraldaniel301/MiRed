export type Tab = 'inicio' | 'dispositivos' | 'historial' | 'salud' | 'ajustes';
export type Kind = 'movil' | 'pc' | 'tv' | 'router' | 'consola' | 'impresora' | 'desconocido';
export type Trust = 'unknown' | 'trusted' | 'suspicious';

export interface PortResult {
  port: number;
  open: boolean;
  service: string;
}

export interface Device {
  id: number;
  mac: string;
  ip: string;
  hostname: string | null;
  vendor: string;
  kind: Kind;
  type_locked: boolean;
  custom_name: string | null;
  trust: Trust;
  first_seen: number;
  last_seen: number;
  online: boolean;
  is_local: boolean;
  guest_until: number | null;
  notes: string | null;
  ports: PortResult[] | null;
  ports_at: number | null;
}

export interface Alert {
  id: number;
  kind: string;
  title: string;
  body: string;
  mac: string | null;
  ts: number;
  read: boolean;
}

export interface HistoryEvent {
  id: number;
  mac: string;
  ip: string;
  kind: string;
  detail: string;
  ts: number;
}

export interface Bucket {
  label: string;
  start: number;
  value: number | null;
}

export interface Settings {
  user_name: string;
  webhook_url: string;
  daily_summary: boolean;
  summary_hour: number;
  offline_hours: number;
  accent: string;
  network_name: string;
}

export interface Counts {
  total: number;
  online: number;
  unknown_online: number;
  suspicious_online: number;
  trusted: number;
  guests: number;
}

export interface NetworkInfo {
  ssid: string | null;
  security: string | null;
  local_ip: string;
  prefix: number;
  gateway: string;
  subnet: string;
  iface: string;
}

export interface ScanRecord {
  started_at: number;
  finished_at: number | null;
  found: number;
  online: number;
  new_count: number;
}

export interface Status {
  version: string;
  onboarded: boolean;
  settings: Settings;
  scanning: boolean;
  network: NetworkInfo | null;
  last_scan: ScanRecord | null;
  counts: Counts;
  unread_alerts: number;
  autostart: { supported: boolean; enabled: boolean };
  now: number;
}

export interface ScorePart {
  key: string;
  label: string;
  points: number;
  max: number;
  detail: string;
}

export interface SpeedResult {
  down_mbps: number;
  up_mbps: number;
  at: number;
}

export interface HealthData {
  score: number;
  summary: string;
  parts: ScorePart[];
  router_ms: number | null;
  internet_ms: number | null;
  loss_pct: number | null;
  dns: string[];
  public_ip: string | null;
  speed: SpeedResult | null;
  ssid: string | null;
  security: string | null;
  gateway: string;
  tested_at: number;
}

export interface Advice {
  id: string;
  level: 'alta' | 'media' | 'baja' | 'info';
  title: string;
  detail: string;
}

export interface HistoryData {
  events: HistoryEvent[];
  hourly: Bucket[];
  daily: Bucket[];
  names: Record<string, string>;
  now: number;
}

export interface Progress {
  phase: string;
  done: number;
  total: number;
  percent: number;
  message: string;
}

export interface ToastItem {
  id: number;
  tone: 'info' | 'alert' | 'error' | 'ok';
  title: string;
  body: string;
}
