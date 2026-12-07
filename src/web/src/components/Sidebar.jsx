import React from 'react';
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
  workspaceId,
  workspaceMeta,
  workspacesList,
}) {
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

        {/* Sidebar Search Input */}
        <div className="sidebar-search-container">
          <SearchIcon size={14} color="var(--text-muted)" />
          <input
            type="text"
            className="sidebar-search-input"
            placeholder="Filter tasks... (e.g. #work @urgent p1)"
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
            <div
              className={`nav-item ${currentView === 'search' ? 'active' : ''}`}
              onClick={() => handleNavigate('search')}
            >
              <div className="nav-item-left">
                <SearchIcon size={18} />
                <span>Search</span>
              </div>
            </div>

            <div
              className={`nav-item ${currentView === 'inbox' ? 'active' : ''} ${
                dragOverTarget?.type === 'project-target' && dragOverTarget?.id === 'inbox'
                  ? 'drop-target-project'
                  : ''
              }`}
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
                  handleMoveTaskToProject(draggedItem.id, 'inbox');
                }
                setDraggedItem(null);
                setDragOverTarget(null);
              }}
            >
              <div className="nav-item-left">
                <InboxIcon size={18} />
                <span>Inbox</span>
              </div>
              <span className="nav-count">{viewCounts.inbox ?? 0}</span>
            </div>

            <div
              className={`nav-item ${currentView === 'today' ? 'active' : ''}`}
              onClick={() => handleNavigate('today')}
            >
              <div className="nav-item-left">
                <TodayCalendarIcon size={18} />
                <span>Today</span>
              </div>
              <span className="nav-count">{viewCounts.today ?? 0}</span>
            </div>

            <div
              className={`nav-item ${currentView === 'upcoming' ? 'active' : ''}`}
              onClick={() => handleNavigate('upcoming')}
            >
              <div className="nav-item-left">
                <UpcomingIcon size={18} />
                <span>Upcoming</span>
              </div>
              <span className="nav-count">{viewCounts.upcoming ?? 0}</span>
            </div>

            <div
              className={`nav-item ${currentView === 'completed' ? 'active' : ''}`}
              onClick={() => handleNavigate('completed')}
            >
              <div className="nav-item-left">
                <CompletedIcon size={18} />
                <span>Completed</span>
              </div>
              <span className="nav-count">
                {tasks.filter((t) => t.isCompleted).length}
              </span>
            </div>

            <div
              className={`nav-item ${currentView === 'trash' ? 'active' : ''}`}
              onClick={() => handleNavigate('trash')}
            >
              <div className="nav-item-left">
                <TrashIcon size={18} />
                <span>Trash</span>
              </div>
              {deletedTasks.length > 0 && (
                <span className="nav-count">
                  {deletedTasks.length}
                </span>
              )}
            </div>
          </div>

          {/* Saved Filters Nav */}
          <div className="nav-section">
            <div className="nav-header">
              <span>Filters</span>
              {canEditWorkspace && (
                <button
                  className="nav-header-btn"
                  title="Add Filter"
                  onClick={onAddFilter}
                >
                  <PlusIcon size={14} />
                </button>
              )}
            </div>
            {workspaceFilters.length === 0 ? (
              <div style={{ padding: '4px 12px', fontSize: 12, color: 'var(--text-muted)' }}>
                No saved filters
              </div>
            ) : (
              workspaceFilters.map((flt) => {
                const viewKey = `filter:${flt.id}`;
                return (
                  <div
                    key={flt.id}
                    className={`nav-item ${currentView === viewKey ? 'active' : ''}`}
                    onClick={() => handleNavigate(viewKey)}
                    onContextMenu={(e) => {
                      if (!canEditWorkspace || !onFilterContextMenu) return;
                      e.preventDefault();
                      e.stopPropagation();
                      onFilterContextMenu({ filter: flt, x: e.clientX, y: e.clientY });
                    }}
                    title={flt.query}
                  >
                    <div className="nav-item-left" style={{ minWidth: 0, flex: 1 }}>
                      <FiltersLabelsIcon size={16} color={flt.color || 'var(--text-muted)'} />
                      <span
                        style={{
                          overflow: 'hidden',
                          textOverflow: 'ellipsis',
                          whiteSpace: 'nowrap',
                        }}
                      >
                        {flt.name}
                      </span>
                    </div>
                    <span className="nav-count">{flt.taskCount ?? 0}</span>
                  </div>
                );
              })
            )}
          </div>

          {/* Projects Nav (Hierarchical & Collapsible) */}
          <div className="nav-section">
            <div
              className={`nav-header ${dragOverTarget?.type === 'root-projects' ? 'drop-target-root-header' : ''}`}
              data-drag-root-projects="true"
              onDragOver={(e) => {
                if (draggedItem?.type === 'project') {
                  e.preventDefault();
                  e.stopPropagation();
                  setDragOverTarget({ type: 'root-projects' });
                  e.dataTransfer.dropEffect = 'move';
                }
              }}
              onDragLeave={(e) => {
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
            >
              <span>Projects</span>
              {dragOverTarget?.type === 'root-projects' && (
                <span style={{ fontSize: 11, color: 'var(--primary-color)', fontWeight: 600 }}>
                  (Move to top level)
                </span>
              )}
              {canEditWorkspace && (
                <button
                  className="nav-header-btn"
                  title="Add Project"
                  onClick={() => setShowAddProjectModal(true)}
                >
                  <PlusIcon size={14} />
                </button>
              )}
            </div>
            {projectTree.map((rootNode) => renderProjectNode(rootNode, 0))}
            {projects.length === 0 && (
              <div style={{ padding: '6px 12px', fontSize: 12, color: 'var(--text-muted)' }}>
                No projects yet
              </div>
            )}
          </div>

          {/* Labels Nav */}
          {allLabels.length > 0 && (
            <div className="nav-section">
              <div className="nav-header">
                <span>Labels</span>
              </div>
              {allLabels.map((lbl) => (
                <div
                  key={lbl.name}
                  className={`nav-item ${currentView === `label:${lbl.name}` ? 'active' : ''}`}
                  onClick={() => handleNavigate(`label:${lbl.name}`)}
                >
                  <div className="nav-item-left">
                    <FiltersLabelsIcon size={16} color={lbl.color || '#eb8909'} />
                    <span>{lbl.name}</span>
                  </div>
                </div>
              ))}
            </div>
          )}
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
                  background: backendMode === 'uniffi' ? '#10b981' : '#60a5fa',
                  flexShrink: 0,
                }}
              />
              <span className="sidebar-mode-name">
                {backendMode === 'uniffi' ? 'UniFFI Bridge' : 'Server API'}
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
