import React, { useState, useEffect, useRef } from 'react';
import {
  PlusIcon,
  AtIcon,
  InboxIcon,
  TodayCalendarIcon,
  PRIORITY_META,
} from '../icons';
import { LabelSelectorPopover, formatLocalDate } from './LabelSelectorPopover';
import { IsoDateInput } from './IsoDateInput';

export function TaskComposer({
  mode = 'inline', // 'inline' | 'modal'
  projects = [],
  currentProject = null,
  allLabels = [],
  labelColorMap = {},
  initialProjectId = '',
  handleCreateWorkspaceLabel,
  onSubmit,
  onCancel,
  autoFocus = true,
}) {
  const [title, setTitle] = useState('');
  const [description, setDescription] = useState('');
  const [priority, setPriority] = useState(4);
  const [projectId, setProjectId] = useState(
    currentProject ? currentProject.id : (initialProjectId || '')
  );
  const [dueDate, setDueDate] = useState('');
  const [labels, setLabels] = useState([]);
  const [isLabelSelectorOpen, setIsLabelSelectorOpen] = useState(false);
  const [isDatePickerOpen, setIsDatePickerOpen] = useState(false);
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [isClosing, setIsClosing] = useState(false);
  const [error, setError] = useState(null);

  const composerRef = useRef(null);
  const titleInputRef = useRef(null);
  const labelTriggerBtnRef = useRef(null);
  const labelSelectorRef = useRef(null);
  const datePickerRef = useRef(null);
  const dateTriggerBtnRef = useRef(null);
  const closingTimerRef = useRef(null);

  useEffect(() => {
    return () => {
      if (closingTimerRef.current) clearTimeout(closingTimerRef.current);
    };
  }, []);

  useEffect(() => {
    if (currentProject) {
      setProjectId(currentProject.id);
    } else if (initialProjectId) {
      setProjectId(initialProjectId);
    }
  }, [currentProject, initialProjectId]);

  useEffect(() => {
    if (autoFocus) {
      const timer = setTimeout(() => {
        titleInputRef.current?.focus({ preventScroll: true });
      }, 50);
      return () => clearTimeout(timer);
    }
  }, [autoFocus]);

  useEffect(() => {
    if (mode === 'inline') {
      const scrollTimer = setTimeout(() => {
        if (!composerRef.current) return;
        const rect = composerRef.current.getBoundingClientRect();
        const viewportHeight = window.innerHeight || document.documentElement.clientHeight;
        const blockAlign = rect.height > viewportHeight - 60 ? 'start' : 'end';
        composerRef.current.scrollIntoView({
          behavior: 'smooth',
          block: blockAlign,
        });
      }, 50);
      return () => clearTimeout(scrollTimer);
    }
  }, [mode]);

  useEffect(() => {
    if (!isDatePickerOpen) return;
    const handleDown = (e) => {
      if (
        datePickerRef.current &&
        !datePickerRef.current.contains(e.target) &&
        dateTriggerBtnRef.current &&
        !dateTriggerBtnRef.current.contains(e.target)
      ) {
        setIsDatePickerOpen(false);
      }
    };
    document.addEventListener('pointerdown', handleDown);
    return () => document.removeEventListener('pointerdown', handleDown);
  }, [isDatePickerOpen]);

  const triggerClose = () => {
    if (isClosing) return;
    if (mode === 'inline') {
      setIsClosing(true);
      if (closingTimerRef.current) clearTimeout(closingTimerRef.current);
      closingTimerRef.current = setTimeout(() => {
        onCancel?.();
      }, 200);
    } else {
      onCancel?.();
    }
  };

  const handleKeyDown = (e) => {
    if (e.key === 'Escape') {
      if (isLabelSelectorOpen) {
        setIsLabelSelectorOpen(false);
        e.stopPropagation();
      } else if (isDatePickerOpen) {
        setIsDatePickerOpen(false);
        e.stopPropagation();
      } else {
        e.preventDefault();
        triggerClose();
      }
    } else if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      handleFormSubmit(e);
    }
  };

  const handleTitleKeyDown = (e) => {
    if (e.key === 'Enter' && !e.shiftKey && !e.ctrlKey && !e.metaKey) {
      e.preventDefault();
      handleFormSubmit(e);
    } else {
      handleKeyDown(e);
    }
  };

  const handleToggleLabel = (labelName) => {
    setLabels((prev) =>
      prev.includes(labelName)
        ? prev.filter((l) => l !== labelName)
        : [...prev, labelName]
    );
  };

  const handleFormSubmit = async (e) => {
    if (e && e.preventDefault) e.preventDefault();
    const cleanTitle = title.trim();
    if (!cleanTitle || isSubmitting || isClosing) return;

    setIsSubmitting(true);
    setError(null);

    const finalProjectId = (mode === 'inline' && currentProject)
      ? currentProject.id
      : (projectId || null);

    try {
      await onSubmit({
        title: cleanTitle,
        description: description.trim(),
        priority,
        projectId: finalProjectId,
        dueDate: dueDate || null,
        labels,
      });

      if (mode === 'inline') {
        setIsClosing(true);
        if (closingTimerRef.current) clearTimeout(closingTimerRef.current);
        closingTimerRef.current = setTimeout(() => {
          onCancel?.();
        }, 200);
      } else {
        setIsSubmitting(false);
      }
    } catch (err) {
      setError(err.message || 'Failed to create task.');
      setIsSubmitting(false);
    }
  };

  const now = new Date();
  const todayIso = formatLocalDate(now);
  const tomorrowDate = new Date(now);
  tomorrowDate.setDate(tomorrowDate.getDate() + 1);
  const tomorrowIso = formatLocalDate(tomorrowDate);

  const getWeekendIso = () => {
    const d = new Date(now);
    const day = d.getDay();
    const diff = day === 6 ? 7 : (day === 0 ? 6 : 6 - day);
    d.setDate(d.getDate() + diff);
    return formatLocalDate(d);
  };
  const weekendIso = getWeekendIso();

  const getNextWeekIso = () => {
    const d = new Date(now);
    const day = d.getDay();
    const diff = (8 - day) % 7 || 7;
    d.setDate(d.getDate() + diff);
    return formatLocalDate(d);
  };
  const nextWeekIso = getNextWeekIso();

  const getDateBadge = () => {
    if (!dueDate) return { label: 'Due date', color: 'var(--text-muted)', isSet: false };
    if (dueDate === todayIso) return { label: 'Today', color: '#058527', isSet: true };
    if (dueDate === tomorrowIso) return { label: 'Tomorrow', color: '#eb8909', isSet: true };
    if (dueDate < todayIso) return { label: dueDate, color: '#dc2626', isSet: true };
    return { label: dueDate, color: '#2563eb', isSet: true };
  };
  const dateBadge = getDateBadge();

  // In project view, inline task editor hides project selector; global modal always shows it
  const showProjectSelector = mode === 'modal' || !currentProject;

  return (
    <div
      ref={composerRef}
      className={`task-composer ${mode === 'modal' ? 'task-composer-modal' : 'task-composer-inline'} ${isClosing ? 'task-composer-closing' : ''}`}
      onKeyDown={handleKeyDown}
    >
      {error && (
        <div className="task-composer-error">
          {error}
        </div>
      )}

      {/* Task Title Input */}
      <div className="task-composer-title-row">
        <input
          ref={titleInputRef}
          type="text"
          className="task-composer-title-input"
          placeholder="Task name"
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          onKeyDown={handleTitleKeyDown}
          disabled={isSubmitting}
        />
      </div>

      {/* Description Textarea */}
      <div className="task-composer-desc-row">
        <textarea
          className="task-composer-desc-textarea"
          placeholder="Description"
          value={description}
          onChange={(e) => setDescription(e.target.value)}
          rows={mode === 'modal' ? 3 : 2}
          disabled={isSubmitting}
        />
      </div>

      {/* Metadata Chips Toolbar (Date, Priority, Labels) */}
      <div className="task-composer-chips-row">
        {/* Due Date Chip */}
        <div style={{ position: 'relative' }}>
          <button
            ref={dateTriggerBtnRef}
            type="button"
            className={`chip-btn task-composer-chip ${dateBadge.isSet ? 'chip-active' : ''}`}
            style={dateBadge.isSet ? { color: dateBadge.color, borderColor: `${dateBadge.color}66` } : {}}
            onClick={() => setIsDatePickerOpen((v) => !v)}
            title="Set due date"
          >
            <TodayCalendarIcon size={14} color={dateBadge.color} />
            <span>{dateBadge.label}</span>
            {dateBadge.isSet && (
              <span
                className="chip-clear-btn"
                onClick={(e) => {
                  e.stopPropagation();
                  setDueDate('');
                }}
                title="Remove due date"
              >
                ×
              </span>
            )}
          </button>

          {isDatePickerOpen && (
            <div ref={datePickerRef} className="task-composer-date-popover">
              <button
                type="button"
                className="date-preset-item"
                onClick={() => {
                  setDueDate(todayIso);
                  setIsDatePickerOpen(false);
                }}
              >
                <TodayCalendarIcon size={14} color="#058527" />
                <span className="preset-name">Today</span>
                <span className="preset-sub">{new Intl.DateTimeFormat('en-US', { weekday: 'short' }).format(now)}</span>
              </button>
              <button
                type="button"
                className="date-preset-item"
                onClick={() => {
                  setDueDate(tomorrowIso);
                  setIsDatePickerOpen(false);
                }}
              >
                <TodayCalendarIcon size={14} color="#eb8909" />
                <span className="preset-name">Tomorrow</span>
                <span className="preset-sub">{new Intl.DateTimeFormat('en-US', { weekday: 'short' }).format(tomorrowDate)}</span>
              </button>
              <button
                type="button"
                className="date-preset-item"
                onClick={() => {
                  setDueDate(weekendIso);
                  setIsDatePickerOpen(false);
                }}
              >
                <TodayCalendarIcon size={14} color="#2563eb" />
                <span className="preset-name">This Weekend</span>
                <span className="preset-sub">Sat</span>
              </button>
              <button
                type="button"
                className="date-preset-item"
                onClick={() => {
                  setDueDate(nextWeekIso);
                  setIsDatePickerOpen(false);
                }}
              >
                <TodayCalendarIcon size={14} color="#7c3aed" />
                <span className="preset-name">Next Week</span>
                <span className="preset-sub">Mon</span>
              </button>

              <div className="date-picker-divider" />

              <div style={{ padding: '6px 8px' }}>
                <IsoDateInput
                  value={dueDate}
                  onChange={(d) => {
                    setDueDate(d);
                    if (d) setIsDatePickerOpen(false);
                  }}
                  placeholder="YYYY-MM-DD"
                  className="chip-btn"
                  style={{ width: '100%', fontSize: 12 }}
                />
              </div>

              {dueDate && (
                <button
                  type="button"
                  className="date-preset-clear"
                  onClick={() => {
                    setDueDate('');
                    setIsDatePickerOpen(false);
                  }}
                >
                  Clear date
                </button>
              )}
            </div>
          )}
        </div>

        {/* Priority Selector Chip */}
        <div style={{ position: 'relative' }}>
          <select
            className={`chip-btn task-composer-chip ${priority < 4 ? 'chip-active' : ''}`}
            value={priority}
            onChange={(e) => setPriority(Number(e.target.value))}
            title="Set priority"
            style={
              priority < 4
                ? {
                    color: PRIORITY_META[priority].color,
                    borderColor: `${PRIORITY_META[priority].color}66`,
                    backgroundColor: PRIORITY_META[priority].bg,
                  }
                : {}
            }
          >
            <option value={1}>🚩 P1 Urgent</option>
            <option value={2}>🚩 P2 High</option>
            <option value={3}>🚩 P3 Medium</option>
            <option value={4}>⚐ Priority 4</option>
          </select>
        </div>

        {/* Labels Chip */}
        <div
          className="inline-labels-container"
          style={{
            position: 'relative',
            display: 'inline-flex',
            alignItems: 'center',
            gap: 4,
            flexWrap: 'wrap',
          }}
        >
          {labels.map((l) => {
            const color = labelColorMap[l.toLowerCase()];
            return (
              <span
                key={l}
                className="task-tag"
                style={{
                  cursor: 'pointer',
                  ...(color
                    ? {
                        color,
                        borderColor: `${color}55`,
                        backgroundColor: `${color}18`,
                      }
                    : {}),
                }}
                title="Click to remove label"
                onClick={() => handleToggleLabel(l)}
              >
                #{l} <span className="task-tag-remove">×</span>
              </span>
            );
          })}

          <button
            ref={labelTriggerBtnRef}
            className="chip-btn task-composer-chip label-picker-trigger"
            type="button"
            onClick={() => setIsLabelSelectorOpen((v) => !v)}
            title="Assign labels"
          >
            <PlusIcon size={12} />
            <span>{labels.length > 0 ? 'Add label' : 'Labels'}</span>
          </button>

          {isLabelSelectorOpen && (
            <LabelSelectorPopover
              popoverRef={labelSelectorRef}
              align="left"
              selectedLabels={labels}
              allLabels={allLabels}
              onToggleLabel={handleToggleLabel}
              onCreateLabel={async (name, color) => {
                if (handleCreateWorkspaceLabel) {
                  const created = await handleCreateWorkspaceLabel(name, color);
                  if (created) {
                    setLabels((prev) =>
                      prev.includes(created) ? prev : [...prev, created]
                    );
                  }
                }
              }}
              onClose={() => setIsLabelSelectorOpen(false)}
            />
          )}
        </div>
      </div>

      {/* Bottom Action Bar */}
      <div className="task-composer-bottom-bar">
        {/* Left: Project Selector (if allowed) */}
        <div className="task-composer-bottom-left">
          {showProjectSelector ? (
            <div
              className="task-composer-project-wrapper"
              style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}
            >
              {!projectId ? (
                <InboxIcon size={13} color="#246fe0" />
              ) : (
                <AtIcon size={13} color="var(--text-muted)" />
              )}
              <select
                className="chip-btn task-composer-project-select"
                value={projectId}
                onChange={(e) => setProjectId(e.target.value)}
                title="Select project"
              >
                <option value="">Inbox</option>
                {projects.map((p) => (
                  <option key={p.id} value={p.id}>
                    @ {p.name}
                  </option>
                ))}
              </select>
            </div>
          ) : (
            <div style={{ fontSize: 12, color: 'var(--text-muted)', display: 'flex', alignItems: 'center', gap: 4 }}>
              <AtIcon size={12} />
              <span>{currentProject?.name}</span>
            </div>
          )}
        </div>

        {/* Right: Actions */}
        <div className="task-composer-bottom-right">
          <button
            type="button"
            className="btn-secondary task-composer-cancel-btn"
            onClick={triggerClose}
            disabled={isSubmitting || isClosing}
          >
            Cancel
          </button>
          <button
            type="button"
            className="btn-primary task-composer-submit-btn"
            onClick={handleFormSubmit}
            disabled={!title.trim() || isSubmitting || isClosing}
          >
            {isSubmitting ? 'Adding...' : 'Add task'}
          </button>
        </div>
      </div>
    </div>
  );
}
