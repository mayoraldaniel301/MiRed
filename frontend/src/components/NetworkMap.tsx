import type { Device } from '../types';
import { ICON_PATHS } from '../icons';
import { displayName, isGuestActive, kindIcon } from '../format';

interface Slot {
  d: Device;
  x: number;
  y: number;
  r: number;
  cls: string;
}

const short = (s: string, n = 13) => (s.length > n ? `${s.slice(0, n - 1)}…` : s);

export function NetworkMap({ devices, now, onSelect }: { devices: Device[]; now: number; onSelect: (d: Device) => void }) {
  const cx = 280;
  const cy = 204;

  if (devices.length === 0) {
    return (
      <div className="map-empty">
        <p>Cuando escanees tu red, aquí verás el router en el centro y todos los dispositivos a su alrededor.</p>
      </div>
    );
  }

  const router = devices.find((d) => d.kind === 'router' && d.online) ?? devices.find((d) => d.kind === 'router');
  const others = devices.filter((d) => d !== router);
  const online = others.filter((d) => d.online);
  const offline = others.filter((d) => !d.online);

  const clsOf = (d: Device) => {
    if (isGuestActive(d, now)) return 'guest';
    if (d.trust === 'suspicious') return 'suspicious';
    if (d.trust === 'trusted') return 'trusted';
    return 'unknown';
  };

  const inner = online.slice(0, 6);
  const outerOnline = online.slice(6, 9);
  const outerOffline = offline.slice(0, Math.max(0, 8 - outerOnline.length));
  const outer = [...outerOnline, ...outerOffline];

  const slots: Slot[] = [];
  inner.forEach((d, i) => {
    const a = (-90 + (360 / inner.length) * i) * (Math.PI / 180);
    slots.push({ d, x: cx + Math.cos(a) * 122, y: cy + Math.sin(a) * 94, r: 25, cls: clsOf(d) });
  });
  outer.forEach((d, i) => {
    const a = (-58 + (360 / Math.max(outer.length, 1)) * i) * (Math.PI / 180);
    slots.push({
      d,
      x: cx + Math.cos(a) * 206,
      y: cy + Math.sin(a) * 158,
      r: 22,
      cls: d.online ? clsOf(d) : 'off',
    });
  });
  const hidden = others.length - inner.length - outer.length;

  return (
    <div className="map-wrap">
      <p className="map-caption">
        {router ? (
          <>
            En el centro: <strong>{displayName(router)}</strong> · <span className="mono">{router.ip}</span>
          </>
        ) : (
          'No se detectó el router en el último escaneo'
        )}
      </p>
      <svg className="map-svg" viewBox="0 0 560 448" role="group" aria-label="Mapa visual de tu red">
        <defs>
          <linearGradient id="map-router" x1="0" y1="0" x2="1" y2="1">
            <stop offset="0" stopColor="var(--accent)" />
            <stop offset="1" stopColor="var(--accent-2)" />
          </linearGradient>
          <radialGradient id="map-glow" cx="0.5" cy="0.5" r="0.5">
            <stop offset="0" stopColor="var(--accent)" stopOpacity="0.30" />
            <stop offset="1" stopColor="var(--accent)" stopOpacity="0" />
          </radialGradient>
        </defs>

        <circle cx={cx} cy={cy} r={230} fill="url(#map-glow)" />
        <ellipse cx={cx} cy={cy} rx={122} ry={94} className="orbit" />
        <ellipse cx={cx} cy={cy} rx={206} ry={158} className="orbit orbit-outer" />

        {slots.map((s) => (
          <line key={`l-${s.d.id}`} x1={cx} y1={cy} x2={s.x} y2={s.y} className={`link ${s.cls}`} />
        ))}

        <g className="router-node" transform={`translate(${cx},${cy})`}>
          <title>{router ? `${displayName(router)} · ${router.ip}` : 'Router'}</title>
          <circle r={44} className="pulse p1" />
          <circle r={44} className="pulse p2" />
          <circle r={38} className="router-core" />
          <path
            d={ICON_PATHS.wifi}
            transform="translate(-16,-16) scale(1.33)"
            className="router-glyph"
          />
        </g>

        {slots.map((s) => {
          const name = short(displayName(s.d));
          const icon = ICON_PATHS[kindIcon(s.d.kind)];
          return (
            <g
              key={s.d.id}
              className={`node ${s.cls}`}
              transform={`translate(${s.x},${s.y})`}
              role="button"
              tabIndex={0}
              aria-label={`${displayName(s.d)}, ${s.d.online ? 'en línea' : 'desconectado'}`}
              onClick={() => onSelect(s.d)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' || e.key === ' ') {
                  e.preventDefault();
                  onSelect(s.d);
                }
              }}
            >
              <title>{`${displayName(s.d)} · ${s.d.ip}`}</title>
              <circle r={s.r + 7} className="halo" />
              <circle r={s.r} className="core" />
              <path d={icon} transform={`translate(-11.5,-11.5) scale(0.96)`} className="glyph" />
              <circle cx={s.r * 0.72} cy={-s.r * 0.72} r={5} className="dot" />
              <text y={s.r + 18} textAnchor="middle" className="node-label">
                {name}
              </text>
            </g>
          );
        })}

        {hidden > 0 && (
          <text x={16} y={436} className="node-sub">
            +{hidden} dispositivo{hidden === 1 ? '' : 's'} más en la lista
          </text>
        )}
      </svg>
      <ul className="map-legend" aria-label="Leyenda del mapa">
        <li><i className="lg trusted" /> De confianza</li>
        <li><i className="lg unknown" /> Sin reconocer</li>
        <li><i className="lg suspicious" /> Sospechoso</li>
        <li><i className="lg guest" /> Invitado</li>
        <li><i className="lg off" /> Desconectado</li>
      </ul>
    </div>
  );
}
