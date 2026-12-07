import React, { useState, useEffect, useRef } from 'react';
import {
  TrashIcon,
} from '../icons';
import { ColorSelector } from './ColorPicker';

export function LabelContextMenu({
  menu,
  onClose,
  onChangeColor,
  onDelete,
}) {
  const menuRef = useRef(null);
  const [showColorPicker, setShowColorPicker] = useState(false);
  const [coords, setCoords] = useState({ x: menu.x, y: menu.y });

  const label = menu.label;
  const currentColor = label.color || '#eb8909';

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
  }, [menu.x, menu.y, showColorPicker]);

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

  return (
    <>
      <div className="task-context-menu-backdrop" onClick={onClose} />
      <div
        ref={menuRef}
        className="task-context-menu"
        style={{ left: `${coords.x}px`, top: `${coords.y}px` }}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="context-menu-section-title">Color</div>
        <ColorSelector
          color={currentColor}
          isPickerOpen={showColorPicker}
          onTogglePicker={setShowColorPicker}
          onSelectPreset={(c) => {
            onChangeColor(label, c);
            onClose();
          }}
          onApplyCustom={(hex) => {
            onChangeColor(label, hex);
            onClose();
          }}
        />

        <div className="context-menu-divider" />

        <button
          className="context-menu-item danger"
          onClick={() => {
            onDelete(label);
            onClose();
          }}
        >
          <TrashIcon size={15} color="#d1453b" />
          <span>Delete label</span>
        </button>
      </div>
    </>
  );
}
