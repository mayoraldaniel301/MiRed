import { useEffect, useState } from 'react';
import { api, errorMessage } from '../api';
import type { NetworkInfo } from '../types';
import { Icon, Logo } from '../icons';

export function Onboarding({ onFinish }: { onFinish: () => void }) {
  const [step, setStep] = useState(0);
  const [name, setName] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [net, setNet] = useState<NetworkInfo | null>(null);
  const [netError, setNetError] = useState<string | null>(null);

  const detect = async () => {
    setNetError(null);
    setNet(null);
    try {
      const r = await api.get<{ network: NetworkInfo }>('/api/network');
      setNet(r.network);
      if (r.network.ssid) {
        api.patch('/api/settings', { network_name: r.network.ssid }).catch(() => undefined);
      }
    } catch (e) {
      setNetError(errorMessage(e));
    }
  };

  useEffect(() => {
    if (step === 1) void detect();
  }, [step]);

  const submitName = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim()) {
      setError('Escribe tu nombre para continuar.');
      return;
    }
    setBusy(true);
    setError(null);
    try {
      await api.post('/api/onboarding', { name: name.trim() });
      setStep(1);
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const startScan = async () => {
    setBusy(true);
    setError(null);
    try {
      await api.post('/api/scan');
      onFinish();
    } catch (err) {
      setError(errorMessage(err));
      setBusy(false);
    }
  };

  return (
    <div className="onboarding">
      <div className="onboarding-card glass">
        <div className="onb-brand">
          <Logo size={44} />
          <span>MiRed</span>
        </div>
        <div className="onb-dots" aria-hidden="true">
          <i className={step >= 0 ? 'on' : ''} />
          <i className={step >= 1 ? 'on' : ''} />
          <i className={step >= 2 ? 'on' : ''} />
        </div>

        {step === 0 && (
          <>
            <h1>Tu red, sin secretos.</h1>
            <p className="onb-lede">
              Voy a mirar tu Wi-Fi y decirte qué dispositivos hay, cuáles conoces y si todo está bien. Todo se queda en este PC.
            </p>
            <form onSubmit={submitName} className="onb-form">
              <label className="label" htmlFor="onb-name">¿Cómo te llamas?</label>
              <input
                id="onb-name"
                className="input input-lg"
                value={name}
                maxLength={60}
                autoFocus
                autoComplete="off"
                placeholder="Tu nombre"
                onChange={(e) => setName(e.target.value)}
              />
              {error && <div className="inline-error" role="alert">{error}</div>}
              <button className="btn btn-primary btn-block" type="submit" disabled={busy}>
                {busy ? 'Un momento…' : 'Continuar'} <Icon name="chevron" size={17} />
              </button>
            </form>
            <p className="onb-fine"><Icon name="lock" size={13} /> Sin cuentas, sin nube y sin telemetría. Solo tú ves estos datos.</p>
          </>
        )}

        {step === 1 && (
          <>
            <h1>Detectando tu red…</h1>
            {!net && !netError && (
              <div className="onb-loading" role="status">
                <span className="spinner" aria-hidden="true" />
                <span>Buscando tu Wi-Fi y tu router…</span>
              </div>
            )}
            {netError && (
              <>
                <div className="inline-error" role="alert">{netError}</div>
                <p className="onb-lede">Comprueba que tienes el Wi-Fi o el cable conectado y vuelve a intentarlo.</p>
                <div className="btn-row">
                  <button className="btn btn-ghost" onClick={() => setStep(0)}>Atrás</button>
                  <button className="btn btn-primary" onClick={() => void detect()}>Reintentar</button>
                </div>
              </>
            )}
            {net && (
              <>
                <p className="onb-lede">Esta es tu red. La he detectado sola, sin que escribas nada.</p>
                <dl className="onb-net">
                  <div><dt><Icon name="wifi" size={15} /> Red Wi-Fi</dt><dd>{net.ssid ?? 'Red por cable / sin nombre'}</dd></div>
                  <div><dt><Icon name="lock" size={15} /> Cifrado</dt><dd>{net.security ?? 'No detectado'}</dd></div>
                  <div><dt><Icon name="laptop" size={15} /> Tu IP</dt><dd className="mono">{net.local_ip}</dd></div>
                  <div><dt><Icon name="router" size={15} /> Router</dt><dd className="mono">{net.gateway}</dd></div>
                  <div><dt><Icon name="globe" size={15} /> Subred</dt><dd className="mono">{net.subnet}</dd></div>
                </dl>
                <div className="btn-row">
                  <button className="btn btn-ghost" onClick={() => setStep(0)}>Atrás</button>
                  <button className="btn btn-primary" onClick={() => setStep(2)}>Buscar dispositivos <Icon name="chevron" size={17} /></button>
                </div>
              </>
            )}
          </>
        )}

        {step === 2 && (
          <>
            <h1>Todo listo, {name.trim() || 'vecino'}.</h1>
            <p className="onb-lede">
              En unos segundos verás quién está conectado a tu Wi-Fi. Cuando termines, podrás poner nombre a cada dispositivo y
              marcar cuáles son de confianza.
            </p>
            <ul className="onb-list">
              <li><Icon name="check" size={16} /> Tu red ya está detectada.</li>
              <li><Icon name="check" size={16} /> No hace falta instalar nada más en el router.</li>
              <li><Icon name="check" size={16} /> Puedes cambiar tu nombre y tus preferencias en Ajustes.</li>
            </ul>
            {error && <div className="inline-error" role="alert">{error}</div>}
            <div className="btn-row">
              <button className="btn btn-primary btn-block" onClick={() => void startScan()} disabled={busy}>
                {busy ? <><span className="spinner sm" /> Empezando…</> : <><Icon name="scan" size={18} /> Buscar dispositivos en mi red</>}
              </button>
            </div>
          </>
        )}
      </div>
    </div>
  );
}
