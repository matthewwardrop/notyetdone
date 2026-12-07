import React, { useState, useEffect } from 'react';
import { Modal } from './Modal';
import { PROJECT_COLORS } from '../icons';
import { ColorSelector } from './ColorPicker';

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
          <ColorSelector
            color={color}
            size={26}
            onSelectPreset={setColor}
            onChangeCustom={setColor}
            applyTitle="Done"
          />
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
