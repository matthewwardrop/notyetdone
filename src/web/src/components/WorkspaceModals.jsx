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

export function WorkspaceModals({
  canManageWorkspaceMembers,
  currentUser,
  fetchWorkspaceMembers,
  handleCreateWorkspace,
  handleInviteMember,
  handleRemoveMember,
  handleUpdateMemberRole,
  inviteForm,
  isInvitingMember,
  loadingMembers,
  memberActionError,
  memberActionSuccess,
  newWorkspaceName,
  setInviteForm,
  setNewWorkspaceName,
  setShowNewWorkspaceModal,
  setShowWorkspaceMembersModal,
  showNewWorkspaceModal,
  showWorkspaceMembersModal,
  workspaceId,
  workspaceMembers,
  workspaceMeta,
  workspacesList,
}) {
  return (
    <>
      {/* Workspace Members & Invites Modal */}
      <Modal
        isOpen={showWorkspaceMembersModal}
        onClose={() => setShowWorkspaceMembersModal(false)}
        className="workspace-members-modal-content"
      >
        <div className="modal-header">
              <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                <UsersIcon size={20} color="var(--primary-color)" />
                <h2 className="modal-title" style={{ margin: 0 }}>
                  Workspace Members
                </h2>
                <span className="user-badge-admin" style={{ marginLeft: 4, background: 'var(--primary-light)', color: 'var(--primary-color)' }}>
                  {workspaceMembers.length} {workspaceMembers.length === 1 ? 'Member' : 'Members'}
                </span>
              </div>
              <button
                style={{ background: 'none', border: 'none', cursor: 'pointer', fontSize: 18 }}
                onClick={() => setShowWorkspaceMembersModal(false)}
              >
                ✕
              </button>
            </div>

            <div className="workspace-members-body">
              {/* Workspace details banner */}
              <div className="workspace-members-banner">
                <div>
                  <div style={{ fontWeight: 600, fontSize: 14 }}>
                    {workspaceMeta?.name || workspacesList.find((w) => w.id === workspaceId)?.name || 'Current Workspace'}
                  </div>
                  <div style={{ fontSize: 12, color: 'var(--text-muted)', marginTop: 2 }}>
                    Your role: <span style={{ fontWeight: 600, color: 'var(--text-primary)' }}>{currentUser?.isAdmin ? 'Global Administrator' : (workspaceMeta?.role ? (workspaceMeta.role.charAt(0).toUpperCase() + workspaceMeta.role.slice(1).toLowerCase()) : 'Member')}</span>
                  </div>
                </div>
                {canManageWorkspaceMembers && (
                  <span className="member-role-badge badge-admin">Can manage members</span>
                )}
              </div>

              {/* Status alerts */}
              {memberActionSuccess && (
                <div className="auth-alert auth-alert-success" style={{ marginBottom: 12 }}>
                  {memberActionSuccess}
                </div>
              )}
              {memberActionError && (
                <div className="auth-alert auth-alert-error" style={{ marginBottom: 12 }}>
                  {memberActionError}
                </div>
              )}

              {/* Invite User Section (Only for Workspace Owners / Admins or Global Admins) */}
              {canManageWorkspaceMembers ? (
                <div className="workspace-invite-card">
                  <h4 style={{ margin: '0 0 8px 0', fontSize: 13, fontWeight: 600 }}>Invite or Add Member</h4>
                  <form onSubmit={handleInviteMember} className="workspace-invite-form">
                    <input
                      type="text"
                      className="form-input"
                      placeholder="Username or email address..."
                      value={inviteForm.identifier}
                      onChange={(e) => setInviteForm({ ...inviteForm, identifier: e.target.value })}
                      required
                      style={{ flex: 1, minWidth: 180 }}
                    />
                    <select
                      className="form-input"
                      value={inviteForm.role}
                      onChange={(e) => setInviteForm({ ...inviteForm, role: e.target.value })}
                      style={{ width: 110 }}
                    >
                      <option value="Editor">Editor</option>
                      <option value="Admin">Admin</option>
                      <option value="Viewer">Viewer</option>
                    </select>
                    <button
                      type="submit"
                      className="btn-primary"
                      disabled={isInvitingMember || !inviteForm.identifier.trim()}
                      style={{ whiteSpace: 'nowrap', padding: '7px 14px' }}
                    >
                      {isInvitingMember ? 'Adding...' : 'Add Member'}
                    </button>
                  </form>
                  <p style={{ margin: '6px 0 0 0', fontSize: 11, color: 'var(--text-muted)' }}>
                    Enter the username or email of a registered user to grant them access to this workspace.
                  </p>
                </div>
              ) : (
                <div style={{ fontSize: 12, color: 'var(--text-muted)', marginBottom: 14, fontStyle: 'italic' }}>
                  Only workspace owners and administrators can invite new members or change roles.
                </div>
              )}

              {/* Members List */}
              <div className="workspace-members-list-container">
                <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: 10 }}>
                  <h4 style={{ margin: 0, fontSize: 13, fontWeight: 600 }}>Current Members</h4>
                  <button
                    type="button"
                    className="btn-secondary"
                    style={{ padding: '2px 8px', fontSize: 11 }}
                    onClick={() => fetchWorkspaceMembers()}
                    disabled={loadingMembers}
                  >
                    Refresh
                  </button>
                </div>
                {loadingMembers ? (
                  <div style={{ textAlign: 'center', padding: '20px 0', color: 'var(--text-muted)', fontSize: 13 }}>
                    Loading members...
                  </div>
                ) : workspaceMembers.length === 0 ? (
                  <div style={{ textAlign: 'center', padding: '20px 0', color: 'var(--text-muted)', fontSize: 13 }}>
                    No members found.
                  </div>
                ) : (
                  <div className="workspace-members-table">
                    {workspaceMembers.map((member) => {
                      const isSelf = member.user_id === currentUser?.id || member.username === currentUser?.username;
                      const isOwner = member.role === 'Owner' || String(member.role).toLowerCase() === 'owner';
                      const formattedRole = member.role
                        ? member.role.charAt(0).toUpperCase() + member.role.slice(1).toLowerCase()
                        : 'Viewer';
                      return (
                        <div key={member.user_id} className="workspace-member-row">
                          <div className="member-avatar">
                            {(member.display_name || member.username || '?')[0].toUpperCase()}
                          </div>
                          <div className="member-info">
                            <div className="member-name-wrap">
                              <span className="member-name">{member.display_name || member.username}</span>
                              {isSelf && <span className="member-you-badge">You</span>}
                            </div>
                            <div className="member-meta">
                              <span>@{member.username}</span>
                              {member.email && <span className="member-email">• {member.email}</span>}
                            </div>
                          </div>

                          <div className="member-role-col">
                            {canManageWorkspaceMembers && !isOwner ? (
                              <select
                                className="member-role-select"
                                value={formattedRole}
                                onChange={(e) => handleUpdateMemberRole(member.user_id, e.target.value)}
                              >
                                <option value="Admin">Admin</option>
                                <option value="Editor">Editor</option>
                                <option value="Viewer">Viewer</option>
                              </select>
                            ) : (
                              <span className={`member-role-badge badge-${(member.role || '').toLowerCase()}`}>
                                {formattedRole}
                              </span>
                            )}
                          </div>

                          <div className="member-action-col">
                            {(canManageWorkspaceMembers && !isOwner) || isSelf ? (
                              <button
                                type="button"
                                className="btn-table-danger"
                                style={{ padding: '4px 8px', fontSize: 11 }}
                                onClick={() => handleRemoveMember(member)}
                                title={isSelf ? 'Leave workspace' : 'Remove member'}
                              >
                                {isSelf ? 'Leave' : 'Remove'}
                              </button>
                            ) : (
                              <span style={{ fontSize: 11, color: 'var(--text-muted)' }}>—</span>
                            )}
                          </div>
                        </div>
                      );
                    })}
                  </div>
                )}
              </div>
            </div>
      </Modal>

      {/* Create New Workspace Modal */}
      <Modal isOpen={showNewWorkspaceModal} onClose={() => setShowNewWorkspaceModal(false)}>
        <div className="modal-header">
              <h2 className="modal-title">Create new workspace</h2>
              <button
                style={{ background: 'none', border: 'none', cursor: 'pointer', fontSize: 18 }}
                onClick={() => setShowNewWorkspaceModal(false)}
              >
                ✕
              </button>
            </div>
            <form onSubmit={handleCreateWorkspace}>
              <div style={{ marginBottom: 16 }}>
                <label style={{ fontSize: 12, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                  Workspace Name
                </label>
                <input
                  type="text"
                  autoFocus
                  required
                  placeholder="e.g. Work, Personal, Team Ops"
                  value={newWorkspaceName}
                  onChange={(e) => setNewWorkspaceName(e.target.value)}
                  style={{
                    width: '100%',
                    padding: '8px 10px',
                    borderRadius: 6,
                    border: '1px solid var(--border-strong)',
                  }}
                />
              </div>
              <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 10 }}>
                <button
                  type="button"
                  className="btn-secondary"
                  onClick={() => setShowNewWorkspaceModal(false)}
                >
                  Cancel
                </button>
                <button type="submit" className="btn-primary" disabled={!newWorkspaceName.trim()}>
                  Create Workspace
                </button>
              </div>
            </form>
      </Modal>
    </>
  );
}
