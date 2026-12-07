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

export function SettingsModal({
  apiToken,
  backendMode,
  bridgeUrl,
  handleInstallClick,
  installPrompt,
  isStandalone,
  loadData,
  serverUrl,
  setApiToken,
  setBackendMode,
  setBridgeUrl,
  setServerUrl,
  setShowApiToken,
  setShowSettingsModal,
  setTzOverride,
  setWorkspaceId,
  tzOverride = 'auto',
  showApiToken,
  showSettingsModal,
  workspaceId,
}) {
  return (
    <>
      {/* Settings / Mode Switch Modal */}
      <Modal isOpen={showSettingsModal} onClose={() => setShowSettingsModal(false)}>
        <div className="modal-header">
              <h2 className="modal-title">NotYetDone Backend Settings</h2>
              <button
                style={{ background: 'none', border: 'none', cursor: 'pointer', fontSize: 18 }}
                onClick={() => setShowSettingsModal(false)}
              >
                ✕
              </button>
            </div>

            <div style={{ marginBottom: 16 }}>
              <label style={{ fontSize: 12, fontWeight: 600, display: 'block', marginBottom: 6 }}>
                Connection Mode
              </label>
              <div style={{ display: 'flex', gap: 10 }}>
                <button
                  className={`btn-secondary ${backendMode === 'server' ? 'active' : ''}`}
                  style={{
                    flex: 1,
                    borderColor: backendMode === 'server' ? 'var(--primary-color)' : '',
                    background: backendMode === 'server' ? 'var(--primary-light)' : '',
                  }}
                  onClick={() => {
                    setBackendMode('server');
                    localStorage.setItem('taskdb_mode', 'server');
                  }}
                >
                  NotYetDone Server (nyd)
                </button>
                <button
                  className={`btn-secondary ${backendMode === 'uniffi' ? 'active' : ''}`}
                  style={{
                    flex: 1,
                    borderColor: backendMode === 'uniffi' ? 'var(--primary-color)' : '',
                    background: backendMode === 'uniffi' ? 'var(--primary-light)' : '',
                  }}
                  onClick={() => {
                    setBackendMode('uniffi');
                    localStorage.setItem('taskdb_mode', 'uniffi');
                  }}
                >
                  UniFFI Python Bridge
                </button>
              </div>
            </div>

            {backendMode === 'server' ? (
              <>
                <div style={{ marginBottom: 12 }}>
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: 4 }}>
                    <label style={{ fontSize: 11, fontWeight: 600 }}>
                      Server URL
                    </label>
                    {serverUrl && (
                      <button
                        type="button"
                        style={{ background: 'none', border: 'none', color: 'var(--primary-color)', fontSize: 11, cursor: 'pointer', padding: 0, fontWeight: 500 }}
                        onClick={() => {
                          setServerUrl('');
                          localStorage.removeItem('taskdb_server');
                        }}
                      >
                        Reset to Default
                      </button>
                    )}
                  </div>
                  <input
                    type="text"
                    value={serverUrl}
                    onChange={(e) => {
                      setServerUrl(e.target.value);
                      localStorage.setItem('taskdb_server', e.target.value);
                    }}
                    placeholder="Leave blank for current server (recommended)"
                    style={{ width: '100%', padding: '6px 8px', borderRadius: 4, border: '1px solid var(--border-strong)' }}
                  />
                  <p style={{ fontSize: 11, color: 'var(--text-muted)', marginTop: 4 }}>
                    Leave blank to automatically connect to this server.
                  </p>
                </div>
                <div style={{ marginBottom: 12 }}>
                  <label style={{ fontSize: 11, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                    Workspace UUID
                  </label>
                  <input
                    type="text"
                    value={workspaceId}
                    onChange={(e) => {
                      setWorkspaceId(e.target.value);
                      localStorage.setItem('taskdb_ws', e.target.value);
                    }}
                    style={{ width: '100%', padding: '6px 8px', borderRadius: 4, border: '1px solid var(--border-strong)' }}
                  />
                </div>
                <div style={{ marginBottom: 12 }}>
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: 4 }}>
                    <label style={{ fontSize: 11, fontWeight: 600 }}>
                      Bearer API Token (optional)
                    </label>
                    <button
                      type="button"
                      style={{ background: 'none', border: 'none', color: 'var(--primary-color)', fontSize: 11, cursor: 'pointer', padding: 0, fontWeight: 500 }}
                      onClick={() => setShowApiToken((v) => !v)}
                    >
                      {showApiToken ? 'Mask Token' : 'Show Token'}
                    </button>
                  </div>
                  <input
                    type={showApiToken ? 'text' : 'password'}
                    value={apiToken}
                    onChange={(e) => {
                      setApiToken(e.target.value);
                      localStorage.setItem('taskdb_token', e.target.value);
                    }}
                    placeholder="tdb_..."
                    style={{ width: '100%', padding: '6px 8px', borderRadius: 4, border: '1px solid var(--border-strong)', fontFamily: showApiToken ? 'inherit' : 'monospace' }}
                  />
                </div>
              </>
            ) : (
              <div style={{ marginBottom: 14 }}>
                <label style={{ fontSize: 11, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                  UniFFI Bridge URL
                </label>
                <input
                  type="text"
                  value={bridgeUrl}
                  onChange={(e) => {
                    setBridgeUrl(e.target.value);
                    localStorage.setItem('taskdb_bridge', e.target.value);
                  }}
                  placeholder="http://127.0.0.1:5174"
                  style={{ width: '100%', padding: '6px 8px', borderRadius: 4, border: '1px solid var(--border-strong)' }}
                />
                <p style={{ fontSize: 11, color: 'var(--text-muted)', marginTop: 4 }}>
                  Run <code>python3 python/bridge.py</code> in a terminal to serve your local SQLite + Automerge replica.
                </p>
              </div>
            )}

            <div style={{ marginTop: 14, paddingTop: 14, borderTop: '1px solid var(--border-subtle)' }}>
              <label style={{ fontSize: 12, fontWeight: 600, display: 'block', marginBottom: 6 }}>
                Timezone for Date Filters
              </label>
              <select
                value={tzOverride}
                onChange={(e) => setTzOverride && setTzOverride(e.target.value)}
                style={{
                  width: '100%',
                  padding: '8px 10px',
                  borderRadius: 6,
                  border: '1px solid var(--border-strong)',
                  background: 'var(--bg-primary)',
                  color: 'var(--text-primary)',
                  fontSize: 13,
                }}
              >
                <option value="auto">
                  Auto (Browser Local: UTC{-(new Date().getTimezoneOffset()) >= 0 ? '+' : ''}
                  {(-(new Date().getTimezoneOffset()) / 60).toFixed(1).replace(/\.0$/, '')})
                </option>
                <option value="0">UTC (UTC+0)</option>
                <option value="-480">Pacific Time (UTC-8)</option>
                <option value="-420">Mountain Time / PDT (UTC-7)</option>
                <option value="-360">Central Time (UTC-6)</option>
                <option value="-300">Eastern Time (UTC-5)</option>
                <option value="-240">EDT / Atlantic (UTC-4)</option>
                <option value="60">Central European (UTC+1)</option>
                <option value="120">CEST / EET (UTC+2)</option>
                <option value="330">India (UTC+5:30)</option>
                <option value="480">China / Singapore (UTC+8)</option>
                <option value="540">Japan / Korea (UTC+9)</option>
                <option value="600">Sydney AEST (UTC+10)</option>
              </select>
            </div>

            <div style={{ marginTop: 14, paddingTop: 14, borderTop: '1px solid var(--border-subtle)' }}>
              <div style={{ fontSize: 12, fontWeight: 600, marginBottom: 6, display: 'flex', alignItems: 'center', gap: 6 }}>
                <InstallAppIcon size={14} color="var(--primary-color)" />
                <span>Progressive Web App (PWA)</span>
              </div>
              {isStandalone ? (
                <div style={{ fontSize: 12, color: '#058527', background: 'rgba(5, 133, 39, 0.08)', padding: '6px 10px', borderRadius: 4 }}>
                  ✓ NotYetDone is installed and running in standalone app mode.
                </div>
              ) : (
                <div style={{ display: 'flex', flexDirection: 'column', gap: 8, background: 'var(--bg-hover)', padding: '10px 12px', borderRadius: 6 }}>
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                    <span style={{ fontSize: 12, fontWeight: 500 }}>Install NotYetDone App:</span>
                    <button
                      className="btn-primary"
                      style={{ padding: '4px 10px', fontSize: 12 }}
                      onClick={handleInstallClick}
                    >
                      {installPrompt ? 'Install Now' : 'Install App'}
                    </button>
                  </div>
                  <div style={{ fontSize: 11, color: 'var(--text-muted)', lineHeight: 1.5 }}>
                    In Brave/Chrome: look for the <strong>Install</strong> icon in the address bar (or click <strong>Brave Menu (⋮) → Save and share → Install NotYetDone</strong>). In iOS Safari: tap <strong>Share → Add to Home Screen</strong>.
                  </div>
                </div>
              )}
            </div>

            <div style={{ display: 'flex', justifyContent: 'flex-end', marginTop: 16 }}>
              <button
                className="btn-primary"
                onClick={() => {
                  setShowSettingsModal(false);
                  loadData();
                }}
              >
                Apply & Reload
              </button>
            </div>
      </Modal>

    </>
  );
}
