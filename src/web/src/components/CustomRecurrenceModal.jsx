import React, { useState, useEffect, useMemo, useRef } from 'react';
import { Modal } from './Modal';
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

const WEEKDAYS = [
  { key: 'mon', label: 'M', title: 'Monday' },
  { key: 'tue', label: 'T', title: 'Tuesday' },
  { key: 'wed', label: 'W', title: 'Wednesday' },
  { key: 'thu', label: 'T', title: 'Thursday' },
  { key: 'fri', label: 'F', title: 'Friday' },
  { key: 'sat', label: 'S', title: 'Saturday' },
  { key: 'sun', label: 'S', title: 'Sunday' },
];

function getDaySuffix(n) {
  if (n >= 11 && n <= 13) return 'th';
  switch (n % 10) {
    case 1:
      return 'st';
    case 2:
      return 'nd';
    case 3:
      return 'rd';
    default:
      return 'th';
  }
}

function parseExistingRule(ruleStr, defaultDateStr) {
  const initial = {
    interval: 1,
    unit: 'weeks',
    weekdays: ['mon'],
    monthOption: 'day_of_month',
    monthDay: 1,
    monthNth: '1st',
    monthWeekday: 'monday',
    advanceMode: 'strict',
    endMode: 'never',
    untilDate: '',
  };

  const refDate = defaultDateStr ? new Date(defaultDateStr + 'T12:00:00Z') : new Date();
  const dayOfWeekIndex = refDate.getUTCDay(); // 0 is Sun, 1 is Mon...
  const weekdayKeys = ['sun', 'mon', 'tue', 'wed', 'thu', 'fri', 'sat'];
  initial.weekdays = [weekdayKeys[dayOfWeekIndex] || 'mon'];
  initial.monthDay = refDate.getUTCDate() || 1;

  if (!ruleStr || typeof ruleStr !== 'string') {
    return initial;
  }

  let s = ruleStr.trim();
  if (s.includes('!')) {
    initial.advanceMode = 'relative';
  }

  // Check until / ending
  const untilMatch = s.match(/(?:until|ending)\s+([0-9]{4}-[0-9]{2}-[0-9]{2})/i);
  if (untilMatch) {
    initial.endMode = 'on_date';
    initial.untilDate = untilMatch[1];
    s = s.replace(/(?:until|ending)\s+[0-9]{4}-[0-9]{2}-[0-9]{2}/i, '').trim();
  }

  const lower = s.toLowerCase();

  // Extract interval number
  const numMatch = lower.match(/every!?\s+(\d+)/);
  if (numMatch) {
    initial.interval = Math.max(1, parseInt(numMatch[1], 10) || 1);
  }

  // Check unit & specifics
  if (lower.includes('year')) {
    initial.unit = 'years';
  } else if (
    lower.includes('month') ||
    lower.includes('last day') ||
    /\b(?:1st|2nd|3rd|4th|last)\b/.test(lower)
  ) {
    initial.unit = 'months';
    if (lower.includes('last day')) {
      initial.monthOption = 'last_day';
    } else {
      const nthMatch = lower.match(
        /\b(1st|2nd|3rd|4th|last|first|second|third|fourth)\s+(monday|tuesday|wednesday|thursday|friday|saturday|sunday|mon|tue|wed|thu|fri|sat|sun)\b/
      );
      if (nthMatch) {
        initial.monthOption = 'nth_weekday';
        let nth = nthMatch[1];
        if (nth === 'first') nth = '1st';
        if (nth === 'second') nth = '2nd';
        if (nth === 'third') nth = '3rd';
        if (nth === 'fourth') nth = '4th';
        initial.monthNth = nth;
        let wd = nthMatch[2];
        if (wd === 'mon') wd = 'monday';
        if (wd === 'tue') wd = 'tuesday';
        if (wd === 'wed') wd = 'wednesday';
        if (wd === 'thu') wd = 'thursday';
        if (wd === 'fri') wd = 'friday';
        if (wd === 'sat') wd = 'saturday';
        if (wd === 'sun') wd = 'sunday';
        initial.monthWeekday = wd;
      } else {
        const dayMatch = lower.match(/\b(\d{1,2})(?:st|nd|rd|th)?\b/);
        if (dayMatch && !numMatch) {
          initial.monthOption = 'day_of_month';
          initial.monthDay = parseInt(dayMatch[1], 10);
        } else {
          initial.monthOption = 'day_of_month';
        }
      }
    }
  } else if (lower.includes('day') && !lower.includes('weekday') && !lower.includes('weekend')) {
    initial.unit = 'days';
  } else {
    // default to weeks
    initial.unit = 'weeks';
    if (lower.includes('weekday') || lower.includes('workday')) {
      initial.weekdays = ['mon', 'tue', 'wed', 'thu', 'fri'];
    } else if (lower.includes('weekend')) {
      initial.weekdays = ['sat', 'sun'];
    } else {
      const foundDays = [];
      ['mon', 'tue', 'wed', 'thu', 'fri', 'sat', 'sun'].forEach((d) => {
        if (new RegExp(`\\b${d}`, 'i').test(lower)) {
          foundDays.push(d);
        }
      });
      if (foundDays.length > 0) {
        initial.weekdays = foundDays;
      }
    }
  }

  return initial;
}

function generateRecurrenceRule(config) {
  const {
    interval,
    unit,
    weekdays,
    monthOption,
    monthDay,
    monthNth,
    monthWeekday,
    advanceMode,
    endMode,
    untilDate,
  } = config;
  const prefix = advanceMode === 'relative' ? 'every!' : 'every';
  const n = Math.max(1, parseInt(interval, 10) || 1);
  let base = '';

  if (unit === 'days') {
    base = n === 1 ? `${prefix} day` : `${prefix} ${n} days`;
  } else if (unit === 'weeks') {
    const daysList = weekdays && weekdays.length > 0 ? weekdays : ['mon'];
    const isAllWeekdays =
      daysList.length === 5 &&
      ['mon', 'tue', 'wed', 'thu', 'fri'].every((d) => daysList.includes(d));
    const isAllWeekends =
      daysList.length === 2 && ['sat', 'sun'].every((d) => daysList.includes(d));

    if (n === 1) {
      if (isAllWeekdays) {
        base = `${prefix} weekday`;
      } else if (isAllWeekends) {
        base = `${prefix} weekend`;
      } else if (daysList.length === 7) {
        base = `${prefix} day`;
      } else {
        base = `${prefix} ${daysList.join(', ')}`;
      }
    } else {
      base = `${prefix} ${n} weeks on ${daysList.join(', ')}`;
    }
  } else if (unit === 'months') {
    if (monthOption === 'last_day') {
      base =
        n === 1
          ? `${prefix} month on the last day`
          : `${prefix} ${n} months on the last day`;
    } else if (monthOption === 'nth_weekday') {
      base =
        n === 1
          ? `${prefix} ${monthNth} ${monthWeekday}`
          : `${prefix} ${n} months on the ${monthNth} ${monthWeekday}`;
    } else {
      const d = Math.min(31, Math.max(1, parseInt(monthDay, 10) || 1));
      const suffix = getDaySuffix(d);
      base =
        n === 1
          ? `${prefix} month on the ${d}${suffix}`
          : `${prefix} ${n} months on the ${d}${suffix}`;
    }
  } else if (unit === 'years') {
    base = n === 1 ? `${prefix} year` : `${prefix} ${n} years`;
  }

  if (endMode === 'on_date' && untilDate) {
    base = `${base} until ${untilDate}`;
  }

  return base;
}

export function CustomRecurrenceModal({ task, onClose, onSave }) {
  const [config, setConfig] = useState(() =>
    parseExistingRule(task?.due?.string, task?.dueDate)
  );

  const previewString = generateRecurrenceRule(config);

  const toggleWeekday = (dayKey) => {
    setConfig((prev) => {
      const current = prev.weekdays || [];
      const exists = current.includes(dayKey);
      if (exists) {
        if (current.length === 1) return prev;
        return { ...prev, weekdays: current.filter((d) => d !== dayKey) };
      } else {
        const order = ['mon', 'tue', 'wed', 'thu', 'fri', 'sat', 'sun'];
        const next = [...current, dayKey].sort(
          (a, b) => order.indexOf(a) - order.indexOf(b)
        );
        return { ...prev, weekdays: next };
      }
    });
  };

  const handleFormSubmit = (e) => {
    e.preventDefault();
    onSave(task.id, previewString);
    onClose();
  };

  const handleRemove = () => {
    onSave(task.id, '');
    onClose();
  };

  return (
    <Modal isOpen={Boolean(task)} onClose={onClose} className="recurrence-modal">
      <div className="modal-header">
          <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
            <span style={{ fontSize: 18 }}>🔁</span>
            <h2 className="modal-title">Custom repeat schedule</h2>
          </div>
          <button
            style={{
              background: 'none',
              border: 'none',
              cursor: 'pointer',
              fontSize: 18,
              color: 'var(--text-muted)',
            }}
            onClick={onClose}
          >
            ✕
          </button>
        </div>

        <form onSubmit={handleFormSubmit}>
          {/* Interval & Frequency Unit */}
          <div className="recurrence-form-section">
            <label className="recurrence-label">Repeat every</label>
            <div className="recurrence-interval-row">
              <input
                type="number"
                min="1"
                max="99"
                className="recurrence-input-num"
                value={config.interval}
                onChange={(e) =>
                  setConfig((prev) => ({
                    ...prev,
                    interval: Math.max(1, parseInt(e.target.value, 10) || 1),
                  }))
                }
              />
              <select
                className="recurrence-select"
                value={config.unit}
                onChange={(e) => setConfig((prev) => ({ ...prev, unit: e.target.value }))}
              >
                <option value="days">{config.interval === 1 ? 'day' : 'days'}</option>
                <option value="weeks">{config.interval === 1 ? 'week' : 'weeks'}</option>
                <option value="months">{config.interval === 1 ? 'month' : 'months'}</option>
                <option value="years">{config.interval === 1 ? 'year' : 'years'}</option>
              </select>
            </div>
          </div>

          {/* Weekly: Day Selection */}
          {config.unit === 'weeks' && (
            <div className="recurrence-form-section">
              <label className="recurrence-label">On days</label>
              <div className="recurrence-weekdays-row">
                {WEEKDAYS.map((wd) => {
                  const isSelected = (config.weekdays || []).includes(wd.key);
                  return (
                    <button
                      key={wd.key}
                      type="button"
                      className={`weekday-btn ${isSelected ? 'selected' : ''}`}
                      title={wd.title}
                      onClick={() => toggleWeekday(wd.key)}
                    >
                      {wd.label}
                    </button>
                  );
                })}
              </div>
              <div className="recurrence-quick-links">
                <button
                  type="button"
                  className="recurrence-link-btn"
                  onClick={() =>
                    setConfig((prev) => ({
                      ...prev,
                      weekdays: ['mon', 'tue', 'wed', 'thu', 'fri'],
                    }))
                  }
                >
                  Weekdays (Mon-Fri)
                </button>
                <button
                  type="button"
                  className="recurrence-link-btn"
                  onClick={() =>
                    setConfig((prev) => ({
                      ...prev,
                      weekdays: ['sat', 'sun'],
                    }))
                  }
                >
                  Weekends (Sat-Sun)
                </button>
                <button
                  type="button"
                  className="recurrence-link-btn"
                  onClick={() =>
                    setConfig((prev) => ({
                      ...prev,
                      weekdays: ['mon', 'tue', 'wed', 'thu', 'fri', 'sat', 'sun'],
                    }))
                  }
                >
                  All days
                </button>
              </div>
            </div>
          )}

          {/* Monthly: Specific Day / Ordinal Weekday / Last Day */}
          {config.unit === 'months' && (
            <div className="recurrence-form-section">
              <label className="recurrence-label">Repeat pattern</label>
              <div className="recurrence-radio-group">
                <label className="recurrence-radio-label">
                  <input
                    type="radio"
                    name="monthOption"
                    value="day_of_month"
                    checked={config.monthOption === 'day_of_month'}
                    onChange={() =>
                      setConfig((prev) => ({ ...prev, monthOption: 'day_of_month' }))
                    }
                  />
                  <span>
                    On day{' '}
                    <input
                      type="number"
                      min="1"
                      max="31"
                      disabled={config.monthOption !== 'day_of_month'}
                      style={{
                        width: 50,
                        padding: '2px 6px',
                        border: '1px solid var(--border-strong)',
                        borderRadius: 4,
                        textAlign: 'center',
                      }}
                      value={config.monthDay}
                      onChange={(e) =>
                        setConfig((prev) => ({
                          ...prev,
                          monthDay: Math.min(
                            31,
                            Math.max(1, parseInt(e.target.value, 10) || 1)
                          ),
                        }))
                      }
                    />{' '}
                    of the month
                  </span>
                </label>

                <label className="recurrence-radio-label">
                  <input
                    type="radio"
                    name="monthOption"
                    value="nth_weekday"
                    checked={config.monthOption === 'nth_weekday'}
                    onChange={() =>
                      setConfig((prev) => ({ ...prev, monthOption: 'nth_weekday' }))
                    }
                  />
                  <span
                    style={{
                      display: 'inline-flex',
                      alignItems: 'center',
                      gap: 6,
                      flexWrap: 'wrap',
                    }}
                  >
                    On the{' '}
                    <select
                      disabled={config.monthOption !== 'nth_weekday'}
                      value={config.monthNth}
                      onChange={(e) =>
                        setConfig((prev) => ({ ...prev, monthNth: e.target.value }))
                      }
                      style={{
                        padding: '2px 6px',
                        borderRadius: 4,
                        border: '1px solid var(--border-strong)',
                      }}
                    >
                      <option value="1st">1st</option>
                      <option value="2nd">2nd</option>
                      <option value="3rd">3rd</option>
                      <option value="4th">4th</option>
                      <option value="last">last</option>
                    </select>
                    <select
                      disabled={config.monthOption !== 'nth_weekday'}
                      value={config.monthWeekday}
                      onChange={(e) =>
                        setConfig((prev) => ({ ...prev, monthWeekday: e.target.value }))
                      }
                      style={{
                        padding: '2px 6px',
                        borderRadius: 4,
                        border: '1px solid var(--border-strong)',
                      }}
                    >
                      <option value="monday">Monday</option>
                      <option value="tuesday">Tuesday</option>
                      <option value="wednesday">Wednesday</option>
                      <option value="thursday">Thursday</option>
                      <option value="friday">Friday</option>
                      <option value="saturday">Saturday</option>
                      <option value="sunday">Sunday</option>
                    </select>
                  </span>
                </label>

                <label className="recurrence-radio-label">
                  <input
                    type="radio"
                    name="monthOption"
                    value="last_day"
                    checked={config.monthOption === 'last_day'}
                    onChange={() =>
                      setConfig((prev) => ({ ...prev, monthOption: 'last_day' }))
                    }
                  />
                  <span>On the last day of the month</span>
                </label>
              </div>
            </div>
          )}

          {/* Mode: Strict vs Completion Relative */}
          <div className="recurrence-form-section">
            <label className="recurrence-label">Recurrence mode</label>
            <div className="recurrence-radio-group">
              <label className="recurrence-radio-label">
                <input
                  type="radio"
                  name="advanceMode"
                  value="strict"
                  checked={config.advanceMode === 'strict'}
                  onChange={() => setConfig((prev) => ({ ...prev, advanceMode: 'strict' }))}
                />
                <div>
                  <strong>Strict recurrence (from due date)</strong>
                  <span className="recurrence-radio-desc">
                    Keeps the original cadence regardless of when you complete the task.
                  </span>
                </div>
              </label>

              <label className="recurrence-radio-label">
                <input
                  type="radio"
                  name="advanceMode"
                  value="relative"
                  checked={config.advanceMode === 'relative'}
                  onChange={() =>
                    setConfig((prev) => ({ ...prev, advanceMode: 'relative' }))
                  }
                />
                <div>
                  <strong>Completion relative (every!)</strong>
                  <span className="recurrence-radio-desc">
                    Reschedules relative to the day you mark the task complete.
                  </span>
                </div>
              </label>
            </div>
          </div>

          {/* Ending / Cutoff */}
          <div className="recurrence-form-section">
            <label className="recurrence-label">Ends</label>
            <div className="recurrence-radio-group">
              <label className="recurrence-radio-label">
                <input
                  type="radio"
                  name="endMode"
                  value="never"
                  checked={config.endMode === 'never'}
                  onChange={() => setConfig((prev) => ({ ...prev, endMode: 'never' }))}
                />
                <span>Never ends</span>
              </label>

              <label className="recurrence-radio-label">
                <input
                  type="radio"
                  name="endMode"
                  value="on_date"
                  checked={config.endMode === 'on_date'}
                  onChange={() => setConfig((prev) => ({ ...prev, endMode: 'on_date' }))}
                />
                <span style={{ display: 'inline-flex', alignItems: 'center', gap: 8 }}>
                  <span>On date:</span>
                  <IsoDateInput
                    disabled={config.endMode !== 'on_date'}
                    value={config.untilDate}
                    onChange={(val) =>
                      setConfig((prev) => ({ ...prev, untilDate: val }))
                    }
                  />
                </span>
              </label>
            </div>
          </div>

          {/* Live Preview Box */}
          <div className="recurrence-preview-box">
            <div className="recurrence-preview-title">Generated Rule Preview</div>
            <div className="recurrence-preview-badge">
              <span style={{ fontSize: 13 }}>🔁</span>
              <span>{previewString}</span>
            </div>
          </div>

          {/* Actions */}
          <div className="recurrence-footer">
            {task?.due?.isRecurring ? (
              <button
                type="button"
                className="chip-btn"
                style={{ color: '#d1453b', borderColor: '#d1453b', fontSize: 13 }}
                onClick={handleRemove}
              >
                Remove recurrence
              </button>
            ) : (
              <div />
            )}
            <div className="recurrence-footer-right">
              <button type="button" className="chip-btn" onClick={onClose}>
                Cancel
              </button>
              <button
                type="submit"
                className="btn-primary"
                style={{ padding: '8px 16px', fontSize: 13, fontWeight: 600 }}
              >
                Save
              </button>
            </div>
          </div>
        </form>
    </Modal>
  );
}

