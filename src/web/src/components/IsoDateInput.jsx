import React, { useState, useEffect, useMemo, useRef } from 'react';
import { TodayCalendarIcon } from '../icons';

export function IsoDateInput({
  value = '',
  onChange,
  onApply,
  onKeyDown,
  autoFocus = false,
  disabled = false,
  placeholder = 'YYYY-MM-DD',
  className = '',
  style = {},
}) {
  const [text, setText] = useState(value || '');
  const hiddenDateRef = useRef(null);

  useEffect(() => {
    setText(value || '');
  }, [value]);

  const handleTextChange = (e) => {
    const nextVal = e.target.value;
    setText(nextVal);
    if (!nextVal) {
      onChange?.('');
    } else if (/^\d{4}-\d{2}-\d{2}$/.test(nextVal)) {
      onChange?.(nextVal);
    }
  };

  const handleBlur = () => {
    if (!text) {
      if (value) onChange?.('');
    } else if (/^\d{4}-\d{2}-\d{2}$/.test(text)) {
      if (text !== value) onChange?.(text);
    } else {
      setText(value || '');
    }
  };

  const handleDatePick = (e) => {
    const picked = e.target.value;
    if (picked) {
      setText(picked);
      onChange?.(picked);
      onApply?.(picked);
    }
  };

  const openPicker = (e) => {
    e.preventDefault();
    e.stopPropagation();
    if (!hiddenDateRef.current) return;
    if (typeof hiddenDateRef.current.showPicker === 'function') {
      try {
        hiddenDateRef.current.showPicker();
      } catch {
        hiddenDateRef.current.focus();
      }
    } else {
      hiddenDateRef.current.focus();
    }
  };

  return (
    <div
      className={`iso-date-input-container ${className}`}
      style={style}
      onClick={(e) => e.stopPropagation()}
    >
      <input
        type="text"
        autoFocus={autoFocus}
        disabled={disabled}
        placeholder={placeholder}
        value={text}
        maxLength={10}
        className="iso-date-text-input"
        onMouseDown={(e) => e.stopPropagation()}
        onChange={handleTextChange}
        onBlur={handleBlur}
        onKeyDown={(e) => {
          if (e.key === 'Enter') {
            e.preventDefault();
            if (!text || /^\d{4}-\d{2}-\d{2}$/.test(text)) {
              onChange?.(text);
              onApply?.(text);
            }
          }
          onKeyDown?.(e);
        }}
      />
      <button
        type="button"
        tabIndex={-1}
        disabled={disabled}
        className="iso-date-picker-icon-btn"
        title="Choose date from calendar"
        onClick={openPicker}
      >
        <TodayCalendarIcon size={14} />
      </button>
      <input
        ref={hiddenDateRef}
        type="date"
        tabIndex={-1}
        aria-hidden="true"
        value={text && /^\d{4}-\d{2}-\d{2}$/.test(text) ? text : ''}
        onChange={handleDatePick}
        style={{
          position: 'absolute',
          opacity: 0,
          width: '1px',
          height: '1px',
          bottom: 0,
          right: '4px',
          pointerEvents: 'none',
          border: 'none',
          padding: 0,
          margin: 0,
        }}
      />
    </div>
  );
}

