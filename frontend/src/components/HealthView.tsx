import { useCallback, useEffect, useState } from 'react';
import type { Advice, HealthData } from '../types';
import { api, errorMessage } from '../api';
import { Icon, type IconName } from '../icons';
import { formatDateTime, msText, pctText } from '../format';
import { ScoreRing } from './ScoreRing';

const LEVEL_META: Record<Advice['level'], { label: string; tone: string; icon: IconName }> = {
  alta: { label: 'Importante', tone: 'bad', icon: 'alert' },
  media: { label: 'Recomendado', tone: 'warn', icon: 'shield' },
  baja: { label: 'Sugerencia', tone: 'accent', icon: 'info' },
  info: { label: 'Información', tone: 'good', icon: 'check' },
};

function partTone(ratio: number): string {
  if (ratio >= 0.8) return 'good';
  if (ratio >= 0.5) return 'mid';
  return 'bad';
}

export function HealthView({ health, loading, onRefresh }: { health: HealthData | null; loading: boolean; onRefresh: () => void }) {
  const [advice, setAdvice] = useState<Advice[] | null>(null);
  const [adviceErr, setAdviceErr] = useState<string | null>(null);
  const [speedBusy, setSpeedBusy] = useState(false);
  const [speedErr, setSpeedErr] = useState<string | null>(null);

  const loadAdvice = useCallback(() => {
    api
      .get<{ advice: Advice[] }>('/api/security')
      .then((r) => {
        setAdvice(r.advice);
        setAdviceErr(null);
      })
      .catch((e) => setAdviceErr(errorMessage(e)));
  }, []);

  useEffect(() => {
    loadAdvice();
  }, [loadAdvice]);

  const runSpeed = async () => {
    setSpeedBusy(true);
    setSpeedErr(null);
    try {
      await api.post('/api/health/speed');
      onRefresh();
      loadAdvice();
    } catch (e) {
      setSpeedErr(errorMessage(e));
    } finally {
      setSpeedBusy(false);
    }
  };

  const speed = health?.speed ?? null;
  const dns = health?.dns ?? [];

  return (
    <div className="view">
      <div className="view-head">
        <div>
          <h1>Salud de tu red</h1>
          <p className="lede">Medido ahora mismo desde este PC. La puntuación se explica sola, sin trucos.</p>
        </div>
        <button className="btn btn-ghost" onClick={onRefresh} disabled={loading}>
          {loading ? <><span className="spinner sm" /> Midiendo…</> : <><Icon name="restore" size={17} /> Volver a medir</>}
        </button>
      </div>

      {loading && !health && (
        <div className="card glass">
          <p className="muted pad"><span className="spinner sm" /> Midiendo latencias, DNS e IP pública…</p>
        </div>
      )}

      {health && (
        <>
          <section className="health-top">
            <article className="card glass health-score-card">
              <ScoreRing score={health.score} size={170} stroke={13} />
              <div className="health-score-text">
                <h2>Tu red hoy</h2>
                <p className="score-summary">{health.summary}</p>
                <p className="hint">Medido {formatDateTime(health.tested_at)}</p>
              </div>
            </article>

            <div className="metrics-grid">
              <div className="metric glass">
                <span className="m-label"><Icon name="router" size={14} /> Latencia al router</span>
                <strong className="m-value">{msText(health.router_ms)}</strong>
                <span className="m-sub">ping a {health.gateway || 'tu router'}</span>
              </div>
              <div className="metric glass">
                <span className="m-label"><Icon name="globe" size={14} /> Latencia a internet</span>
                <strong className="m-value">{msText(health.internet_ms)}</strong>
                <span className="m-sub">ping a 1.1.1.1</span>
              </div>
              <div className="metric glass">
                <span className="m-label"><Icon name="health" size={14} /> Pérdida de paquetes</span>
                <strong className="m-value">{pctText(health.loss_pct)}</strong>
                <span className="m-sub">4 pings a internet</span>
              </div>
              <div className="metric glass">
                <span className="m-label"><Icon name="bolt" size={14} /> Velocidad</span>
                <strong className="m-value m-small">{speed ? `${speed.down_mbps} ↓ / ${speed.up_mbps} ↑ Mbps` : 'Sin medir'}</strong>
                <span className="m-sub">{speed ? `Test del ${formatDateTime(speed.at)}` : 'Usa el test de abajo'}</span>
              </div>
              <div className="metric glass">
                <span className="m-label"><Icon name="wifi" size={14} /> Tu Wi-Fi</span>
                <strong className="m-value m-small">{health.ssid ?? 'Sin nombre / cable'}</strong>
                <span className="m-sub">{health.security ?? 'Cifrado no detectado'}</span>
              </div>
              <div className="metric glass">
                <span className="m-label"><Icon name="lock" size={14} /> DNS que usas</span>
                <strong className="m-value m-small">{dns.length ? dns.join(', ') : 'No detectado'}</strong>
                <span className="m-sub">los que tiene configurados Windows</span>
              </div>
              <div className="metric glass">
                <span className="m-label"><Icon name="globe" size={14} /> IP pública</span>
                <strong className="m-value m-small">{health.public_ip ?? 'No disponible'}</strong>
                <span className="m-sub">consultada a ipify.org</span>
              </div>
              <div className="metric glass">
                <span className="m-label"><Icon name="clock" size={14} /> Última medición</span>
                <strong className="m-value m-small">{formatDateTime(health.tested_at)}</strong>
                <span className="m-sub">se recalcula al pulsar «Volver a medir»</span>
              </div>
            </div>
          </section>

          <section className="health-mid">
            <article className="card glass">
              <div className="card-head">
                <div>
                  <h2>De dónde sale tu puntuación</h2>
                  <p className="sub">Cada parte vale hasta 20 puntos. Lo que no se puede medir, no resta.</p>
                </div>
              </div>
              <ul className="parts">
                {health.parts.map((p) => {
                  const ratio = p.max > 0 ? p.points / p.max : 0;
                  return (
                    <li key={p.key}>
                      <div className="part-head">
                        <span>{p.label}</span>
                        <strong>{p.points} / {p.max}</strong>
                      </div>
                      <div className="part-bar">
                        <span className={`tone-${partTone(ratio)}`} style={{ width: `${Math.max(2, ratio * 100)}%` }} />
                      </div>
                      <p>{p.detail}</p>
                    </li>
                  );
                })}
              </ul>
            </article>

            <article className="card glass speed-card">
              <div className="card-head">
                <div>
                  <h2>Test de velocidad</h2>
                  <p className="sub">Honesto: mide lo que de verdad llega a este PC ahora mismo.</p>
                </div>
              </div>
              <p className="hint">
                Descarga 10 MB y sube 3 MB contra el servidor público de Cloudflare (speed.cloudflare.com). Consume datos de tu conexión y
                tarda unos segundos. Si tienes otros aparatos usándola a la vez, el resultado baja.
              </p>
              {speed && (
                <div className="speed-result">
                  <div>
                    <span className="m-label">Bajada</span>
                    <strong className="speed-num">{speed.down_mbps} <small>Mbps</small></strong>
                  </div>
                  <div>
                    <span className="m-label">Subida</span>
                    <strong className="speed-num">{speed.up_mbps} <small>Mbps</small></strong>
                  </div>
                </div>
              )}
              {speedErr && <div className="inline-error" role="alert">{speedErr}</div>}
              <button className="btn btn-primary" onClick={() => void runSpeed()} disabled={speedBusy}>
                {speedBusy ? <><span className="spinner sm" /> Midiendo… puede tardar hasta 20 s</> : <><Icon name="bolt" size={17} /> {speed ? 'Medir otra vez' : 'Medir velocidad'}</>}
              </button>
            </article>
          </section>
        </>
      )}

      <section className="advice-section">
        <div className="section-head">
          <div>
            <h2>Consejos de seguridad</h2>
            <p className="lede">Solo basados en lo que MiRed ve de verdad en tu red. Nada inventado.</p>
          </div>
          <button className="btn btn-ghost btn-sm" onClick={loadAdvice}>
            <Icon name="restore" size={15} /> Actualizar
          </button>
        </div>
        {adviceErr && <div className="inline-error" role="alert">{adviceErr}</div>}
        {!advice && !adviceErr && (
          <div className="card glass">
            <p className="muted pad"><span className="spinner sm" /> Revisando tu red…</p>
          </div>
        )}
        {advice && (
          <div className="advice-grid">
            {advice.map((a) => {
              const meta = LEVEL_META[a.level];
              return (
                <article key={a.id} className={`advice glass tone-${meta.tone}`}>
                  <div className="advice-head">
                    <span className="advice-ico"><Icon name={meta.icon} size={18} /></span>
                    <div>
                      <span className="advice-level">{meta.label}</span>
                      <h3>{a.title}</h3>
                    </div>
                  </div>
                  <p>{a.detail}</p>
                </article>
              );
            })}
          </div>
        )}
        <p className="fine">
          <Icon name="lock" size={13} /> MiRed no inventa vulnerabilidades ni escanea puertos de otros. Solo analiza puertos de tus dispositivos «De
          confianza» y solo si tú lo pides desde su ficha.
        </p>
      </section>
    </div>
  );
}
