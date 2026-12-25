import { useCallback, useEffect, useState } from 'react';
import type { HistoryData, HistoryEvent } from '../types';
import { api, errorMessage } from '../api';
import { Icon, type IconName } from '../icons';
import { eventText, formatDateTime, timeAgo } from '../format';
import { BarChart } from './Charts';
import { EmptyState } from './Tags';

function eventMeta(kind: string): { icon: IconName; tone: string } {
  switch (kind) {
    case 'online':
      return { icon: 'wifi', tone: 'good' };
    case 'offline':
      return { icon: 'close', tone: 'off' };
    case 'new':
      return { icon: 'bolt', tone: 'accent' };
    default:
      return { icon: 'info', tone: 'accent' };
  }
}

function TimelineRow({ e, name, now }: { e: HistoryEvent; name: string; now: number }) {
  const meta = eventMeta(e.kind);
  return (
    <li className="tl-row">
      <span className={`tl-dot tone-${meta.tone}`}>
        <Icon name={meta.icon} size={14} />
      </span>
      <div className="tl-text">
        <strong>{name}</strong>
        <span>
          {eventText(e.kind)}
          {e.kind !== 'new' ? ` · ${e.ip}` : ''}
        </span>
      </div>
      <span className="tl-time" title={formatDateTime(e.ts)}>
        {timeAgo(e.ts, now)}
      </span>
    </li>
  );
}

export function HistoryView({ now }: { now: number }) {
  const [data, setData] = useState<HistoryData | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(() => {
    setError(null);
    api
      .get<HistoryData>('/api/history?days=14')
      .then(setData)
      .catch((e) => setError(errorMessage(e)));
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  return (
    <div className="view">
      <div className="view-head">
        <div>
          <h1>Historial</h1>
          <p className="lede">Quién se conecta, cuándo y cuántos dispositivos hay en cada momento.</p>
        </div>
      </div>

      <section className="card glass exports-card">
        <div>
          <h2>Exportar datos</h2>
          <p className="sub">Archivos reales, listos para abrir en Excel o en otra herramienta.</p>
        </div>
        <div className="btn-row">
          <a className="btn btn-ghost btn-sm" href="/api/export/devices.csv" download>
            <Icon name="download" size={15} /> Dispositivos CSV
          </a>
          <a className="btn btn-ghost btn-sm" href="/api/export/devices.json" download>
            <Icon name="download" size={15} /> Dispositivos JSON
          </a>
          <a className="btn btn-ghost btn-sm" href="/api/export/history.csv" download>
            <Icon name="download" size={15} /> Historial CSV
          </a>
          <a className="btn btn-ghost btn-sm" href="/api/export/history.json" download>
            <Icon name="download" size={15} /> Historial JSON
          </a>
        </div>
      </section>

      {error && (
        <div className="card glass">
          <div className="inline-error" role="alert">{error}</div>
          <div className="btn-row">
            <button className="btn btn-ghost btn-sm" onClick={load}>Reintentar</button>
          </div>
        </div>
      )}

      {!data && !error && (
        <div className="card glass">
          <p className="muted pad"><span className="spinner sm" /> Cargando historial…</p>
        </div>
      )}

      {data && (
        <>
          <section className="charts-grid">
            <article className="card glass chart-card">
              <div className="card-head">
                <div>
                  <h2>Dispositivos por hora</h2>
                  <p className="sub">Media de conectados en las últimas 24 h</p>
                </div>
              </div>
              <BarChart buckets={data.hourly} gradientId="grad-hour" />
            </article>
            <article className="card glass chart-card">
              <div className="card-head">
                <div>
                  <h2>Dispositivos por día</h2>
                  <p className="sub">Media de conectados en los últimos 14 días</p>
                </div>
              </div>
              <BarChart buckets={data.daily} gradientId="grad-day" />
            </article>
          </section>

          <section className="card glass">
            <div className="card-head">
              <div>
                <h2>Línea de tiempo</h2>
                <p className="sub">Conexiones, desconexiones y primeras apariciones</p>
              </div>
            </div>
            {data.events.length === 0 ? (
              <EmptyState
                icon="devices"
                title="Sin eventos todavía"
                text="Haz tu primer escaneo y aquí verás cada conexión y desconexión que detecte MiRed."
              />
            ) : (
              <ul className="timeline">
                {data.events.map((e) => (
                  <TimelineRow key={e.id} e={e} name={data.names[e.mac] ?? e.mac} now={now} />
                ))}
              </ul>
            )}
          </section>
        </>
      )}
    </div>
  );
}
