import React from 'react';
import { ChevronIcon, PlusIcon } from '../icons';

export function SidebarSectionHeader({
  title,
  badge = null,
  actionTitle = '',
  onAction = null,
  className = '',
  ...rest
}) {
  return (
    <div className={`nav-header ${className}`.trim()} {...rest}>
      <span>{title}</span>
      {badge}
      {onAction && (
        <button
          type="button"
          className="nav-header-btn"
          title={actionTitle}
          onClick={onAction}
        >
          <PlusIcon size={14} />
        </button>
      )}
    </div>
  );
}

export function SidebarNavItem({
  icon,
  label,
  count = null,
  showZeroCount = false,
  isActive = false,
  depth = 0,
  hasChildren = false,
  isCollapsed = false,
  onToggleCollapse = null,
  collapseTitle = '',
  badge = null,
  labelStyle = {},
  className = '',
  style = {},
  ...rest
}) {
  const showCount =
    count !== null &&
    count !== undefined &&
    (count > 0 || showZeroCount);

  return (
    <div
      className={`nav-item ${hasChildren || depth > 0 ? 'project-nav-item' : ''} ${
        isActive ? 'active' : ''
      } ${className}`.trim()}
      style={{
        ...(depth > 0 ? { paddingLeft: `${10 + depth * 16}px` } : {}),
        ...style,
      }}
      {...rest}
    >
      <div className="nav-item-left">
        {hasChildren && onToggleCollapse && (
          <button
            type="button"
            className="tree-expander-btn"
            style={{ left: `${depth * 16 - 5}px` }}
            onClick={onToggleCollapse}
            title={collapseTitle || (isCollapsed ? 'Expand' : 'Collapse')}
          >
            <ChevronIcon size={12} expanded={!isCollapsed} />
          </button>
        )}
        {icon}
        <span
          style={{
            overflow: 'hidden',
            textOverflow: 'ellipsis',
            whiteSpace: 'nowrap',
            ...labelStyle,
          }}
        >
          {label}
        </span>
        {badge}
      </div>
      {showCount && <span className="nav-count">{count}</span>}
    </div>
  );
}
