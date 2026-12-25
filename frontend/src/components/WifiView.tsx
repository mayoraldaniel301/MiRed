import { useCallback, useEffect, useMemo, useState } from 'react';
import type { BandChannels, BandRecommendation, Bufferbloat, ChannelSlot, WifiData, WifiMeasurement, WifiTip } from '../types';
import { api, errorMessage } from '../api';
import { Icon, type IconName } from '../icons';
import { formatDateTime, msText } from '../format';

const BAND_LABEL: Record<string, string> = { '2.4': '2,4 GHz', '5': '5 GHz', '6': '6 GHz' };
const BAND_ORDER = ['2.4', '5', '6'];

function bandLabel(b: string | null | undefined): string {
  if (!b) return '—';
  return BAND_LABEL[b] ?? `${b} GHz`;
}

const TIP_META: Record<WifiTip['level'], { label: string; tone: string; icon: IconName }> = {
  alta: { label: 'Importante', tone: 'bad', icon: 'alert' },
  media: { label: 'Recomendado', tone: 'warn', icon: 'shield' },
  baja: { label: 'Sugerencia', tone: 'accent', icon: 'info' },
  info: { label: 'Información', tone: 'good', icon: 'check' },
};

function gradeTone(grade: string): string {
  if (grade === 'A' || grade === 'B') return 'good';
  if (grade === 'C') return 'warn';
  if (grade === 'D' || grade === 'F') return 'bad';
  return 'neutral';
}

function placementTone(level: string): string {
  if (level === 'excelente' || level === 'buena') return 'good';
  if (level === 'regular') return 'warn';
  if (level === 'mala' || level === 'muy mala') return 'bad';
  return 'neutral';
}

function ChannelGraph({ slots }: { slots: ChannelSlot[] }) {
  return (
    <div className="ch-graph" role="img" aria-label="Ocupación estimada de cada canal según las redes cercanas">
      {slots.map((s) => (
        <div
          key={s.channel}
          className={`ch-col ${s.own ? 'own' : ''} ${s.recommended ? 'rec' : ''} ${s.current ? 'cur' : ''}`}
          title={`Canal ${s.channel}: ${s.count} red(es) en el canal${s.networks.length ? ` (${s.networks.join(', ')})` : ''}`}
        >
          <i className="ch-flag" aria-hidden="true" />
          <span className="ch-bar" style={{ height: `${Math.max(3, Math.round(s.level * 96))}px` }} />
          <span className="ch-n">{s.channel}</span>
        </div>
      ))}
    </div>
  );
}

function netText(m: WifiMeasurement): string {
  return `${bandLabel(m.band)}${m.channel != null ? ` · canal ${m.channel}` : ''}${m.width_mhz != null ? ` · ${m.width_mhz} MHz` : ''}`;
}

type DeltaDir = 'lower' | 'higher';

interface CompareRow {
  label: string;
  unit: string;
  dir: DeltaDir;
  raw: (m: WifiMeasurement) => number | null;
}

const COMPARE_ROWS: CompareRow[] = [
  { label: 'Velocidad de bajada', unit: 'Mbps', dir: 'higher', raw: (m) => m.down_mbps },
  { label: 'Velocidad de subida', unit: 'Mbps', dir: 'higher', raw: (m) => m.up_mbps },
  { label: 'Latencia sin carga', unit: 'ms', dir: 'lower', raw: (m) => m.internet_ms },
  { label: 'Latencia con carga', unit: 'ms', dir: 'lower', raw: (m) => m.loaded_internet_ms },
  { label: 'Latencia añadida (saturación)', unit: 'ms', dir: 'lower', raw: (m) => m.added_ms },
  { label: 'Pérdida de paquetes', unit: '%', dir: 'lower', raw: (m) => m.loss_pct },
  { label: 'Señal', unit: '%', dir: 'higher', raw: (m) => m.signal_pct },
  { label: 'Uso del canal', unit: '%', dir: 'lower', raw: (m) => m.utilization_pct },
];

function fmtNum(v: number | null, unit: string): string {
  if (v == null) return '—';
  const rounded = Math.round(v * 10) / 10;
  return `${rounded} ${unit}`;
}

function deltaInfo(row: CompareRow, before: WifiMeasurement, after: WifiMeasurement): { text: string; tone: string } | null {
  const a = row.raw(before);
  const b = row.raw(after);
  if (a == null || b == null) return null;
  const diff = Math.round((b - a) * 10) / 10;
  if (Math.abs(diff) < 0.05) return { text: 'igual', tone: 'neutral' };
  const better = row.dir === 'lower' ? diff < 0 : diff > 0;
  return { text: `${diff > 0 ? '+' : '−'}${Math.abs(diff)} ${row.unit} · ${better ? 'mejor' : 'peor'}`, tone: better ? 'good' : 'bad' };
}

function BloatBox({ bloat }: { bloat: Bufferbloat }) {
  const tone = gradeTone(bloat.grade);
  return (
    <div className={`bloat-box tone-${tone}`}>
      <div className="bloat-grade" aria-label={`Nota ${bloat.grade}`}>
        <strong>{bloat.grade}</strong>
        <span>saturación</span>
      </div>
      <div className="bloat-body">
        <p className="bloat-verdict">{bloat.verdict}</p>
        <div className="bloat-nums">
          <div>
            <span className="m-label">Internet sin carga</span>
            <strong>{msText(bloat.idle_internet_ms)}</strong>
          </div>
          <div>
            <span className="m-label">Internet con carga</span>
            <strong>{msText(bloat.loaded_internet_ms)}</strong>
          </div>
          <div>
            <span className="m-label">Latencia añadida</span>
            <strong>{bloat.added_ms != null ? `+${bloat.added_ms} ms` : '—'}</strong>
          </div>
          <div>
            <span className="m-label">Router con carga</span>
            <strong>{msText(bloat.loaded_router_ms)}</strong>
          </div>
        </div>
        <p className="hint">
          Medido {formatDateTime(bloat.at)} descargando 60 MB de Cloudflare. «Con carga» es la latencia mientras se descargaba; «router con carga» es el
          peor ping al router durante la descarga.
        </p>
      </div>
    </div>
  );
}

function BandCard({ rec, currentBand }: { rec: BandRecommendation; currentBand: string }) {
  const here = currentBand === rec.band;
  return (
    <article className={`band-card glass ${rec.available ? '' : 'off'} ${here ? 'here' : ''}`}>
      <div className="band-head">
        <h3>{rec.label}</h3>
        {here && <span className="tag trusted">Estás aquí</span>}
      </div>
      {rec.available ? (
        <>
          <p className="band-best">
            {rec.best_channel != null ? (
              <>
                Mejor canal: <strong>{rec.best_channel}</strong>
                {rec.best_width_mhz != null && <> · {rec.best_width_mhz} MHz</>}
              </>
            ) : (
              'Sin datos suficientes'
            )}
          </p>
          <p className="band-meta">
            {rec.networks} red{rec.networks === 1 ? '' : 'es'} visible{rec.networks === 1 ? '' : 's'}
            {rec.current_channel != null && (
              <>
                {' '}
                · tu canal: {rec.current_channel}
                {rec.current_ok ? ' (bien)' : ' (mejorable)'}
              </>
            )}
          </p>
          <p className="band-usage">{rec.usage}</p>
        </>
      ) : (
        <p className="band-usage">{rec.reason}</p>
      )}
    </article>
  );
}

export function WifiView({ notify }: { notify: (tone: 'info' | 'alert' | 'error' | 'ok', title: string, body: string) => void }) {
  const [data, setData] = useState<WifiData | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [busy, setBusy] = useState<'measure' | 'bloat' | null>(null);
  const [bandSel, setBandSel] = useState<string | null>(null);
  const [beforeId, setBeforeId] = useState<number | null>(null);
  const [afterId, setAfterId] = useState<number | null>(null);

  const load = useCallback(async (showSpinner = true): Promise<WifiData | null> => {
    if (showSpinner) setLoading(true);
    try {
      const r = await api.get<WifiData>('/api/wifi');
      setData(r);
      setError(null);
      return r;
    } catch (e) {
      setError(errorMessage(e));
      return null;
    } finally {
      if (showSpinner) setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  // Selección por defecto de la comparación: la penúltima medición como «antes» y la última como «después».
  useEffect(() => {
    if (!data) return;
    const list = data.measurements;
    const ids = new Set(list.map((m) => m.id));
    setAfterId((cur) => (cur != null && ids.has(cur) ? cur : list[0]?.id ?? null));
    setBeforeId((cur) => (cur != null && ids.has(cur) ? cur : list[1]?.id ?? null));
  }, [data]);

  const runMeasure = async () => {
    setBusy('measure');
    try {
      const r = await api.post<{ measurement: WifiMeasurement }>('/api/wifi/measure');
      const fresh = await load(false);
      setAfterId(r.measurement.id);
      const prev = fresh?.measurements.find((m) => m.id !== r.measurement.id);
      setBeforeId(prev?.id ?? null);
      notify('ok', 'Medición guardada', `${netText(r.measurement)} · ${fmtNum(r.measurement.down_mbps, 'Mbps')} de bajada`);
    } catch (e) {
      notify('error', 'No se pudo medir', errorMessage(e));
    } finally {
      setBusy(null);
    }
  };

  const runBloat = async () => {
    setBusy('bloat');
    try {
      await api.post('/api/wifi/bufferbloat');
      await load(false);
      notify('ok', 'Prueba de saturación lista', 'Mira la nota y la latencia con carga.');
    } catch (e) {
      notify('error', 'La prueba de saturación falló', errorMessage(e));
    } finally {
      setBusy(null);
    }
  };

  const removeMeasurement = async (id: number) => {
    try {
      await api.delete(`/api/wifi/measurements/${id}`);
      await load(false);
    } catch (e) {
      notify('error', 'No se pudo borrar', errorMessage(e));
    }
  };

  const report = data?.report ?? null;
  const activeBand = bandSel ?? (report?.current.band || report?.recommendation.band || '5');
  const activeRec = useMemo(() => report?.bands.find((b) => b.band === activeBand) ?? null, [report, activeBand]);
  const activeChannels: BandChannels | null = useMemo(
    () => report?.channels.find((c) => c.band === activeBand) ?? null,
    [report, activeBand]
  );
  const activeNetworks = useMemo(
    () => (report ? report.networks.filter((n) => n.band === activeBand) : []),
    [report, activeBand]
  );

  const before = data?.measurements.find((m) => m.id === beforeId) ?? null;
  const after = data?.measurements.find((m) => m.id === afterId) ?? null;
  const cur = report?.current;
  const sat = data?.saturation;
  const bloat = data?.bufferbloat ?? null;

  return (
    <div className="view wifi-view">
      <div className="view-head">
        <div>
          <p className="eyebrow">Wi-Fi v2.0</p>
          <h1>Mejora tu Wi-Fi</h1>
          <p className="lede">
            Canales, bandas, ancho, ubicación del router y saturación, con datos que Windows y tu router dan de verdad. MiRed te dice qué cambiar; el
            cambio lo haces tú en el router. Sin promesas de milagros.
          </p>
        </div>
        <div className="btn-row">
          <button className="btn btn-ghost" onClick={() => void load()} disabled={loading || busy !== null}>
            {loading ? <><span className="spinner sm" /> Analizando…</> : <><Icon name="restore" size={17} /> Analizar</>}
          </button>
          <button className="btn btn-primary" onClick={() => void runMeasure()} disabled={busy !== null || loading || !data || data.demo}>
            {busy === 'measure' ? <><span className="spinner sm" /> Midiendo…</> : <><Icon name="bolt" size={17} /> Medir ahora</>}
          </button>
        </div>
      </div>

      {data?.demo && (
        <div className="demo-note glass" role="status">
          <Icon name="info" size={16} />
          <span>
            Estás viendo datos de ejemplo (<span className="mono">--sembrar-demo</span>): una red inventada con mediciones inventadas. En uso normal verás
            tu red real y «Medir ahora» estará activo.
          </span>
        </div>
      )}

      <p className="hint wifi-measure-note">
        <Icon name="info" size={14} />
        <span>
          «Medir ahora» tarda unos 15 segundos, descarga 60 MB y sube 3 MB de <span className="mono">speed.cloudflare.com</span> para medir velocidad, latencia y
          saturación, y guarda el resultado para comparar antes y después. «Analizar» solo lee canales y señal (no gasta datos).
        </span>
      </p>

      {error && !data && (
        <div className="card glass">
          <div className="inline-error" role="alert">{error}</div>
          <div className="btn-row" style={{ marginTop: 12 }}>
            <button className="btn btn-ghost btn-sm" onClick={() => void load()}>Reintentar</button>
          </div>
        </div>
      )}

      {!data && loading && (
        <div className="card glass">
          <p className="muted pad"><span className="spinner sm" /> Leyendo canales, bandas y señal del Wi-Fi…</p>
        </div>
      )}

      {report && cur && data && (
        <>
          {error && <div className="inline-error" role="alert">{error}</div>}

          <article className={`card glass rec-card ${report.recommendation.current_ok ? 'tone-good' : 'tone-warn'}`}>
            <div className="rec-head">
              <span className="rec-ico"><Icon name="wifi" size={22} /></span>
              <div>
                <span className="advice-level">Recomendación principal</span>
                <h2>{report.recommendation.title}</h2>
              </div>
              <span className={`tag ${report.recommendation.current_ok ? 'trusted' : 'unknown'}`}>
                {report.recommendation.current_ok ? 'Ya estás en el mejor bloque' : 'Se puede mejorar'}
              </span>
            </div>
            <p className="rec-detail">{report.recommendation.detail}</p>
            <p className="fine">
              <Icon name="lock" size={13} /> MiRed no modifica la configuración de tu router. Te dice qué poner; el cambio lo haces tú desde el panel del
              router.
            </p>
          </article>

          <section className="metrics-grid wifi-metrics">
            <div className="metric glass">
              <span className="m-label"><Icon name="wifi" size={14} /> Tu conexión</span>
              <strong className="m-value m-small">{cur.connected ? cur.ssid ?? 'Red sin nombre' : 'Sin Wi-Fi (cable o apagado)'}</strong>
              <span className="m-sub">
                {cur.connected
                  ? `${bandLabel(cur.band)}${cur.channel != null ? ` · canal ${cur.channel}` : ''}${cur.radio ? ` · ${cur.radio}` : ''}`
                  : 'Conéctate a tu Wi-Fi para medir la señal'}
              </span>
            </div>
            <div className="metric glass">
              <span className="m-label"><Icon name="health" size={14} /> Señal</span>
              <strong className="m-value m-small">
                {cur.signal_pct != null ? `${cur.signal_pct} %` : 'Sin dato'}
                {cur.rssi_dbm != null && <span className="m-soft"> · {cur.rssi_dbm} dBm</span>}
              </strong>
              <span className="m-sub">{report.placement.level !== 'sin datos' ? `Calidad ${report.placement.level}` : 'Windows no da el RSSI'}</span>
            </div>
            <div className="metric glass">
              <span className="m-label"><Icon name="bolt" size={14} /> Ancho de canal</span>
              <strong className="m-value m-small">{cur.width_mhz != null ? `${cur.width_mhz} MHz` : 'No expuesto'}</strong>
              <span className="m-sub">
                {cur.width_mhz != null
                  ? 'según Windows'
                  : `Windows no lo muestra aquí; recomendado: ${report.recommendation.width_mhz ?? 80} MHz`}
              </span>
            </div>
            <div className="metric glass">
              <span className="m-label"><Icon name="router" size={14} /> Velocidad de enlace</span>
              <strong className="m-value m-small">
                {cur.rx_mbps != null || cur.tx_mbps != null ? `${cur.rx_mbps ?? '—'} ↓ / ${cur.tx_mbps ?? '—'} ↑` : 'Sin dato'}
              </strong>
              <span className="m-sub">Mbps entre este PC y el router</span>
            </div>
            <div className="metric glass">
              <span className="m-label"><Icon name="devices" size={14} /> Uso del canal</span>
              <strong className="m-value m-small">
                {sat?.utilization_pct != null ? `${sat.utilization_pct} %` : 'Sin dato'}
              </strong>
              <span className="m-sub">
                {sat?.utilization_pct != null ? 'lo que anuncia tu router por el aire' : 'tu router no lo anuncia en esta banda'}
              </span>
            </div>
            <div className="metric glass">
              <span className="m-label"><Icon name="user" size={14} /> Equipos en tu banda</span>
              <strong className="m-value m-small">{sat?.stations != null ? String(sat.stations) : 'Sin dato'}</strong>
              <span className="m-sub">{sat?.stations != null ? 'estaciones según el router' : 'tu router no lo anuncia en esta banda'}</span>
            </div>
          </section>

          <section className="card glass ch-card">
            <div className="card-head">
              <div>
                <h2>Análisis de canales</h2>
                <p className="sub">
                  Altura de cada barra: cuánta interferencia estimada hay en ese canal según las redes que veo cerca ({report.networks.length} puntos de
                  acceso). Es una estimación, no una medición del espectro.
                </p>
              </div>
            </div>
            {report.networks_note && <p className="ch-note"><Icon name="info" size={14} /> {report.networks_note}</p>}
            <div className="chips" role="tablist" aria-label="Banda a analizar">
              {BAND_ORDER.map((b) => {
                const rec = report.bands.find((x) => x.band === b);
                const n = rec?.networks ?? 0;
                return (
                  <button key={b} role="tab" aria-selected={activeBand === b} className={`chip ${activeBand === b ? 'on' : ''}`} onClick={() => setBandSel(b)}>
                    {bandLabel(b)} <span className="chip-n">{n}</span>
                    {!rec?.available && <span className="chip-off">no disponible</span>}
                  </button>
                );
              })}
            </div>

            {activeRec && !activeRec.available ? (
              <p className="muted pad">{activeRec.reason}</p>
            ) : (
              <>
                {activeChannels && <ChannelGraph slots={activeChannels.slots} />}
                <ul className="ch-legend">
                  <li><i className="lg-bar" /> Ocupación estimada</li>
                  <li><i className="lg-rec" /> Canal recomendado</li>
                  <li><i className="lg-cur" /> Tu red / tu canal ahora</li>
                </ul>
              </>
            )}

            {activeRec && activeRec.available && (
              <div className="ch-rec glass">
                <div className="ch-rec-head">
                  <span className="advice-level">Mejor opción en {activeRec.label}</span>
                  <strong>
                    {activeRec.best_channel != null
                      ? `Canal ${activeRec.best_channel}${activeRec.best_width_mhz != null ? ` · ${activeRec.best_width_mhz} MHz` : ''}`
                      : 'Sin datos'}
                  </strong>
                </div>
                <p>{activeRec.reason}</p>
                {activeRec.alternatives.length > 0 && (
                  <p className="ch-alts">
                    Alternativas: {activeRec.alternatives.map((a) => `canal ${a.channel} (${a.width_mhz} MHz)`).join(' · ')}
                  </p>
                )}
                <p className="hint">{activeRec.note}</p>
              </div>
            )}

            {activeNetworks.length > 0 && (
              <div className="table-wrap">
                <table className="wifi-table">
                  <thead>
                    <tr>
                      <th>Red</th>
                      <th>Canal</th>
                      <th>Señal</th>
                      <th>Uso del canal</th>
                      <th>Estaciones</th>
                    </tr>
                  </thead>
                  <tbody>
                    {activeNetworks.map((n) => (
                      <tr key={n.bssid} className={n.own ? 'own' : ''}>
                        <td>
                          {n.ssid || <em>(red oculta)</em>} {n.own && <span className="tag trusted">Tu red</span>}
                          <span className="table-sub mono">{n.bssid}</span>
                        </td>
                        <td>{n.channel ?? '—'}</td>
                        <td>{n.signal_pct != null ? `${n.signal_pct} %` : '—'}</td>
                        <td>{n.utilization_pct != null ? `${n.utilization_pct} %` : '—'}</td>
                        <td>{n.stations != null ? n.stations : '—'}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </section>

          <section className="bands-grid">
            {report.bands.map((b) => (
              <BandCard key={b.band} rec={b} currentBand={cur.band} />
            ))}
          </section>

          <section className="wifi-two">
            <article className={`card glass placement-card tone-${placementTone(report.placement.level)}`}>
              <div className="card-head">
                <div>
                  <h2>Ubicación del router</h2>
                  <p className="sub">Qué señal llega desde donde estás ahora mismo</p>
                </div>
                <span className={`tag level-${placementTone(report.placement.level)}`}>Señal {report.placement.level}</span>
              </div>
              <h3 className="placement-title">{report.placement.headline}</h3>
              <p className="placement-detail">{report.placement.detail}</p>
              {report.placement.signal_pct != null && (
                <div className="part-bar placement-bar" aria-hidden="true">
                  <span className={placementTone(report.placement.level) === 'good' ? 'tone-good' : placementTone(report.placement.level) === 'warn' ? 'tone-mid' : 'tone-bad'} style={{ width: `${Math.max(4, report.placement.signal_pct)}%` }} />
                </div>
              )}
              <ul className="placement-tips">
                {report.placement.tips.map((t) => (
                  <li key={t}><Icon name="check" size={15} /> <span>{t}</span></li>
                ))}
              </ul>
            </article>

            <article className="card glass saturation-card">
              <div className="card-head">
                <div>
                  <h2>Dispositivos que saturan</h2>
                  <p className="sub">Si la red se atasca cuando hay carga</p>
                </div>
              </div>
              <p className="hint">{sat?.note}</p>

              {bloat ? <BloatBox bloat={bloat} /> : (
                <p className="muted pad">Todavía no hay una prueba de saturación. Pulsa el botón y mantén la red tranquila unos segundos.</p>
              )}
              <div className="btn-row">
                <button className="btn btn-primary btn-sm" onClick={() => void runBloat()} disabled={busy !== null || loading}>
                  {busy === 'bloat' ? <><span className="spinner sm" /> Descargando 60 MB y midiendo…</> : <><Icon name="bolt" size={15} /> {bloat ? 'Medir saturación otra vez' : 'Medir saturación'}</>}
                </button>
              </div>

              {sat && sat.candidates.length > 0 && (
                <div className="candidates">
                  <span className="label">Candidatos por tipo de aparato (no por tráfico medido)</span>
                  <div className="cand-chips">
                    {sat.candidates.map((c) => (
                      <span key={c.ip} className="cand-chip">
                        <Icon name={c.kind === 'tv' ? 'tv' : c.kind === 'consola' ? 'gamepad' : 'laptop'} size={14} /> {c.name}
                        <small>{c.kind_label}</small>
                      </span>
                    ))}
                  </div>
                  <p className="hint">
                    Las teles, consolas y PCs suelen ser los que más datos mueven (vídeo, juegos, descargas), pero MiRed no puede ver cuánto gasta cada uno.
                    Para saberlo, mira el panel de tu router si lo tiene, o pausa aparatos uno a uno y repite la prueba.
                  </p>
                </div>
              )}
            </article>
          </section>

          <section className="card glass compare-card">
            <div className="card-head">
              <div>
                <h2>Antes y después</h2>
                <p className="sub">
                  Compara dos mediciones guardadas. Haz una, cambia el canal o la banda en el router, espera a que se reconecte y vuelve a pulsar «Medir
                  ahora».
                </p>
              </div>
            </div>

            {data.measurements.length < 2 ? (
              <p className="muted pad">
                Aún no hay dos mediciones para comparar. Pulsa «Medir ahora» antes de cambiar algo en el router y otra vez después. Solo se guardan en tu
                PC.
              </p>
            ) : (
              <>
                <div className="compare-selects">
                  <label>
                    <span className="label">Antes</span>
                    <select className="select" value={beforeId ?? ''} onChange={(e) => setBeforeId(Number(e.target.value))}>
                      {data.measurements.map((m) => (
                        <option key={m.id} value={m.id}>{formatDateTime(m.ts)} · {netText(m)}</option>
                      ))}
                    </select>
                  </label>
                  <label>
                    <span className="label">Después</span>
                    <select className="select" value={afterId ?? ''} onChange={(e) => setAfterId(Number(e.target.value))}>
                      {data.measurements.map((m) => (
                        <option key={m.id} value={m.id}>{formatDateTime(m.ts)} · {netText(m)}</option>
                      ))}
                    </select>
                  </label>
                </div>

                {before && after && (
                  <div className="table-wrap">
                    <table className="wifi-table compare-table">
                      <thead>
                        <tr>
                          <th>Medida</th>
                          <th>Antes</th>
                          <th>Después</th>
                          <th>Cambio</th>
                        </tr>
                      </thead>
                      <tbody>
                        <tr>
                          <td>Banda y canal</td>
                          <td>{netText(before)}</td>
                          <td>{netText(after)}</td>
                          <td className="hint">{before.channel === after.channel && before.band === after.band ? 'sin cambio' : 'cambio de canal o banda'}</td>
                        </tr>
                        {COMPARE_ROWS.map((row) => {
                          const d = deltaInfo(row, before, after);
                          return (
                            <tr key={row.label}>
                              <td>{row.label}</td>
                              <td>{fmtNum(row.raw(before), row.unit)}</td>
                              <td>{fmtNum(row.raw(after), row.unit)}</td>
                              <td>{d ? <span className={`delta tone-${d.tone}`}>{d.text}</span> : <span className="hint">—</span>}</td>
                            </tr>
                          );
                        })}
                      </tbody>
                    </table>
                  </div>
                )}
                <p className="hint">
                  Una sola medición puede variar por la hora, el vecino o lo que estén usando en casa. Para fiarte de una mejora, repite la comparación dos
                  o tres veces en momentos parecidos. Si el cambio no ayuda, vuelve a la configuración anterior.
                </p>

                <details className="measure-history">
                  <summary>Historial de mediciones ({data.measurements.length})</summary>
                  <ul>
                    {data.measurements.map((m) => (
                      <li key={m.id}>
                        <span>
                          <strong>{formatDateTime(m.ts)}</strong> · {netText(m)}
                          {m.down_mbps != null && <> · {m.down_mbps} Mbps ↓</>}
                          {m.added_ms != null && <> · +{m.added_ms} ms con carga</>}
                        </span>
                        <button className="icon-btn" onClick={() => void removeMeasurement(m.id)} aria-label="Borrar medición">
                          <Icon name="trash" size={15} />
                        </button>
                      </li>
                    ))}
                  </ul>
                </details>
              </>
            )}
          </section>

          <section className="advice-section">
            <div className="section-head">
              <div>
                <h2>Consejos accionables</h2>
                <p className="lede">Solo lo que se puede hacer desde tu router o desde tu casa, con lo que MiRed ha medido de verdad.</p>
              </div>
            </div>
            <div className="advice-grid">
              {report.tips.map((t) => {
                const meta = TIP_META[t.level];
                return (
                  <article key={t.id} className={`advice glass tone-${meta.tone}`}>
                    <div className="advice-head">
                      <span className="advice-ico"><Icon name={meta.icon} size={18} /></span>
                      <div>
                        <span className="advice-level">{meta.label}</span>
                        <h3>{t.title}</h3>
                      </div>
                    </div>
                    <p>{t.detail}</p>
                  </article>
                );
              })}
            </div>
            <p className="fine">
              <Icon name="lock" size={13} />
              <span>
                El análisis usa solo Windows (<span className="mono">netsh wlan</span>) y no envía nada fuera. Solo «Medir ahora» y «Medir saturación»
                descargan datos de <span className="mono">speed.cloudflare.com</span>, y solo cuando los pulsas.
              </span>
            </p>
          </section>
        </>
      )}
    </div>
  );
}
