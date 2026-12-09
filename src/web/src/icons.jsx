import React from 'react';

export const PROJECT_COLORS = [
  '#dc4c3e', // Berry Red
  '#eb8909', // Orange
  '#246fe0', // Blue
  '#058527', // Green
  '#692fc2', // Purple
  '#d946ef', // Magenta
  '#0d9488', // Teal
  '#64748b', // Slate
];

export const PROJECT_COLOR_META = [
  { color: '#dc4c3e', name: 'Berry Red' },
  { color: '#eb8909', name: 'Orange' },
  { color: '#246fe0', name: 'Blue' },
  { color: '#058527', name: 'Green' },
  { color: '#692fc2', name: 'Purple' },
  { color: '#d946ef', name: 'Magenta' },
  { color: '#0d9488', name: 'Teal' },
  { color: '#64748b', name: 'Slate' },
];

export function getProjectColor(id = '', customColors = null) {
  if (!id) return PROJECT_COLORS[0];
  if (customColors && customColors[id]) {
    return customColors[id];
  }
  if (typeof window !== 'undefined') {
    try {
      const stored =
        window.__nyd_project_colors ||
        JSON.parse(localStorage.getItem('nyd_project_colors') || '{}');
      if (stored[id]) return stored[id];
    } catch {}
  }
  let hash = 0;
  for (let i = 0; i < id.length; i++) {
    hash = (hash * 31 + id.charCodeAt(i)) | 0;
  }
  return PROJECT_COLORS[Math.abs(hash) % PROJECT_COLORS.length];
}

export const PRIORITY_META = {
  1: { label: 'Priority 1', short: 'P1', color: '#d1453b', bg: 'rgba(209, 69, 59, 0.10)' },
  2: { label: 'Priority 2', short: 'P2', color: '#eb8909', bg: 'rgba(235, 137, 9, 0.10)' },
  3: { label: 'Priority 3', short: 'P3', color: '#246fe0', bg: 'rgba(36, 111, 224, 0.10)' },
  4: { label: 'Priority 4', short: 'P4', color: '#808080', bg: 'transparent' },
};

export function PriorityFlagIcon({ priority = 4, size = 16 }) {
  const p = PRIORITY_META[priority] || PRIORITY_META[4];
  const filled = priority && priority < 4;
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" style={{ flexShrink: 0 }}>
      <path
        d="M5 21V4m0 0h13.4a.6.6 0 0 1 .48.96L16 9l2.88 4.04a.6.6 0 0 1-.48.96H5"
        stroke={p.color}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
        fill={filled ? p.color : 'none'}
        fillOpacity={filled ? 0.22 : 0}
      />
    </svg>
  );
}

export function InboxIcon({ size = 18, color = '#246fe0' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path
        d="M4 13h4.5l1.5 2.5h4L15.5 13H20M5.4 5.6 3.3 12.4A2 2 0 0 0 3.2 13v5a2 2 0 0 0 2 2h13.6a2 2 0 0 0 2-2v-5c0-.2-.03-.4-.1-.6l-2.1-6.8A2 2 0 0 0 16.7 4H7.3a2 2 0 0 0-1.9 1.6Z"
        stroke={color}
        strokeWidth="1.7"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function TodayCalendarIcon({ size = 18, color = '#058527' }) {
  const day = new Date().getDate();
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <rect x="3.5" y="4.5" width="17" height="16" rx="2.5" stroke={color} strokeWidth="1.7" />
      <path d="M8 3v3M16 3v3M3.5 9h17" stroke={color} strokeWidth="1.7" strokeLinecap="round" />
      <text
        x="12"
        y="17.5"
        textAnchor="middle"
        fill={color}
        fontSize="8.5"
        fontWeight="700"
        fontFamily="system-ui, sans-serif"
      >
        {day}
      </text>
    </svg>
  );
}

export function UpcomingIcon({ size = 18, color = '#692fc2' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <rect x="3.5" y="4.5" width="17" height="16" rx="2.5" stroke={color} strokeWidth="1.7" />
      <path d="M8 3v3M16 3v3M3.5 9.5h17" stroke={color} strokeWidth="1.7" strokeLinecap="round" />
      <circle cx="8.5" cy="13.5" r="1.1" fill={color} />
      <circle cx="12" cy="13.5" r="1.1" fill={color} />
      <circle cx="15.5" cy="13.5" r="1.1" fill={color} />
      <circle cx="8.5" cy="17" r="1.1" fill={color} />
      <circle cx="12" cy="17" r="1.1" fill={color} />
    </svg>
  );
}

export function FilterIcon({ size = 18, color = '#eb8909' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path
        d="M3.5 5h17l-6.5 7.8v5.7l-4 2v-7.7L3.5 5Z"
        stroke={color}
        strokeWidth="1.7"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function FiltersLabelsIcon({ size = 18, color = '#eb8909' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path
        d="M3.5 7.5A2.5 2.5 0 0 1 6 5h5.17a2.5 2.5 0 0 1 1.77.73l6.33 6.33a2.5 2.5 0 0 1 0 3.54l-4.67 4.67a2.5 2.5 0 0 1-3.54 0L4.73 13.94A2.5 2.5 0 0 1 4 12.17V7.5Z"
        stroke={color}
        strokeWidth="1.7"
      />
      <circle cx="8.5" cy="9.5" r="1.3" fill={color} />
    </svg>
  );
}

export function CompletedIcon({ size = 18, color = '#058527' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <circle cx="12" cy="12" r="8.5" stroke={color} strokeWidth="1.7" />
      <path
        d="m8.5 12.2 2.3 2.3 4.8-4.8"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function TrashIcon({ size = 18, color = '#64748b' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path
        d="M3 6h18m-2 0v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2m-6 5v6m4-6v6"
        stroke={color}
        strokeWidth="1.7"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function AtIcon({ size = 16, color = '#808080' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" style={{ flexShrink: 0 }}>
      <circle cx="12" cy="12" r="4" stroke={color} strokeWidth="2" />
      <path
        d="M16 8v5a3 3 0 0 0 6 0v-1a10 10 0 1 0-3.92 7.94"
        stroke={color}
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function HashIcon({ size = 16, color = '#808080' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" style={{ flexShrink: 0 }}>
      <path
        d="M10 4 8 20M16 4l-2 16M5 9h15M4 15h15"
        stroke={color}
        strokeWidth="2"
        strokeLinecap="round"
      />
    </svg>
  );
}

export function SubtaskIcon({ size = 13, color = '#808080' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <circle cx="6" cy="6" r="2.5" stroke={color} strokeWidth="1.8" />
      <circle cx="18" cy="18" r="2.5" stroke={color} strokeWidth="1.8" />
      <path d="M6 8.5v5a4.5 4.5 0 0 0 4.5 4.5h5" stroke={color} strokeWidth="1.8" strokeLinecap="round" />
    </svg>
  );
}

export function ChevronIcon({ size = 14, expanded = false, color = '#808080' }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      style={{
        transform: expanded ? 'rotate(90deg)' : 'rotate(0deg)',
        transition: 'transform 0.15s ease',
        flexShrink: 0,
      }}
    >
      <path
        d="M9 18l6-6-6-6"
        stroke={color}
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function BackCaretIcon({ size = 18, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path
        d="M15 19l-7-7 7-7"
        stroke={color}
        strokeWidth="2.2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function InstallAppIcon({ size = 16, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path
        d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l5 5 5-5M12 15V3"
        stroke={color}
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function WarningIcon({ size = 14, color = '#dc2626' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" style={{ flexShrink: 0 }}>
      <path
        d="M12 9v4m0 4h.01M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"
        stroke={color}
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function SidebarToggleIcon({ size = 18 }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <rect x="3" y="4" width="18" height="16" rx="2.5" stroke="currentColor" strokeWidth="1.7" />
      <path d="M9 4v16" stroke="currentColor" strokeWidth="1.7" />
    </svg>
  );
}

export function SearchIcon({ size = 16 }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <circle cx="11" cy="11" r="6.8" stroke="currentColor" strokeWidth="1.8" />
      <path d="m16.2 16.2 4 4" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" />
    </svg>
  );
}

export function PlusIcon({ size = 16 }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path d="M12 5v14M5 12h14" stroke="currentColor" strokeWidth="2" strokeLinecap="round" />
    </svg>
  );
}

export function SyncIcon({ size = 16, spinning = false }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      className={spinning ? 'spin-icon' : ''}
    >
      <path
        d="M20 11a8.1 8.1 0 0 0-15.5-2m-.5-4v4h4M4 13a8.1 8.1 0 0 0 15.5 2m.5 4v-4h-4"
        stroke="currentColor"
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function WorkspaceIcon({ size = 16, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <rect x="3" y="7" width="18" height="13" rx="2" stroke={color} strokeWidth="1.8" />
      <path d="M8 7V5a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" stroke={color} strokeWidth="1.8" />
      <line x1="12" y1="12" x2="12" y2="12.01" stroke={color} strokeWidth="2.5" strokeLinecap="round" />
    </svg>
  );
}

export function ViewOptionsIcon({ size = 16, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path d="M4 6h16M4 12h16M4 18h16" stroke={color} strokeWidth="1.8" strokeLinecap="round" />
      <circle cx="8" cy="6" r="2" fill="var(--bg-app, #ffffff)" stroke={color} strokeWidth="1.8" />
      <circle cx="16" cy="12" r="2" fill="var(--bg-app, #ffffff)" stroke={color} strokeWidth="1.8" />
      <circle cx="10" cy="18" r="2" fill="var(--bg-app, #ffffff)" stroke={color} strokeWidth="1.8" />
    </svg>
  );
}

export function CheckIcon({ size = 14, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path d="M5 13l4 4L19 7" stroke={color} strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

export function SortIcon({ size = 14, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path d="M7 4v16M7 4l-3 3M7 4l3 3M17 20V4M17 20l-3-3M17 20l3-3" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

export function DeadlineIcon({ size = 14, color = '#d1453b' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <circle cx="12" cy="13" r="8" stroke={color} strokeWidth="1.8" />
      <path d="M12 9v4l2.5 2.5" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
      <path d="M5 3 2 6M19 3l3 3" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
      <path d="M6.5 19.5 4.5 21.5M17.5 19.5 19.5 21.5" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

/**
 * Returns semantic urgency color for a due date or deadline:
 * - Red (#d1453b): date/time has passed
 * - Yellow/Amber (#d97706): within the next 7 days
 * - Green (#058527): 7 or more days in the future
 */
export function getDateUrgencyColor(dateValue, fallbackColor = '#808080') {
  if (!dateValue || typeof dateValue !== 'string') return fallbackColor;
  const trimmed = dateValue.trim();
  if (!trimmed) return fallbackColor;

  const now = new Date();
  const todayStart = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  const oneWeekOut = todayStart + 7 * 86400000;

  // Date-only YYYY-MM-DD
  const dateOnlyMatch = /^(\d{4})-(\d{2})-(\d{2})$/.exec(trimmed);
  if (dateOnlyMatch) {
    const targetMs = new Date(
      Number(dateOnlyMatch[1]),
      Number(dateOnlyMatch[2]) - 1,
      Number(dateOnlyMatch[3])
    ).getTime();
    if (targetMs < todayStart) return '#d1453b';
    if (targetMs < oneWeekOut) return '#d97706';
    return '#058527';
  }

  // Date + time (ISO or space-separated)
  const normalized = trimmed.includes('T') ? trimmed : trimmed.replace(' ', 'T');
  const parsed = new Date(normalized);
  if (Number.isNaN(parsed.getTime())) return fallbackColor;

  const targetMs = parsed.getTime();
  if (targetMs < now.getTime()) return '#d1453b';
  if (targetMs < oneWeekOut) return '#d97706';
  return '#058527';
}

/**
 * Returns a human-readable tooltip for a due date or deadline, e.g.:
 * - "3 days overdue" / "Due today" / "5 days before due"
 * - "3 days past deadline" / "Deadline today" / "5 days before deadline"
 */
export function getDateUrgencyTooltip(dateValue, kind = 'due') {
  if (!dateValue || typeof dateValue !== 'string') return '';
  const trimmed = dateValue.trim();
  if (!trimmed) return '';

  const now = new Date();
  const todayStart = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  const isDeadline = kind === 'deadline';

  const dateOnlyMatch = /^(\d{4})-(\d{2})-(\d{2})$/.exec(trimmed);
  if (dateOnlyMatch) {
    const targetMs = new Date(
      Number(dateOnlyMatch[1]),
      Number(dateOnlyMatch[2]) - 1,
      Number(dateOnlyMatch[3])
    ).getTime();
    const diffDays = Math.round((targetMs - todayStart) / 86400000);
    if (diffDays < 0) {
      const d = Math.abs(diffDays);
      return isDeadline
        ? `${d} ${d === 1 ? 'day' : 'days'} past deadline`
        : `${d} ${d === 1 ? 'day' : 'days'} overdue`;
    }
    if (diffDays === 0) {
      return isDeadline ? 'Deadline today' : 'Due today';
    }
    return isDeadline
      ? `${diffDays} ${diffDays === 1 ? 'day' : 'days'} before deadline`
      : `${diffDays} ${diffDays === 1 ? 'day' : 'days'} before due`;
  }

  const normalized = trimmed.includes('T') ? trimmed : trimmed.replace(' ', 'T');
  const parsed = new Date(normalized);
  if (Number.isNaN(parsed.getTime())) return '';

  const targetDayStart = new Date(
    parsed.getFullYear(),
    parsed.getMonth(),
    parsed.getDate()
  ).getTime();
  const diffDays = Math.round((targetDayStart - todayStart) / 86400000);

  if (diffDays < 0) {
    const d = Math.abs(diffDays);
    return isDeadline
      ? `${d} ${d === 1 ? 'day' : 'days'} past deadline`
      : `${d} ${d === 1 ? 'day' : 'days'} overdue`;
  }
  if (diffDays === 0) {
    if (parsed.getTime() < now.getTime()) {
      return isDeadline ? 'Past deadline (earlier today)' : 'Overdue (earlier today)';
    }
    return isDeadline ? 'Deadline today' : 'Due today';
  }
  return isDeadline
    ? `${diffDays} ${diffDays === 1 ? 'day' : 'days'} before deadline`
    : `${diffDays} ${diffDays === 1 ? 'day' : 'days'} before due`;
}

/**
 * Splits a stored date or datetime string into { date: 'YYYY-MM-DD', time: 'HH:MM:SS' | '' }.
 */
export function splitDateTimeParts(raw) {
  if (!raw || typeof raw !== 'string') return { date: '', time: '' };
  const trimmed = raw.trim();
  const m = /^(\d{4}-\d{2}-\d{2})(?:[T ](\d{2}:\d{2})(?::(\d{2}))?)?/.exec(trimmed);
  if (!m) return { date: '', time: '' };
  const date = m[1];
  const time = m[2] ? `${m[2]}:${m[3] || '00'}` : '';
  return { date, time };
}

/**
 * Formats a date/datetime for UI rendering as "YYYY-MM-DD" or "YYYY-MM-DD HH:MM:SS" (without 'T').
 */
export function formatDisplayDateTime(dateStr, datetimeStr = null, timezoneStr = null) {
  const source = datetimeStr || dateStr;
  if (!source || typeof source !== 'string') return '';
  const { date, time } = splitDateTimeParts(source);
  if (!date) return source.replace('T', ' ');
  if (!time) return date;
  return timezoneStr ? `${date} ${time} (${timezoneStr})` : `${date} ${time}`;
}

export function GripIcon({ size = 14, color = 'var(--text-muted)' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" style={{ flexShrink: 0, opacity: 0.6 }}>
      <circle cx="9" cy="6" r="1.5" fill={color} />
      <circle cx="15" cy="6" r="1.5" fill={color} />
      <circle cx="9" cy="12" r="1.5" fill={color} />
      <circle cx="15" cy="12" r="1.5" fill={color} />
      <circle cx="9" cy="18" r="1.5" fill={color} />
      <circle cx="15" cy="18" r="1.5" fill={color} />
    </svg>
  );
}

export function MoreHorizontalIcon({ size = 16, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <circle cx="5" cy="12" r="2" fill={color} />
      <circle cx="12" cy="12" r="2" fill={color} />
      <circle cx="19" cy="12" r="2" fill={color} />
    </svg>
  );
}

export function EditIcon({ size = 15, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path
        d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function DuplicateIcon({ size = 15, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <rect x="9" y="9" width="13" height="13" rx="2" stroke={color} strokeWidth="1.8" />
      <path
        d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
      />
    </svg>
  );
}

export function MoveToIcon({ size = 15, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path
        d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M12 11l3 3m0 0l-3 3m3-3H8"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function SunIcon({ size = 16, color = '#eb8909' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <circle cx="12" cy="12" r="4.5" stroke={color} strokeWidth="1.8" />
      <path
        d="M12 2v2.5M12 19.5V22M4.22 4.22l1.77 1.77M18.01 18.01l1.77 1.77M2 12h2.5M19.5 12H22M4.22 19.78l1.77-1.77M18.01 5.99l1.77-1.77"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
      />
    </svg>
  );
}

export function LoungeIcon({ size = 16, color = '#246fe0' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path
        d="M7 9a3 3 0 0 1 3-3h4a3 3 0 0 1 3 3v5H7V9z"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M4 11a2 2 0 0 1 2-2h1v6H6a2 2 0 0 1-2-2v-2z"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M17 9h1a2 2 0 0 1 2 2v2a2 2 0 0 1-2 2h-1V9z"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M6 14h12v3a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1v-3z"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M7 18l-1 2.5M17 18l1 2.5"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
      />
    </svg>
  );
}

export function CalendarMonthIcon({ size = 16, color = '#692fc2' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <rect x="3" y="4" width="18" height="17" rx="2.5" stroke={color} strokeWidth="1.8" />
      <path d="M8 2.5v3M16 2.5v3M3 8.5h18" stroke={color} strokeWidth="1.8" strokeLinecap="round" />
      <circle cx="7.5" cy="12" r="1.1" fill={color} />
      <circle cx="12" cy="12" r="1.1" fill={color} />
      <circle cx="16.5" cy="12" r="1.1" fill={color} />
      <circle cx="7.5" cy="16" r="1.1" fill={color} />
      <circle cx="12" cy="16" r="1.1" fill={color} />
      <circle cx="16.5" cy="16" r="1.1" fill={color} />
    </svg>
  );
}

export function UserIcon({ size = 16, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <circle cx="12" cy="7" r="4" stroke={color} strokeWidth="1.8" />
      <path
        d="M5 21v-2a5 5 0 0 1 5-5h4a5 5 0 0 1 5 5v2"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
      />
    </svg>
  );
}

export function ShieldIcon({ size = 16, color = '#8b5cf6' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path
        d="M12 3L4 6.5v6c0 5 3.5 9.5 8 10.5 4.5-1 8-5.5 8-10.5v-6L12 3z"
        stroke={color}
        strokeWidth="1.8"
        strokeLinejoin="round"
      />
      <path
        d="M9 12l2 2 4-4"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function KeyIcon({ size = 16, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <circle cx="8" cy="15" r="4" stroke={color} strokeWidth="1.8" />
      <path
        d="M10.85 12.15L19 4M19 4h3v3M15 8l2 2"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function EyeIcon({ size = 16, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke={color} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
      <path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z" />
      <circle cx="12" cy="12" r="3" />
    </svg>
  );
}

export function UsersIcon({ size = 16, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path
        d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <circle cx="9" cy="7" r="4" stroke={color} strokeWidth="1.8" />
      <path
        d="M23 21v-2a4 4 0 0 0-3-3.87"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M16 3.13a4 4 0 0 1 0 7.75"
        stroke={color}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function ChevronDownIcon({ size = 12, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path
        d="M6 9l6 6 6-6"
        stroke={color}
        strokeWidth="2.5"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function UploadIcon({ size = 16, color = 'currentColor' }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
      <path
        d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"
        stroke={color}
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <polyline
        points="17 8 12 3 7 8"
        stroke={color}
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <line
        x1="12"
        y1="3"
        x2="12"
        y2="15"
        stroke={color}
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}




