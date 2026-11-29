import React, { useState, useEffect, useMemo, useRef } from 'react';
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

export function ProjectContextMenu({
  menu,
  onClose,
  onEdit,
  onChangeColor,
  onMoveProject,
  onDelete,
  projects = [],
  projectColors = {},
}) {
  const menuRef = useRef(null);
  const colorInputRef = useRef(null);
  const [showMoveSubmenu, setShowMoveSubmenu] = useState(false);
  const [showColorPicker, setShowColorPicker] = useState(false);
  const [coords, setCoords] = useState({ x: menu.x, y: menu.y });

  const project = menu.project;
  const currentColor = getProjectColor(project.id, projectColors);
  const [customHex, setCustomHex] = useState(currentColor);

  const isPresetColor = PROJECT_COLORS.some(
    (c) => c.toLowerCase() === currentColor.toLowerCase()
  );
  const isCustomColor = !isPresetColor;

  // Viewport containment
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
  }, [menu.x, menu.y, showMoveSubmenu, showColorPicker]);

  // Click outside & Escape key listeners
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

  // Candidate parents excluding self and self's descendants
  const validParentCandidates = useMemo(() => {
    const descendants = new Set();
    const queue = [project.id];
    while (queue.length > 0) {
      const cur = queue.shift();
      for (const p of projects) {
        const parentId = p.effectiveParentId || p.parent?.id;
        if (parentId === cur && !descendants.has(p.id)) {
          descendants.add(p.id);
          queue.push(p.id);
        }
      }
    }
    return projects.filter((p) => p.id !== project.id && !descendants.has(p.id));
  }, [project.id, projects]);

  return (
    <>
      <div className="task-context-menu-backdrop" onClick={onClose} />
      <div
        ref={menuRef}
        className="task-context-menu"
        style={{ left: `${coords.x}px`, top: `${coords.y}px` }}
        onClick={(e) => e.stopPropagation()}
      >
        {/* Edit Action */}
        <button
          className="context-menu-item"
          onClick={() => {
            onEdit(project);
            onClose();
          }}
        >
          <EditIcon size={15} />
          <span>Edit project</span>
        </button>

        <div className="context-menu-divider" />

        {/* Color Palette Row */}
        <div className="context-menu-section-title">Color</div>
        <div className="context-menu-color-row">
          {PROJECT_COLORS.map((c) => {
            const isSelected = currentColor.toLowerCase() === c.toLowerCase();
            const meta = PROJECT_COLOR_META.find(
              (m) => m.color.toLowerCase() === c.toLowerCase()
            );
            return (
              <button
                key={c}
                className={`context-color-btn ${isSelected ? 'active' : ''}`}
                style={{ backgroundColor: c }}
                title={meta?.name || c}
                onClick={() => {
                  onChangeColor(project.id, c);
                  onClose();
                }}
              >
                {isSelected && <CheckIcon size={12} color="#ffffff" />}
              </button>
            );
          })}

          {/* Custom Color Dot */}
          <button
            type="button"
            className={`context-color-btn custom-color-btn ${
              isCustomColor || showColorPicker ? 'active' : ''
            }`}
            style={
              isCustomColor
                ? { backgroundColor: currentColor, background: currentColor }
                : {}
            }
            title={isCustomColor ? `Custom color (${currentColor})` : 'Choose custom color...'}
            onClick={() => {
              setShowColorPicker((prev) => {
                const next = !prev;
                if (next) {
                  setTimeout(() => {
                    if (colorInputRef.current) {
                      if (typeof colorInputRef.current.showPicker === 'function') {
                        try {
                          colorInputRef.current.showPicker();
                        } catch {}
                      } else {
                        colorInputRef.current.click();
                      }
                    }
                  }, 50);
                }
                return next;
              });
            }}
          >
            {isCustomColor ? (
              <CheckIcon size={12} color="#ffffff" />
            ) : (
              <span
                style={{
                  fontSize: 13,
                  fontWeight: 700,
                  color: '#ffffff',
                  textShadow: '0 1px 2px rgba(0,0,0,0.8)',
                  lineHeight: 1,
                }}
              >
                +
              </span>
            )}
          </button>
        </div>

        {/* Custom Color Selector */}
        {showColorPicker && (
          <div className="context-color-picker-wrap">
            <input
              ref={colorInputRef}
              type="color"
              className="context-color-native-input"
              value={
                customHex.startsWith('#') && customHex.length === 7
                  ? customHex
                  : currentColor.startsWith('#') && currentColor.length === 7
                  ? currentColor
                  : '#7c3aed'
              }
              onChange={(e) => {
                const val = e.target.value;
                setCustomHex(val);
                onChangeColor(project.id, val);
                onClose();
              }}
              title="Click to open color selector"
            />
            <input
              type="text"
              className="context-color-hex-input"
              placeholder="#RRGGBB"
              value={customHex}
              maxLength={7}
              autoFocus
              onChange={(e) => setCustomHex(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  e.preventDefault();
                  if (/^#?[0-9a-fA-F]{6}$/.test(customHex)) {
                    const hex = customHex.startsWith('#') ? customHex : `#${customHex}`;
                    onChangeColor(project.id, hex);
                    onClose();
                  }
                }
              }}
            />
            <button
              type="button"
              className="context-date-apply-btn"
              title="Apply color (Enter)"
              disabled={!/^#?[0-9a-fA-F]{6}$/.test(customHex)}
              onClick={() => {
                if (/^#?[0-9a-fA-F]{6}$/.test(customHex)) {
                  const hex = customHex.startsWith('#') ? customHex : `#${customHex}`;
                  onChangeColor(project.id, hex);
                  onClose();
                }
              }}
            >
              ✓
            </button>
          </div>
        )}

        <div className="context-menu-divider" />

        {/* Move / Nest Project */}
        <button
          className="context-menu-item"
          onClick={() => setShowMoveSubmenu((prev) => !prev)}
        >
          <MoveToIcon size={15} />
          <span>Move / Nest under...</span>
          <ChevronIcon size={12} expanded={showMoveSubmenu} style={{ marginLeft: 'auto' }} />
        </button>

        {showMoveSubmenu && (
          <div className="context-menu-submenu">
            <button
              className="context-menu-item"
              onClick={() => {
                onMoveProject(project.id, null);
                onClose();
              }}
            >
              <HashIcon size={14} color="var(--text-muted)" />
              <span>(None - Root Project)</span>
            </button>
            {validParentCandidates.map((p) => (
              <button
                key={p.id}
                className="context-menu-item"
                onClick={() => {
                  onMoveProject(project.id, p.id);
                  onClose();
                }}
              >
                <HashIcon size={14} color={getProjectColor(p.id, projectColors)} />
                <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                  {p.name}
                </span>
              </button>
            ))}
          </div>
        )}

        <div className="context-menu-divider" />

        {/* Delete Project */}
        <button
          className="context-menu-item danger"
          onClick={() => {
            onDelete(project.id);
            onClose();
          }}
        >
          <TrashIcon size={15} color="#d1453b" />
          <span>Delete project</span>
        </button>
      </div>
    </>
  );
}

