import type { Alert } from '../types';
import { Icon, type IconName } from '../icons';
import { formatDateTime, timeAgo } from '../format';

export function alertMeta(kind: string): { icon: IconName; tone: string; label: string } {
  switch (kind) {
    case 'new':
      return { icon: 'wifi', tone: 'good', label: 'Nuevo' };
    case 'suspicious':
      return { icon: 'alert', tone: 'bad', label: 'Sospechoso' };
    case 'missing':
      return { icon: 'clock', tone: 'warn', label: 'Desaparecido' };
    case 'summary':
      return { icon: 'bolt', tone: 'accent', label: 'Resumen' };
    default:
      return { icon: 'bell', tone: 'accent', label: 'Aviso' };
  }
}

export function AlertRow({ alert, now }: { alert: Alert; now: number }) {
  const meta = alertMeta(alert.kind);
  return (
    <li className={`alert-row ${alert.read ? '' : 'unread'}`}>
      <span className={`alert-ico tone-${meta.tone}`}>
        <Icon name={meta.icon} size={18} />
      </span>
      <div className="alert-text">
        <div className="alert-title">
          <span className="alert-kind">{meta.label}</span>
          {alert.title}
        </div>
        <p>{alert.body}</p>
        <span className="alert-time" title={formatDateTime(alert.ts)}>
          {timeAgo(alert.ts, now)}
        </span>
      </div>
    </li>
  );
}
