import React, { useState, useEffect, useRef } from 'react';
import { formatRecurrenceRule } from '../recurrence';
import {
  InboxIcon,
  TodayCalendarIcon,
  TrashIcon,
  PriorityFlagIcon,
  AtIcon,
  ChevronIcon,
  DeadlineIcon,
  MoreHorizontalIcon,
  EditIcon,
  DuplicateIcon,
  MoveToIcon,
  SunIcon,
  LoungeIcon,
  CalendarMonthIcon,
  getProjectColor,
  getDateUrgencyColor,
  formatDisplayDateTime,
  splitDateTimeParts,
  PRIORITY_META,
} from '../icons';
import { IsoDateInput } from './IsoDateInput';
import { formatLocalDate } from './LabelSelectorPopover';

export function TaskContextMenu({
  menu,
  onClose,
  onEdit,
  onUpdateTask,
  onMoveToProject,
  onDuplicate,
  onDelete,
  onCustomRecurrence,
  projects = [],
}) {
  const menuRef = useRef(null);
  const [showMoveSubmenu, setShowMoveSubmenu] = useState(false);
  const [showDeadlineSubmenu, setShowDeadlineSubmenu] = useState(false);
  const [showScheduleSubmenu, setShowScheduleSubmenu] = useState(false);
  const task = menu.task;
  const targetTasks = menu.tasks?.length ? menu.tasks : [task];
  const targetIds = targetTasks.map((t) => t.id);
  const isMulti = targetTasks.length > 1;

  const firstPrio = targetTasks[0]?.priority || 4;
  const sharedPriority = targetTasks.every((t) => (t.priority || 4) === firstPrio)
    ? firstPrio
    : null;

  const firstDueDate = targetTasks[0]?.dueDate || '';
  const sharedDueDate = targetTasks.every((t) => (t.dueDate || '') === firstDueDate)
    ? firstDueDate
    : null;
  const hasAnyDue = targetTasks.some((t) => Boolean(t.dueDate));

  const firstDueStr = targetTasks[0]?.due?.datetime || targetTasks[0]?.dueDate || '';
  const sharedDueStr = targetTasks.every((t) => (t.due?.datetime || t.dueDate || '') === firstDueStr)
    ? firstDueStr
    : '';
  const firstDueTz = targetTasks[0]?.due?.timezone || '';
  const sharedDueTz = targetTasks.every((t) => (t.due?.timezone || '') === firstDueTz)
    ? firstDueTz
    : '';

  const firstDl = targetTasks[0]?.deadline || '';
  const sharedDeadline = targetTasks.every((t) => (t.deadline || '') === firstDl) ? firstDl : '';
  const hasAnyDeadline = targetTasks.some((t) => Boolean(t.deadline));

  const initialDueParts = splitDateTimeParts(sharedDueStr);
  const [customDate, setCustomDate] = useState(
    initialDueParts.time
      ? `${initialDueParts.date} ${initialDueParts.time}`
      : initialDueParts.date
  );
  const [customDateTz, setCustomDateTz] = useState(sharedDueTz);

  const initialDlParts = splitDateTimeParts(sharedDeadline);
  const [customDeadline, setCustomDeadline] = useState(
    initialDlParts.time
      ? `${initialDlParts.date} ${initialDlParts.time}`
      : initialDlParts.date
  );
  const [customDeadlineTz, setCustomDeadlineTz] = useState(
    typeof sharedDeadline === 'string' && sharedDeadline.trim().endsWith('Z') ? 'UTC' : ''
  );
  const [coords, setCoords] = useState({ x: menu.x, y: menu.y });

  // Viewport containment
  useEffect(() => {
    if (!menuRef.current) return;
    const rect = menuRef.current.getBoundingClientRect();
    let x = menu.x;
    let y = menu.y;
    if (x + rect.width > window.innerWidth - 12) {
      x = Math.max(12, window.innerWidth - rect.width - 12);
    }
    if (y + rect.height > window.innerHeight - 12) {
      y = Math.max(12, window.innerHeight - rect.height - 12);
    }
    setCoords({ x, y });
  }, [menu.x, menu.y, showMoveSubmenu, showDeadlineSubmenu, showScheduleSubmenu]);

  // Click outside & Escape key listeners
  useEffect(() => {
    const handleDown = (e) => {
      if (e.target.closest?.('.iso-picker-popup')) return;
      if (menuRef.current && !menuRef.current.contains(e.target)) {
        onClose();
      }
    };
    const handleKey = (e) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('mousedown', handleDown, true);
    window.addEventListener('keydown', handleKey);
    return () => {
      window.removeEventListener('mousedown', handleDown, true);
      window.removeEventListener('keydown', handleKey);
    };
  }, [onClose]);

  const now = new Date();
  const todayIso = formatLocalDate(now);
  const tomorrowDate = new Date(now);
  tomorrowDate.setDate(tomorrowDate.getDate() + 1);
  const tomorrowIso = formatLocalDate(tomorrowDate);

  const getWeekendIso = () => {
    const d = new Date(now);
    const day = d.getDay(); // 0 is Sun, 6 is Sat
    const diff = day === 6 ? 7 : (day === 0 ? 6 : 6 - day);
    d.setDate(d.getDate() + diff);
    return formatLocalDate(d);
  };
  const weekendIso = getWeekendIso();

  const getNextWeekIso = () => {
    const d = new Date(now);
    const day = d.getDay(); // 0 is Sun, 1 is Mon, 2 is Tue ... 6 is Sat
    // Monday of next week:
    // If today is Sunday (0), next Monday is +1 day
    // If today is Monday (1), next Monday is +7 days
    // If today is Tuesday (2), next Monday is +6 days
    // If today is Saturday (6), next Monday is +2 days
    const diff = day === 0 ? 1 : 8 - day;
    d.setDate(d.getDate() + diff);
    return formatLocalDate(d);
  };
  const nextWeekIso = getNextWeekIso();

  return (
    <>
      <div className="task-context-menu-backdrop" onClick={onClose} />
      <div
        ref={menuRef}
        className="task-context-menu"
        style={{ left: `${coords.x}px`, top: `${coords.y}px` }}
        onClick={(e) => e.stopPropagation()}
      >
        {/* Edit Action / Multi-select header */}
        {isMulti ? (
          <div className="context-menu-section-title" style={{ paddingTop: 6, paddingBottom: 4 }}>
            {targetTasks.length} tasks selected
          </div>
        ) : (
          <button
            className="context-menu-item"
            onClick={() => {
              onEdit(task.id);
              onClose();
            }}
          >
            <EditIcon size={15} />
            <span>Edit task</span>
          </button>
        )}

        <div className="context-menu-divider" />

        {/* Priority Row */}
        <div className="context-menu-section-title">Priority</div>
        <div className="context-menu-priority-row">
          {[1, 2, 3, 4].map((p) => {
            const meta = PRIORITY_META[p];
            const isSelected = sharedPriority === p;
            return (
              <button
                key={p}
                className={`context-priority-btn ${isSelected ? 'active' : ''}`}
                title={meta.label}
                onClick={() => {
                  onUpdateTask(targetIds, { priority: p });
                  onClose();
                }}
              >
                <PriorityFlagIcon priority={p} size={15} />
              </button>
            );
          })}
        </div>

        <div className="context-menu-divider" />

        {/* Schedule / Due Date (Icon only: Today, Tomorrow, Weekend, Next Week, ...) */}
        <div className="context-menu-section-title">Schedule</div>
        <div className="context-menu-schedule-row">
          <button
            className={`context-schedule-btn ${sharedDueDate === todayIso ? 'active' : ''}`}
            title={`Today (${todayIso})`}
            onClick={() => {
              onUpdateTask(targetIds, { dueDate: sharedDueDate === todayIso ? '' : todayIso });
              onClose();
            }}
          >
            <TodayCalendarIcon size={16} color="#058527" />
          </button>

          <button
            className={`context-schedule-btn ${sharedDueDate === tomorrowIso ? 'active' : ''}`}
            title={`Tomorrow (${tomorrowIso})`}
            onClick={() => {
              onUpdateTask(targetIds, {
                dueDate: sharedDueDate === tomorrowIso ? '' : tomorrowIso,
              });
              onClose();
            }}
          >
            <SunIcon size={16} color="#eb8909" />
          </button>

          <button
            className={`context-schedule-btn ${sharedDueDate === weekendIso ? 'active' : ''}`}
            title={`This Weekend (${weekendIso})`}
            onClick={() => {
              onUpdateTask(targetIds, {
                dueDate: sharedDueDate === weekendIso ? '' : weekendIso,
              });
              onClose();
            }}
          >
            <LoungeIcon size={16} color="#246fe0" />
          </button>

          <button
            className={`context-schedule-btn ${sharedDueDate === nextWeekIso ? 'active' : ''}`}
            title={`Next Week (${nextWeekIso})`}
            onClick={() => {
              onUpdateTask(targetIds, {
                dueDate: sharedDueDate === nextWeekIso ? '' : nextWeekIso,
              });
              onClose();
            }}
          >
            <CalendarMonthIcon size={16} color="#692fc2" />
          </button>

          <button
            className={`context-schedule-btn ${
              showScheduleSubmenu ||
              (sharedDueDate &&
                sharedDueDate !== todayIso &&
                sharedDueDate !== tomorrowIso &&
                sharedDueDate !== weekendIso &&
                sharedDueDate !== nextWeekIso)
                ? 'active'
                : ''
            }`}
            style={{ flex: 1 }}
            title="More dates and recurrence options..."
            onClick={() => setShowScheduleSubmenu((prev) => !prev)}
          >
            <MoreHorizontalIcon size={16} color="var(--text-muted)" />
          </button>

          {hasAnyDue && (
            <button
              className="context-schedule-btn"
              title="No date (clear schedule)"
              onClick={() => {
                onUpdateTask(targetIds, { dueDate: '', dueDatetime: '', dueTimezone: '' });
                onClose();
              }}
            >
              <span style={{ fontSize: 13, fontWeight: 'bold', color: 'var(--text-muted)' }}>✕</span>
            </button>
          )}
        </div>

        {/* Schedule Submenu with Custom Date Picker */}
        {showScheduleSubmenu && (
          <div className="context-menu-submenu" style={{ padding: '4px 8px' }}>
            <div className="context-date-picker-wrap">
              <IsoDateInput
                autoFocus
                enableTime
                value={customDate}
                timezone={customDateTz}
                onChange={(val, meta) => {
                  setCustomDate(val);
                  setCustomDateTz(meta?.timezone || '');
                }}
                onApply={(val, meta) => {
                  if (val) {
                    const parts = meta || splitDateTimeParts(val);
                    const nextUpdates = { dueDate: parts.date };
                    if (parts.time) {
                      nextUpdates.dueDatetime = `${parts.date}T${parts.time}`;
                      if (parts.timezone || targetTasks.some((t) => t.due?.timezone)) {
                        nextUpdates.dueTimezone = parts.timezone || '';
                      }
                    } else {
                      if (targetTasks.some((t) => t.due?.datetime)) nextUpdates.dueDatetime = '';
                      if (targetTasks.some((t) => t.due?.timezone)) nextUpdates.dueTimezone = '';
                    }
                    onUpdateTask(targetIds, nextUpdates);
                    onClose();
                  }
                }}
              />
              <button
                type="button"
                className="context-date-apply-btn"
                title="Apply date (Enter)"
                disabled={!splitDateTimeParts(customDate).date}
                onClick={() => {
                  const parts = splitDateTimeParts(customDate);
                  if (parts.date) {
                    const nextUpdates = { dueDate: parts.date };
                    if (parts.time) {
                      nextUpdates.dueDatetime = `${parts.date}T${parts.time}`;
                      if (customDateTz || targetTasks.some((t) => t.due?.timezone)) {
                        nextUpdates.dueTimezone = customDateTz || '';
                      }
                    } else {
                      if (targetTasks.some((t) => t.due?.datetime)) nextUpdates.dueDatetime = '';
                      if (targetTasks.some((t) => t.due?.timezone)) nextUpdates.dueTimezone = '';
                    }
                    onUpdateTask(targetIds, nextUpdates);
                    onClose();
                  }
                }}
              >
                ✓
              </button>
            </div>
          </div>
        )}

        {/* Recurrence / Repeat */}
        {!isMulti && (
          <button
            className="context-menu-item"
            onClick={() => {
              if (onCustomRecurrence) onCustomRecurrence(task);
              onClose();
            }}
          >
            <span style={{ fontSize: 13, marginRight: 6 }}>🔁</span>
            <span>
              {task.recurrence
                ? `Repeat: ${formatRecurrenceRule(task.recurrence) || 'Recurring'}`
                : 'Repeat...'}
            </span>
          </button>
        )}

        <div className="context-menu-divider" />

        {/* Move to Project */}
        <button
          className="context-menu-item"
          onClick={() => setShowMoveSubmenu((prev) => !prev)}
        >
          <MoveToIcon size={15} />
          <span>Move to project...</span>
          <ChevronIcon size={12} expanded={showMoveSubmenu} style={{ marginLeft: 'auto' }} />
        </button>

        {showMoveSubmenu && (
          <div className="context-menu-submenu">
            <button
              className="context-menu-item"
              onClick={() => {
                onMoveToProject(targetIds, null);
                onClose();
              }}
            >
              <InboxIcon size={14} color="#246fe0" />
              <span>Inbox</span>
            </button>
            {projects.map((proj) => (
              <button
                key={proj.id}
                className="context-menu-item"
                onClick={() => {
                  onMoveToProject(targetIds, proj.id);
                  onClose();
                }}
              >
                <AtIcon size={14} color={getProjectColor(proj.id)} />
                <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                  {proj.name}
                </span>
              </button>
            ))}
          </div>
        )}

        {/* Hard Deadline Submenu */}
        <button
          className="context-menu-item"
          onClick={() => setShowDeadlineSubmenu((prev) => !prev)}
        >
          <DeadlineIcon
            size={15}
            color={sharedDeadline ? getDateUrgencyColor(sharedDeadline, '#d1453b') : 'var(--text-muted)'}
          />
          <span>
            Deadline{sharedDeadline ? ` (${formatDisplayDateTime(sharedDeadline)})` : '...'}
          </span>
          <ChevronIcon size={12} expanded={showDeadlineSubmenu} style={{ marginLeft: 'auto' }} />
        </button>

        {showDeadlineSubmenu && (
          <div className="context-menu-submenu" style={{ padding: '4px 8px' }}>
            <div className="context-date-picker-wrap">
              <IsoDateInput
                autoFocus
                enableTime
                timezones={['UTC']}
                value={customDeadline}
                timezone={customDeadlineTz}
                onChange={(val, meta) => {
                  setCustomDeadline(val);
                  setCustomDeadlineTz(meta?.timezone || '');
                }}
                onApply={(val, meta) => {
                  if (!val) {
                    onUpdateTask(targetIds, { deadline: '' });
                  } else {
                    const parts = meta || splitDateTimeParts(val);
                    const formatted = parts.time
                      ? parts.timezone === 'UTC'
                        ? `${parts.date}T${parts.time}Z`
                        : `${parts.date} ${parts.time}`
                      : parts.date;
                    onUpdateTask(targetIds, { deadline: formatted });
                  }
                  onClose();
                }}
              />
              <button
                type="button"
                className="context-date-apply-btn"
                title="Apply deadline (Enter)"
                disabled={Boolean(customDeadline && !splitDateTimeParts(customDeadline).date)}
                onClick={() => {
                  if (!customDeadline) {
                    onUpdateTask(targetIds, { deadline: '' });
                    onClose();
                  } else {
                    const parts = splitDateTimeParts(customDeadline);
                    if (parts.date) {
                      const formatted = parts.time
                        ? customDeadlineTz === 'UTC'
                          ? `${parts.date}T${parts.time}Z`
                          : `${parts.date} ${parts.time}`
                        : parts.date;
                      onUpdateTask(targetIds, { deadline: formatted });
                      onClose();
                    }
                  }
                }}
              >
                ✓
              </button>
              {hasAnyDeadline && (
                <button
                  type="button"
                  className="context-date-apply-btn"
                  style={{
                    backgroundColor: 'transparent',
                    borderColor: 'var(--border-strong)',
                    color: 'var(--text-muted)',
                  }}
                  title="Clear deadline"
                  onClick={() => {
                    onUpdateTask(targetIds, { deadline: '' });
                    onClose();
                  }}
                >
                  ✕
                </button>
              )}
            </div>
          </div>
        )}

        {/* Duplicate */}
        <button
          className="context-menu-item"
          onClick={() => {
            onDuplicate(isMulti ? targetTasks : task);
            onClose();
          }}
        >
          <DuplicateIcon size={15} />
          <span>{isMulti ? `Duplicate ${targetTasks.length} tasks` : 'Duplicate task'}</span>
        </button>

        <div className="context-menu-divider" />

        {/* Delete */}
        <button
          className="context-menu-item danger"
          onClick={() => {
            onDelete(targetIds);
            onClose();
          }}
        >
          <TrashIcon size={15} color="#d1453b" />
          <span>{isMulti ? `Delete ${targetTasks.length} tasks` : 'Delete task'}</span>
        </button>
      </div>
    </>
  );
}

