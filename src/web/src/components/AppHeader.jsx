import React from 'react';
import {
  SidebarToggleIcon,
  SearchIcon,
  SyncIcon,
  ChevronIcon,
  WorkspaceIcon,
  CheckIcon,
  UserIcon,
  UsersIcon,
  ShieldIcon,
  PlusIcon,
} from '../icons';

export function AppHeader({
  apiToken,
  authStatus,
  backendMode,
  currentUser,
  handleNavigate,
  handleOpenWorkspaceMembersModal,
  handleSelectWorkspace,
  handleSync,
  handleToggleSidebar,
  isSyncing,
  isWorkspaceMenuOpen,
  mobileSearchOpen,
  openAuthModal,
  searchQuery,
  setIsWorkspaceMenuOpen,
  setMobileSearchOpen,
  setSearchQuery,
  setShowNewWorkspaceModal,
  setShowSettingsModal,
  syncWatermark,
  tasks,
  workspaceId,
  workspaceMenuRef,
  workspaceMeta,
  workspacesList,
}) {
  return (
    <>
      {/* Top Header */}
      <header className="app-header">
        <div className="header-left">
          <button
            className="header-icon-btn"
            title="Toggle Sidebar"
            onClick={handleToggleSidebar}
          >
            <SidebarToggleIcon size={20} />
          </button>
          <div className="logo-area" onClick={() => handleNavigate('inbox')}>
            <img src="/icon.svg" width="22" height="22" alt="NotYetDone" style={{ display: 'block' }} />
            <span className="logo-text">NotYetDone</span>
          </div>

          {/* Workspace Selector Dropdown - Desktop Header */}
          <div className="workspace-selector-container header-workspace-desktop" ref={workspaceMenuRef}>
            <button
              className={`workspace-selector-btn ${isWorkspaceMenuOpen ? 'open' : ''}`}
              onClick={() => setIsWorkspaceMenuOpen((v) => !v)}
              title="Switch Workspace"
            >
              <WorkspaceIcon size={14} color="#ffffff" />
              <span className="workspace-name-label">
                {workspaceMeta?.name ||
                  workspacesList.find((w) => w.id === workspaceId)?.name ||
                  'Workspace'}
              </span>
              <ChevronIcon size={11} expanded={isWorkspaceMenuOpen} color="#ffffff" />
            </button>

            {isWorkspaceMenuOpen && (
              <div className="workspace-dropdown-menu">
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
                        onClick={() => handleSelectWorkspace(ws.id)}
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
                      setIsWorkspaceMenuOpen(false);
                      setShowNewWorkspaceModal(true);
                    }}
                  >
                    <PlusIcon size={13} />
                    <span>Create new workspace</span>
                  </button>
                  <button
                    className="workspace-create-btn"
                    onClick={() => {
                      setIsWorkspaceMenuOpen(false);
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

        </div>

        <div className="header-right">
          {/* Mobile Search Toggle Icon -> Navigate to Search view */}
          <button
            className="header-icon-btn header-search-mobile-btn"
            title="Search tasks"
            onClick={() => handleNavigate('search')}
          >
            <SearchIcon size={18} />
          </button>

          <div
            className="mode-badge header-mode-desktop"
            title="Click to change connection mode"
            onClick={() => setShowSettingsModal(true)}
          >
            <span
              style={{
                width: 7,
                height: 7,
                borderRadius: '50%',
                background: backendMode === 'bridge' ? '#10b981' : '#60a5fa',
              }}
            />
            {backendMode === 'bridge' ? 'REST Bridge' : 'Server API'}
            {syncWatermark !== null && (
              <span style={{ opacity: 0.85, fontSize: 10 }}>#{syncWatermark}</span>
            )}
          </div>

          <button
            className="header-icon-btn"
            title="Sync with NotYetDone"
            onClick={handleSync}
          >
            <SyncIcon size={18} spinning={isSyncing} />
          </button>

          {/* Workspace Members & Invites Button */}
          <button
            className="header-icon-btn"
            title="Workspace Members & Invites"
            onClick={handleOpenWorkspaceMembersModal}
          >
            <UsersIcon size={18} />
          </button>

          {/* User Account Button */}
          <button
            className="header-user-btn"
            title={currentUser ? `Account: @${currentUser.username}` : (authStatus.allowRegistration ? "Sign In / Sign Up" : "Sign In")}
            onClick={openAuthModal}
          >
            {currentUser?.isAdmin ? (
              <ShieldIcon size={14} color="#ffffff" />
            ) : (
              <UserIcon size={14} color="#ffffff" />
            )}
            <span style={{ maxWidth: 100, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
              {currentUser?.displayName || currentUser?.username || (apiToken ? 'Account' : 'Sign In')}
            </span>
            {currentUser?.isAdmin && (
              <span className="user-badge-admin">Admin</span>
            )}
          </button>
        </div>
      </header>
    </>
  );
}
