import React, { useState } from 'react';
import { Modal } from './Modal';
import { IsoDateInput } from './IsoDateInput';
import { formatRecurrenceRule } from '../recurrence';

const WEEKDAYS = [
  { key: 'Mon', label: 'M', title: 'Monday' },
  { key: 'Tue', label: 'T', title: 'Tuesday' },
  { key: 'Wed', label: 'W', title: 'Wednesday' },
  { key: 'Thu', label: 'T', title: 'Thursday' },
  { key: 'Fri', label: 'F', title: 'Friday' },
  { key: 'Sat', label: 'S', title: 'Saturday' },
  { key: 'Sun', label: 'S', title: 'Sunday' },
];

const WEEKDAY_FULL_MAP = {
  Mon: 'monday',
  Tue: 'tuesday',
  Wed: 'wednesday',
  Thu: 'thursday',
  Fri: 'friday',
  Sat: 'saturday',
  Sun: 'sunday',
};

const FULL_TO_WEEKDAY = {
  monday: 'Mon',
  tuesday: 'Tue',
  wednesday: 'Wed',
  thursday: 'Thu',
  friday: 'Fri',
  saturday: 'Sat',
  sunday: 'Sun',
};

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

function configFromRule(rule, defaultDateStr) {
  const refDate = defaultDateStr ? new Date(defaultDateStr + 'T12:00:00Z') : new Date();
  const weekdayKeys = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
  const initial = {
    interval: 1,
    unit: 'weeks',
    weekdays: [weekdayKeys[refDate.getUTCDay()] || 'Mon'],
    monthOption: 'day_of_month',
    monthDay: refDate.getUTCDate() || 1,
    monthNth: '1st',
    monthWeekday: 'monday',
    yearMonth: refDate.getUTCMonth() + 1 || 1,
    yearDay: refDate.getUTCDate() || 1,
    advanceMode: 'strict',
    endMode: 'never',
    untilDate: '',
  };

  if (!rule || typeof rule !== 'object' || !rule.type) {
    return initial;
  }

  initial.advanceMode = rule.is_relative ? 'relative' : 'strict';
  if (rule.until) {
    initial.endMode = 'on_date';
    initial.untilDate = rule.until;
  }
  initial.interval = Math.max(1, Number(rule.interval) || 1);

  switch (rule.type) {
    case 'daily':
      initial.unit = 'days';
      break;
    case 'weekdays':
      initial.unit = 'weeks';
      initial.weekdays = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri'];
      break;
    case 'weekends':
      initial.unit = 'weeks';
      initial.weekdays = ['Sat', 'Sun'];
      break;
    case 'weekly':
      initial.unit = 'weeks';
      if (Array.isArray(rule.days_of_week) && rule.days_of_week.length > 0) {
        initial.weekdays = rule.days_of_week;
      }
      break;
    case 'monthly':
      initial.unit = 'months';
      initial.monthOption = 'day_of_month';
      break;
    case 'monthly_day':
      initial.unit = 'months';
      initial.monthOption = 'day_of_month';
      initial.monthDay = Number(rule.day) || initial.monthDay;
      break;
    case 'monthly_last_day':
      initial.unit = 'months';
      initial.monthOption = 'last_day';
      break;
    case 'monthly_nth_weekday':
      initial.unit = 'months';
      initial.monthOption = 'nth_weekday';
      initial.monthNth =
        rule.nth === -1 ? 'last' : `${rule.nth}${getDaySuffix(Number(rule.nth) || 1)}`;
      initial.monthWeekday = WEEKDAY_FULL_MAP[rule.weekday] || 'monday';
      break;
    case 'yearly':
      initial.unit = 'years';
      break;
    case 'yearly_month_day':
      initial.unit = 'years';
      initial.yearMonth = Number(rule.month) || initial.yearMonth;
      initial.yearDay = Number(rule.day) || initial.yearDay;
      break;
    default:
      break;
  }

  return initial;
}

function buildRecurrenceRule(config) {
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
  const is_relative = advanceMode === 'relative';
  const n = Math.max(1, parseInt(interval, 10) || 1);
  let rule;

  if (unit === 'days') {
    rule = { type: 'daily', interval: n, is_relative };
  } else if (unit === 'weeks') {
    const daysList = weekdays && weekdays.length > 0 ? weekdays : ['Mon'];
    const isAllWeekdays =
      daysList.length === 5 &&
      ['Mon', 'Tue', 'Wed', 'Thu', 'Fri'].every((d) => daysList.includes(d));
    const isAllWeekends =
      daysList.length === 2 && ['Sat', 'Sun'].every((d) => daysList.includes(d));

    if (n === 1 && isAllWeekdays) {
      rule = { type: 'weekdays', is_relative };
    } else if (n === 1 && isAllWeekends) {
      rule = { type: 'weekends', is_relative };
    } else if (n === 1 && daysList.length === 7) {
      rule = { type: 'daily', interval: 1, is_relative };
    } else {
      rule = { type: 'weekly', interval: n, days_of_week: daysList, is_relative };
    }
  } else if (unit === 'months') {
    if (monthOption === 'last_day') {
      rule = { type: 'monthly_last_day', interval: n, is_relative };
    } else if (monthOption === 'nth_weekday') {
      const nth = monthNth === 'last' ? -1 : parseInt(monthNth, 10) || 1;
      const weekday = FULL_TO_WEEKDAY[monthWeekday] || 'Mon';
      rule = { type: 'monthly_nth_weekday', interval: n, nth, weekday, is_relative };
    } else {
      const day = Math.min(31, Math.max(1, parseInt(monthDay, 10) || 1));
      rule = { type: 'monthly_day', interval: n, day, is_relative };
    }
  } else {
    rule = { type: 'yearly', interval: n, is_relative };
  }

  if (endMode === 'on_date' && untilDate) {
    rule.until = untilDate;
  }

  return rule;
}

export function CustomRecurrenceModal({ task, onClose, onSave }) {
  const [config, setConfig] = useState(() =>
    configFromRule(task?.recurrence, task?.dueDate)
  );

  const previewRule = buildRecurrenceRule(config);
  const previewString = formatRecurrenceRule(previewRule);

  const toggleWeekday = (dayKey) => {
    setConfig((prev) => {
      const current = prev.weekdays || [];
      const exists = current.includes(dayKey);
      if (exists) {
        if (current.length === 1) return prev;
        return { ...prev, weekdays: current.filter((d) => d !== dayKey) };
      } else {
        const order = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
        const next = [...current, dayKey].sort(
          (a, b) => order.indexOf(a) - order.indexOf(b)
        );
        return { ...prev, weekdays: next };
      }
    });
  };

  const handleFormSubmit = (e) => {
    e.preventDefault();
    onSave(task.id, previewRule);
    onClose();
  };

  const handleRemove = () => {
    onSave(task.id, null);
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
            {task?.recurrence ? (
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

