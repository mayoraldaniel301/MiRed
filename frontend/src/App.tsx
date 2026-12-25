import { useCallback, useEffect, useRef, useState } from 'react';
import { api, errorMessage } from './api';
import type { Alert, Counts, Device, HealthData, Progress, Status, Tab, ToastItem } from './types';
import { Icon, Logo, type IconName } from './icons';
import { Onboarding } from './components/Onboarding';
import { HomeView } from './components/HomeView';
import { DevicesView } from './components/DevicesView';
import { DeviceDrawer } from './components/DeviceDrawer';
import { HistoryView } from './components/HistoryView';
import { HealthView } from './components/HealthView';
import { WifiView } from './components/WifiView';
import { SettingsView } from './components/SettingsView';
import { AlertRow } from './components/AlertRow';

const TABS: { id: Tab; label: string; icon: IconName }[] = [
  { id: 'inicio', label: 'Inicio', icon: 'home' },
  { id: 'dispositivos', label: 'Dispositivos', icon: 'devices' },
  { id: 'historial', label: 'Historial', icon: 'history' },
  { id: 'salud', label: 'Salud', icon: 'health' },
  { id: 'wifi', label: 'Wi-Fi', icon: 'wifi' },
  { id: 'ajustes', label: 'Ajustes', icon: 'settings' },
];
const TAB_IDS: string[] = TABS.map((t) => t.id);

function tabFromHash(): Tab {
  const h = window.location.hash.replace(/^#\/?/, '');
  return TAB_IDS.includes(h) ? (h as Tab) : 'inicio';
}

export default function App() {
  const [status, setStatus] = useState<Status | null>(null);
  const [bootError, setBootError] = useState<string | null>(null);
  const [tab, setTabState] = useState<Tab>(tabFromHash);
  const [devices, setDevices] = useState<Device[]>([]);
  const [counts, setCounts] = useState<Counts | null>(null);
  const [alerts, setAlerts] = useState<Alert[]>([]);
  const [health, setHealth] = useState<HealthData | null>(null);
  const [healthLoading, setHealthLoading] = useState(false);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [scanning, setScanning] = useState(false);
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [alertsOpen, setAlertsOpen] = useState(false);
  const [nowTick, setNowTick] = useState(() => Math.floor(Date.now() / 1000));
  const toastSeq = useRef(0);

  const setTab = (t: Tab) => {
    setTabState(t);
    if (window.location.hash !== `#/${t}`) window.location.hash = `#/${t}`;
    window.scrollTo(0, 0);
  };

  const pushToast = useCallback((tone: ToastItem['tone'], title: string, body: string) => {
    const id = ++toastSeq.current;
    setToasts((list) => [...list.slice(-3), { id, tone, title, body }]);
    window.setTimeout(() => {
      setToasts((list) => list.filter((t) => t.id !== id));
    }, 6500);
  }, []);

  const refreshStatus = useCallback(async () => {
    try {
      setStatus(await api.get<Status>('/api/status'));
      setBootError(null);
    } catch (e) {
      setBootError(errorMessage(e));
    }
  }, []);

  const refreshDevices = useCallback(async () => {
    try {
      const r = await api.get<{ devices: Device[]; counts: Counts }>('/api/devices');
      setDevices(r.devices);
      setCounts(r.counts);
    } catch {
      /* el estado general ya muestra el error de conexión */
    }
  }, []);

  const refreshAlerts = useCallback(async () => {
    try {
      const r = await api.get<{ alerts: Alert[] }>('/api/alerts?limit=60');
      setAlerts(r.alerts);
    } catch {
      /* silencioso */
    }
  }, []);

  const refreshHealth = useCallback(async () => {
    setHealthLoading(true);
    try {
      setHealth(await api.get<HealthData>('/api/health/network'));
    } catch {
      /* se muestra "no se pudo medir" */
    } finally {
      setHealthLoading(false);
    }
  }, []);

  useEffect(() => {
    void refreshStatus();
    void refreshDevices();
    void refreshAlerts();
    void refreshHealth();
  }, [refreshStatus, refreshDevices, refreshAlerts, refreshHealth]);

  useEffect(() => {
    const id = window.setInterval(() => setNowTick(Math.floor(Date.now() / 1000)), 30000);
    return () => window.clearInterval(id);
  }, []);

  useEffect(() => {
    const onHash = () => {
      setTabState(tabFromHash());
      window.scrollTo(0, 0);
    };
    window.addEventListener('hashchange', onHash);
    return () => window.removeEventListener('hashchange', onHash);
  }, []);

  useEffect(() => {
    if (status?.scanning) setScanning(true);
  }, [status?.scanning]);

  useEffect(() => {
    const accent = status?.settings.accent;
    if (accent) {
      document.documentElement.dataset.accent = accent;
      localStorage.setItem('mired-accent', accent);
    }
  }, [status?.settings.accent]);

  useEffect(() => {
    const es = new EventSource('/api/events');
    es.onmessage = (ev) => {
      let data: Record<string, unknown>;
      try {
        data = JSON.parse(ev.data) as Record<string, unknown>;
      } catch {
        return;
      }
      const type = data.type;
      if (type === 'progress') {
        setProgress({
          phase: String(data.phase ?? ''),
          done: Number(data.done ?? 0),
          total: Number(data.total ?? 0),
          percent: Number(data.percent ?? 0),
          message: String(data.message ?? ''),
        });
        setScanning(true);
      } else if (type === 'scan_done') {
        setScanning(false);
        setProgress(null);
        void refreshDevices();
        void refreshStatus();
        void refreshAlerts();
        void refreshHealth();
        pushToast('ok', 'Escaneo terminado', `${data.online} dispositivos en línea · ${data.new_count} nuevos`);
      } else if (type === 'scan_error') {
        setScanning(false);
        setProgress(null);
        pushToast('error', 'El escaneo falló', String(data.message ?? 'Error desconocido'));
      } else if (type === 'alert') {
        const a = data.alert as Alert;
        void refreshAlerts();
        pushToast('alert', a.title, a.body);
      } else if (type === 'devices_changed') {
        void refreshDevices();
        void refreshStatus();
      } else if (type === 'settings_changed') {
        void refreshStatus();
      }
    };
    return () => es.close();
  }, [refreshAlerts, refreshDevices, refreshHealth, refreshStatus, pushToast]);

  const startScan = useCallback(async () => {
    try {
      const r = await api.post<{ started: boolean }>('/api/scan');
      setScanning(true);
      if (!r.started) {
        setProgress((p) => p ?? { phase: 'detectando', done: 0, total: 0, percent: 3, message: 'El escaneo ya está en marcha…' });
      }
    } catch (e) {
      pushToast('error', 'No se pudo empezar el escaneo', errorMessage(e));
    }
  }, [pushToast]);

  const openAlerts = async () => {
    setAlertsOpen(true);
    try {
      await api.post('/api/alerts/read', {});
      setAlerts((list) => list.map((a) => ({ ...a, read: true })));
      void refreshStatus();
    } catch {
      /* ignorar */
    }
  };

  if (!status) {
    return (
      <div className="app boot">
        <div className="aurora" aria-hidden="true">
          <span className="a1" />
          <span className="a2" />
          <span className="a3" />
        </div>
        <div className="boot-box">
          <Logo size={60} />
          <h1>MiRed</h1>
          {bootError ? (
            <>
              <div className="inline-error" role="alert">{bootError}</div>
              <p className="muted">¿Está arrancado el servidor de MiRed en este PC? Abre iniciar-mired.bat y recarga esta página.</p>
              <button className="btn btn-ghost btn-sm" onClick={() => void refreshStatus()}>Reintentar</button>
            </>
          ) : (
            <p className="muted"><span className="spinner sm" /> Cargando tu red…</p>
          )}
        </div>
      </div>
    );
  }

  if (!status.onboarded) {
    return (
      <Onboarding
        onFinish={() => {
          void refreshStatus();
          void refreshDevices();
        }}
      />
    );
  }

  const now = nowTick;
  const selected = selectedId != null ? devices.find((d) => d.id === selectedId) ?? null : null;
  const net = status.network;
  const countsSafe = counts ?? status.counts;

  return (
    <div className="app">
      <div className="aurora" aria-hidden="true">
        <span className="a1" />
        <span className="a2" />
        <span className="a3" />
      </div>

      <aside className="sidebar">
        <div className="brand">
          <Logo size={38} />
          <div>
            <span className="brand-name">MiRed</span>
            <span className="brand-tag">Tu red, en local</span>
          </div>
        </div>
        <div className="side-net glass">
          {net ? (
            <>
              <span className="side-net-label"><Icon name="wifi" size={14} /> {net.ssid ?? 'Red por cable'}</span>
              <span className="mono">{net.subnet}</span>
            </>
          ) : (
            <span className="side-net-label"><Icon name="wifi" size={14} /> Red sin detectar</span>
          )}
        </div>
        <nav className="side-nav" aria-label="Secciones">
          {TABS.map((t) => (
            <button key={t.id} className={`nav-btn ${tab === t.id ? 'on' : ''}`} onClick={() => setTab(t.id)}>
              <Icon name={t.icon} size={19} />
              <span>{t.label}</span>
              {t.id === 'dispositivos' && countsSafe.online > 0 && <em>{countsSafe.online}</em>}
            </button>
          ))}
        </nav>
        <div className="side-foot">
          <Icon name="lock" size={13} />
          <span>Local y privado · v{status.version}</span>
        </div>
      </aside>

      <div className="main-wrap">
        <header className="topbar">
          <div className="topbar-brand">
            <Logo size={30} />
            <span>MiRed</span>
          </div>
          <div className="topbar-net">
            {net && (
              <span className="net-chip glass">
                <Icon name="wifi" size={14} /> {net.ssid ?? 'Red por cable'}
              </span>
            )}
          </div>
          <div className="topbar-actions">
            <button className="btn btn-primary btn-scan" onClick={() => void startScan()} disabled={scanning}>
              <Icon name="scan" size={17} className={scanning ? 'spin' : ''} />
              <span>{scanning ? `${progress?.percent ?? 0}%` : 'Escanear ahora'}</span>
            </button>
            <button className="icon-btn bell-btn" onClick={() => void openAlerts()} aria-label={`Alertas${status.unread_alerts > 0 ? `, ${status.unread_alerts} sin leer` : ''}`}>
              <Icon name="bell" size={20} />
              {status.unread_alerts > 0 && <span className="badge">{status.unread_alerts}</span>}
            </button>
          </div>
        </header>

        <main className="content" key={tab}>
          {tab === 'inicio' && (
            <HomeView
              status={status}
              devices={devices}
              counts={counts}
              alerts={alerts}
              health={health}
              healthLoading={healthLoading}
              scanning={scanning}
              progress={progress}
              onSelect={(d) => setSelectedId(d.id)}
              onOpenAlerts={() => void openAlerts()}
              onGoTab={setTab}
            />
          )}
          {tab === 'dispositivos' && (
            <DevicesView devices={devices} counts={counts} now={now} scanning={scanning} onSelect={(d) => setSelectedId(d.id)} onScan={() => void startScan()} />
          )}
          {tab === 'historial' && <HistoryView now={now} />}
          {tab === 'salud' && <HealthView health={health} loading={healthLoading} onRefresh={() => void refreshHealth()} />}
          {tab === 'wifi' && <WifiView notify={pushToast} />}
          {tab === 'ajustes' && (
            <SettingsView
              status={status}
              onRefresh={async () => {
                await refreshStatus();
                await refreshHealth();
              }}
              notify={pushToast}
            />
          )}
        </main>
      </div>

      <nav className="bottom-nav" aria-label="Secciones">
        {TABS.map((t) => (
          <button key={t.id} className={`nav-btn ${tab === t.id ? 'on' : ''}`} onClick={() => setTab(t.id)}>
            <span className="bn-ico">
              <Icon name={t.icon} size={20} />
              {t.id === 'dispositivos' && countsSafe.online > 0 && <em>{countsSafe.online}</em>}
            </span>
            <span>{t.label}</span>
          </button>
        ))}
      </nav>

      {selected && (
        <DeviceDrawer
          device={selected}
          now={now}
          onClose={() => setSelectedId(null)}
          onUpdated={(d) => {
            setDevices((list) => list.map((x) => (x.id === d.id ? d : x)));
            void refreshStatus();
          }}
          onError={(m) => pushToast('error', 'No se pudo guardar', m)}
        />
      )}

      {alertsOpen && (
        <div className="drawer-overlay right" onMouseDown={() => setAlertsOpen(false)}>
          <aside className="panel glass" role="dialog" aria-modal="true" aria-label="Alertas" onMouseDown={(e) => e.stopPropagation()}>
            <header className="panel-head">
              <div>
                <h2>Alertas</h2>
                <p className="sub">Avisos de tu red</p>
              </div>
              <button className="icon-btn" onClick={() => setAlertsOpen(false)} aria-label="Cerrar">
                <Icon name="close" />
              </button>
            </header>
            <div className="panel-body">
              {alerts.length === 0 ? (
                <p className="muted pad">Todavía no hay alertas.</p>
              ) : (
                <ul className="alert-list">
                  {alerts.map((a) => (
                    <AlertRow key={a.id} alert={a} now={now} />
                  ))}
                </ul>
              )}
            </div>
          </aside>
        </div>
      )}

      <div className="toasts" aria-live="polite">
        {toasts.map((t) => (
          <div key={t.id} className={`toast glass tone-${t.tone}`} role="status">
            <span className="toast-ico">
              <Icon name={t.tone === 'error' ? 'alert' : t.tone === 'alert' ? 'bell' : t.tone === 'ok' ? 'check' : 'info'} size={17} />
            </span>
            <div className="toast-text">
              <strong>{t.title}</strong>
              <p>{t.body}</p>
            </div>
            <button className="icon-btn" onClick={() => setToasts((l) => l.filter((x) => x.id !== t.id))} aria-label="Cerrar aviso">
              <Icon name="close" size={14} />
            </button>
          </div>
        ))}
      </div>
    </div>
  );
}
