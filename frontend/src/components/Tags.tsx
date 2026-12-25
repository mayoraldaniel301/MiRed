import type { Device } from '../types';
import { Icon } from '../icons';
import { TRUST_LABELS, isGuestActive, kindIcon, remaining } from '../format';

export function DeviceAvatar({ d, size = 'md' }: { d: Device; size?: 'sm' | 'md' | 'lg' }) {
  return (
    <span className={`dev-avatar kind-${d.kind} ${size} ${d.online ? '' : 'off'}`}>
      <Icon name={kindIcon(d.kind)} size={size === 'lg' ? 28 : size === 'sm' ? 17 : 22} />
    </span>
  );
}

export function StatusPill({ online }: { online: boolean }) {
  return (
    <span className={`status-pill ${online ? 'on' : 'off'}`}>
      <i />
      {online ? 'En línea' : 'Desconectado'}
    </span>
  );
}

export function TrustBadge({ d, now }: { d: Device; now: number }) {
  if (isGuestActive(d, now)) {
    return (
      <span className="tag guest">
        <Icon name="guest" size={12} /> Invitado · {remaining(d.guest_until as number, now)}
      </span>
    );
  }
  return <span className={`tag ${d.trust}`}>{TRUST_LABELS[d.trust]}</span>;
}

export function EmptyState({
  icon,
  title,
  text,
  action,
}: {
  icon: 'bell' | 'search' | 'devices' | 'shield';
  title: string;
  text: string;
  action?: React.ReactNode;
}) {
  return (
    <div className="empty">
      <span className="empty-icon">
        <Icon name={icon} size={26} />
      </span>
      <h3>{title}</h3>
      <p>{text}</p>
      {action}
    </div>
  );
}
