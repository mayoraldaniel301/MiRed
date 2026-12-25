import { useEffect, useRef, useState } from 'react';
import type { Status, ToastItem } from '../types';
import { api, errorMessage } from '../api';
import { Icon, type IconName } from '../icons';

const ACCENTS: { id: string; label: string; color: string }[] = [
  { id: 'cyan', label: 'Cian', color: '#22d3ee' },
  { id: 'violet', label: 'Violeta', color: '#a78bfa' },
  { id: 'emerald', label: 'Esmeralda', color: '#34d399' },
  { id: 'amber', label: 'Ámbar', color: '#fbbf24' },
  { id: 'rose', label: 'Rosa', color: '#fb7185' },
];

interface InstallPromptEvent extends Event {
  prompt: () => Promise<void>;
  userChoice: Promise<{ outcome: 'accepted' | 'dismissed' }>;
}

function Toggle({ checked, onChange, label, disabled }: { checked: boolean; onChange: (v: boolean) => void; label: string; disabled?: boolean }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      className={`switch ${checked ? 'on' : ''}`}
      disabled={disabled}
      onClick={() => onChange(!checked)}
    >
      <span />
    </button>
  );
}

function SetCard({ icon, title, sub, children }: { icon: IconName; title: string; sub?: string; children: React.ReactNode }) {
  return (
    <section className="card glass set-card">
      <div className="set-head">
        <span className="set-ico"><Icon name={icon} size={18} /></span>
        <div>
          <h2>{title}</h2>
          {sub && <p className="sub">{sub}</p>}
        </div>
      </div>
      <div className="set-body">{children}</div>
    </section>
  );
}

export function SettingsView({
  status,
  onRefresh,
  notify,
}: {
  status: Status;
  onRefresh: () => Promise<void>;
  notify: (tone: ToastItem['tone'], title: string, body: string) => void;
}) {
  const s = status.settings;
  const [name, setName] = useState(s.user_name);
  const [webhook, setWebhook] = useState(s.webhook_url);
  const [webhookBusy, setWebhookBusy] = useState<string | null>(null);
  const [autoBusy, setAutoBusy] = useState(false);
  const [hours, setHours] = useState(String(s.offline_hours));
  const [installEvt, setInstallEvt] = useState<InstallPromptEvent | null>(null);
  const fileRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    setName(s.user_name);
    setWebhook(s.webhook_url);
    setHours(String(s.offline_hours));
  }, [s.user_name, s.webhook_url, s.offline_hours]);

  useEffect(() => {
    const handler = (e: Event) => {
      e.preventDefault();
      setInstallEvt(e as InstallPromptEvent);
    };
    window.addEventListener('beforeinstallprompt', handler);
    return () => window.removeEventListener('beforeinstallprompt', handler);
  }, []);

  const saveSettings = async (body: Record<string, unknown>, okTitle: string, okBody = 'Se guardó en este PC.') => {
    try {
      await api.patch('/api/settings', body);
      await onRefresh();
      notify('ok', okTitle, okBody);
    } catch (e) {
      notify('error', 'No se pudo guardar', errorMessage(e));
    }
  };

  const saveName = () => {
    const v = name.trim();
    if (!v) {
      notify('error', 'El nombre no puede estar vacío', 'Escribe tu nombre para continuar.');
      return;
    }
    if (v !== s.user_name) void saveSettings({ user_name: v }, 'Nombre actualizado');
  };

  const pickAccent = (id: string) => {
    document.documentElement.dataset.accent = id;
    localStorage.setItem('mired-accent', id);
    if (id !== s.accent) void saveSettings({ accent: id }, 'Color actualizado');
  };

  const saveWebhook = async () => {
    setWebhookBusy('save');
    try {
      await api.patch('/api/settings', { webhook_url: webhook.trim() });
      await onRefresh();
      notify('ok', webhook.trim() ? 'Webhook guardado' : 'Webhook eliminado', webhook.trim() ? 'Se guardó solo en este PC.' : 'Ya no se enviarán alertas a Discord.');
    } catch (e) {
      notify('error', 'No se pudo guardar el webhook', errorMessage(e));
    } finally {
      setWebhookBusy(null);
    }
  };

  const testWebhook = async () => {
    setWebhookBusy('test');
    try {
      if (webhook.trim() !== s.webhook_url) {
        await api.patch('/api/settings', { webhook_url: webhook.trim() });
        await onRefresh();
      }
      await api.post('/api/webhook/test');
      notify('ok', 'Webhook probado', 'Mira tu canal de Discord: debería haber llegado un mensaje de prueba.');
    } catch (e) {
      notify('error', 'El webhook falló', errorMessage(e));
    } finally {
      setWebhookBusy(null);
    }
  };

  const saveHours = () => {
    const v = Number(hours);
    if (!Number.isInteger(v) || v < 1 || v > 720) {
      notify('error', 'Horas no válidas', 'Escribe un número entero entre 1 y 720.');
      setHours(String(s.offline_hours));
      return;
    }
    if (v !== s.offline_hours) void saveSettings({ offline_hours: v }, 'Aviso de desaparición actualizado');
  };

  const toggleDaily = (v: boolean) => {
    void saveSettings({ daily_summary: v }, v ? 'Resumen diario activado' : 'Resumen diario desactivado');
  };

  const toggleAutostart = async (enabled: boolean) => {
    setAutoBusy(true);
    try {
      const r = await api.post<{ supported: boolean; enabled: boolean }>('/api/autostart', { enabled });
      await onRefresh();
      notify(
        'ok',
        r.enabled ? 'Inicio automático activado' : 'Inicio automático desactivado',
        r.enabled ? 'MiRed arrancará en segundo plano al iniciar sesión en Windows.' : 'MiRed ya no se abrirá solo con Windows.',
      );
    } catch (e) {
      notify('error', 'No se pudo cambiar el inicio automático', errorMessage(e));
    } finally {
      setAutoBusy(false);
    }
  };

  const restore = async (file: File) => {
    let parsed: unknown;
    try {
      parsed = JSON.parse(await file.text());
    } catch {
      notify('error', 'No se pudo restaurar', 'El archivo no es una copia válida de MiRed.');
      return;
    }
    if (!window.confirm('Se aplicarán tu nombre, tus ajustes y el reconocimiento de dispositivos de la copia. Tu webhook no se toca. ¿Continuar?')) {
      return;
    }
    try {
      const r = await api.post<{ devices: number }>('/api/backup', parsed);
      await onRefresh();
      notify('ok', 'Copia restaurada', `${r.devices} dispositivos reconocidos aplicados.`);
    } catch (e) {
      notify('error', 'No se pudo restaurar', errorMessage(e));
    }
  };

  const install = async () => {
    if (!installEvt) return;
    await installEvt.prompt();
    const choice = await installEvt.userChoice;
    setInstallEvt(null);
    notify(
      choice.outcome === 'accepted' ? 'ok' : 'info',
      choice.outcome === 'accepted' ? 'MiRed instalado' : 'Instalación cancelada',
      'También puedes usar el menú del navegador → «Instalar app» o «Añadir a pantalla de inicio».',
    );
  };

  return (
    <div className="view">
      <div className="view-head">
        <div>
          <h1>Ajustes</h1>
          <p className="lede">Todo se guarda en este PC. Tú decides qué sale (casi nada) y qué no.</p>
        </div>
      </div>

      <div className="settings-grid">
        <SetCard icon="user" title="Tu nombre" sub="Solo se usa para saludarte en el panel.">
          <div className="inline-form">
            <input className="input" value={name} maxLength={60} onChange={(e) => setName(e.target.value)} aria-label="Tu nombre" placeholder="Tu nombre" onKeyDown={(e) => { if (e.key === 'Enter') saveName(); }} />
            <button className="btn btn-ghost btn-sm" onClick={saveName}>Guardar</button>
          </div>
        </SetCard>

        <SetCard icon="bolt" title="Acento de color" sub="Cambia el brillo de la interfaz a tu gusto.">
          <div className="accents" role="group" aria-label="Acento de color">
            {ACCENTS.map((a) => (
              <button key={a.id} className={`accent-btn ${s.accent === a.id ? 'on' : ''}`} onClick={() => pickAccent(a.id)} aria-label={a.label} title={a.label}>
                <span style={{ background: a.color }} />
                {a.label}
              </button>
            ))}
          </div>
        </SetCard>

        <SetCard icon="bell" title="Avisos de tu red" sub="Cuándo quieres que te avise. Las alertas siempre quedan en la campana de la app.">
          <div className="set-row">
            <div>
              <strong>Resumen diario</strong>
              <p className="hint">Un resumen al día con lo que ha pasado en tu red. Solo si MiRed está abierto a esa hora.</p>
            </div>
            <Toggle checked={s.daily_summary} onChange={toggleDaily} label="Resumen diario" />
          </div>
          {s.daily_summary && (
            <div className="set-row">
              <div>
                <strong>Hora del resumen</strong>
                <p className="hint">Se envía una vez al día, a esta hora local.</p>
              </div>
              <select className="select" value={s.summary_hour} onChange={(e) => void saveSettings({ summary_hour: Number(e.target.value) }, 'Hora del resumen guardada')} aria-label="Hora del resumen diario">
                {Array.from({ length: 24 }, (_, h) => (
                  <option key={h} value={h}>{String(h).padStart(2, '0')}:00</option>
                ))}
              </select>
            </div>
          )}
          <div className="set-row">
            <div>
              <strong>Aviso de dispositivo desaparecido</strong>
              <p className="hint">Te aviso cuando un dispositivo «De confianza» lleva este tiempo sin aparecer por tu red.</p>
            </div>
            <div className="inline-form">
              <input className="input input-num" type="number" min={1} max={720} value={hours} onChange={(e) => setHours(e.target.value)} onBlur={saveHours} onKeyDown={(e) => { if (e.key === 'Enter') (e.target as HTMLInputElement).blur(); }} aria-label="Horas para avisar de un dispositivo desaparecido" />
              <span className="muted">horas</span>
            </div>
          </div>
          <p className="hint">
            <Icon name="info" size={13} /> La notificación del PC es un aviso de Windows. Si no la ves, revisa que las notificaciones de PowerShell no
            estén silenciadas en Configuración → Sistema → Notificaciones. La alerta siempre queda en la campana de MiRed.
          </p>
        </SetCard>

        <SetCard icon="globe" title="Webhook de Discord (opcional)" sub="Envía las alertas a tu canal. La URL se guarda solo en este PC y nunca sale en las copias de seguridad.">
          <div className="inline-form">
            <input className="input" type="url" value={webhook} placeholder="https://discord.com/api/webhooks/…" onChange={(e) => setWebhook(e.target.value)} aria-label="URL del webhook de Discord" spellCheck={false} />
          </div>
          <div className="btn-row">
            <button className="btn btn-primary btn-sm" onClick={() => void saveWebhook()} disabled={webhookBusy !== null}>{webhookBusy === 'save' ? 'Guardando…' : 'Guardar URL'}</button>
            <button className="btn btn-ghost btn-sm" onClick={() => void testWebhook()} disabled={webhookBusy !== null || !webhook.trim()}>{webhookBusy === 'test' ? <><span className="spinner sm" /> Enviando…</> : 'Probar webhook'}</button>
            {s.webhook_url && <button className="btn btn-ghost btn-sm danger" onClick={() => { setWebhook(''); void (async () => { try { await api.patch('/api/settings', { webhook_url: '' }); await onRefresh(); notify('ok', 'Webhook eliminado', 'Ya no se enviarán alertas a Discord.'); } catch (e) { notify('error', 'No se pudo quitar', errorMessage(e)); } })(); }}>Quitar</button>}
          </div>
          <p className="hint">En Discord: canal → Editar canal → Integraciones → Webhooks → Nuevo webhook → Copiar URL.</p>
        </SetCard>

        <SetCard icon="restore" title="Inicio automático con Windows" sub="Arranca en segundo plano al iniciar sesión, sin ventana y sin administrador.">
          <div className="set-row">
            <div>
              <strong>Arrancar con Windows</strong>
              <p className="hint">Se guarda en el registro de tu usuario. No hay icono en bandeja: el panel se abre en el navegador.</p>
            </div>
            {status.autostart.supported ? (
              <Toggle checked={status.autostart.enabled} onChange={(v) => void toggleAutostart(v)} label="Inicio automático con Windows" disabled={autoBusy} />
            ) : (
              <span className="tag">Solo Windows</span>
            )}
          </div>
        </SetCard>

        <SetCard icon="download" title="Copia de seguridad" sub="Guarda tus ajustes y el reconocimiento de dispositivos. Sin secretos: el webhook nunca se incluye.">
          <div className="btn-row">
            <a className="btn btn-primary btn-sm" href="/api/backup" download>
              <Icon name="download" size={15} /> Exportar configuración
            </a>
            <button className="btn btn-ghost btn-sm" onClick={() => fileRef.current?.click()}>
              <Icon name="upload" size={15} /> Restaurar desde archivo
            </button>
            <input
              ref={fileRef}
              type="file"
              accept="application/json,.json"
              className="visually-hidden"
              onChange={(e) => {
                const f = e.target.files?.[0];
                if (f) void restore(f);
                e.target.value = '';
              }}
            />
          </div>
        </SetCard>

        <SetCard icon="phone" title="App instalable (PWA)" sub="MiRed se puede instalar como app en el móvil y en el PC, sin tienda de aplicaciones.">
          {installEvt ? (
            <button className="btn btn-primary btn-sm" onClick={() => void install()}>
              <Icon name="download" size={15} /> Instalar MiRed como app
            </button>
          ) : (
            <p className="hint">
              En Chrome o Edge: abre el menú del navegador y elige «Instalar MiRed» o «Añadir a pantalla de inicio». En Android también sale como
              opción al abrir el panel por tu dirección de Tailscale.
            </p>
          )}
        </SetCard>

        <SetCard icon="lock" title="Privacidad y límites" sub="Lo que de verdad hace MiRed con tus datos.">
          <ul className="about-list">
            <li>El servidor escucha solo en <span className="mono">127.0.0.1</span>. Para entrar desde el móvil usa Tailscale Serve; nunca se abre a internet.</li>
            <li>Todo (dispositivos, historial y ajustes) se guarda en <span className="mono">datos/mired.db</span> en este PC.</li>
            <li>Sin cuentas, sin telemetría y sin nube. Solo se contacta con internet para el test de velocidad (Cloudflare), la IP pública (ipify.org), el ping a 1.1.1.1 y tu webhook de Discord si lo activas.</li>
            <li>No hay APK propio: en Android se usa la PWA instalable. No hay icono en bandeja del sistema.</li>
          </ul>
        </SetCard>

        <SetCard icon="info" title="Acerca de MiRed" sub={`Versión ${status.version} · Rust + React · Licencia MIT`}>
          <p className="hint">
            Hecho por Daniel Mayoral. El código está en{' '}
            <a href="https://github.com/mayoraldaniel301/MiRed" target="_blank" rel="noreferrer">github.com/mayoraldaniel301/MiRed</a>.
            Si te sirve, una estrella ayuda a que más gente lo descubra.
          </p>
        </SetCard>
      </div>
    </div>
  );
}
