import React, { useState, useRef, useEffect } from 'react';
import {
  InboxIcon,
  TodayCalendarIcon,
  UpcomingIcon,
  FilterIcon,
  HashIcon,
  CompletedIcon,
  TrashIcon,
  SearchIcon,
  PlusIcon,
  ChevronIcon,
  ChevronDownIcon,
  UploadIcon,
  WorkspaceIcon,
  CheckIcon,
  UserIcon,
  UsersIcon,
} from '../icons';
import { SidebarNavItem, SidebarSectionHeader } from './SidebarNav';

export function Sidebar({
  allLabels,
  apiToken,
  authStatus,
  backendMode,
  canEditWorkspace,
  currentUser,
  currentView,
  deletedTasks,
  dragOverTarget,
  draggedItem,
  handleCloseMobileSidebar,
  handleMoveProjectToRoot,
  handleMoveTaskToProject,
  handleNavigate,
  handleOpenWorkspaceMembersModal,
  handleSelectWorkspace,
  handleToggleTaskLabel,
  handleTouchEndClean,
  handleTouchStart,
  isSidebarWorkspaceOpen,
  openAuthModal,
  projectTree,
  projects,
  renderProjectNode,
  searchQuery,
  setDragOverTarget,
  setDraggedItem,
  setIsSidebarWorkspaceOpen,
  setSearchQuery,
  setShowAddProjectModal,
  setShowNewWorkspaceModal,
  setShowSettingsModal,
  sidebarOpen,
  sidebarWorkspaceRef,
  syncWatermark,
  tasks,
  touchJustDraggedRef,
  workspaceFilters = [],
  viewCounts = {},
  onAddFilter,
  onFilterContextMenu,
  onReorderFilter,
  onAddLabel,
  onLabelContextMenu,
  onOpenAddTaskModal,
  onOpenImportModal,
  workspaceId,
  workspaceMeta,
  workspacesList,
}) {
  const [showAddMenu, setShowAddMenu] = useState(false);
  const addComboRef = useRef(null);

  useEffect(() => {
    if (!showAddMenu) return;

    const handlePointerDown = (e) => {
      if (addComboRef.current && !addComboRef.current.contains(e.target)) {
        setShowAddMenu(false);
      }
    };

    const handleKeyDown = (e) => {
      if (e.key === 'Escape') {
        setShowAddMenu(false);
      }
    };

    document.addEventListener('pointerdown', handlePointerDown);
    document.addEventListener('keydown', handleKeyDown);
    return () => {
      document.removeEventListener('pointerdown', handlePointerDown);
      document.removeEventListener('keydown', handleKeyDown);
    };
  }, [showAddMenu]);

  return (
    <>
      {/* Mobile backdrop overlay for sidebar */}
      <div
        className={`sidebar-mobile-backdrop ${sidebarOpen ? 'open' : ''}`}
        onClick={handleCloseMobileSidebar}
        aria-hidden="true"
      />

      {/* Main Sidebar */}
      <aside className={`sidebar ${sidebarOpen ? '' : 'collapsed'}`}>
        {/* Mobile Workspace Switcher inside sidebar */}
        <div className="sidebar-workspace-container" ref={sidebarWorkspaceRef}>
          <button
            className={`sidebar-workspace-btn ${isSidebarWorkspaceOpen ? 'open' : ''}`}
            onClick={() => setIsSidebarWorkspaceOpen((v) => !v)}
            title="Switch Workspace"
          >
            <div className="sidebar-workspace-left">
              <div className="sidebar-workspace-icon">
                <WorkspaceIcon size={16} color="var(--primary-color)" />
              </div>
              <div className="sidebar-workspace-meta">
                <span className="sidebar-workspace-title">
                  {workspaceMeta?.name ||
                    workspacesList.find((w) => w.id === workspaceId)?.name ||
                    'Workspace'}
                </span>
                <span className="sidebar-workspace-sub">Switch workspace</span>
              </div>
            </div>
            <ChevronIcon size={12} expanded={isSidebarWorkspaceOpen} />
          </button>

          {isSidebarWorkspaceOpen && (
            <div className="sidebar-workspace-dropdown">
              <div className="workspace-dropdown-header">
                <span>Workspaces</span>
                <span className="workspace-count-badge">{workspacesList.length}</span>
              </div>
              <div className="workspace-list-items">
                {workspacesList.map((ws) => {
                  const isSelected = ws.id === workspaceId;
                  return (
                    <div
                      key={ws.id}
                      className={`workspace-menu-item ${isSelected ? 'active' : ''}`}
                      onClick={() => {
                        handleSelectWorkspace(ws.id);
                        setIsSidebarWorkspaceOpen(false);
                      }}
                    >
                      <div className="workspace-item-left">
                        <WorkspaceIcon
                          size={14}
                          color={isSelected ? 'var(--primary-color)' : 'var(--text-muted)'}
                        />
                        <div className="workspace-item-info">
                          <span className="workspace-item-name">{ws.name}</span>
                          <span className="workspace-item-id">{ws.id.slice(0, 8)}...</span>
                        </div>
                      </div>
                      {isSelected && <CheckIcon size={14} color="var(--primary-color)" />}
                    </div>
                  );
                })}
                {workspacesList.length === 0 && (
                  <div className="workspace-item-empty">No workspaces found</div>
                )}
              </div>
              <div className="workspace-dropdown-footer">
                <button
                  className="workspace-create-btn"
                  onClick={() => {
                    setIsSidebarWorkspaceOpen(false);
                    setShowNewWorkspaceModal(true);
                  }}
                >
                  <PlusIcon size={13} />
                  <span>Create new workspace</span>
                </button>
                <button
                  className="workspace-create-btn"
                  onClick={() => {
                    setIsSidebarWorkspaceOpen(false);
                    handleOpenWorkspaceMembersModal();
                  }}
                  style={{ marginTop: 4 }}
                >
                  <UsersIcon size={13} />
                  <span>Members & Invites</span>
                </button>
              </div>
            </div>
          )}
        </div>

        {/* Sidebar Add Task Combo */}
        {canEditWorkspace && (
          <div
            className={`sidebar-add-task-combo ${showAddMenu ? 'open' : ''}`}
            ref={addComboRef}
          >
            <button
              type="button"
              className="sidebar-add-task-btn"
              title="Add task"
              onClick={() => {
                if (handleCloseMobileSidebar) handleCloseMobileSidebar();
                if (onOpenAddTaskModal) onOpenAddTaskModal();
              }}
            >
              <PlusIcon size={15} color="#ffffff" />
              <span>Add Task</span>
            </button>
            <button
              type="button"
              className="sidebar-add-caret-btn"
              title="More actions"
              aria-label="More actions"
              aria-expanded={showAddMenu}
              onClick={(e) => {
                e.stopPropagation();
                setShowAddMenu((prev) => !prev);
              }}
            >
              <ChevronDownIcon size={12} color="#ffffff" />
            </button>
            {showAddMenu && (
              <div className="header-add-dropdown-menu sidebar-add-dropdown-menu">
                <button
                  type="button"
                  className="dropdown-item"
                  onClick={(e) => {
                    e.stopPropagation();
                    setShowAddMenu(false);
                    if (handleCloseMobileSidebar) handleCloseMobileSidebar();
                    if (onOpenImportModal) onOpenImportModal();
                  }}
                >
                  <UploadIcon size={15} color="var(--primary-color)" />
                  <span>Import...</span>
                </button>
              </div>
            )}
          </div>
        )}

        {/* Sidebar Search Input */}
        <div className="sidebar-search-container">
          <SearchIcon size={14} color="var(--text-muted)" />
          <input
            type="text"
            className="sidebar-search-input"
            placeholder="Filter tasks... (e.g. @work #urgent p1)"
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
          />
          {searchQuery && (
            <button
              className="sidebar-search-clear-btn"
              type="button"
              onClick={() => setSearchQuery('')}
            >
              ×
            </button>
          )}
        </div>

        <div
          className="sidebar-scroll"
          onScroll={(e) => {
            const el = e.currentTarget;
            el.classList.add('is-scrolling');
            if (el._scrollTimer) clearTimeout(el._scrollTimer);
            el._scrollTimer = setTimeout(() => {
              el.classList.remove('is-scrolling');
            }, 800);
          }}
        >
          <div className="nav-section">
            <SidebarNavItem
              icon={<SearchIcon size={18} />}
              label="Search"
              isActive={currentView === 'search'}
              onClick={() => handleNavigate('search')}
            />

            <SidebarNavItem
              icon={<InboxIcon size={18} />}
              label="Inbox"
              count={viewCounts.inbox ?? 0}
              showZeroCount={true}
              isActive={currentView === 'inbox'}
              className={
                dragOverTarget?.type === 'project-target' && dragOverTarget?.id === 'inbox'
                  ? 'drop-target-project'
                  : ''
              }
              data-drag-project-id="inbox"
              onClick={() => {
                if (touchJustDraggedRef.current) return;
                handleNavigate('inbox');
              }}
              onDragOver={(e) => {
                e.preventDefault();
                if (draggedItem?.type === 'task') {
                  setDragOverTarget({ type: 'project-target', id: 'inbox' });
                  e.dataTransfer.dropEffect = 'move';
                }
              }}
              onDragLeave={() => {
                if (dragOverTarget?.id === 'inbox') setDragOverTarget(null);
              }}
              onDrop={(e) => {
                e.preventDefault();
                if (draggedItem?.type === 'task') {
                  handleMoveTaskToProject(draggedItem.ids?.length ? draggedItem.ids : draggedItem.id, 'inbox');
                }
                setDraggedItem(null);
                setDragOverTarget(null);
              }}
            />

            <SidebarNavItem
              icon={<TodayCalendarIcon size={18} />}
              label="Today"
              count={viewCounts.today ?? 0}
              showZeroCount={true}
              isActive={currentView === 'today'}
              onClick={() => handleNavigate('today')}
            />

            <SidebarNavItem
              icon={<UpcomingIcon size={18} />}
              label="Upcoming"
              count={viewCounts.upcoming ?? 0}
              showZeroCount={true}
              isActive={currentView === 'upcoming'}
              onClick={() => handleNavigate('upcoming')}
            />

            <SidebarNavItem
              icon={<CompletedIcon size={18} />}
              label="Completed"
              count={tasks.filter((t) => t.isCompleted).length}
              showZeroCount={true}
              isActive={currentView === 'completed'}
              onClick={() => handleNavigate('completed')}
            />

            <SidebarNavItem
              icon={<TrashIcon size={18} />}
              label="Trash"
              count={deletedTasks.length}
              isActive={currentView === 'trash'}
              onClick={() => handleNavigate('trash')}
            />
          </div>

          {/* Saved Filters Nav */}
          <div className="nav-section">
            <SidebarSectionHeader
              title="Filters"
              actionTitle="Add Filter"
              onAction={canEditWorkspace ? onAddFilter : null}
            />
            {workspaceFilters.length === 0 ? (
              <div style={{ padding: '4px 12px', fontSize: 12, color: 'var(--text-muted)' }}>
                No saved filters
              </div>
            ) : (
              workspaceFilters.map((flt) => {
                const viewKey = `filter:${flt.id}`;
                const isDragging = draggedItem?.type === 'filter' && draggedItem?.id === flt.id;
                const isDragOver = dragOverTarget?.type === 'filter' && dragOverTarget?.id === flt.id;
                const dragClass = isDragOver
                  ? dragOverTarget.position === 'top'
                    ? 'drag-over-top'
                    : 'drag-over-bottom'
                  : '';
                return (
                  <SidebarNavItem
                    key={flt.id}
                    icon={<FilterIcon size={16} color={flt.color || 'var(--text-muted)'} />}
                    label={flt.name}
                    count={flt.taskCount ?? 0}
                    showZeroCount={true}
                    isActive={currentView === viewKey}
                    className={`${isDragging ? 'is-dragging' : ''} ${dragClass}`.trim()}
                    data-drag-filter-id={flt.id}
                    draggable={canEditWorkspace}
                    onClick={() => {
                      if (touchJustDraggedRef.current) return;
                      handleNavigate(viewKey);
                    }}
                    onContextMenu={(e) => {
                      if (!canEditWorkspace || !onFilterContextMenu) return;
                      e.preventDefault();
                      e.stopPropagation();
                      onFilterContextMenu({ filter: flt, x: e.clientX, y: e.clientY });
                    }}
                    onTouchStart={(e) => {
                      if (!canEditWorkspace) return;
                      handleTouchStart(e, { type: 'filter', id: flt.id });
                    }}
                    onTouchEnd={handleTouchEndClean}
                    onDragStart={(e) => {
                      if (!canEditWorkspace) return;
                      e.stopPropagation();
                      e.dataTransfer.setData('text/plain', flt.id);
                      e.dataTransfer.effectAllowed = 'move';
                      setTimeout(() => {
                        setDraggedItem({ type: 'filter', id: flt.id });
                      }, 0);
                    }}
                    onDragOver={(e) => {
                      if (!canEditWorkspace) return;
                      if (draggedItem?.type === 'filter' && draggedItem.id !== flt.id) {
                        e.preventDefault();
                        e.stopPropagation();
                        e.dataTransfer.dropEffect = 'move';
                        const rect = e.currentTarget.getBoundingClientRect();
                        const pos = e.clientY - rect.top < rect.height * 0.5 ? 'top' : 'bottom';
                        if (
                          dragOverTarget?.type !== 'filter' ||
                          dragOverTarget?.id !== flt.id ||
                          dragOverTarget?.position !== pos
                        ) {
                          setDragOverTarget({ type: 'filter', id: flt.id, position: pos });
                        }
                      }
                    }}
                    onDrop={(e) => {
                      if (!canEditWorkspace) return;
                      if (draggedItem?.type === 'filter' && draggedItem.id !== flt.id) {
                        e.preventDefault();
                        e.stopPropagation();
                        const rect = e.currentTarget.getBoundingClientRect();
                        const pos = e.clientY - rect.top < rect.height * 0.5 ? 'top' : 'bottom';
                        onReorderFilter?.(draggedItem.id, flt.id, pos);
                        setDraggedItem(null);
                        setDragOverTarget(null);
                      }
                    }}
                    onDragEnd={() => {
                      setDraggedItem(null);
                      setDragOverTarget(null);
                    }}
                    title={flt.query}
                  />
                );
              })
            )}
          </div>

          {/* Projects Nav (Hierarchical & Collapsible) */}
          <div className="nav-section">
            <SidebarSectionHeader
              title="Projects"
              className={dragOverTarget?.type === 'root-projects' ? 'drop-target-root-header' : ''}
              data-drag-root-projects="true"
              badge={
                dragOverTarget?.type === 'root-projects' ? (
                  <span style={{ fontSize: 11, color: 'var(--primary-color)', fontWeight: 600 }}>
                    (Move to top level)
                  </span>
                ) : null
              }
              actionTitle="Add Project"
              onAction={canEditWorkspace ? () => setShowAddProjectModal(true) : null}
              onDragOver={(e) => {
                if (draggedItem?.type === 'project') {
                  e.preventDefault();
                  e.stopPropagation();
                  setDragOverTarget({ type: 'root-projects' });
                  e.dataTransfer.dropEffect = 'move';
                }
              }}
              onDragLeave={() => {
                if (dragOverTarget?.type === 'root-projects') {
                  setDragOverTarget(null);
                }
              }}
              onDrop={(e) => {
                e.preventDefault();
                e.stopPropagation();
                if (draggedItem?.type === 'project') {
                  handleMoveProjectToRoot(draggedItem.id);
                }
                setDraggedItem(null);
                setDragOverTarget(null);
              }}
            />
            {projectTree.map((rootNode) => renderProjectNode(rootNode, 0))}
            {projects.length === 0 && (
              <div style={{ padding: '6px 12px', fontSize: 12, color: 'var(--text-muted)' }}>
                No projects yet
              </div>
            )}
          </div>

          {/* Labels Nav */}
          <div className="nav-section">
            <SidebarSectionHeader
              title="Labels"
              actionTitle="Add Label"
              onAction={canEditWorkspace ? onAddLabel : null}
            />
            {allLabels.length === 0 ? (
              <div style={{ padding: '4px 12px', fontSize: 12, color: 'var(--text-muted)' }}>
                No labels yet
              </div>
            ) : (
              allLabels.map((lbl) => {
                const isDraggingLabel =
                  draggedItem?.type === 'label' && draggedItem?.id === lbl.name;
                const isLabelDropTarget =
                  dragOverTarget?.type === 'label-target' && dragOverTarget?.id === lbl.name;
                return (
                  <SidebarNavItem
                    key={lbl.name}
                    icon={<HashIcon size={16} color={lbl.color || '#eb8909'} />}
                    label={lbl.name}
                    isActive={currentView === `label:${lbl.name}`}
                    className={`${isDraggingLabel ? 'is-dragging' : ''} ${
                      isLabelDropTarget ? 'drop-target-project' : ''
                    }`.trim()}
                    data-drag-label-name={lbl.name}
                    onClick={() => {
                      if (touchJustDraggedRef.current) return;
                      handleNavigate(`label:${lbl.name}`);
                    }}
                    onContextMenu={(e) => {
                      if (!canEditWorkspace || !onLabelContextMenu) return;
                      e.preventDefault();
                      e.stopPropagation();
                      onLabelContextMenu({ label: lbl, x: e.clientX, y: e.clientY });
                    }}
                    onTouchStart={(e) => {
                      if (!canEditWorkspace) return;
                      handleTouchStart?.(e, {
                        type: 'label',
                        id: lbl.name,
                        name: lbl.name,
                        color: lbl.color,
                      });
                    }}
                    onTouchEnd={handleTouchEndClean}
                    onTouchCancel={handleTouchEndClean}
                    draggable={canEditWorkspace}
                    onDragStart={(e) => {
                      e.stopPropagation();
                      e.dataTransfer.setData(
                        'text/plain',
                        JSON.stringify({ type: 'label', id: lbl.name })
                      );
                      e.dataTransfer.effectAllowed = 'copyMove';
                      setDraggedItem({
                        type: 'label',
                        id: lbl.name,
                        name: lbl.name,
                        color: lbl.color,
                      });
                    }}
                    onDragOver={(e) => {
                      if (draggedItem?.type === 'task') {
                        e.preventDefault();
                        e.stopPropagation();
                        setDragOverTarget({ type: 'label-target', id: lbl.name });
                        e.dataTransfer.dropEffect = 'copy';
                      }
                    }}
                    onDragLeave={(e) => {
                      e.stopPropagation();
                      if (e.currentTarget.contains(e.relatedTarget)) return;
                      if (
                        dragOverTarget?.type === 'label-target' &&
                        dragOverTarget?.id === lbl.name
                      ) {
                        setDragOverTarget(null);
                      }
                    }}
                    onDrop={(e) => {
                      e.preventDefault();
                      e.stopPropagation();
                      if (draggedItem?.type === 'task') {
                        handleToggleTaskLabel?.(
                          draggedItem.ids?.length ? draggedItem.ids : draggedItem.id,
                          lbl.name
                        );
                      }
                      setDraggedItem(null);
                      setDragOverTarget(null);
                    }}
                    onDragEnd={() => {
                      setDraggedItem(null);
                      setDragOverTarget(null);
                    }}
                  />
                );
              })
            )}
          </div>
        </div>

        {/* Sidebar Footer with Connection Status, Settings & Install */}
        <div className="sidebar-footer">
          <div
            className="nav-item"
            style={{ marginBottom: 8, padding: '6px 8px', borderRadius: 6, background: 'var(--bg-hover)', cursor: 'pointer' }}
            onClick={openAuthModal}
            title={currentUser ? "User Profile" : (authStatus.allowRegistration ? "Sign In / Sign Up" : "Sign In")}
          >
            <div className="nav-item-left">
              <UserIcon size={16} color="var(--primary-color)" />
              <span style={{ fontSize: 12, fontWeight: 500, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                {currentUser ? (currentUser.displayName || currentUser.username) : (apiToken ? 'Connected User' : (authStatus.allowRegistration ? 'Sign In / Sign Up' : 'Sign In'))}
              </span>
            </div>
            {currentUser?.isAdmin && (
              <span className="user-badge-admin" style={{ fontSize: 9 }}>Admin</span>
            )}
          </div>

          <div
            className="sidebar-mode-card"
            onClick={() => setShowSettingsModal(true)}
            title="Connection mode and settings"
          >
            <div className="sidebar-mode-indicator">
              <span
                style={{
                  width: 8,
                  height: 8,
                  borderRadius: '50%',
                  background: backendMode === 'bridge' ? '#10b981' : '#60a5fa',
                  flexShrink: 0,
                }}
              />
              <span className="sidebar-mode-name">
                {backendMode === 'bridge' ? 'REST Bridge' : 'Server API'}
              </span>
              {syncWatermark !== null && (
                <span className="sidebar-mode-seq">#{syncWatermark}</span>
              )}
            </div>
            <span className="sidebar-settings-link" title="Open Settings">⚙ Settings</span>
          </div>
        </div>
      </aside>

    </>
  );
}
