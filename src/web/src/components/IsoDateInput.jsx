import React, { useState, useEffect, useRef, useMemo } from 'react';
import { createPortal } from 'react-dom';
import { TodayCalendarIcon } from '../icons';

const DATE_ONLY_RE = /^\d{4}-\d{2}-\d{2}$/;
const TIME_RE = /^([01]?\d|2[0-3]):([0-5]\d)(?::([0-5]\d))?$/;
const DATETIME_RE = /^(\d{4}-\d{2}-\d{2})[T ](\d{2}:\d{2})(?::(\d{2}))?$/;

function normalizeTimeText(raw) {
  if (!raw) return '';
  const trimmed = raw.trim();
  const m = TIME_RE.exec(trimmed);
  if (!m) return null;
  const hh = m[1].padStart(2, '0');
  const mm = m[2];
  const ss = m[3] || '00';
  return `${hh}:${mm}:${ss}`;
}

function splitInputValue(val) {
  if (!val || typeof val !== 'string') return { date: '', time: '' };
  const trimmed = val.trim();
  if (DATE_ONLY_RE.test(trimmed)) return { date: trimmed, time: '' };
  const m = DATETIME_RE.exec(trimmed);
  if (m) {
    return { date: m[1], time: `${m[2]}:${m[3] || '00'}` };
  }
  return { date: '', time: '' };
}

function formatYmd(year, monthIdx, day) {
  const y = String(year).padStart(4, '0');
  const m = String(monthIdx + 1).padStart(2, '0');
  const d = String(day).padStart(2, '0');
  return `${y}-${m}-${d}`;
}

const MONTH_NAMES = [
  'January', 'February', 'March', 'April', 'May', 'June',
  'July', 'August', 'September', 'October', 'November', 'December',
];

const WEEKDAYS = ['Su', 'Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa'];

const DEFAULT_TIMEZONES = [
  'UTC',
  'America/Los_Angeles',
  'America/Denver',
  'America/Chicago',
  'America/New_York',
  'Europe/London',
  'Europe/Paris',
  'Asia/Tokyo',
  'Australia/Sydney',
];

export function IsoDateInput({
  value = '',
  timezone = '',
  timezones = DEFAULT_TIMEZONES,
  onChange,
  onApply,
  onKeyDown,
  autoFocus = false,
  disabled = false,
  enableTime = false,
  placeholder,
  className = '',
  style = {},
}) {
  const initial = splitInputValue(value);
  const [text, setText] = useState(
    initial.time ? `${initial.date} ${initial.time}` : initial.date
  );
  const [tzValue, setTzValue] = useState(timezone || '');
  const [isOpen, setIsOpen] = useState(false);
  const [popupCoords, setPopupCoords] = useState({ left: 0, top: 0 });

  // Draft state inside the popup (only committed on Done / Enter / single-click date-only)
  const [draftDate, setDraftDate] = useState(initial.date);
  const [draftTime, setDraftTime] = useState(initial.time);
  const [draftTz, setDraftTz] = useState(timezone || '');

  const now = new Date();
  const initialDateObj = initial.date
    ? new Date(
        Number(initial.date.slice(0, 4)),
        Number(initial.date.slice(5, 7)) - 1,
        Number(initial.date.slice(8, 10))
      )
    : now;
  const [viewYear, setViewYear] = useState(initialDateObj.getFullYear());
  const [viewMonth, setViewMonth] = useState(initialDateObj.getMonth());

  const hhRef = useRef(null);
  const mmRef = useRef(null);
  const ssRef = useRef(null);

  const [hh, mm, ss] = useMemo(() => {
    if (!draftTime) return ['', '', ''];
    const parts = draftTime.split(':');
    return [parts[0] || '', parts[1] || '', parts[2] || ''];
  }, [draftTime]);

  const updateTimeSegment = (segIdx, rawVal, autoAdvanceRef = null) => {
    const digits = rawVal.replace(/\D/g, '').slice(-2);
    const next = [hh, mm, ss];
    if (!digits) {
      next[segIdx] = '';
    } else {
      const maxVal = segIdx === 0 ? 23 : 59;
      let num = parseInt(digits, 10);
      if (num > maxVal) num = maxVal;
      next[segIdx] = digits.length === 2 ? String(num).padStart(2, '0') : digits;
    }

    if (!next[0] && !next[1] && !next[2]) {
      setDraftTime('');
      setDraftTz('');
    } else {
      setDraftTime(
        `${next[0] || '00'}:${next[1] || '00'}:${next[2] || '00'}`
      );
    }

    if (digits.length === 2 && autoAdvanceRef?.current) {
      autoAdvanceRef.current.focus();
      autoAdvanceRef.current.select();
    }
  };

  const stepTimeSegment = (segIdx, delta) => {
    const maxVal = segIdx === 0 ? 23 : 59;
    const next = [hh || '00', mm || '00', ss || '00'];
    const cur = parseInt(next[segIdx], 10) || 0;
    const stepped = (cur + delta + (maxVal + 1)) % (maxVal + 1);
    next[segIdx] = String(stepped).padStart(2, '0');
    setDraftTime(`${next[0]}:${next[1]}:${next[2]}`);
  };

  const handleSegmentKeyDown = (segIdx, e, prevRef, nextRef) => {
    if (e.key === 'ArrowUp') {
      e.preventDefault();
      stepTimeSegment(segIdx, 1);
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      stepTimeSegment(segIdx, -1);
    } else if (e.key === 'ArrowRight' && nextRef?.current && e.currentTarget.selectionStart === e.currentTarget.value.length) {
      e.preventDefault();
      nextRef.current.focus();
      nextRef.current.select();
    } else if (e.key === 'ArrowLeft' && prevRef?.current && e.currentTarget.selectionStart === 0) {
      e.preventDefault();
      prevRef.current.focus();
      prevRef.current.select();
    } else if (e.key === 'Enter') {
      e.preventDefault();
      handleCommitDraft();
    }
  };

  const containerRef = useRef(null);
  const popupRef = useRef(null);

  useEffect(() => {
    const parsed = splitInputValue(value);
    setText(parsed.time ? `${parsed.date} ${parsed.time}` : parsed.date);
    if (!isOpen) {
      setDraftDate(parsed.date);
      setDraftTime(parsed.time);
    }
    if (parsed.date) {
      setViewYear(Number(parsed.date.slice(0, 4)));
      setViewMonth(Number(parsed.date.slice(5, 7)) - 1);
    }
  }, [value, isOpen]);

  useEffect(() => {
    setTzValue(timezone || '');
    if (!isOpen) {
      setDraftTz(timezone || '');
    }
  }, [timezone, isOpen]);

  const effectivePlaceholder =
    placeholder || (enableTime ? 'YYYY-MM-DD HH:MM:SS' : 'YYYY-MM-DD');

  const emitChange = (nextDate, nextTime, nextTz, triggerApply = false) => {
    const cleanTime = enableTime ? normalizeTimeText(nextTime) || '' : '';
    const cleanTz = cleanTime ? nextTz || '' : '';
    const formatted = nextDate
      ? cleanTime
        ? `${nextDate} ${cleanTime}`
        : nextDate
      : '';
    setText(formatted);
    setTzValue(cleanTz);
    onChange?.(formatted, {
      date: nextDate,
      time: cleanTime,
      timezone: cleanTz,
    });
    if (triggerApply) {
      onApply?.(formatted, {
        date: nextDate,
        time: cleanTime,
        timezone: cleanTz,
      });
    }
  };

  const openPopup = () => {
    const parsed = splitInputValue(text);
    setDraftDate(parsed.date);
    setDraftTime(parsed.time);
    setDraftTz(tzValue || '');
    if (parsed.date) {
      setViewYear(Number(parsed.date.slice(0, 4)));
      setViewMonth(Number(parsed.date.slice(5, 7)) - 1);
    }
    setIsOpen(true);
  };

  // Position popup cleanly in viewport
  useEffect(() => {
    if (!isOpen || !containerRef.current) return;
    const rect = containerRef.current.getBoundingClientRect();
    const popupWidth = 264;
    const popupHeight = enableTime ? 320 : 250;
    let left = rect.left;
    let top = rect.bottom + 6;
    if (left + popupWidth > window.innerWidth - 12) {
      left = Math.max(12, window.innerWidth - popupWidth - 12);
    }
    if (top + popupHeight > window.innerHeight - 12) {
      top = Math.max(12, rect.top - popupHeight - 6);
    }
    setPopupCoords({ left, top });
  }, [isOpen, enableTime]);

  // Close on click outside or Escape
  useEffect(() => {
    if (!isOpen) return;
    const handleDown = (e) => {
      if (
        containerRef.current &&
        !containerRef.current.contains(e.target) &&
        (!popupRef.current || !popupRef.current.contains(e.target))
      ) {
        setIsOpen(false);
      }
    };
    const handleKey = (e) => {
      if (e.key === 'Escape') {
        e.stopPropagation();
        setIsOpen(false);
      }
    };
    window.addEventListener('mousedown', handleDown, true);
    window.addEventListener('keydown', handleKey, true);
    return () => {
      window.removeEventListener('mousedown', handleDown, true);
      window.removeEventListener('keydown', handleKey, true);
    };
  }, [isOpen]);

  const handleTextChange = (e) => {
    const nextVal = e.target.value;
    setText(nextVal);
    if (!nextVal) {
      onChange?.('', { date: '', time: '', timezone: '' });
    } else {
      const parsed = splitInputValue(nextVal);
      if (parsed.date && (enableTime || !parsed.time)) {
        setViewYear(Number(parsed.date.slice(0, 4)));
        setViewMonth(Number(parsed.date.slice(5, 7)) - 1);
        onChange?.(parsed.time ? `${parsed.date} ${parsed.time}` : parsed.date, {
          date: parsed.date,
          time: parsed.time,
          timezone: parsed.time ? tzValue : '',
        });
      }
    }
  };

  const handleBlur = () => {
    if (!text) {
      if (value) {
        onChange?.('', { date: '', time: '', timezone: '' });
      }
      return;
    }
    const parsed = splitInputValue(text);
    if (parsed.date && (enableTime || !parsed.time)) {
      const formatted = parsed.time ? `${parsed.date} ${parsed.time}` : parsed.date;
      setText(formatted);
      if (formatted !== value) {
        onChange?.(formatted, {
          date: parsed.date,
          time: parsed.time,
          timezone: parsed.time ? tzValue : '',
        });
      }
    } else {
      const fallback = splitInputValue(value);
      setText(fallback.time ? `${fallback.date} ${fallback.time}` : fallback.date);
    }
  };

  const todayStr = formatYmd(now.getFullYear(), now.getMonth(), now.getDate());
  const validDraftTime = normalizeTimeText(draftTime);
  const hasDraftTime = Boolean(validDraftTime);

  const calendarDays = useMemo(() => {
    const firstDay = new Date(viewYear, viewMonth, 1).getDay();
    const daysInMonth = new Date(viewYear, viewMonth + 1, 0).getDate();
    const cells = [];
    for (let i = 0; i < firstDay; i++) cells.push(null);
    for (let d = 1; d <= daysInMonth; d++) cells.push(d);
    return cells;
  }, [viewYear, viewMonth]);

  const handleSelectDay = (day) => {
    const nextDate = formatYmd(viewYear, viewMonth, day);
    if (!enableTime) {
      emitChange(nextDate, '', '', true);
      setIsOpen(false);
    } else {
      setDraftDate(nextDate);
    }
  };

  const handleCommitDraft = () => {
    const targetDate = draftDate || (hasDraftTime ? todayStr : '');
    if (!targetDate) {
      emitChange('', '', '', true);
    } else {
      emitChange(targetDate, validDraftTime || '', draftTz, true);
    }
    setIsOpen(false);
  };

  return (
    <div
      ref={containerRef}
      className={`iso-date-input-container ${className}`}
      style={style}
      onClick={(e) => e.stopPropagation()}
    >
      <input
        type="text"
        autoFocus={autoFocus}
        disabled={disabled}
        placeholder={effectivePlaceholder}
        value={text}
        maxLength={enableTime ? 19 : 10}
        className={`iso-date-text-input ${enableTime ? 'has-time' : ''}`}
        onMouseDown={(e) => e.stopPropagation()}
        onChange={handleTextChange}
        onBlur={handleBlur}
        onKeyDown={(e) => {
          if (e.key === 'Enter') {
            e.preventDefault();
            if (!text) {
              emitChange('', '', '', true);
            } else {
              const parsed = splitInputValue(text);
              if (parsed.date && (enableTime || !parsed.time)) {
                emitChange(parsed.date, parsed.time, parsed.time ? tzValue : '', true);
              }
            }
            setIsOpen(false);
          }
          onKeyDown?.(e);
        }}
      />
      <button
        type="button"
        tabIndex={-1}
        disabled={disabled}
        className="iso-date-picker-icon-btn"
        title={enableTime ? 'Choose date, time & timezone' : 'Choose date from calendar'}
        onClick={(e) => {
          e.preventDefault();
          e.stopPropagation();
          if (disabled) return;
          if (isOpen) {
            setIsOpen(false);
          } else {
            openPopup();
          }
        }}
      >
        <TodayCalendarIcon size={14} />
      </button>

      {isOpen &&
        typeof document !== 'undefined' &&
        createPortal(
          <div
            ref={popupRef}
            className="iso-picker-popup"
            style={{ left: `${popupCoords.left}px`, top: `${popupCoords.top}px` }}
            onMouseDown={(e) => e.stopPropagation()}
            onClick={(e) => e.stopPropagation()}
          >
            <div className="iso-picker-header">
              <button
                type="button"
                className="iso-picker-nav-btn"
                title="Previous month"
                onClick={() => {
                  if (viewMonth === 0) {
                    setViewYear((y) => y - 1);
                    setViewMonth(11);
                  } else {
                    setViewMonth((m) => m - 1);
                  }
                }}
              >
                ‹
              </button>
              <span className="iso-picker-month-label">
                {MONTH_NAMES[viewMonth]} {viewYear}
              </span>
              <button
                type="button"
                className="iso-picker-nav-btn"
                title="Next month"
                onClick={() => {
                  if (viewMonth === 11) {
                    setViewYear((y) => y + 1);
                    setViewMonth(0);
                  } else {
                    setViewMonth((m) => m + 1);
                  }
                }}
              >
                ›
              </button>
            </div>

            <div className="iso-picker-weekdays">
              {WEEKDAYS.map((wd) => (
                <span key={wd}>{wd}</span>
              ))}
            </div>

            <div className="iso-picker-grid">
              {calendarDays.map((day, idx) => {
                if (!day) return <span key={`empty-${idx}`} className="iso-picker-empty" />;
                const ymd = formatYmd(viewYear, viewMonth, day);
                const isSelected = ymd === draftDate;
                const isToday = ymd === todayStr;
                return (
                  <button
                    key={ymd}
                    type="button"
                    className={`iso-picker-day ${isSelected ? 'selected' : ''} ${
                      isToday ? 'today' : ''
                    }`}
                    onClick={() => handleSelectDay(day)}
                  >
                    {day}
                  </button>
                );
              })}
            </div>

            {enableTime && (
              <div className="iso-picker-time-section">
                <div className="iso-picker-time-row">
                  <label className="iso-picker-field-label">Time (24h)</label>
                  <div className="segmented-time-input" title="24-hour time (HH:MM:SS)">
                    <input
                      ref={hhRef}
                      type="text"
                      inputMode="numeric"
                      placeholder="HH"
                      maxLength={2}
                      value={hh}
                      className="segmented-time-part"
                      onFocus={(e) => e.target.select()}
                      onChange={(e) => updateTimeSegment(0, e.target.value, mmRef)}
                      onKeyDown={(e) => handleSegmentKeyDown(0, e, null, mmRef)}
                    />
                    <span className="segmented-time-sep">:</span>
                    <input
                      ref={mmRef}
                      type="text"
                      inputMode="numeric"
                      placeholder="MM"
                      maxLength={2}
                      value={mm}
                      className="segmented-time-part"
                      onFocus={(e) => e.target.select()}
                      onChange={(e) => updateTimeSegment(1, e.target.value, ssRef)}
                      onKeyDown={(e) => handleSegmentKeyDown(1, e, hhRef, ssRef)}
                    />
                    <span className="segmented-time-sep">:</span>
                    <input
                      ref={ssRef}
                      type="text"
                      inputMode="numeric"
                      placeholder="SS"
                      maxLength={2}
                      value={ss}
                      className="segmented-time-part"
                      onFocus={(e) => e.target.select()}
                      onChange={(e) => updateTimeSegment(2, e.target.value, null)}
                      onKeyDown={(e) => handleSegmentKeyDown(2, e, mmRef, null)}
                    />
                    {draftTime && (
                      <button
                        type="button"
                        className="segmented-time-clear-btn"
                        title="Clear time"
                        onClick={() => {
                          setDraftTime('');
                          setDraftTz('');
                        }}
                      >
                        ×
                      </button>
                    )}
                  </div>
                </div>
                <div className="iso-picker-time-row">
                  <label className="iso-picker-field-label">Timezone</label>
                  <select
                    className="chip-tz-select"
                    disabled={!hasDraftTime}
                    value={hasDraftTime ? draftTz : ''}
                    title={
                      hasDraftTime
                        ? 'Timezone (defaults to local time)'
                        : 'Specify a time to set timezone'
                    }
                    onChange={(e) => setDraftTz(e.target.value)}
                  >
                    <option value="">Local time</option>
                    {draftTz && !timezones.includes(draftTz) && (
                      <option value={draftTz}>{draftTz}</option>
                    )}
                    {timezones.map((tz) => (
                      <option key={tz} value={tz}>
                        {tz}
                      </option>
                    ))}
                  </select>
                </div>
              </div>
            )}

            <div className="iso-picker-footer">
              <button
                type="button"
                className="iso-picker-footer-btn"
                onClick={() => {
                  setDraftDate('');
                  setDraftTime('');
                  setDraftTz('');
                  emitChange('', '', '', true);
                  setIsOpen(false);
                }}
              >
                Clear
              </button>
              <button
                type="button"
                className="iso-picker-footer-btn"
                onClick={() => {
                  setViewYear(now.getFullYear());
                  setViewMonth(now.getMonth());
                  if (!enableTime) {
                    emitChange(todayStr, '', '', true);
                    setIsOpen(false);
                  } else {
                    setDraftDate(todayStr);
                  }
                }}
              >
                Today
              </button>
              <button
                type="button"
                className="iso-picker-footer-btn primary"
                onClick={handleCommitDraft}
              >
                Done
              </button>
            </div>
          </div>,
          document.body
        )}
    </div>
  );
}
