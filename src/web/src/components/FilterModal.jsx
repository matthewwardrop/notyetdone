import React, { useState, useEffect } from 'react';
import { Modal } from './Modal';
import { CheckIcon, PROJECT_COLORS, PROJECT_COLOR_META } from '../icons';

export function FilterModal({
  isOpen,
  onClose,
  onSave,
  editingFilter = null,
  initialQuery = '',
  errorMessage = '',
}) {
  const [name, setName] = useState('');
  const [query, setQuery] = useState('');
  const [color, setColor] = useState(PROJECT_COLORS[0] || '#dc2626');
  const [isSaving, setIsSaving] = useState(false);

  useEffect(() => {
    if (!isOpen) return;
    if (editingFilter) {
      setName(editingFilter.name || '');
      setQuery(editingFilter.query || '');
      setColor(editingFilter.color || PROJECT_COLORS[0] || '#dc2626');
    } else {
      setName('');
      setQuery(initialQuery || '');
      setColor(PROJECT_COLORS[0] || '#dc2626');
    }
    setIsSaving(false);
  }, [isOpen, editingFilter, initialQuery]);

  if (!isOpen) return null;

  const handleSubmit = async (e) => {
    e.preventDefault();
    if (!name.trim() || !query.trim() || isSaving) return;
    setIsSaving(true);
    try {
      await onSave({
        id: editingFilter?.id || null,
        name: name.trim(),
        query: query.trim(),
        color,
      });
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <Modal
      isOpen={isOpen}
      onClose={onClose}
      title={editingFilter ? 'Edit Filter' : 'Add Filter'}
      maxWidth={460}
    >
      <form onSubmit={handleSubmit} style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
        {errorMessage && (
          <div
            style={{
              background: '#fee2e2',
              color: '#b91c1c',
              padding: '8px 12px',
              borderRadius: 6,
              fontSize: 13,
            }}
          >
            {errorMessage}
          </div>
        )}

        <div>
          <label style={{ display: 'block', fontSize: 13, fontWeight: 500, marginBottom: 6 }}>
            Name
          </label>
          <input
            type="text"
            className="form-input"
            placeholder="e.g. Urgent Engineering"
            value={name}
            onChange={(e) => setName(e.target.value)}
            required
            autoFocus
            style={{ width: '100%', boxSizing: 'border-box' }}
          />
        </div>

        <div>
          <label style={{ display: 'block', fontSize: 13, fontWeight: 500, marginBottom: 6 }}>
            Filter Query
          </label>
          <input
            type="text"
            className="form-input"
            placeholder="e.g. ##Engineering & (@urgent | p1) & !complete"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            required
            style={{ width: '100%', boxSizing: 'border-box', fontFamily: 'monospace', fontSize: 13 }}
          />
          <div style={{ fontSize: 11.5, color: 'var(--text-muted)', marginTop: 6, lineHeight: 1.45 }}>
            Supports <code>&amp;</code>, <code>|</code>, <code>!</code>, <code>()</code>,{' '}
            <code>#project</code>, <code>##project</code> (with subprojects), <code>@label</code>,{' '}
            <code>p1</code>–<code>p4</code>, <code>!due</code>,{' '}
            <code>created before: -4 hours</code>, <code>today at 3pm</code>, and text search.
            Completed tasks are hidden by default unless you include <code>complete</code>.
          </div>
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

            {/* Custom color selector dot */}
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
                value={
                  color.startsWith('#') && color.length === 7
                    ? color
                    : '#7c3aed'
                }
                onChange={(e) => setColor(e.target.value)}
                style={{ position: 'absolute', opacity: 0, width: 0, height: 0, pointerEvents: 'none' }}
              />
              {!PROJECT_COLORS.some((c) => c.toLowerCase() === color.toLowerCase()) ? (
                <CheckIcon size={14} color="#ffffff" />
              ) : (
                <span
                  style={{
                    fontSize: 14,
                    fontWeight: 700,
                    color: '#ffffff',
                    textShadow: '0 1px 2px rgba(0,0,0,0.8)',
                    lineHeight: 1,
                  }}
                >
                  +
                </span>
              )}
            </label>
          </div>
        </div>

        <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 8, marginTop: 6 }}>
          <button type="button" className="btn-secondary" onClick={onClose}>
            Cancel
          </button>
          <button
            type="submit"
            className="btn-primary"
            disabled={!name.trim() || !query.trim() || isSaving}
          >
            {isSaving ? 'Saving...' : editingFilter ? 'Save Changes' : 'Add Filter'}
          </button>
        </div>
      </form>
    </Modal>
  );
}
