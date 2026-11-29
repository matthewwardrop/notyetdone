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

const LABEL_PRESET_COLORS = [
  '#d1453b', // Berry Red
  '#eb8909', // Orange
  '#e5a50a', // Amber
  '#058527', // Green
  '#14aaf5', // Sky Blue
  '#246fe0', // Blue
  '#8e24aa', // Grape
  '#7b68ee', // Violet
  '#555555', // Charcoal
];

export function LabelSelectorPopover({
  popoverRef,
  align = 'right',
  selectedLabels = [],
  allLabels = [],
  onToggleLabel,
  onCreateLabel,
  onClose,
}) {
  const [searchQuery, setSearchQuery] = useState('');
  const [color, setColor] = useState('#246fe0');

  const cleanQuery = searchQuery.trim().replace(/^@/, '');
  const filteredLabels = allLabels.filter((l) =>
    l.name.toLowerCase().includes(cleanQuery.toLowerCase())
  );

  const hasExactMatch = allLabels.some(
    (l) => l.name.toLowerCase() === cleanQuery.toLowerCase()
  );

  const handleCreate = async () => {
    if (!cleanQuery) return;
    await onCreateLabel(cleanQuery, color);
    setSearchQuery('');
  };

  return (
    <div
      ref={popoverRef}
      className={`label-selector-popover ${align === 'left' ? 'align-left' : ''}`}
      onClick={(e) => e.stopPropagation()}
    >
      <div className="label-selector-header">
        <span className="label-selector-title">Assign labels</span>
        <button
          className="label-selector-close-btn"
          type="button"
          onClick={onClose}
          title="Close"
        >
          ×
        </button>
      </div>

      <div className="label-selector-search">
        <SearchIcon size={13} />
        <input
          type="text"
          className="label-selector-input"
          placeholder="Search or create label..."
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter') {
              e.preventDefault();
              handleCreate();
            }
          }}
          autoFocus
        />
        {searchQuery && (
          <button
            type="button"
            className="label-clear-search-btn"
            onClick={() => setSearchQuery('')}
            title="Clear search"
          >
            ×
          </button>
        )}
      </div>

      <div className="label-selector-list">
        {filteredLabels.map((lbl) => {
          const isAssigned = selectedLabels.includes(lbl.name);
          return (
            <div
              key={lbl.name}
              className={`label-option-row ${isAssigned ? 'selected' : ''}`}
              onClick={() => onToggleLabel(lbl.name)}
            >
              <div className={`label-checkbox ${isAssigned ? 'checked' : ''}`}>
                {isAssigned && <CheckIcon size={11} color="#ffffff" />}
              </div>
              <span
                className="label-color-dot"
                style={{
                  backgroundColor: lbl.color || 'var(--text-muted)',
                }}
              />
              <span className="label-name-text">@{lbl.name}</span>
            </div>
          );
        })}

        {filteredLabels.length === 0 && !cleanQuery && (
          <div className="label-empty-hint">
            No labels in workspace yet. Type above to create one.
          </div>
        )}
      </div>

      {cleanQuery && !hasExactMatch && (
        <div className="label-create-box">
          <div className="label-create-header">
            <span>Create:</span>
            <strong>@{cleanQuery}</strong>
          </div>
          <div className="label-color-swatches">
            {LABEL_PRESET_COLORS.map((c) => (
              <button
                key={c}
                type="button"
                className={`label-color-swatch ${color === c ? 'active' : ''}`}
                style={{ backgroundColor: c }}
                onClick={() => setColor(c)}
                title={c}
              />
            ))}
          </div>
          <button
            type="button"
            className="label-create-action-btn"
            onClick={handleCreate}
          >
            <PlusIcon size={12} />
            <span>Create & Assign</span>
          </button>
        </div>
      )}

      <div className="label-selector-footer">
        <button
          type="button"
          className="btn-primary label-done-btn"
          onClick={onClose}
        >
          Done
        </button>
      </div>
    </div>
  );
}

export function formatLocalDate(input = new Date()) {
  if (!input) return '';
  const d = input instanceof Date ? input : new Date(input);
  if (isNaN(d.getTime())) return '';
  const year = d.getFullYear();
  const month = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  return `${year}-${month}-${day}`;
}

export function formatLocalDateTime(input = new Date()) {
  if (!input) return '';
  const d = input instanceof Date ? input : new Date(input);
  if (isNaN(d.getTime())) return '';
  const year = d.getFullYear();
  const month = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  const hours = String(d.getHours()).padStart(2, '0');
  const minutes = String(d.getMinutes()).padStart(2, '0');
  const seconds = String(d.getSeconds()).padStart(2, '0');
  return `${year}-${month}-${day} ${hours}:${minutes}:${seconds}`;
}

