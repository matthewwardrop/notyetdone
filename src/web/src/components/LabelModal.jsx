import React, { useState, useEffect } from 'react';
import { Modal } from './Modal';
import { CheckIcon, PROJECT_COLORS, PROJECT_COLOR_META } from '../icons';

export function LabelModal({
  isOpen,
  onClose,
  onSave,
}) {
  const [name, setName] = useState('');
  const [color, setColor] = useState(PROJECT_COLORS[0] || '#dc2626');
  const [isSaving, setIsSaving] = useState(false);

  useEffect(() => {
    if (!isOpen) return;
    setName('');
    setColor(PROJECT_COLORS[0] || '#dc2626');
    setIsSaving(false);
  }, [isOpen]);

  if (!isOpen) return null;

  const handleSubmit = async (e) => {
    e.preventDefault();
    if (!name.trim() || isSaving) return;
    setIsSaving(true);
    try {
      await onSave(name.trim(), color);
      onClose();
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <Modal isOpen={isOpen} onClose={onClose} title="Add Label" maxWidth={420}>
      <form onSubmit={handleSubmit} style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
        <div>
          <label style={{ display: 'block', fontSize: 13, fontWeight: 500, marginBottom: 6 }}>
            Name
          </label>
          <input
            type="text"
            className="form-input"
            placeholder="e.g. urgent"
            value={name}
            onChange={(e) => setName(e.target.value)}
            required
            autoFocus
            style={{ width: '100%', boxSizing: 'border-box' }}
          />
        </div>

        <div>
          <label style={{ display: 'block', fontSize: 13, fontWeight: 500, marginBottom: 6 }}>
            Color
          </label>
          <div style={{ display: 'flex', gap: 8, alignItems: 'center', flexWrap: 'wrap' }}>
            {PROJECT_COLORS.map((c) => {
              const isSelected = color.toLowerCase() === c.toLowerCase();
              const meta = PROJECT_COLOR_META.find(
                (m) => m.color.toLowerCase() === c.toLowerCase()
              );
              return (
                <button
                  key={c}
                  type="button"
                  className={`context-color-btn ${isSelected ? 'active' : ''}`}
                  style={{ backgroundColor: c, width: 26, height: 26 }}
                  title={meta?.name || c}
                  onClick={() => setColor(c)}
                >
                  {isSelected && <CheckIcon size={14} color="#ffffff" />}
                </button>
              );
            })}

            <label
              className={`context-color-btn custom-color-btn ${
                !PROJECT_COLORS.some((c) => c.toLowerCase() === color.toLowerCase())
                  ? 'active'
                  : ''
              }`}
              style={
                !PROJECT_COLORS.some((c) => c.toLowerCase() === color.toLowerCase())
                  ? { backgroundColor: color, width: 26, height: 26 }
                  : { width: 26, height: 26 }
              }
              title="Custom color selector"
            >
              <input
                type="color"
                value={color.startsWith('#') && color.length === 7 ? color : '#7c3aed'}
                onChange={(e) => setColor(e.target.value)}
                style={{ position: 'absolute', opacity: 0, width: 0, height: 0, pointerEvents: 'none' }}
              />
              {!PROJECT_COLORS.some((c) => c.toLowerCase() === color.toLowerCase()) && (
                <CheckIcon size={14} color="#ffffff" />
              )}
            </label>
          </div>
        </div>

        <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 8, marginTop: 6 }}>
          <button type="button" className="btn-secondary" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" className="btn-primary" disabled={!name.trim() || isSaving}>
            {isSaving ? 'Adding...' : 'Add Label'}
          </button>
        </div>
      </form>
    </Modal>
  );
}
