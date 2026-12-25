import type { Alert, Counts, Device, HealthData, Progress, Status, Tab } from '../types';
import { Icon, type IconName } from '../icons';
import { msText, pctText, timeAgo } from '../format';
import { ScoreRing } from './ScoreRing';
import { NetworkMap } from './NetworkMap';
import { AlertRow } from './AlertRow';
import { EmptyState } from './Tags';

function phaseLabel(phase: string): string {
  switch (phase) {
    case 'detectando':
      return 'Detectando tu red';
    case 'ping':
      return 'Buscando dispositivos';
    case 'identificando':
      return 'Identificando dispositivos';
    default:
      return 'Trabajando';
  }
}

function ScanProgress({ progress }: { progress: Progress | null }) {
  const pct = progress?.percent ?? 4;
  return (
    <section className="scan-card glass" role="status" aria-live="polite">
      <div className="scan-head">
        <span className="spinner" aria-hidden="true" />
        <div className="scan-text">
          <strong>{progress?.message ?? 'Preparando el escaneo…'}</strong>
          <span className="sub">
            {phaseLabel(progress?.phase ?? 'detectando')}
            {progress && progress.total > 0 ? ` · ${progress.done} de ${progress.total}` : ''}
          </span>
        </div>
        <span className="scan-pct">{progress ? `${pct}%` : ''}</span>
      </div>
      <div className="progress" aria-hidden="true">
        <span style={{ width: `${pct}%` }} />
      </div>
    </section>
  );
}

function StatTile({
  icon,
  label,
  value,
  tone,
  hint,
}: {
  icon: IconName;
  label: string;
  value: number;
  tone: 'good' | 'warn' | 'bad' | 'accent' | 'neutral';
  hint?: string;
}) {
  return (
    <div className={`stat-tile glass tone-${tone}`}>
      <span className="stat-ico">
        <Icon name={icon} size={19} />
      </span>
      <div>
        <span className="stat-label">{label}</span>
        <strong className="stat-value">{value}</strong>
        {hint && <span className="stat-hint">{hint}</span>}
      </div>
    </div>
  );
}

export function HomeView({
  status,
  devices,
  counts,
  alerts,
  health,
  healthLoading,
  scanning,
  progress,
  onSelect,
  onOpenAlerts,
  onGoTab,
}: {
  status: Status;
  devices: Device[];
  counts: Counts | null;
  alerts: Alert[];
  health: HealthData | null;
  healthLoading: boolean;
  scanning: boolean;
  progress: Progress | null;
  onSelect: (d: Device) => void;
  onOpenAlerts: () => void;
  onGoTab: (t: Tab) => void;
}) {
  const now = status.now;
  const net = status.network;
  const lastScan = status.last_scan?.finished_at ?? status.last_scan?.started_at ?? null;
  const recentAlerts = alerts.slice(0, 3);

  return (
    <div className="view home">
      <section className="hero-row">
        <p className="eyebrow">Tu red, en local</p>
        <h1>
          Hola, {status.settings.user_name || 'vecino'} <span className="wave" aria-hidden="true">👋</span>
        </h1>
        <p className="lede">
          {net ? (
            <>
              Estás en <strong>{net.ssid ?? 'una red por cable'}</strong> · <span className="mono">{net.subnet}</span> · router{' '}
              <span className="mono">{net.gateway}</span>
            </>
          ) : (
            'Pulsa «Escanear ahora» para descubrir tu red.'
          )}
          {lastScan ? <> · Último escaneo {timeAgo(lastScan, now)}</> : null}
        </p>
      </section>

      {scanning && <ScanProgress progress={progress} />}

      <section className="home-grid">
        <article className="card glass score-card">
          <div className="card-head">
            <div>
              <h2>Salud de tu red</h2>
              <p className="sub">Calculada con datos reales de ahora mismo</p>
            </div>
            <button className="btn btn-ghost btn-sm" onClick={() => onGoTab('salud')}>
              Ver detalle <Icon name="chevron" size={14} />
            </button>
          </div>
          <div className="score-body">
            <ScoreRing score={health?.score ?? null} />
            <div className="score-text">
              {healthLoading && !health && <p className="muted">Midiendo latencias y revisando tu red…</p>}
              {health && (
                <>
                  <p className="score-summary">{health.summary}</p>
                  <ul className="mini-metrics">
                    <li>
                      <span>Router</span>
                      <strong>{msText(health.router_ms)}</strong>
                    </li>
                    <li>
                      <span>Internet</span>
                      <strong>{msText(health.internet_ms)}</strong>
                    </li>
                    <li>
                      <span>Pérdida</span>
                      <strong>{pctText(health.loss_pct)}</strong>
                    </li>
                  </ul>
                </>
              )}
              {!health && !healthLoading && <p className="muted">No se pudo medir la salud ahora mismo.</p>}
            </div>
          </div>
        </article>

        <div className="stat-grid">
          <StatTile icon="wifi" label="En línea" value={counts?.online ?? 0} tone="good" hint="ahora mismo" />
          <StatTile icon="shield" label="De confianza" value={counts?.trusted ?? 0} tone="accent" hint="reconocidos" />
          <StatTile
            icon="eye"
            label="Sin reconocer"
            value={counts?.unknown_online ?? 0}
            tone={(counts?.unknown_online ?? 0) > 0 ? 'warn' : 'neutral'}
            hint="conectados ahora"
          />
          <StatTile
            icon="alert"
            label="Sospechosos"
            value={counts?.suspicious_online ?? 0}
            tone={(counts?.suspicious_online ?? 0) > 0 ? 'bad' : 'neutral'}
            hint="conectados ahora"
          />
        </div>
      </section>

      <section className="card glass map-card">
        <div className="card-head">
          <div>
            <h2>Mapa de tu red</h2>
            <p className="sub">Toca un dispositivo para verlo y reconocerlo</p>
          </div>
          <button className="btn btn-ghost btn-sm" onClick={() => onGoTab('dispositivos')}>
            Ver lista <Icon name="chevron" size={14} />
          </button>
        </div>
        <NetworkMap devices={devices} now={now} onSelect={onSelect} />
      </section>

      <section className="card glass alerts-mini">
        <div className="card-head">
          <div>
            <h2>Últimas alertas</h2>
            <p className="sub">Dispositivos nuevos, sospechosos y desapariciones</p>
          </div>
          <button className="btn btn-ghost btn-sm" onClick={onOpenAlerts}>
            Ver todas
            {status.unread_alerts > 0 && <span className="badge">{status.unread_alerts}</span>}
          </button>
        </div>
        {recentAlerts.length === 0 ? (
          <EmptyState
            icon="bell"
            title="Sin alertas por ahora"
            text="Cuando aparezca un dispositivo nuevo o pase algo raro, lo verás aquí y te avisaré en el PC."
          />
        ) : (
          <ul className="alert-list">
            {recentAlerts.map((a) => (
              <AlertRow key={a.id} alert={a} now={now} />
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}
