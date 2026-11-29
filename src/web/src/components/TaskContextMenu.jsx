import React, { useState, useEffect, useMemo, useRef } from 'react';
import {
  InboxIcon,
  TodayCalendarIcon,
  UpcomingIcon,
  FiltersLabelsIcon,
  CompletedIcon,
  TrashIcon,
  SidebarToggleIcon,
  SearchIcon,
  PlusIcon,
  SyncIcon,
  PriorityFlagIcon,
  HashIcon,
  SubtaskIcon,
  ChevronIcon,
  WarningIcon,
  WorkspaceIcon,
  ViewOptionsIcon,
  CheckIcon,
  SortIcon,
  DeadlineIcon,
  GripIcon,
  MoreHorizontalIcon,
  EditIcon,
  DuplicateIcon,
  MoveToIcon,
  SunIcon,
  LoungeIcon,
  CalendarMonthIcon,
  BackCaretIcon,
  InstallAppIcon,
  UserIcon,
  UsersIcon,
  EyeIcon,
  ShieldIcon,
  KeyIcon,
  getProjectColor,
  PROJECT_COLORS,
  PROJECT_COLOR_META,
  PRIORITY_META,
} from '../icons';
import { IsoDateInput } from './IsoDateInput';
import { formatLocalDate } from './LabelSelectorPopover';

export function TaskContextMenu({
  menu,
  onClose,
  onEdit,
  onQuickUpdate,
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
  const [customDate, setCustomDate] = useState(menu.task?.dueDate || '');
  const [customDeadline, setCustomDeadline] = useState(menu.task?.deadline || '');
  const [coords, setCoords] = useState({ x: menu.x, y: menu.y });

  const task = menu.task;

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
        {/* Edit Action */}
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

        <div className="context-menu-divider" />

        {/* Priority Row */}
        <div className="context-menu-section-title">Priority</div>
        <div className="context-menu-priority-row">
          {[1, 2, 3, 4].map((p) => {
            const meta = PRIORITY_META[p];
            const isSelected = (task.priority || 4) === p;
            return (
              <button
                key={p}
                className={`context-priority-btn ${isSelected ? 'active' : ''}`}
                title={meta.label}
                onClick={() => {
                  onQuickUpdate(task.id, { priority: p });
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
            className={`context-schedule-btn ${task.dueDate === todayIso ? 'active' : ''}`}
            title={`Today (${todayIso})`}
            onClick={() => {
              onQuickUpdate(task.id, { dueDate: task.dueDate === todayIso ? '' : todayIso });
              onClose();
            }}
          >
            <TodayCalendarIcon size={16} color="#058527" />
          </button>

          <button
            className={`context-schedule-btn ${task.dueDate === tomorrowIso ? 'active' : ''}`}
            title={`Tomorrow (${tomorrowIso})`}
            onClick={() => {
              onQuickUpdate(task.id, { dueDate: task.dueDate === tomorrowIso ? '' : tomorrowIso });
              onClose();
            }}
          >
            <SunIcon size={16} color="#eb8909" />
          </button>

          <button
            className={`context-schedule-btn ${task.dueDate === weekendIso ? 'active' : ''}`}
            title={`This Weekend (${weekendIso})`}
            onClick={() => {
              onQuickUpdate(task.id, { dueDate: task.dueDate === weekendIso ? '' : weekendIso });
              onClose();
            }}
          >
            <LoungeIcon size={16} color="#246fe0" />
          </button>

          <button
            className={`context-schedule-btn ${task.dueDate === nextWeekIso ? 'active' : ''}`}
            title={`Next Week (${nextWeekIso})`}
            onClick={() => {
              onQuickUpdate(task.id, { dueDate: task.dueDate === nextWeekIso ? '' : nextWeekIso });
              onClose();
            }}
          >
            <CalendarMonthIcon size={16} color="#692fc2" />
          </button>

          <button
            className={`context-schedule-btn ${
              showScheduleSubmenu ||
              (task.dueDate &&
                task.dueDate !== todayIso &&
                task.dueDate !== tomorrowIso &&
                task.dueDate !== weekendIso &&
                task.dueDate !== nextWeekIso)
                ? 'active'
                : ''
            }`}
            style={{ flex: 1 }}
            title="More dates and recurrence options..."
            onClick={() => setShowScheduleSubmenu((prev) => !prev)}
          >
            <MoreHorizontalIcon size={16} color="var(--text-muted)" />
          </button>

          {task.dueDate && (
            <button
              className="context-schedule-btn"
              title="No date (clear schedule)"
              onClick={() => {
                onQuickUpdate(task.id, { dueDate: '' });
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
                value={customDate}
                onChange={(val) => setCustomDate(val)}
                onApply={(val) => {
                  if (val) {
                    onQuickUpdate(task.id, { dueDate: val });
                    onClose();
                  }
                }}
              />
              <button
                type="button"
                className="context-date-apply-btn"
                title="Apply date (Enter)"
                disabled={!customDate || !/^\d{4}-\d{2}-\d{2}$/.test(customDate)}
                onClick={() => {
                  if (customDate && /^\d{4}-\d{2}-\d{2}$/.test(customDate)) {
                    onQuickUpdate(task.id, { dueDate: customDate });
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
        <button
          className="context-menu-item"
          onClick={() => {
            if (onCustomRecurrence) onCustomRecurrence(task);
            onClose();
          }}
        >
          <span style={{ fontSize: 13, marginRight: 6 }}>🔁</span>
          <span>{task.due?.isRecurring ? `Repeat: ${task.due.string || 'Recurring'}` : 'Repeat...'}</span>
        </button>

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
                onMoveToProject(task.id, null);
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
                  onMoveToProject(task.id, proj.id);
                  onClose();
                }}
              >
                <HashIcon size={14} color={getProjectColor(proj.id)} />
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
          <DeadlineIcon size={15} color="#d1453b" />
          <span>Deadline{task.deadline ? ` (${task.deadline})` : '...'}</span>
          <ChevronIcon size={12} expanded={showDeadlineSubmenu} style={{ marginLeft: 'auto' }} />
        </button>

        {showDeadlineSubmenu && (
          <div className="context-menu-submenu" style={{ padding: '4px 8px' }}>
            <div className="context-date-picker-wrap">
              <IsoDateInput
                autoFocus
                value={customDeadline}
                onChange={(val) => setCustomDeadline(val)}
                onApply={(val) => {
                  onQuickUpdate(task.id, { deadline: val || '' });
                  onClose();
                }}
              />
              <button
                type="button"
                className="context-date-apply-btn"
                title="Apply deadline (Enter)"
                disabled={Boolean(customDeadline && !/^\d{4}-\d{2}-\d{2}$/.test(customDeadline))}
                onClick={() => {
                  if (!customDeadline || /^\d{4}-\d{2}-\d{2}$/.test(customDeadline)) {
                    onQuickUpdate(task.id, { deadline: customDeadline || '' });
                    onClose();
                  }
                }}
              >
                ✓
              </button>
              {task.deadline && (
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
                    onQuickUpdate(task.id, { deadline: '' });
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
            onDuplicate(task);
            onClose();
          }}
        >
          <DuplicateIcon size={15} />
          <span>Duplicate task</span>
        </button>

        <div className="context-menu-divider" />

        {/* Delete */}
        <button
          className="context-menu-item danger"
          onClick={() => {
            onDelete(task.id);
            onClose();
          }}
        >
          <TrashIcon size={15} color="#d1453b" />
          <span>Delete task</span>
        </button>
      </div>
    </>
  );
}

