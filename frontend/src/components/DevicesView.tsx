import { useMemo, useState } from 'react';
import type { Counts, Device, Kind } from '../types';
import { Icon } from '../icons';
import {
  KIND_LABELS,
  KINDS,
  displayName,
  isGuestActive,
  kindIcon,
  timeAgo,
} from '../format';
import { DeviceAvatar, EmptyState, StatusPill, TrustBadge } from './Tags';

type FilterId = 'all' | 'online' | 'trusted' | 'unknown' | 'suspicious' | 'guest' | 'offline';
type SortId = 'status' | 'last' | 'kind' | 'name';
type ViewId = 'cards' | 'list';

const FILTERS: { id: FilterId; label: string }[] = [
  { id: 'all', label: 'Todos' },
  { id: 'online', label: 'En línea' },
  { id: 'trusted', label: 'De confianza' },
  { id: 'unknown', label: 'Sin reconocer' },
  { id: 'suspicious', label: 'Sospechosos' },
  { id: 'guest', label: 'Invitados' },
  { id: 'offline', label: 'Desconectados' },
];

function matchesFilter(d: Device, f: FilterId, now: number): boolean {
  const guest = isGuestActive(d, now);
  switch (f) {
    case 'all':
      return true;
    case 'online':
      return d.online;
    case 'trusted':
      return d.trust === 'trusted';
    case 'unknown':
      return d.trust === 'unknown' && !guest;
    case 'suspicious':
      return d.trust === 'suspicious';
    case 'guest':
      return guest;
    case 'offline':
      return !d.online;
  }
}

function trustRank(d: Device, now: number): number {
  if (d.trust === 'suspicious') return 0;
  if (d.trust === 'unknown' && !isGuestActive(d, now)) return 1;
  if (isGuestActive(d, now)) return 2;
  return 3;
}

function DeviceCard({ d, now, onSelect }: { d: Device; now: number; onSelect: (d: Device) => void }) {
  return (
    <button className={`device-card glass ${d.online ? '' : 'is-off'} trust-${d.trust}`} onClick={() => onSelect(d)}>
      <div className="dc-top">
        <DeviceAvatar d={d} />
        <StatusPill online={d.online} />
      </div>
      <div className="dc-name">{displayName(d)}</div>
      <div className="dc-sub">{d.vendor && d.vendor !== 'Desconocido' ? d.vendor : KIND_LABELS[d.kind]}</div>
      <div className="dc-meta">
        <span className="mono">{d.ip || 'sin IP'}</span>
        <span className="dc-kind"><Icon name={kindIcon(d.kind)} size={13} /> {KIND_LABELS[d.kind]}</span>
      </div>
      <div className="dc-foot">
        <TrustBadge d={d} now={now} />
        <span className="dc-time">{timeAgo(d.last_seen, now)}</span>
      </div>
    </button>
  );
}

function DeviceRow({ d, now, onSelect }: { d: Device; now: number; onSelect: (d: Device) => void }) {
  return (
    <button className={`device-row ${d.online ? '' : 'is-off'}`} onClick={() => onSelect(d)}>
      <DeviceAvatar d={d} size="sm" />
      <span className="dr-main">
        <strong>{displayName(d)}</strong>
        <span className="dr-sub">{d.vendor && d.vendor !== 'Desconocido' ? d.vendor : 'Fabricante desconocido'}</span>
      </span>
      <span className="dr-col mono">{d.ip || '—'}</span>
      <span className="dr-col dr-kind"><Icon name={kindIcon(d.kind)} size={14} /> {KIND_LABELS[d.kind]}</span>
      <span className="dr-col"><TrustBadge d={d} now={now} /></span>
      <span className="dr-col"><StatusPill online={d.online} /></span>
      <span className="dr-col dr-time">{timeAgo(d.last_seen, now)}</span>
    </button>
  );
}

export function DevicesView({
  devices,
  counts,
  now,
  scanning,
  onSelect,
  onScan,
}: {
  devices: Device[];
  counts: Counts | null;
  now: number;
  scanning: boolean;
  onSelect: (d: Device) => void;
  onScan: () => void;
}) {
  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState<FilterId>('all');
  const [kind, setKind] = useState<Kind | 'all'>('all');
  const [sort, setSort] = useState<SortId>('status');
  const [view, setView] = useState<ViewId>(() => (localStorage.getItem('mired-view') === 'list' ? 'list' : 'cards'));

  const setViewPersist = (v: ViewId) => {
    setView(v);
    localStorage.setItem('mired-view', v);
  };

  const countFor = (f: FilterId) => devices.filter((d) => matchesFilter(d, f, now)).length;

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    const list = devices.filter((d) => {
      if (!matchesFilter(d, filter, now)) return false;
      if (kind !== 'all' && d.kind !== kind) return false;
      if (!q) return true;
      const haystack = [displayName(d), d.hostname ?? '', d.custom_name ?? '', d.ip, d.mac, d.vendor, KIND_LABELS[d.kind]]
        .join(' ')
        .toLowerCase();
      return haystack.includes(q);
    });
    const sorted = [...list];
    sorted.sort((a, b) => {
      switch (sort) {
        case 'last':
          return b.last_seen - a.last_seen;
        case 'kind': {
          const k = KIND_LABELS[a.kind].localeCompare(KIND_LABELS[b.kind], 'es');
          return k !== 0 ? k : displayName(a).localeCompare(displayName(b), 'es');
        }
        case 'name':
          return displayName(a).localeCompare(displayName(b), 'es');
        default: {
          if (a.online !== b.online) return a.online ? -1 : 1;
          const r = trustRank(a, now) - trustRank(b, now);
          return r !== 0 ? r : b.last_seen - a.last_seen;
        }
      }
    });
    return sorted;
  }, [devices, query, filter, kind, sort, now]);

  const hasActiveFilters = query.trim() !== '' || filter !== 'all' || kind !== 'all';
  const clearFilters = () => {
    setQuery('');
    setFilter('all');
    setKind('all');
  };

  return (
    <div className="view">
      <div className="view-head">
        <div>
          <h1>Dispositivos</h1>
          <p className="lede">
            {devices.length} dispositivos guardados · {counts?.online ?? 0} en línea ahora · {counts?.guests ?? 0} invitados
          </p>
        </div>
        <button className="btn btn-primary" onClick={onScan} disabled={scanning}>
          <Icon name="scan" size={18} className={scanning ? 'spin' : ''} />
          {scanning ? 'Escaneando…' : 'Escanear ahora'}
        </button>
      </div>

      <div className="toolbar card glass">
        <div className="search">
          <Icon name="search" size={18} />
          <input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Buscar por nombre, IP, MAC o fabricante…"
            aria-label="Buscar dispositivos"
          />
          {query && (
            <button className="icon-btn" onClick={() => setQuery('')} aria-label="Limpiar búsqueda">
              <Icon name="close" size={16} />
            </button>
          )}
        </div>
        <div className="toolbar-row">
          <div className="chips" role="group" aria-label="Filtrar por estado">
            {FILTERS.map((f) => (
              <button key={f.id} className={`chip ${filter === f.id ? 'on' : ''}`} onClick={() => setFilter(f.id)}>
                {f.label}
                <span className="chip-n">{countFor(f.id)}</span>
              </button>
            ))}
          </div>
          <div className="toolbar-right">
            <select className="select" value={kind} onChange={(e) => setKind(e.target.value as Kind | 'all')} aria-label="Filtrar por tipo">
              <option value="all">Todos los tipos</option>
              {KINDS.map((k) => (
                <option key={k} value={k}>
                  {KIND_LABELS[k]}
                </option>
              ))}
            </select>
            <select className="select" value={sort} onChange={(e) => setSort(e.target.value as SortId)} aria-label="Ordenar">
              <option value="status">Estado</option>
              <option value="last">Última vez visto</option>
              <option value="kind">Tipo</option>
              <option value="name">Nombre</option>
            </select>
            <div className="seg" role="group" aria-label="Vista">
              <button className={view === 'cards' ? 'on' : ''} onClick={() => setViewPersist('cards')} aria-label="Vista tarjetas" title="Tarjetas">
                <Icon name="grid" size={17} />
              </button>
              <button className={view === 'list' ? 'on' : ''} onClick={() => setViewPersist('list')} aria-label="Vista lista" title="Lista">
                <Icon name="list" size={17} />
              </button>
            </div>
          </div>
        </div>
      </div>

      {filtered.length === 0 ? (
        <div className="card glass">
          {devices.length === 0 ? (
            <EmptyState
              icon="devices"
              title="Todavía no hay dispositivos"
              text="Pulsa «Escanear ahora» y en unos segundos verás todo lo que está conectado a tu Wi-Fi."
              action={
                <button className="btn btn-primary" onClick={onScan} disabled={scanning}>
                  <Icon name="scan" size={18} /> Escanear mi red
                </button>
              }
            />
          ) : (
            <EmptyState
              icon="search"
              title="Ningún dispositivo coincide"
              text="Prueba con otro filtro, otro tipo o borra la búsqueda."
              action={
                hasActiveFilters ? (
                  <button className="btn btn-ghost" onClick={clearFilters}>
                    Limpiar filtros
                  </button>
                ) : undefined
              }
            />
          )}
        </div>
      ) : view === 'cards' ? (
        <div className="device-grid">
          {filtered.map((d) => (
            <DeviceCard key={d.id} d={d} now={now} onSelect={onSelect} />
          ))}
        </div>
      ) : (
        <div className="card glass device-list">
          {filtered.map((d) => (
            <DeviceRow key={d.id} d={d} now={now} onSelect={onSelect} />
          ))}
        </div>
      )}
    </div>
  );
}
