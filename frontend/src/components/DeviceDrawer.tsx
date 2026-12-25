import { useEffect, useState } from 'react';
import type { Device, Kind, Trust } from '../types';
import { api, errorMessage } from '../api';
import { Icon, type IconName } from '../icons';
import {
  KIND_LABELS,
  KINDS,
  TRUST_LABELS,
  displayName,
  formatDateTime,
  formatFull,
  isGuestActive,
  kindIcon,
  remaining,
  timeAgo,
} from '../format';
import { DeviceAvatar, StatusPill, TrustBadge } from './Tags';

const TRUST_OPTIONS: { id: Trust; hint: string; icon: IconName }[] = [
  { id: 'trusted', hint: 'Es mío', icon: 'shield' },
  { id: 'unknown', hint: 'Aún no sé', icon: 'eye' },
  { id: 'suspicious', hint: 'No lo reconozco', icon: 'alert' },
];

export function DeviceDrawer({
  device,
  now,
  onClose,
  onUpdated,
  onError,
}: {
  device: Device;
  now: number;
  onClose: () => void;
  onUpdated: (d: Device) => void;
  onError: (msg: string) => void;
}) {
  const [name, setName] = useState(device.custom_name ?? '');
  const [notes, setNotes] = useState(device.notes ?? '');
  const [busy, setBusy] = useState<string | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const [confirmMine, setConfirmMine] = useState(false);

  useEffect(() => {
    setName(device.custom_name ?? '');
    setNotes(device.notes ?? '');
    setErr(null);
    setConfirmMine(false);
    // Solo al cambiar de dispositivo
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [device.id]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose]);

  const patch = async (key: string, body: Record<string, unknown>) => {
    setBusy(key);
    setErr(null);
    try {
      const r = await api.patch<{ device: Device }>(`/api/devices/${device.id}`, body);
      onUpdated(r.device);
    } catch (e) {
      const m = errorMessage(e);
      setErr(m);
      onError(m);
    } finally {
      setBusy(null);
    }
  };

  const runPortScan = async () => {
    setBusy('ports');
    setErr(null);
    try {
      const r = await api.post<{ device: Device }>(`/api/devices/${device.id}/portscan`, { confirm: true });
      onUpdated(r.device);
    } catch (e) {
      const m = errorMessage(e);
      setErr(m);
      onError(m);
    } finally {
      setBusy(null);
    }
  };

  const openPorts = device.ports?.filter((p) => p.open) ?? [];
  const guarded = device.trust !== 'trusted';

  return (
    <div className="drawer-overlay" onMouseDown={onClose}>
      <aside
        className="drawer glass"
        role="dialog"
        aria-modal="true"
        aria-label={`Dispositivo ${displayName(device)}`}
        onMouseDown={(e) => e.stopPropagation()}
      >
        <header className="drawer-head">
          <DeviceAvatar d={device} size="lg" />
          <div className="drawer-title">
            <h2>{displayName(device)}</h2>
            <p>
              {device.ip || 'Sin IP'} · <span className="mono">{device.mac}</span>
            </p>
          </div>
          <button className="icon-btn" onClick={onClose} aria-label="Cerrar">
            <Icon name="close" />
          </button>
        </header>

        <div className="drawer-body">
          <div className="row-between">
            <StatusPill online={device.online} />
            <TrustBadge d={device} now={now} />
            {device.is_local && <span className="tag local">Este PC</span>}
          </div>

          {err && (
            <div className="inline-error" role="alert">
              {err}
            </div>
          )}

          <section className="field-group">
            <label className="label" htmlFor="dev-name">
              Nombre
            </label>
            <input
              id="dev-name"
              className="input"
              value={name}
              maxLength={80}
              placeholder={device.vendor && device.vendor !== 'Desconocido' ? device.vendor : 'Ponle un nombre'}
              onChange={(e) => setName(e.target.value)}
              onBlur={() => {
                if ((device.custom_name ?? '') !== name.trim() && busy === null) void patch('name', { custom_name: name.trim() });
              }}
              onKeyDown={(e) => {
                if (e.key === 'Enter') (e.target as HTMLInputElement).blur();
              }}
            />
          </section>

          <section className="field-group">
            <span className="label">¿Qué es?</span>
            <div className="kind-grid" role="group" aria-label="Tipo de dispositivo">
              {KINDS.map((k: Kind) => (
                <button
                  key={k}
                  className={`kind-btn ${device.kind === k ? 'on' : ''}`}
                  disabled={busy !== null}
                  onClick={() => {
                    if (device.kind !== k) void patch('kind', { kind: k });
                  }}
                >
                  <Icon name={kindIcon(k)} size={18} />
                  <span>{KIND_LABELS[k]}</span>
                </button>
              ))}
            </div>
          </section>

          <section className="field-group">
            <span className="label">Confianza</span>
            <div className="trust-seg" role="group" aria-label="Confianza">
              {TRUST_OPTIONS.map((t) => (
                <button
                  key={t.id}
                  className={`trust-btn ${t.id} ${device.trust === t.id ? 'on' : ''}`}
                  disabled={busy !== null}
                  onClick={() => {
                    if (device.trust !== t.id) void patch('trust', { trust: t.id });
                  }}
                >
                  <Icon name={t.icon} size={17} />
                  <span>{TRUST_LABELS[t.id]}</span>
                  <small>{t.hint}</small>
                </button>
              ))}
            </div>
          </section>

          <section className="field-group">
            <span className="label">Modo invitado temporal</span>
            {isGuestActive(device, now) ? (
              <p className="hint">
                Invitado hasta <strong>{formatDateTime(device.guest_until)}</strong> (quedan {remaining(device.guest_until as number, now)}). Mientras
                tanto no salta ninguna alerta por él.
              </p>
            ) : (
              <p className="hint">Marca a una visita para que no salten alertas durante un tiempo. Cuando caduque, vuelve a ser un dispositivo normal.</p>
            )}
            <div className="btn-row">
              {[1, 4, 24].map((h) => (
                <button key={h} className="btn btn-ghost btn-sm" disabled={busy !== null} onClick={() => void patch('guest', { guest_hours: h })}>
                  <Icon name="guest" size={15} /> {h} h
                </button>
              ))}
              {isGuestActive(device, now) && (
                <button className="btn btn-ghost btn-sm danger" disabled={busy !== null} onClick={() => void patch('guest', { guest_hours: 0 })}>
                  Quitar invitado
                </button>
              )}
            </div>
          </section>

          <section className="field-group">
            <label className="label" htmlFor="dev-notes">
              Notas
            </label>
            <textarea
              id="dev-notes"
              className="input textarea"
              rows={2}
              maxLength={500}
              value={notes}
              placeholder="Solo tú lo ves. Se guarda en este PC."
              onChange={(e) => setNotes(e.target.value)}
              onBlur={() => {
                if ((device.notes ?? '') !== notes.trim() && busy === null) void patch('notes', { notes: notes.trim() });
              }}
            />
          </section>

          <section className="field-group">
            <span className="label">Datos</span>
            <dl className="kv">
              <div>
                <dt>Fabricante</dt>
                <dd>{device.vendor || 'Desconocido'}</dd>
              </div>
              <div>
                <dt>Hostname</dt>
                <dd>{device.hostname || '—'}</dd>
              </div>
              <div>
                <dt>Primera vez</dt>
                <dd>{formatFull(device.first_seen)}</dd>
              </div>
              <div>
                <dt>Última vez</dt>
                <dd>
                  {formatFull(device.last_seen)} <span className="muted">({timeAgo(device.last_seen, now)})</span>
                </dd>
              </div>
            </dl>
          </section>

          <section className="field-group scan-box">
            <span className="label">
              <Icon name="lock" size={14} /> Análisis de puertos (opcional)
            </span>
            {guarded ? (
              <p className="hint">
                Solo analizo dispositivos marcados como <strong>De confianza</strong>, es decir, que sean tuyos. Marca este como tuyo para poder
                analizarlo.
              </p>
            ) : !device.online ? (
              <p className="hint">Este dispositivo no está conectado ahora mismo. El análisis solo funciona con dispositivos en línea.</p>
            ) : (
              <>
                <p className="hint">
                  Comprueba 14 puertos TCP comunes con conexiones normales. No ataca ni explota nada. Hazlo solo con dispositivos que sean tuyos.
                </p>
                <label className="check">
                  <input type="checkbox" checked={confirmMine} onChange={(e) => setConfirmMine(e.target.checked)} />
                  <span>Confirmo que este dispositivo es mío y quiero analizarlo.</span>
                </label>
                <button className="btn btn-primary btn-sm" disabled={!confirmMine || busy !== null} onClick={() => void runPortScan()}>
                  {busy === 'ports' ? (
                    <>
                      <span className="spinner sm" /> Analizando…
                    </>
                  ) : (
                    <>
                      <Icon name="scan" size={15} /> Analizar puertos
                    </>
                  )}
                </button>
              </>
            )}
            {device.ports && device.ports_at && (
              <div className="port-result">
                <p className="hint">Resultado de {formatDateTime(device.ports_at)}:</p>
                {openPorts.length === 0 ? (
                  <p className="port-none">
                    <Icon name="check" size={15} /> Ninguno de los {device.ports.length} puertos comunes está abierto.
                  </p>
                ) : (
                  <ul className="port-list">
                    {openPorts.map((p) => (
                      <li key={p.port}>
                        <span className="mono">{p.port}</span> {p.service}
                      </li>
                    ))}
                  </ul>
                )}
              </div>
            )}
          </section>
        </div>
      </aside>
    </div>
  );
}
