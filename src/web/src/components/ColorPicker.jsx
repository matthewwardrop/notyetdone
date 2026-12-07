import React, { useState, useEffect, useRef, useCallback } from 'react';
import { CheckIcon, PROJECT_COLORS, PROJECT_COLOR_META } from '../icons';

function clamp(val, min, max) {
  return Math.min(max, Math.max(min, val));
}

export function normalizeHex(raw) {
  if (!raw || typeof raw !== 'string') return null;
  const trimmed = raw.trim();
  if (/^#[0-9a-fA-F]{6}$/.test(trimmed)) return trimmed.toUpperCase();
  if (/^[0-9a-fA-F]{6}$/.test(trimmed)) return `#${trimmed.toUpperCase()}`;
  return null;
}

export function hexToRgb(hex) {
  const norm = normalizeHex(hex);
  if (!norm) return null;
  return {
    r: parseInt(norm.slice(1, 3), 16),
    g: parseInt(norm.slice(3, 5), 16),
    b: parseInt(norm.slice(5, 7), 16),
  };
}

export function rgbToHex(r, g, b) {
  const toHex = (n) => clamp(Math.round(n), 0, 255).toString(16).padStart(2, '0');
  return `#${toHex(r)}${toHex(g)}${toHex(b)}`.toUpperCase();
}

export function rgbToHsv(r, g, b) {
  const rn = r / 255;
  const gn = g / 255;
  const bn = b / 255;
  const max = Math.max(rn, gn, bn);
  const min = Math.min(rn, gn, bn);
  const d = max - min;

  let h = 0;
  if (d !== 0) {
    if (max === rn) h = ((gn - bn) / d) % 6;
    else if (max === gn) h = (bn - rn) / d + 2;
    else h = (rn - gn) / d + 4;
    h *= 60;
    if (h < 0) h += 360;
  }
  const s = max === 0 ? 0 : d / max;
  const v = max;
  return { h, s, v };
}

export function hsvToRgb(h, s, v) {
  const c = v * s;
  const x = c * (1 - Math.abs(((h / 60) % 2) - 1));
  const m = v - c;
  let r1 = 0;
  let g1 = 0;
  let b1 = 0;
  if (h < 60) [r1, g1, b1] = [c, x, 0];
  else if (h < 120) [r1, g1, b1] = [x, c, 0];
  else if (h < 180) [r1, g1, b1] = [0, c, x];
  else if (h < 240) [r1, g1, b1] = [0, x, c];
  else if (h < 300) [r1, g1, b1] = [x, 0, c];
  else [r1, g1, b1] = [c, 0, x];

  return {
    r: Math.round((r1 + m) * 255),
    g: Math.round((g1 + m) * 255),
    b: Math.round((b1 + m) * 255),
  };
}

export function hsvToHex(h, s, v) {
  const { r, g, b } = hsvToRgb(h, s, v);
  return rgbToHex(r, g, b);
}

function parseInitialHsv(hex) {
  const rgb = hexToRgb(hex) || hexToRgb('#7C3AED');
  return rgbToHsv(rgb.r, rgb.g, rgb.b);
}

/**
 * Full radial hue + saturation wheel with brightness slider,
 * circular color preview swatch, and editable HEX code input.
 */
export function RadialColorDialog({
  color = '#7c3aed',
  onChange,
  onApply,
  applyTitle = 'Apply color (Enter)',
  wheelSize = 144,
}) {
  const canvasRef = useRef(null);
  const wheelRef = useRef(null);
  const isDraggingRef = useRef(false);

  const [hsv, setHsv] = useState(() => parseInitialHsv(color));
  const [hexInput, setHexInput] = useState(() => normalizeHex(color) || '#7C3AED');
  const lastHexRef = useRef(normalizeHex(color) || '#7C3AED');

  // Sync if external color prop changes to something different
  useEffect(() => {
    const norm = normalizeHex(color);
    if (!norm || norm === lastHexRef.current) return;
    const rgb = hexToRgb(norm);
    if (rgb) {
      lastHexRef.current = norm;
      setHsv(rgbToHsv(rgb.r, rgb.g, rgb.b));
      setHexInput(norm);
    }
  }, [color]);

  // Draw the full radial hue/saturation disk once for the configured size
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const dpr = window.devicePixelRatio || 1;
    const pxSize = Math.round(wheelSize * dpr);
    canvas.width = pxSize;
    canvas.height = pxSize;

    const ctx = canvas.getContext('2d');
    const img = ctx.createImageData(pxSize, pxSize);
    const data = img.data;
    const radius = pxSize / 2;

    for (let y = 0; y < pxSize; y++) {
      for (let x = 0; x < pxSize; x++) {
        const dx = x - radius + 0.5;
        const dy = y - radius + 0.5;
        const dist = Math.hypot(dx, dy);
        const idx = (y * pxSize + x) * 4;
        if (dist <= radius) {
          const s = clamp(dist / radius, 0, 1);
          const h = ((Math.atan2(dy, dx) * 180) / Math.PI + 360) % 360;
          const { r, g, b } = hsvToRgb(h, s, 1);
          const alpha = dist > radius - 1 ? clamp(radius - dist, 0, 1) * 255 : 255;
          data[idx] = r;
          data[idx + 1] = g;
          data[idx + 2] = b;
          data[idx + 3] = Math.round(alpha);
        } else {
          data[idx + 3] = 0;
        }
      }
    }
    ctx.putImageData(img, 0, 0);
  }, [wheelSize]);

  const commitHsv = useCallback(
    (nextHsv) => {
      setHsv(nextHsv);
      const nextHex = hsvToHex(nextHsv.h, nextHsv.s, nextHsv.v);
      lastHexRef.current = nextHex;
      setHexInput(nextHex);
      onChange?.(nextHex);
    },
    [onChange]
  );

  const updateFromPointer = useCallback(
    (e) => {
      if (!wheelRef.current) return;
      const rect = wheelRef.current.getBoundingClientRect();
      const radius = rect.width / 2;
      const dx = e.clientX - (rect.left + radius);
      const dy = e.clientY - (rect.top + radius);
      const dist = Math.min(Math.hypot(dx, dy), radius);
      const s = clamp(dist / radius, 0, 1);
      const h = ((Math.atan2(dy, dx) * 180) / Math.PI + 360) % 360;
      commitHsv({ h, s, v: hsv.v });
    },
    [commitHsv, hsv.v]
  );

  const previewHex = hsvToHex(hsv.h, hsv.s, hsv.v);
  const fullBrightHex = hsvToHex(hsv.h, hsv.s, 1);
  const validHex = normalizeHex(hexInput);

  const angleRad = (hsv.h * Math.PI) / 180;
  const thumbLeftPct = 50 + hsv.s * 50 * Math.cos(angleRad);
  const thumbTopPct = 50 + hsv.s * 50 * Math.sin(angleRad);

  return (
    <div
      className="custom-color-dialog"
      onMouseDown={(e) => e.stopPropagation()}
      onClick={(e) => e.stopPropagation()}
    >
      <div
        ref={wheelRef}
        className="radial-hue-wheel"
        style={{ width: wheelSize, height: wheelSize }}
        onPointerDown={(e) => {
          e.preventDefault();
          e.stopPropagation();
          isDraggingRef.current = true;
          e.currentTarget.setPointerCapture(e.pointerId);
          updateFromPointer(e);
        }}
        onPointerMove={(e) => {
          if (!isDraggingRef.current) return;
          e.stopPropagation();
          updateFromPointer(e);
        }}
        onPointerUp={(e) => {
          isDraggingRef.current = false;
          if (e.currentTarget.hasPointerCapture(e.pointerId)) {
            e.currentTarget.releasePointerCapture(e.pointerId);
          }
        }}
        onPointerCancel={() => {
          isDraggingRef.current = false;
        }}
      >
        <canvas
          ref={canvasRef}
          className="radial-hue-canvas"
          style={{ width: wheelSize, height: wheelSize }}
        />
        <div
          className="radial-hue-brightness-overlay"
          style={{ backgroundColor: `rgba(0, 0, 0, ${1 - hsv.v})` }}
        />
        <div
          className="radial-hue-thumb"
          style={{
            left: `${thumbLeftPct}%`,
            top: `${thumbTopPct}%`,
            backgroundColor: previewHex,
          }}
        />
      </div>

      <div className="radial-brightness-row">
        <input
          type="range"
          min={0}
          max={100}
          value={Math.round(hsv.v * 100)}
          className="radial-brightness-slider"
          style={{
            background: `linear-gradient(to right, #000000, ${fullBrightHex})`,
          }}
          title="Brightness"
          onChange={(e) => {
            const v = Number(e.target.value) / 100;
            commitHsv({ h: hsv.h, s: hsv.s, v });
          }}
        />
      </div>

      <div className="custom-color-meta-row">
        <span
          className="custom-color-preview-circle"
          style={{ backgroundColor: validHex || previewHex }}
          title={validHex || previewHex}
        />
        <input
          type="text"
          className="context-color-hex-input"
          placeholder="#RRGGBB"
          value={hexInput}
          maxLength={7}
          onChange={(e) => {
            const raw = e.target.value;
            setHexInput(raw);
            const norm = normalizeHex(raw);
            if (norm) {
              const rgb = hexToRgb(norm);
              if (rgb) {
                lastHexRef.current = norm;
                setHsv(rgbToHsv(rgb.r, rgb.g, rgb.b));
                onChange?.(norm);
              }
            }
          }}
          onKeyDown={(e) => {
            if (e.key === 'Enter') {
              e.preventDefault();
              e.stopPropagation();
              if (validHex) {
                onApply?.(validHex);
              }
            }
          }}
        />
        {onApply && (
          <button
            type="button"
            className="context-date-apply-btn"
            title={applyTitle}
            disabled={!validHex}
            onClick={(e) => {
              e.stopPropagation();
              if (validHex) onApply(validHex);
            }}
          >
            ✓
          </button>
        )}
      </div>
    </div>
  );
}

/**
 * Shared preset color swatches + custom radial hue button + expandable RadialColorDialog.
 */
export function ColorSelector({
  color,
  onSelectPreset,
  onChangeCustom,
  onApplyCustom,
  size = 22,
  isPickerOpen,
  onTogglePicker,
  wheelSize = 144,
  applyTitle = 'Apply color (Enter)',
}) {
  const [internalOpen, setInternalOpen] = useState(false);
  const open = isPickerOpen !== undefined ? isPickerOpen : internalOpen;

  const toggleOpen = () => {
    if (onTogglePicker) {
      onTogglePicker(!open);
    } else {
      setInternalOpen((prev) => !prev);
    }
  };

  const closePicker = () => {
    if (onTogglePicker) {
      onTogglePicker(false);
    } else {
      setInternalOpen(false);
    }
  };

  const normalizedCurrent = (color || '').toLowerCase();
  const isPresetColor = PROJECT_COLORS.some(
    (c) => c.toLowerCase() === normalizedCurrent
  );
  const isCustomColor = Boolean(color) && !isPresetColor;

  return (
    <div className="color-selector-container">
      <div className="context-menu-color-row" style={{ gap: size > 22 ? 8 : undefined }}>
        {PROJECT_COLORS.map((c) => {
          const isSelected = normalizedCurrent === c.toLowerCase();
          const meta = PROJECT_COLOR_META.find(
            (m) => m.color.toLowerCase() === c.toLowerCase()
          );
          return (
            <button
              key={c}
              type="button"
              className={`context-color-btn ${isSelected ? 'active' : ''}`}
              style={{ backgroundColor: c, width: size, height: size }}
              title={meta?.name || c}
              onClick={() => {
                closePicker();
                onSelectPreset(c);
              }}
            >
              {isSelected && <CheckIcon size={size > 22 ? 14 : 12} color="#ffffff" />}
            </button>
          );
        })}

        <button
          type="button"
          className={`context-color-btn custom-color-btn ${
            isCustomColor || open ? 'active' : ''
          }`}
          style={{
            width: size,
            height: size,
            ...(isCustomColor ? { backgroundColor: color, background: color } : {}),
          }}
          title={isCustomColor ? `Custom color (${color})` : 'Choose custom color...'}
          onClick={(e) => {
            e.stopPropagation();
            toggleOpen();
          }}
        >
          {isCustomColor && <CheckIcon size={size > 22 ? 14 : 12} color="#ffffff" />}
        </button>
      </div>

      {open && (
        <RadialColorDialog
          color={color}
          wheelSize={wheelSize}
          applyTitle={applyTitle}
          onChange={onChangeCustom}
          onApply={(hex) => {
            if (onApplyCustom) {
              onApplyCustom(hex);
            } else {
              onChangeCustom?.(hex);
              closePicker();
            }
          }}
        />
      )}
    </div>
  );
}
