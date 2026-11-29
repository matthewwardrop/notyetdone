import React from 'react';
import { Modal } from './Modal';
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

export function AccountModals({
  adminActionLoading,
  adminConfig,
  adminConfigLoading,
  adminConfigSuccess,
  adminError,
  adminLoading,
  adminNewUserForm,
  adminNewUserOpen,
  adminPasswordError,
  adminPasswordInput,
  adminPasswordLoading,
  adminPasswordModalUser,
  adminSearch,
  adminUsers,
  authError,
  authForm,
  authLoading,
  authModalTab,
  authStatus,
  currentUser,
  fetchAdminUsers,
  handleAdminCreateUserSubmit,
  handleAdminDeleteUser,
  handleAdminIssueToken,
  handleAdminSetPasswordSubmit,
  handleAdminToggleActive,
  handleAdminToggleAdmin,
  handleLogout,
  handleSelfChangePasswordSubmit,
  handleSignupSubmit,
  handleSwitchUserSubmit,
  handleToggleRegistration,
  passwordForm,
  passwordLoading,
  passwordMsg,
  setAdminNewUserForm,
  setAdminNewUserOpen,
  setAdminPasswordError,
  setAdminPasswordInput,
  setAdminPasswordModalUser,
  setAdminSearch,
  setAuthError,
  setAuthForm,
  setAuthModalTab,
  setPasswordForm,
  setShowAdminModal,
  setShowAuthModal,
  setTokenRevealModal,
  showAdminModal,
  showAuthModal,
  tokenRevealModal,
}) {
  return (
    <>
      {/* User Account / Profile Modal */}
      <Modal
        isOpen={showAuthModal}
        onClose={() => setShowAuthModal(false)}
        contentStyle={{ maxWidth: 460 }}
      >
        <div className="modal-header">
              <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                <UserIcon size={18} color="var(--primary-color)" />
                <h2 className="modal-title">{currentUser ? 'My Account' : 'Sign In / Sign Up'}</h2>
              </div>
              <button
                style={{ background: 'none', border: 'none', cursor: 'pointer', fontSize: 18 }}
                onClick={() => setShowAuthModal(false)}
              >
                ✕
              </button>
            </div>

            {currentUser ? (
              <div>
                {/* User Identity & Info Card */}
                <div style={{ background: 'var(--bg-hover)', padding: '14px 16px', borderRadius: 8, marginBottom: 18, border: '1px solid var(--border-subtle)' }}>
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: 12 }}>
                    <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
                      <div className="user-avatar-circle" style={{ width: 40, height: 40, fontSize: 16 }}>
                        {(currentUser.displayName || currentUser.username)[0].toUpperCase()}
                      </div>
                      <div>
                        <div style={{ fontWeight: 600, fontSize: 14 }}>{currentUser.displayName || currentUser.username}</div>
                        <div style={{ fontSize: 12, color: 'var(--text-muted)' }}>
                          @{currentUser.username} {currentUser.email ? `• ${currentUser.email}` : ''}
                        </div>
                      </div>
                    </div>
                    {currentUser.isAdmin ? (
                      <span className="user-badge-admin" style={{ padding: '3px 8px', fontSize: 11 }}>Admin</span>
                    ) : (
                      <span className="badge-pill badge-member" style={{ fontSize: 11 }}>Member</span>
                    )}
                  </div>

                  <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap', paddingTop: 10, borderTop: '1px solid var(--border-subtle)' }}>
                    {currentUser.isAdmin && (
                      <button
                        type="button"
                        className="btn-secondary"
                        style={{ fontSize: 12, padding: '5px 10px', display: 'flex', alignItems: 'center', gap: 6 }}
                        onClick={() => {
                          setShowAuthModal(false);
                          setShowAdminModal(true);
                          fetchAdminUsers();
                        }}
                      >
                        <ShieldIcon size={13} color="#7c3aed" />
                        <span>User Administration</span>
                      </button>
                    )}
                    <button
                      type="button"
                      className="btn-secondary btn-table-danger"
                      style={{ fontSize: 12, padding: '5px 10px' }}
                      onClick={handleLogout}
                    >
                      Sign Out
                    </button>
                  </div>
                </div>

                {/* Change Password Form */}
                <div style={{ borderTop: '1px solid var(--border-subtle)', paddingTop: 16 }}>
                  <h3 style={{ fontSize: 13, fontWeight: 600, margin: '0 0 12px 0', display: 'flex', alignItems: 'center', gap: 6 }}>
                    <KeyIcon size={14} color="var(--primary-color)" />
                    <span>Change Password</span>
                  </h3>

                  {passwordMsg && (
                    <div
                      style={{
                        color: passwordMsg.type === 'error' ? '#dc2626' : '#16a34a',
                        background: passwordMsg.type === 'error' ? 'rgba(220, 38, 38, 0.08)' : 'rgba(22, 163, 74, 0.08)',
                        padding: '8px 12px',
                        borderRadius: 6,
                        fontSize: 12,
                        marginBottom: 12,
                      }}
                    >
                      {passwordMsg.text}
                    </div>
                  )}

                  <form onSubmit={handleSelfChangePasswordSubmit}>
                    <div style={{ marginBottom: 10 }}>
                      <label style={{ fontSize: 11, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                        Current Password <span style={{ fontWeight: 400, color: 'var(--text-muted)' }}>(leave blank if not set)</span>
                      </label>
                      <input
                        type="password"
                        placeholder="Current password"
                        value={passwordForm.currentPassword}
                        onChange={(e) => setPasswordForm({ ...passwordForm, currentPassword: e.target.value })}
                        style={{ width: '100%', padding: '7px 9px', borderRadius: 5, border: '1px solid var(--border-strong)', fontSize: 13 }}
                      />
                    </div>

                    <div style={{ marginBottom: 10 }}>
                      <label style={{ fontSize: 11, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                        New Password <span style={{ color: '#dc2626' }}>*</span>
                      </label>
                      <input
                        type="password"
                        required
                        placeholder="Enter new password"
                        value={passwordForm.newPassword}
                        onChange={(e) => setPasswordForm({ ...passwordForm, newPassword: e.target.value })}
                        style={{ width: '100%', padding: '7px 9px', borderRadius: 5, border: '1px solid var(--border-strong)', fontSize: 13 }}
                      />
                    </div>

                    <div style={{ marginBottom: 14 }}>
                      <label style={{ fontSize: 11, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                        Confirm New Password <span style={{ color: '#dc2626' }}>*</span>
                      </label>
                      <input
                        type="password"
                        required
                        placeholder="Confirm new password"
                        value={passwordForm.confirmPassword}
                        onChange={(e) => setPasswordForm({ ...passwordForm, confirmPassword: e.target.value })}
                        style={{ width: '100%', padding: '7px 9px', borderRadius: 5, border: '1px solid var(--border-strong)', fontSize: 13 }}
                      />
                    </div>

                    <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 8 }}>
                      <button
                        type="button"
                        className="btn-secondary"
                        style={{ padding: '6px 12px', fontSize: 12 }}
                        onClick={() => setShowAuthModal(false)}
                      >
                        Close
                      </button>
                      <button
                        type="submit"
                        className="btn-primary"
                        disabled={passwordLoading || !passwordForm.newPassword}
                        style={{ padding: '6px 14px', fontSize: 12 }}
                      >
                        {passwordLoading ? 'Updating...' : 'Update Password'}
                      </button>
                    </div>
                  </form>
                </div>
              </div>
            ) : (
              <div>
                <div className="auth-tabs-bar">
                  {Boolean(authStatus.allowRegistration) && (
                    <button
                      className={`auth-tab-btn ${authModalTab === 'signup' ? 'active' : ''}`}
                      onClick={() => {
                        setAuthModalTab('signup');
                        setAuthError(null);
                      }}
                    >
                      Sign Up
                    </button>
                  )}
                  <button
                    className={`auth-tab-btn ${(authModalTab === 'switch' || !authStatus.allowRegistration) ? 'active' : ''}`}
                    onClick={() => {
                      setAuthModalTab('switch');
                      setAuthError(null);
                    }}
                  >
                    Connect with Token
                  </button>
                </div>

                {authError && (
                  <div style={{ color: '#dc2626', background: 'rgba(220, 38, 38, 0.08)', padding: '8px 12px', borderRadius: 6, fontSize: 12, marginBottom: 14 }}>
                    {authError}
                  </div>
                )}

                {authModalTab === 'signup' && Boolean(authStatus.allowRegistration) ? (
                  <form onSubmit={handleSignupSubmit}>
                    <div style={{ marginBottom: 12 }}>
                      <label style={{ fontSize: 11, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                        Username <span style={{ color: '#dc2626' }}>*</span>
                      </label>
                      <input
                        type="text"
                        required
                        autoFocus
                        placeholder="e.g. janesmith"
                        value={authForm.username}
                        onChange={(e) => setAuthForm({ ...authForm, username: e.target.value })}
                        style={{ width: '100%', padding: '8px 10px', borderRadius: 6, border: '1px solid var(--border-strong)' }}
                      />
                    </div>

                    <div style={{ marginBottom: 12 }}>
                      <label style={{ fontSize: 11, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                        Display / Full Name
                      </label>
                      <input
                        type="text"
                        placeholder="e.g. Jane Smith"
                        value={authForm.displayName}
                        onChange={(e) => setAuthForm({ ...authForm, displayName: e.target.value })}
                        style={{ width: '100%', padding: '8px 10px', borderRadius: 6, border: '1px solid var(--border-strong)' }}
                      />
                    </div>

                    <div style={{ marginBottom: 16 }}>
                      <label style={{ fontSize: 11, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                        Email (optional)
                      </label>
                      <input
                        type="email"
                        placeholder="e.g. jane@example.com"
                        value={authForm.email}
                        onChange={(e) => setAuthForm({ ...authForm, email: e.target.value })}
                        style={{ width: '100%', padding: '8px 10px', borderRadius: 6, border: '1px solid var(--border-strong)' }}
                      />
                    </div>

                    <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 10 }}>
                      <button
                        type="button"
                        className="btn-secondary"
                        onClick={() => setShowAuthModal(false)}
                      >
                        Cancel
                      </button>
                      <button
                        type="submit"
                        className="btn-primary"
                        disabled={authLoading || !authForm.username.trim()}
                      >
                        {authLoading ? 'Signing up...' : 'Create Account'}
                      </button>
                    </div>
                  </form>
                ) : (
                  <form onSubmit={handleSwitchUserSubmit}>
                    <div style={{ marginBottom: 14 }}>
                      <label style={{ fontSize: 11, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                        Authenticate with API Token
                      </label>
                      <input
                        type="text"
                        placeholder="tdb_..."
                        value={authForm.token}
                        onChange={(e) => setAuthForm({ ...authForm, token: e.target.value })}
                        style={{ width: '100%', padding: '8px 10px', borderRadius: 6, border: '1px solid var(--border-strong)' }}
                      />
                      <div style={{ fontSize: 11, color: 'var(--text-muted)', marginTop: 4 }}>
                        Enter your secret bearer token to switch your active session.
                      </div>
                    </div>

                    <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 10 }}>
                      <button
                        type="button"
                        className="btn-secondary"
                        onClick={() => setShowAuthModal(false)}
                      >
                        Cancel
                      </button>
                      <button
                        type="submit"
                        className="btn-primary"
                        disabled={authLoading || !authForm.token.trim()}
                      >
                        {authLoading ? 'Connecting...' : 'Connect Token'}
                      </button>
                    </div>
                  </form>
                )}
              </div>
            )}
      </Modal>

      {/* Admin User Management Modal */}
      <Modal
        isOpen={showAdminModal}
        onClose={() => setShowAdminModal(false)}
        className="admin-modal-content"
      >
        <div className="modal-header">
              <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                <ShieldIcon size={20} color="#7c3aed" />
                <h2 className="modal-title" style={{ margin: 0 }}>User Administration</h2>
                <span className="user-badge-admin" style={{ marginLeft: 4 }}>
                  {adminUsers.length} Users
                </span>
              </div>
              <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
                <button
                  type="button"
                  className="btn-secondary btn-table-danger"
                  style={{ padding: '4px 10px', fontSize: 12 }}
                  onClick={handleLogout}
                  title="Sign out of NotYetDone"
                >
                  Sign Out
                </button>
                <button
                  className="btn-primary"
                  style={{ padding: '4px 10px', fontSize: 12 }}
                  onClick={() => setAdminNewUserOpen((v) => !v)}
                >
                  {adminNewUserOpen ? 'Cancel' : '+ Add User'}
                </button>
                <button
                  style={{ background: 'none', border: 'none', cursor: 'pointer', fontSize: 18 }}
                  onClick={() => setShowAdminModal(false)}
                >
                  ✕
                </button>
              </div>
            </div>

            {/* Server Configuration Section */}
            <div style={{ background: 'var(--bg-hover)', border: '1px solid var(--border-subtle)', borderRadius: 8, padding: '12px 14px', marginBottom: 16 }}>
              <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap', gap: 10 }}>
                <div>
                  <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                    <span style={{ fontSize: 13, fontWeight: 600 }}>Public User Self-Registration</span>
                    <span
                      style={{
                        fontSize: 10,
                        fontWeight: 600,
                        padding: '2px 7px',
                        borderRadius: 4,
                        background: adminConfig.allowRegistration ? 'rgba(22, 163, 74, 0.12)' : 'rgba(220, 38, 38, 0.12)',
                        color: adminConfig.allowRegistration ? '#16a34a' : '#dc2626',
                      }}
                    >
                      {adminConfig.allowRegistration ? 'Enabled' : 'Disabled'}
                    </span>
                    {adminConfigSuccess && (
                      <span style={{ fontSize: 11, color: '#16a34a', fontWeight: 500 }}>Saved!</span>
                    )}
                  </div>
                  <div style={{ fontSize: 11, color: 'var(--text-muted)', marginTop: 2 }}>
                    When disabled, new users cannot self-register. Only administrators can create user accounts.
                  </div>
                </div>

                {adminConfig.allowRegistration ? (
                  <button
                    type="button"
                    className="btn-secondary"
                    disabled={adminConfigLoading}
                    onClick={() => handleToggleRegistration(false)}
                    style={{
                      padding: '5px 14px',
                      fontSize: 12,
                      fontWeight: 600,
                      borderRadius: 6,
                      border: '1px solid var(--border-strong)',
                      color: 'var(--text-main)',
                      cursor: adminConfigLoading ? 'wait' : 'pointer',
                    }}
                  >
                    {adminConfigLoading ? 'Updating...' : 'Disable'}
                  </button>
                ) : (
                  <button
                    type="button"
                    className="btn-primary"
                    disabled={adminConfigLoading}
                    onClick={() => handleToggleRegistration(true)}
                    style={{
                      padding: '5px 14px',
                      fontSize: 12,
                      fontWeight: 600,
                      borderRadius: 6,
                      cursor: adminConfigLoading ? 'wait' : 'pointer',
                    }}
                  >
                    {adminConfigLoading ? 'Updating...' : 'Enable'}
                  </button>
                )}
              </div>
            </div>

            {/* Add User Subform */}
            {adminNewUserOpen && (
              <div style={{ background: 'var(--bg-hover)', border: '1px solid var(--border-subtle)', borderRadius: 8, padding: 14, marginBottom: 16 }}>
                <h3 style={{ fontSize: 13, fontWeight: 600, margin: '0 0 10px 0' }}>Create New User</h3>
                <form onSubmit={handleAdminCreateUserSubmit}>
                  <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(200px, 1fr))', gap: 10, marginBottom: 12 }}>
                    <div>
                      <label style={{ fontSize: 11, fontWeight: 600, display: 'block', marginBottom: 4 }}>Username *</label>
                      <input
                        type="text"
                        required
                        placeholder="username"
                        value={adminNewUserForm.username}
                        onChange={(e) => setAdminNewUserForm({ ...adminNewUserForm, username: e.target.value })}
                        style={{ width: '100%', padding: '6px 8px', borderRadius: 4, border: '1px solid var(--border-strong)' }}
                      />
                    </div>
                    <div>
                      <label style={{ fontSize: 11, fontWeight: 600, display: 'block', marginBottom: 4 }}>Display Name</label>
                      <input
                        type="text"
                        placeholder="Full Name"
                        value={adminNewUserForm.displayName}
                        onChange={(e) => setAdminNewUserForm({ ...adminNewUserForm, displayName: e.target.value })}
                        style={{ width: '100%', padding: '6px 8px', borderRadius: 4, border: '1px solid var(--border-strong)' }}
                      />
                    </div>
                    <div>
                      <label style={{ fontSize: 11, fontWeight: 600, display: 'block', marginBottom: 4 }}>Email</label>
                      <input
                        type="email"
                        placeholder="user@example.com"
                        value={adminNewUserForm.email}
                        onChange={(e) => setAdminNewUserForm({ ...adminNewUserForm, email: e.target.value })}
                        style={{ width: '100%', padding: '6px 8px', borderRadius: 4, border: '1px solid var(--border-strong)' }}
                      />
                    </div>
                    <div>
                      <label style={{ fontSize: 11, fontWeight: 600, display: 'block', marginBottom: 4 }}>Password (optional)</label>
                      <input
                        type="password"
                        placeholder="Optional initial password"
                        value={adminNewUserForm.password}
                        onChange={(e) => setAdminNewUserForm({ ...adminNewUserForm, password: e.target.value })}
                        style={{ width: '100%', padding: '6px 8px', borderRadius: 4, border: '1px solid var(--border-strong)' }}
                      />
                    </div>
                  </div>
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                    <label style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12, cursor: 'pointer' }}>
                      <input
                        type="checkbox"
                        checked={adminNewUserForm.isAdmin}
                        onChange={(e) => setAdminNewUserForm({ ...adminNewUserForm, isAdmin: e.target.checked })}
                      />
                      <span>Grant Administrator Privileges</span>
                    </label>
                    <div style={{ display: 'flex', gap: 8 }}>
                      <button
                        type="button"
                        className="btn-secondary"
                        style={{ padding: '4px 10px', fontSize: 12 }}
                        onClick={() => setAdminNewUserOpen(false)}
                      >
                        Cancel
                      </button>
                      <button
                        type="submit"
                        className="btn-primary"
                        style={{ padding: '4px 10px', fontSize: 12 }}
                        disabled={adminActionLoading || !adminNewUserForm.username.trim()}
                      >
                        {adminActionLoading ? 'Creating...' : 'Create User'}
                      </button>
                    </div>
                  </div>
                </form>
              </div>
            )}

            {/* Filter Search Input */}
            <div style={{ display: 'flex', alignItems: 'center', gap: 8, marginBottom: 12 }}>
              <input
                type="text"
                placeholder="Search users by name, username, email..."
                value={adminSearch}
                onChange={(e) => setAdminSearch(e.target.value)}
                style={{ flex: 1, padding: '7px 10px', borderRadius: 6, border: '1px solid var(--border-strong)', fontSize: 12 }}
              />
              <button
                className="btn-secondary"
                style={{ padding: '6px 12px', fontSize: 12 }}
                onClick={fetchAdminUsers}
                disabled={adminLoading}
              >
                {adminLoading ? 'Refreshing...' : 'Refresh'}
              </button>
            </div>

            {adminError && (
              <div style={{ color: '#dc2626', background: 'rgba(220, 38, 38, 0.08)', padding: '8px 12px', borderRadius: 6, fontSize: 12, marginBottom: 12 }}>
                {adminError}
              </div>
            )}

            {/* Users Table */}
            <div className="admin-table-wrapper">
              <table className="admin-table">
                <thead>
                  <tr>
                    <th>User</th>
                    <th>Email</th>
                    <th>Role</th>
                    <th>Status</th>
                    <th>Tokens</th>
                    <th>Actions</th>
                  </tr>
                </thead>
                <tbody>
                  {adminUsers
                    .filter((u) => {
                      if (!adminSearch.trim()) return true;
                      const q = adminSearch.toLowerCase();
                      return (
                        u.username.toLowerCase().includes(q) ||
                        u.display_name.toLowerCase().includes(q) ||
                        (u.email && u.email.toLowerCase().includes(q))
                      );
                    })
                    .map((u) => {
                      const isSelf = u.id === currentUser?.id;
                      const isRoot = false;
                      return (
                        <tr key={u.id}>
                          <td>
                            <div className="user-cell">
                              <div className="user-avatar-circle">
                                {(u.display_name || u.username)[0].toUpperCase()}
                              </div>
                              <div className="user-info-col">
                                <span className="user-name-primary">
                                  {u.display_name} {isSelf && <span style={{ fontSize: 10, color: 'var(--primary-color)' }}>(You)</span>}
                                </span>
                                <span className="user-username-sub">@{u.username}</span>
                              </div>
                            </div>
                          </td>
                          <td style={{ color: u.email ? 'var(--text-main)' : 'var(--text-muted)' }}>
                            {u.email || '—'}
                          </td>
                          <td>
                            <span className={u.is_admin ? "badge-pill badge-admin" : "badge-pill badge-member"}>
                              {u.is_admin ? "Admin" : "Member"}
                            </span>
                          </td>
                          <td>
                            <span className={u.is_active ? "badge-pill badge-active" : "badge-pill badge-suspended"}>
                              {u.is_active ? "Active" : "Suspended"}
                            </span>
                          </td>
                          <td style={{ fontSize: 12, color: 'var(--text-muted)' }}>
                            {u.token_count || 0} active
                          </td>
                          <td>
                            <div className="admin-action-btns">
                              <button
                                className="btn-table-action"
                                title="Set user password"
                                disabled={adminActionLoading}
                                onClick={() => {
                                  setAdminPasswordModalUser(u);
                                  setAdminPasswordInput('');
                                  setAdminPasswordError(null);
                                }}
                              >
                                Set Password
                              </button>
                              <button
                                className="btn-table-action"
                                title={u.is_admin ? "Demote from Admin" : "Promote to Admin"}
                                disabled={adminActionLoading}
                                onClick={() => handleAdminToggleAdmin(u)}
                              >
                                {u.is_admin ? "Revoke Admin" : "Make Admin"}
                              </button>
                              <button
                                className="btn-table-action"
                                title={u.is_active ? "Suspend User" : "Activate User"}
                                disabled={adminActionLoading}
                                onClick={() => handleAdminToggleActive(u)}
                              >
                                {u.is_active ? "Suspend" : "Activate"}
                              </button>
                              <button
                                className="btn-table-action"
                                title="Generate new API token"
                                disabled={adminActionLoading || !u.is_active}
                                onClick={() => handleAdminIssueToken(u)}
                              >
                                Issue Token
                              </button>
                              <button
                                className="btn-table-action btn-table-danger"
                                title="Delete user account"
                                disabled={adminActionLoading || isRoot || isSelf}
                                onClick={() => handleAdminDeleteUser(u)}
                              >
                                Delete
                              </button>
                            </div>
                          </td>
                        </tr>
                      );
                    })}
                  {adminUsers.length === 0 && !adminLoading && (
                    <tr>
                      <td colSpan="6" style={{ textAlign: 'center', padding: 24, color: 'var(--text-muted)' }}>
                        No users found
                      </td>
                    </tr>
                  )}
                </tbody>
              </table>
            </div>
      </Modal>

      {/* Admin Set Password Modal */}
      <Modal
        isOpen={Boolean(adminPasswordModalUser)}
        onClose={() => setAdminPasswordModalUser(null)}
        zIndex={1100}
        contentStyle={{ maxWidth: 420 }}
      >
        {adminPasswordModalUser && (
          <>
            <div className="modal-header">
              <h3 className="modal-title">Set Password for @{adminPasswordModalUser.username}</h3>
              <button
                style={{ background: 'none', border: 'none', cursor: 'pointer', fontSize: 18 }}
                onClick={() => setAdminPasswordModalUser(null)}
              >
                ✕
              </button>
            </div>

            {adminPasswordError && (
              <div style={{ color: '#dc2626', background: 'rgba(220, 38, 38, 0.08)', padding: '8px 12px', borderRadius: 6, fontSize: 12, marginBottom: 12 }}>
                {adminPasswordError}
              </div>
            )}

            <form onSubmit={handleAdminSetPasswordSubmit}>
              <div style={{ marginBottom: 16 }}>
                <label style={{ fontSize: 11, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                  New Password <span style={{ color: '#dc2626' }}>*</span>
                </label>
                <input
                  type="password"
                  required
                  autoFocus
                  placeholder="Enter new password"
                  value={adminPasswordInput}
                  onChange={(e) => setAdminPasswordInput(e.target.value)}
                  style={{ width: '100%', padding: '8px 10px', borderRadius: 6, border: '1px solid var(--border-strong)' }}
                />
              </div>

              <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 10 }}>
                <button
                  type="button"
                  className="btn-secondary"
                  onClick={() => setAdminPasswordModalUser(null)}
                >
                  Cancel
                </button>
                <button
                  type="submit"
                  className="btn-primary"
                  disabled={adminPasswordLoading || !adminPasswordInput.trim()}
                >
                  {adminPasswordLoading ? 'Saving...' : 'Set Password'}
                </button>
              </div>
            </form>
          </>
        )}
      </Modal>

      {/* Token Reveal Modal */}
      <Modal
        isOpen={Boolean(tokenRevealModal)}
        onClose={() => setTokenRevealModal(null)}
      >
        {tokenRevealModal && (
          <>
            <div className="modal-header">
              <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                <KeyIcon size={18} color="var(--primary-color)" />
                <h2 className="modal-title">{tokenRevealModal.title}</h2>
              </div>
              <button
                style={{ background: 'none', border: 'none', cursor: 'pointer', fontSize: 18 }}
                onClick={() => setTokenRevealModal(null)}
              >
                ✕
              </button>
            </div>

            <p style={{ fontSize: 12, color: 'var(--text-muted)', lineHeight: 1.5, margin: '0 0 12px 0' }}>
              Your secret Bearer API token has been created for <strong>{tokenRevealModal.username}</strong>. Keep it secure; this is your access token for the NotYetDone server.
            </p>

            <div style={{ display: 'flex', gap: 8, marginBottom: 16 }}>
              <input
                type="text"
                readOnly
                value={tokenRevealModal.token}
                style={{
                  flex: 1,
                  fontFamily: 'monospace',
                  fontSize: 12,
                  padding: '8px 10px',
                  borderRadius: 6,
                  border: '1px solid var(--border-strong)',
                  background: 'var(--bg-hover)',
                }}
                onClick={(e) => e.target.select()}
              />
              <button
                className="btn-primary"
                onClick={() => {
                  navigator.clipboard.writeText(tokenRevealModal.token);
                  alert('Token copied to clipboard!');
                }}
              >
                Copy
              </button>
            </div>

            <div style={{ display: 'flex', justifyContent: 'flex-end' }}>
              <button className="btn-secondary" onClick={() => setTokenRevealModal(null)}>
                Done
              </button>
            </div>
          </>
        )}
      </Modal>
    </>
  );
}
