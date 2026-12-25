import type { Device, Kind, Trust } from './types';
import type { IconName } from './icons';

export const KINDS: Kind[] = ['movil', 'pc', 'tv', 'router', 'consola', 'impresora', 'desconocido'];

export const KIND_LABELS: Record<Kind, string> = {
  movil: 'Móvil',
  pc: 'PC',
  tv: 'TV',
  router: 'Router',
  consola: 'Consola',
  impresora: 'Impresora',
  desconocido: 'Desconocido',
};

export const KIND_ICONS: Record<Kind, IconName> = {
  movil: 'phone',
  pc: 'laptop',
  tv: 'tv',
  router: 'router',
  consola: 'gamepad',
  impresora: 'printer',
  desconocido: 'unknown',
};

export const TRUST_LABELS: Record<Trust, string> = {
  unknown: 'Sin reconocer',
  trusted: 'De confianza',
  suspicious: 'Sospechoso',
};

export function kindIcon(kind: Kind): IconName {
  return KIND_ICONS[kind] ?? 'unknown';
}

export function shortMac(mac: string): string {
  const parts = mac.split(':');
  return parts.length === 6 ? parts[4] + parts[5] : mac;
}

/** Mismo criterio que el backend para el nombre visible. */
export function displayName(d: Device): string {
  const custom = d.custom_name?.trim();
  if (custom) return custom;
  const host = d.hostname?.trim();
  if (host) return host;
  if (d.is_local) return 'Este PC';
  if (d.vendor.trim() && d.vendor !== 'Desconocido') return `${d.vendor} (${shortMac(d.mac)})`;
  if (d.ip) return `Dispositivo ${d.ip}`;
  return `Dispositivo ${shortMac(d.mac)}`;
}

export function isGuestActive(d: Device, now: number): boolean {
  return d.guest_until != null && d.guest_until > now;
}

export function timeAgo(ts: number, now: number): string {
  const s = Math.max(0, now - ts);
  if (s < 45) return 'ahora mismo';
  if (s < 3600) return `hace ${Math.max(1, Math.round(s / 60))} min`;
  if (s < 86400) return `hace ${Math.max(1, Math.round(s / 3600))} h`;
  const days = Math.max(1, Math.round(s / 86400));
  return days === 1 ? 'hace 1 día' : `hace ${days} días`;
}

export function formatDateTime(ts: number | null | undefined): string {
  if (!ts) return '—';
  return new Date(ts * 1000).toLocaleString('es-ES', { day: '2-digit', month: 'short', hour: '2-digit', minute: '2-digit' });
}

export function formatFull(ts: number | null | undefined): string {
  if (!ts) return '—';
  return new Date(ts * 1000).toLocaleString('es-ES', {
    day: '2-digit',
    month: 'short',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

export function remaining(until: number, now: number): string {
  const s = until - now;
  if (s <= 0) return 'caducado';
  if (s < 3600) return `${Math.max(1, Math.round(s / 60))} min`;
  const h = s / 3600;
  return h >= 10 ? `${Math.round(h)} h` : `${h.toFixed(1)} h`;
}

export function msText(v: number | null | undefined): string {
  return v == null ? '—' : `${v} ms`;
}

export function pctText(v: number | null | undefined): string {
  return v == null ? '—' : `${v} %`;
}

export function eventText(kind: string): string {
  switch (kind) {
    case 'online':
      return 'Se conectó';
    case 'offline':
      return 'Se desconectó';
    case 'new':
      return 'Primera vez visto';
    default:
      return kind;
  }
}
