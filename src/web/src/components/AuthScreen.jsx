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

export function AuthScreen({
  authScreenError,
  authScreenForm,
  authScreenLoading,
  authScreenTab,
  authStatus,
  backendMode,
  checkAuthInitial,
  currentUser,
  handleAuthScreenLogin,
  handleAuthScreenSignup,
  handleAuthScreenToken,
  serverConnectionError,
  serverUrl,
  setAuthScreenError,
  setAuthScreenForm,
  setAuthScreenTab,
  setServerConnectionError,
  setServerUrl,
  setShowSettingsModal,
}) {
  if (backendMode !== 'uniffi' && !currentUser) {
    if (authStatus.loading) {
      return (
        <div className="login-screen-wrapper">
          <div style={{ display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 16 }}>
            <div className="login-brand-icon spin-icon">
              <WorkspaceIcon size={24} />
            </div>
            <div style={{ fontSize: 14, color: 'var(--text-muted)' }}>Connecting to NotYetDone...</div>
          </div>
        </div>
      );
    }

    return (
      <div className="login-screen-wrapper">
        <div className="login-card">
          <div className="login-brand-header">
            <div className="login-brand-icon">
              <WorkspaceIcon size={24} />
            </div>
            <h1 className="login-title">NotYetDone</h1>
            <p className="login-subtitle">Collaborative local-first task management</p>
          </div>

          {serverConnectionError && (
            <div className="login-alert-error" style={{ marginBottom: 14 }}>
              <div style={{ marginBottom: 6 }}>{serverConnectionError}</div>
              <div style={{ display: 'flex', gap: 8, justifyContent: 'flex-end', marginTop: 8 }}>
                <button
                  type="button"
                  className="btn-secondary"
                  style={{ fontSize: 11, padding: '3px 8px' }}
                  onClick={() => {
                    setServerConnectionError(null);
                    checkAuthInitial();
                  }}
                >
                  Retry
                </button>
                <button
                  type="button"
                  className="btn-secondary"
                  style={{ fontSize: 11, padding: '3px 8px' }}
                  onClick={() => setShowSettingsModal(true)}
                >
                  Backend Settings
                </button>
              </div>
            </div>
          )}

          {authScreenError && !serverConnectionError && (
            <div className="login-alert-error">
              <div>{authScreenError}</div>
              {serverUrl && (
                <div style={{ marginTop: 8, paddingTop: 6, borderTop: '1px solid rgba(220, 38, 38, 0.2)', fontSize: 11, display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
                  <span style={{ color: 'var(--text-muted)' }}>Configured Server URL: <strong>{serverUrl}</strong></span>
                  <button
                    type="button"
                    className="btn-secondary"
                    style={{ fontSize: 10, padding: '2px 8px' }}
                    onClick={() => {
                      setServerUrl('');
                      localStorage.removeItem('taskdb_server');
                      setAuthScreenError(null);
                    }}
                  >
                    Reset Server URL
                  </button>
                </div>
              )}
            </div>
          )}

          {authStatus.needsSetup ? (
            <div>
              <div className="setup-admin-banner">
                <ShieldIcon size={20} className="banner-icon" />
                <div>
                  <div className="banner-title">Initial Setup Required</div>
                  <div className="banner-desc">
                    No accounts exist yet. Create the initial administrator account below to set up this NotYetDone server.
                  </div>
                </div>
              </div>

              <form onSubmit={handleAuthScreenSignup} noValidate>
                <div style={{ marginBottom: 14 }}>
                  <label style={{ display: 'block', fontSize: 12, fontWeight: 600, marginBottom: 6, color: 'var(--text-main)' }}>
                    Admin Username *
                  </label>
                  <input
                    type="text"
                    name="username"
                    autoComplete="username"
                    required
                    autoFocus
                    placeholder="e.g. admin"
                    value={authScreenForm.username}
                    onChange={(e) => setAuthScreenForm({ ...authScreenForm, username: e.target.value })}
                    style={{ width: '100%', padding: '8px 12px', borderRadius: 6, border: '1px solid var(--border-strong)', background: 'var(--bg-app)', color: 'var(--text-main)', fontSize: 13 }}
                  />
                </div>

                <div style={{ marginBottom: 14 }}>
                  <label style={{ display: 'block', fontSize: 12, fontWeight: 600, marginBottom: 6, color: 'var(--text-main)' }}>
                    Password
                  </label>
                  <input
                    type="password"
                    name="password"
                    autoComplete="new-password"
                    placeholder="Password (recommended)"
                    value={authScreenForm.password}
                    onChange={(e) => setAuthScreenForm({ ...authScreenForm, password: e.target.value })}
                    style={{ width: '100%', padding: '8px 12px', borderRadius: 6, border: '1px solid var(--border-strong)', background: 'var(--bg-app)', color: 'var(--text-main)', fontSize: 13 }}
                  />
                </div>

                <div style={{ marginBottom: 14 }}>
                  <label style={{ display: 'block', fontSize: 12, fontWeight: 600, marginBottom: 6, color: 'var(--text-main)' }}>
                    Display Name
                  </label>
                  <input
                    type="text"
                    name="displayName"
                    placeholder="e.g. Administrator"
                    value={authScreenForm.displayName}
                    onChange={(e) => setAuthScreenForm({ ...authScreenForm, displayName: e.target.value })}
                    style={{ width: '100%', padding: '8px 12px', borderRadius: 6, border: '1px solid var(--border-strong)', background: 'var(--bg-app)', color: 'var(--text-main)', fontSize: 13 }}
                  />
                </div>

                <div style={{ marginBottom: 20 }}>
                  <label style={{ display: 'block', fontSize: 12, fontWeight: 600, marginBottom: 6, color: 'var(--text-main)' }}>
                    Email (optional)
                  </label>
                  <input
                    type="email"
                    name="email"
                    autoComplete="email"
                    placeholder="admin@example.com"
                    value={authScreenForm.email}
                    onChange={(e) => setAuthScreenForm({ ...authScreenForm, email: e.target.value })}
                    style={{ width: '100%', padding: '8px 12px', borderRadius: 6, border: '1px solid var(--border-strong)', background: 'var(--bg-app)', color: 'var(--text-main)', fontSize: 13 }}
                  />
                </div>

                <button
                  type="submit"
                  className="btn-primary"
                  disabled={authScreenLoading}
                  style={{ width: '100%', padding: '10px 16px', fontSize: 14, fontWeight: 600, borderRadius: 6 }}
                >
                  {authScreenLoading ? 'Creating Admin...' : 'Create Administrator Account'}
                </button>
              </form>
            </div>
          ) : (
            <div>
              <div className="auth-tabs-bar" style={{ justifyContent: 'center', marginBottom: 20 }}>
                <button
                  type="button"
                  className={`auth-tab-btn ${authScreenTab === 'login' ? 'active' : ''}`}
                  onClick={() => { setAuthScreenTab('login'); setAuthScreenError(null); }}
                >
                  Log In
                </button>
                {Boolean(authStatus.allowRegistration) && !authStatus.needsSetup && (
                  <button
                    type="button"
                    className={`auth-tab-btn ${authScreenTab === 'signup' ? 'active' : ''}`}
                    onClick={() => { setAuthScreenTab('signup'); setAuthScreenError(null); }}
                  >
                    Sign Up
                  </button>
                )}
                <button
                  type="button"
                  className={`auth-tab-btn ${authScreenTab === 'token' ? 'active' : ''}`}
                  onClick={() => { setAuthScreenTab('token'); setAuthScreenError(null); }}
                >
                  API Token
                </button>
              </div>

              {authScreenTab === 'login' && (
                <form onSubmit={handleAuthScreenLogin} noValidate>
                  <div style={{ marginBottom: 14 }}>
                    <label style={{ display: 'block', fontSize: 12, fontWeight: 600, marginBottom: 6, color: 'var(--text-main)' }}>
                      Username
                    </label>
                    <input
                      type="text"
                      name="username"
                      autoComplete="username"
                      required
                      autoFocus
                      placeholder="Username"
                      value={authScreenForm.username}
                      onChange={(e) => setAuthScreenForm({ ...authScreenForm, username: e.target.value })}
                      style={{ width: '100%', padding: '8px 12px', borderRadius: 6, border: '1px solid var(--border-strong)', background: 'var(--bg-app)', color: 'var(--text-main)', fontSize: 13 }}
                    />
                  </div>

                  <div style={{ marginBottom: 20 }}>
                    <label style={{ display: 'block', fontSize: 12, fontWeight: 600, marginBottom: 6, color: 'var(--text-main)' }}>
                      Password
                    </label>
                    <input
                      type="password"
                      name="password"
                      autoComplete="current-password"
                      placeholder="Password"
                      value={authScreenForm.password}
                      onChange={(e) => setAuthScreenForm({ ...authScreenForm, password: e.target.value })}
                      style={{ width: '100%', padding: '8px 12px', borderRadius: 6, border: '1px solid var(--border-strong)', background: 'var(--bg-app)', color: 'var(--text-main)', fontSize: 13 }}
                    />
                  </div>

                  <button
                    type="submit"
                    className="btn-primary"
                    disabled={authScreenLoading}
                    style={{ width: '100%', padding: '10px 16px', fontSize: 14, fontWeight: 600, borderRadius: 6 }}
                  >
                    {authScreenLoading ? 'Signing In...' : 'Log In'}
                  </button>

                  {authStatus.allowRegistration === false && (
                    <div style={{ textAlign: 'center', fontSize: 11, color: 'var(--text-muted)', marginTop: 14 }}>
                      User self-registration is disabled on this server. Contact an administrator to request an account.
                    </div>
                  )}
                </form>
              )}

              {authScreenTab === 'signup' && Boolean(authStatus.allowRegistration) && (
                <form onSubmit={handleAuthScreenSignup} noValidate>
                  <div style={{ marginBottom: 14 }}>
                    <label style={{ display: 'block', fontSize: 12, fontWeight: 600, marginBottom: 6, color: 'var(--text-main)' }}>
                      Username *
                    </label>
                    <input
                      type="text"
                      name="username"
                      autoComplete="username"
                      required
                      autoFocus
                      placeholder="Username"
                      value={authScreenForm.username}
                      onChange={(e) => setAuthScreenForm({ ...authScreenForm, username: e.target.value })}
                      style={{ width: '100%', padding: '8px 12px', borderRadius: 6, border: '1px solid var(--border-strong)', background: 'var(--bg-app)', color: 'var(--text-main)', fontSize: 13 }}
                    />
                  </div>

                  <div style={{ marginBottom: 14 }}>
                    <label style={{ display: 'block', fontSize: 12, fontWeight: 600, marginBottom: 6, color: 'var(--text-main)' }}>
                      Password
                    </label>
                    <input
                      type="password"
                      name="password"
                      autoComplete="new-password"
                      placeholder="Password"
                      value={authScreenForm.password}
                      onChange={(e) => setAuthScreenForm({ ...authScreenForm, password: e.target.value })}
                      style={{ width: '100%', padding: '8px 12px', borderRadius: 6, border: '1px solid var(--border-strong)', background: 'var(--bg-app)', color: 'var(--text-main)', fontSize: 13 }}
                    />
                  </div>

                  <div style={{ marginBottom: 14 }}>
                    <label style={{ display: 'block', fontSize: 12, fontWeight: 600, marginBottom: 6, color: 'var(--text-main)' }}>
                      Display Name
                    </label>
                    <input
                      type="text"
                      name="displayName"
                      placeholder="e.g. Jane Doe"
                      value={authScreenForm.displayName}
                      onChange={(e) => setAuthScreenForm({ ...authScreenForm, displayName: e.target.value })}
                      style={{ width: '100%', padding: '8px 12px', borderRadius: 6, border: '1px solid var(--border-strong)', background: 'var(--bg-app)', color: 'var(--text-main)', fontSize: 13 }}
                    />
                  </div>

                  <div style={{ marginBottom: 20 }}>
                    <label style={{ display: 'block', fontSize: 12, fontWeight: 600, marginBottom: 6, color: 'var(--text-main)' }}>
                      Email (optional)
                    </label>
                    <input
                      type="email"
                      name="email"
                      autoComplete="email"
                      placeholder="jane@example.com"
                      value={authScreenForm.email}
                      onChange={(e) => setAuthScreenForm({ ...authScreenForm, email: e.target.value })}
                      style={{ width: '100%', padding: '8px 12px', borderRadius: 6, border: '1px solid var(--border-strong)', background: 'var(--bg-app)', color: 'var(--text-main)', fontSize: 13 }}
                    />
                  </div>

                  <button
                    type="submit"
                    className="btn-primary"
                    disabled={authScreenLoading}
                    style={{ width: '100%', padding: '10px 16px', fontSize: 14, fontWeight: 600, borderRadius: 6 }}
                  >
                    {authScreenLoading ? 'Creating Account...' : 'Sign Up'}
                  </button>
                </form>
              )}

              {authScreenTab === 'token' && (
                <form onSubmit={handleAuthScreenToken} noValidate>
                  <div style={{ marginBottom: 20 }}>
                    <label style={{ display: 'block', fontSize: 12, fontWeight: 600, marginBottom: 6, color: 'var(--text-main)' }}>
                      Bearer API Token *
                    </label>
                    <input
                      type="password"
                      name="token"
                      required
                      autoFocus
                      placeholder="Paste your NotYetDone API token"
                      value={authScreenForm.token}
                      onChange={(e) => setAuthScreenForm({ ...authScreenForm, token: e.target.value })}
                      style={{ width: '100%', fontFamily: 'monospace', padding: '8px 12px', borderRadius: 6, border: '1px solid var(--border-strong)', background: 'var(--bg-app)', color: 'var(--text-main)', fontSize: 13 }}
                    />
                  </div>

                  <button
                    type="submit"
                    className="btn-primary"
                    disabled={authScreenLoading}
                    style={{ width: '100%', padding: '10px 16px', fontSize: 14, fontWeight: 600, borderRadius: 6 }}
                  >
                    {authScreenLoading ? 'Verifying...' : 'Sign In with Token'}
                  </button>
                </form>
              )}
            </div>
          )}
        </div>
      </div>
    );
  }

  return null;
}
