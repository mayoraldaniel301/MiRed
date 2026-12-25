import type { Bucket } from '../types';

export function BarChart({ buckets, gradientId, suffix = '' }: { buckets: Bucket[]; gradientId: string; suffix?: string }) {
  const W = 720;
  const H = 220;
  const padL = 34;
  const padR = 10;
  const padT = 16;
  const padB = 30;
  const values = buckets.map((b) => b.value ?? 0);
  const max = Math.max(1, ...values);
  const niceMax = Math.max(1, Math.ceil(max));
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;
  const step = plotW / Math.max(1, buckets.length);
  const barW = Math.min(34, step * 0.56);
  const labelEvery = buckets.length > 16 ? 3 : 2;
  const ticks = [0, 0.5, 1];

  return (
    <svg className="chart" viewBox={`0 0 ${W} ${H}`} role="img" aria-label="Gráfica de dispositivos conectados">
      <defs>
        <linearGradient id={gradientId} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="var(--accent)" stopOpacity="0.95" />
          <stop offset="1" stopColor="var(--accent-2)" stopOpacity="0.45" />
        </linearGradient>
      </defs>
      {ticks.map((t) => {
        const y = padT + plotH * (1 - t);
        return (
          <g key={t}>
            <line x1={padL} x2={W - padR} y1={y} y2={y} className="chart-grid" />
            <text x={padL - 8} y={y + 4} textAnchor="end" className="chart-axis">
              {Math.round(niceMax * t)}
            </text>
          </g>
        );
      })}
      {buckets.map((b, i) => {
        const x = padL + step * i + (step - barW) / 2;
        const v = b.value;
        const h = v == null ? 0 : Math.max(3, (v / niceMax) * plotH);
        const y = padT + plotH - h;
        const showLabel = (buckets.length - 1 - i) % labelEvery === 0;
        return (
          <g key={`${b.start}-${i}`} className="chart-col">
            <title>{`${b.label}: ${v == null ? 'sin datos' : `${v}${suffix}`}`}</title>
            {v == null ? (
              <rect x={x} y={padT + plotH - 3} width={barW} height={3} rx={1.5} className="chart-empty" />
            ) : (
              <rect x={x} y={y} width={barW} height={h} rx={Math.min(6, barW / 2)} fill={`url(#${gradientId})`} />
            )}
            {showLabel && (
              <text x={x + barW / 2} y={H - 10} textAnchor="middle" className="chart-axis">
                {b.label}
              </text>
            )}
          </g>
        );
      })}
      <line x1={padL} x2={W - padR} y1={padT + plotH} y2={padT + plotH} className="chart-base" />
    </svg>
  );
}
