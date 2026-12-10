import React from 'react';
import { formatRecurrenceRule } from '../recurrence';
import {
  TodayCalendarIcon,
  CompletedIcon,
  PlusIcon,
  PriorityFlagIcon,
  AtIcon,
  HashIcon,
  DeadlineIcon,
  BackCaretIcon,
  EyeIcon,
  getProjectColor,
  getDateUrgencyColor,
  getDateUrgencyTooltip,
  splitDateTimeParts,
} from '../icons';
import { MarkdownRenderer } from '../Markdown';
import { IsoDateInput } from './IsoDateInput';
import { LabelSelectorPopover, formatLocalDate } from './LabelSelectorPopover';
import { ProjectModals } from './ProjectModals';
import { SettingsModal } from './SettingsModal';
import { WorkspaceModals } from './WorkspaceModals';

export function TaskDetailPanel({
  allLabels,
  apiToken,
  backendMode,
  bridgeUrl,
  canEditWorkspace,
  canManageWorkspaceMembers,
  client,
  closingTimerRef,
  currentUser,
  editProjectColor,
  editProjectDesc,
  editProjectName,
  editProjectParent,
  editingProject,
  editingTask,
  fetchWorkspaceMembers,
  handleCloseTaskDetail,
  handleCreateProject,
  handleCreateWorkspace,
  handleCreateWorkspaceLabel,
  handleDeleteProject,
  handleDeleteTask,
  handleInstallClick,
  handleInviteMember,
  handleUpdateTask,
  handleRemoveMember,
  handleSaveCustomRecurrence,
  handleSaveDescription,
  handleToggleComplete,
  handleToggleTaskLabel,
  handleUpdateMemberRole,
  handleUpdateProject,
  installPrompt,
  inviteForm,
  isClosingTask,
  isEditingDesc,
  isInvitingMember,
  isLabelSelectorOpen,
  isStandalone,
  labelColorMap,
  labelSelectorRef,
  labelTriggerBtnRef,
  loadData,
  loadingMembers,
  memberActionError,
  memberActionSuccess,
  newProjectColor,
  newProjectDesc,
  newProjectName,
  newProjectParent,
  newWorkspaceName,
  projects,
  serverUrl,
  setApiToken,
  setBackendMode,
  setBridgeUrl,
  setClosingTask,
  setCustomRecurrenceTask,
  setEditProjectColor,
  setEditProjectDesc,
  setEditProjectName,
  setEditProjectParent,
  setEditingProject,
  setErrorMessage,
  setInviteForm,
  setIsEditingDesc,
  setIsLabelSelectorOpen,
  setNewProjectColor,
  setNewProjectDesc,
  setNewProjectName,
  setNewProjectParent,
  setNewWorkspaceName,
  setServerUrl,
  setShowAddProjectModal,
  setShowApiToken,
  setShowNewWorkspaceModal,
  setShowSettingsModal,
  setTzOverride,
  setShowWorkspaceMembersModal,
  setTasks,
  setWorkspaceId,
  showAddProjectModal,
  showApiToken,
  showNewWorkspaceModal,
  showSettingsModal,
  tzOverride,
  showWorkspaceMembersModal,
  tasks,
  validEditParentCandidates,
  workspaceId,
  workspaceMembers,
  workspaceMeta,
  workspacesList,
}) {
  return (
    <>
      {/* Right Column / Third Pane: Edit Task View */}
      {editingTask && (
        <aside
          className={`detail-pane ${isClosingTask ? 'closing' : ''}`}
          onAnimationEnd={(e) => {
            if (e.target !== e.currentTarget) return;
            if (
              isClosingTask &&
              (e.animationName === 'slideOutRight' || e.animationName.includes('slideOut'))
            ) {
              if (closingTimerRef.current) {
                clearTimeout(closingTimerRef.current);
                closingTimerRef.current = null;
              }
              setClosingTask(null);
            }
          }}
        >
          <div className="detail-header">
            <div className="detail-header-left">
              <button
                className="task-back-btn"
                title="Back to task list"
                onClick={handleCloseTaskDetail}
              >
                <BackCaretIcon size={18} />
              </button>
              <span
                style={{
                  display: 'inline-flex',
                  alignItems: 'center',
                  gap: 4,
                  fontSize: 12,
                  fontWeight: 600,
                  color: 'var(--text-secondary)',
                }}
              >
                <AtIcon
                  size={14}
                  color={getProjectColor(editingTask.projectId || '')}
                />
                {editingTask.projectName || 'Inbox'}
              </span>
              {!canEditWorkspace && (
                <span
                  style={{
                    display: 'inline-flex',
                    alignItems: 'center',
                    gap: 4,
                    fontSize: 11,
                    padding: '2px 6px',
                    borderRadius: 4,
                    background: 'var(--bg-secondary)',
                    color: 'var(--text-muted)',
                    marginLeft: 6,
                  }}
                >
                  <EyeIcon size={12} />
                  View-only
                </span>
              )}
            </div>
            <div className="detail-header-actions">
              {canEditWorkspace && (
                <button
                  className="task-action-btn"
                  title="Delete task"
                  onClick={() => {
                    handleDeleteTask(editingTask.id);
                    handleCloseTaskDetail();
                  }}
                >
                  <svg width="16" height="16" viewBox="0 0 24 24" fill="none">
                    <path
                      d="M3 6h18M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2m3 0v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6"
                      stroke="currentColor"
                      strokeWidth="1.8"
                      strokeLinecap="round"
                      strokeLinejoin="round"
                    />
                  </svg>
                </button>
              )}
              <button
                className="task-action-btn detail-close-btn"
                title="Close edit pane"
                onClick={handleCloseTaskDetail}
              >
                ✕
              </button>
            </div>
          </div>

          <div className="detail-scroll">
            {/* Task completion toggle + title */}
            <div style={{ display: 'flex', alignItems: 'flex-start', gap: 10 }}>
              <div
                className={`task-checkbox priority-${editingTask.priority || 4} ${
                  editingTask.isCompleted ? 'checked' : ''
                }`}
                style={{ marginTop: 6, cursor: canEditWorkspace ? 'pointer' : 'default' }}
                onClick={() => {
                  if (canEditWorkspace) {
                    handleToggleComplete(editingTask);
                  }
                }}
              >
                {editingTask.isCompleted && (
                  <svg width="10" height="10" viewBox="0 0 24 24" fill="none">
                    <path
                      d="M5 13l4 4L19 7"
                      stroke="#ffffff"
                      strokeWidth="3"
                      strokeLinecap="round"
                      strokeLinejoin="round"
                    />
                  </svg>
                )}
              </div>
              <input
                type="text"
                className="detail-title-input"
                value={editingTask.title}
                readOnly={!canEditWorkspace}
                disabled={!canEditWorkspace}
                style={!canEditWorkspace ? { cursor: 'default' } : undefined}
                onChange={(e) => {
                  if (!canEditWorkspace) return;
                  const val = e.target.value;
                  setTasks((prev) =>
                    prev.map((t) => (t.id === editingTask.id ? { ...t, title: val } : t))
                  );
                }}
                onBlur={(e) => {
                  if (!canEditWorkspace) return;
                  if (backendMode === 'bridge') {
                    fetch(`${bridgeUrl}/api/tasks/${editingTask.id}`, {
                      method: 'PATCH',
                      headers: { 'Content-Type': 'application/json' },
                      body: JSON.stringify({ title: e.target.value }),
                    }).catch((err) => {
                      setErrorMessage(err.message);
                      loadData();
                    });
                  } else {
                    client.updateTask(workspaceId, editingTask.id, {
                      title: e.target.value,
                    }).catch((err) => {
                      setErrorMessage(err.message);
                      loadData();
                    });
                  }
                }}
              />
            </div>

            {/* Markdown Description with Double Click to Edit */}
            <div className="markdown-section">
              <div className="markdown-header-row">
                <span style={{ fontSize: 11, fontWeight: 700, textTransform: 'uppercase', color: 'var(--text-muted)', letterSpacing: 0.5 }}>
                  Description
                </span>
                {canEditWorkspace && (!isEditingDesc ? (
                  <button
                    type="button"
                    className="markdown-edit-btn"
                    onClick={() => setIsEditingDesc(true)}
                  >
                    Edit
                  </button>
                ) : (
                  <button
                    type="button"
                    className="markdown-edit-btn"
                    onClick={() => {
                      handleSaveDescription(editingTask.id, editingTask.description || '');
                      setIsEditingDesc(false);
                    }}
                  >
                    Done
                  </button>
                ))}
              </div>

              {isEditingDesc ? (
                <div className="markdown-editor-wrapper">
                  <textarea
                    className="markdown-textarea"
                    autoFocus
                    placeholder="Add details with Markdown (headings, lists, code, links)..."
                    value={editingTask.description || ''}
                    onChange={(e) => {
                      const val = e.target.value;
                      setTasks((prev) =>
                        prev.map((t) => (t.id === editingTask.id ? { ...t, description: val } : t))
                      );
                    }}
                    onBlur={(e) => {
                      handleSaveDescription(editingTask.id, e.target.value);
                    }}
                    onKeyDown={(e) => {
                      if (e.key === 'Escape' || (e.key === 'Enter' && (e.metaKey || e.ctrlKey))) {
                        handleSaveDescription(editingTask.id, e.target.value);
                        setIsEditingDesc(false);
                      }
                    }}
                  />
                  <div className="markdown-editor-actions">
                    <span className="markdown-hint">Supports Markdown • Double-click to edit • Esc to save</span>
                    <button
                      type="button"
                      className="btn-primary"
                      style={{ padding: '3px 10px', fontSize: 12 }}
                      onClick={() => {
                        handleSaveDescription(editingTask.id, editingTask.description || '');
                        setIsEditingDesc(false);
                      }}
                    >
                      Preview
                    </button>
                  </div>
                </div>
              ) : (
                <MarkdownRenderer
                  content={editingTask.description}
                  onDoubleClick={canEditWorkspace ? () => setIsEditingDesc(true) : undefined}
                />
              )}
            </div>

            <div className="detail-section-title">Properties</div>

            {/* Project Picker */}
            <div className="detail-prop-row">
              <div className="detail-prop-label">
                <AtIcon size={14} />
                <span>Project</span>
              </div>
              <div className="detail-prop-control">
                <select
                  className="chip-btn"
                  disabled={!canEditWorkspace}
                  value={editingTask.projectId || ''}
                  onChange={(e) => {
                    const newProjId = e.target.value || null;
                    const p = projects.find((p) => p.id === newProjId);
                    setTasks((prev) =>
                      prev.map((t) =>
                        t.id === editingTask.id
                          ? { ...t, projectId: newProjId, projectName: p?.name || null }
                          : t
                      )
                    );
                    if (backendMode === 'bridge') {
                      fetch(`${bridgeUrl}/api/tasks/${editingTask.id}`, {
                        method: 'PATCH',
                        headers: { 'Content-Type': 'application/json' },
                        body: JSON.stringify({
                          projectId: newProjId,
                          clearProject: !newProjId,
                        }),
                      });
                    } else {
                      client.updateTask(workspaceId, editingTask.id, {
                        projectId: newProjId,
                        clearProject: !newProjId,
                      });
                    }
                  }}
                >
                  <option value="">Inbox</option>
                  {projects.map((p) => (
                    <option key={p.id} value={p.id}>
                      @ {p.name}
                    </option>
                  ))}
                </select>
              </div>
            </div>

            {/* Priority Picker */}
            <div className="detail-prop-row">
              <div className="detail-prop-label">
                <PriorityFlagIcon priority={editingTask.priority || 4} size={14} />
                <span>Priority</span>
              </div>
              <div className="detail-prop-control">
                <select
                  className="chip-btn"
                  disabled={!canEditWorkspace}
                  value={editingTask.priority || 4}
                  onChange={(e) => {
                    const prio = Number(e.target.value);
                    setTasks((prev) =>
                      prev.map((t) => (t.id === editingTask.id ? { ...t, priority: prio } : t))
                    );
                    if (backendMode === 'bridge') {
                      fetch(`${bridgeUrl}/api/tasks/${editingTask.id}`, {
                        method: 'PATCH',
                        headers: { 'Content-Type': 'application/json' },
                        body: JSON.stringify({ priority: prio }),
                      });
                    } else {
                      client.updateTask(workspaceId, editingTask.id, { priority: prio });
                    }
                  }}
                >
                  <option value={1}>P1 Priority (Urgent)</option>
                  <option value={2}>P2 Priority (High)</option>
                  <option value={3}>P3 Priority (Medium)</option>
                  <option value={4}>P4 Priority (None)</option>
                </select>
              </div>
            </div>

            {/* Status Picker */}
            <div className="detail-prop-row">
              <div className="detail-prop-label">
                <CompletedIcon size={14} />
                <span>Status</span>
              </div>
              <div className="detail-prop-control">
                <select
                  className="chip-btn"
                  disabled={!canEditWorkspace}
                  value={editingTask.status === 'Canceled' ? 'Todo' : editingTask.status || 'Todo'}
                  onChange={(e) => {
                    const st = e.target.value;
                    const isDone = st === 'Done';
                    setTasks((prev) =>
                      prev.map((t) =>
                        t.id === editingTask.id ? { ...t, status: st, isCompleted: isDone } : t
                      )
                    );
                    if (backendMode === 'bridge') {
                      fetch(`${bridgeUrl}/api/tasks/${editingTask.id}`, {
                        method: 'PATCH',
                        headers: { 'Content-Type': 'application/json' },
                        body: JSON.stringify({ status: st, isCompleted: isDone }),
                      });
                    } else {
                      client.updateTask(workspaceId, editingTask.id, {
                        status: st,
                      });
                    }
                  }}
                >
                  <option value="Todo">Todo</option>
                  <option value="InProgress">In Progress</option>
                  <option value="Done">Done</option>
                </select>
              </div>
            </div>

            {/* Due Date */}
            {(() => {
              const dueParts = splitDateTimeParts(editingTask.due?.datetime || editingTask.dueDate);
              const dueDisplayValue = dueParts.time
                ? `${dueParts.date} ${dueParts.time}`
                : dueParts.date;
              const dueTz = editingTask.due?.timezone || '';
              const dueTooltip = getDateUrgencyTooltip(
                editingTask.due?.datetime || editingTask.dueDate,
                'due'
              );
              return (
                <div className="detail-prop-row" style={{ alignItems: 'flex-start' }} title={dueTooltip || undefined}>
                  <div className="detail-prop-label" style={{ paddingTop: 4 }}>
                    <TodayCalendarIcon
                      size={14}
                      color={getDateUrgencyColor(editingTask.due?.datetime || editingTask.dueDate, '#058527')}
                    />
                    <span>Due date</span>
                  </div>
                  <div className="detail-prop-control detail-datetime-row" style={{ alignItems: 'flex-start' }}>
                    <IsoDateInput
                      className="chip-date-input"
                      enableTime
                      disabled={!canEditWorkspace}
                      value={dueDisplayValue}
                      timezone={dueTz}
                      onChange={(val, meta) => {
                        if (!val) {
                          handleUpdateTask(editingTask.id, {
                            dueDate: '',
                            ...(editingTask.due?.datetime ? { dueDatetime: '' } : {}),
                            ...(editingTask.due?.timezone ? { dueTimezone: '' } : {}),
                          });
                        } else {
                          const nextUpdates = { dueDate: meta.date };
                          if (meta.time) {
                            nextUpdates.dueDatetime = `${meta.date}T${meta.time}`;
                            if (meta.timezone || editingTask.due?.timezone) {
                              nextUpdates.dueTimezone = meta.timezone || '';
                            }
                          } else {
                            if (editingTask.due?.datetime) nextUpdates.dueDatetime = '';
                            if (editingTask.due?.timezone) nextUpdates.dueTimezone = '';
                          }
                          handleUpdateTask(editingTask.id, nextUpdates);
                        }
                      }}
                    />
                    {canEditWorkspace && dueParts.date && (
                      <button
                        className="chip-clear-btn"
                        style={{ marginTop: 4 }}
                        title="Clear due date"
                        onClick={() => {
                          handleUpdateTask(editingTask.id, {
                            dueDate: '',
                            ...(editingTask.due?.datetime ? { dueDatetime: '' } : {}),
                            ...(editingTask.due?.timezone ? { dueTimezone: '' } : {}),
                          });
                        }}
                      >
                        ×
                      </button>
                    )}
                  </div>
                </div>
              );
            })()}

            {/* Recurrence Summary & Modal Trigger */}
            <div className="detail-prop-row">
              <div className="detail-prop-label">
                <span style={{ fontSize: 13, display: 'inline-flex' }}>🔁</span>
                <span>Repeat</span>
              </div>
              <div className="detail-prop-control" style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                <button
                  type="button"
                  className="chip-btn"
                  disabled={!canEditWorkspace}
                  style={{
                    cursor: canEditWorkspace ? 'pointer' : 'default',
                    textAlign: 'left',
                    fontWeight: editingTask.recurrence ? 600 : 400,
                    color: editingTask.recurrence ? 'var(--primary-color)' : 'var(--text-muted)',
                  }}
                  title={canEditWorkspace ? "Click to configure repeat schedule" : undefined}
                  onClick={canEditWorkspace ? () => setCustomRecurrenceTask(editingTask) : undefined}
                >
                  {editingTask.recurrence
                    ? formatRecurrenceRule(editingTask.recurrence) || 'Recurring'
                    : 'Does not repeat'}
                </button>
                {canEditWorkspace && editingTask.recurrence && (
                  <button
                    type="button"
                    className="chip-clear-btn"
                    title="Remove recurrence"
                    onClick={() => handleSaveCustomRecurrence(editingTask.id, null)}
                  >
                    ×
                  </button>
                )}
              </div>
            </div>

            {/* Deadline Selector */}
            {(() => {
              const dlParts = splitDateTimeParts(editingTask.deadline);
              const dlDisplayValue = dlParts.time
                ? `${dlParts.date} ${dlParts.time}`
                : dlParts.date;
              const dlIsUtc = typeof editingTask.deadline === 'string' && editingTask.deadline.trim().endsWith('Z');
              const dlTooltip = getDateUrgencyTooltip(editingTask.deadline, 'deadline');
              return (
                <div className="detail-prop-row" style={{ alignItems: 'flex-start' }} title={dlTooltip || undefined}>
                  <div className="detail-prop-label" style={{ paddingTop: 4 }}>
                    <DeadlineIcon
                      size={14}
                      color={getDateUrgencyColor(editingTask.deadline, 'var(--text-muted)')}
                    />
                    <span>Deadline</span>
                  </div>
                  <div className="detail-prop-control detail-datetime-row" style={{ alignItems: 'flex-start' }}>
                    <IsoDateInput
                      className="chip-date-input"
                      enableTime
                      timezones={['UTC']}
                      disabled={!canEditWorkspace}
                      value={dlDisplayValue}
                      timezone={dlIsUtc ? 'UTC' : ''}
                      onChange={(val, meta) => {
                        if (!val) {
                          handleUpdateTask(editingTask.id, { deadline: '' });
                        } else if (meta.time) {
                          handleUpdateTask(editingTask.id, {
                            deadline:
                              meta.timezone === 'UTC'
                                ? `${meta.date}T${meta.time}Z`
                                : `${meta.date} ${meta.time}`,
                          });
                        } else {
                          handleUpdateTask(editingTask.id, { deadline: meta.date });
                        }
                      }}
                    />
                    {canEditWorkspace && dlParts.date && (
                      <button
                        className="chip-clear-btn"
                        style={{ marginTop: 4 }}
                        title="Clear deadline"
                        onClick={() => handleUpdateTask(editingTask.id, { deadline: '' })}
                      >
                        ×
                      </button>
                    )}
                  </div>
                </div>
              );
            })()}

            {/* Labels */}
            <div className="detail-prop-row" style={{ alignItems: 'flex-start' }}>
              <div className="detail-prop-label" style={{ paddingTop: 4 }}>
                <HashIcon size={14} />
                <span>Labels</span>
              </div>
              <div className="detail-labels-container">
                {(editingTask.labels || []).map((l) => {
                  const color = labelColorMap[l.toLowerCase()];
                  return (
                    <span
                      key={l}
                      className="task-tag"
                      style={{
                        cursor: canEditWorkspace ? 'pointer' : 'default',
                        ...(color
                          ? {
                              color,
                              borderColor: `${color}55`,
                              backgroundColor: `${color}18`,
                            }
                          : {}),
                      }}
                      title={canEditWorkspace ? "Click to remove label" : undefined}
                      onClick={canEditWorkspace ? () => handleToggleTaskLabel(editingTask.id, l, false) : undefined}
                    >
                      #{l} {canEditWorkspace && <span className="task-tag-remove">×</span>}
                    </span>
                  );
                })}
                {canEditWorkspace && (
                  <button
                    ref={labelTriggerBtnRef}
                    className="chip-btn label-picker-trigger"
                    type="button"
                    onClick={() => setIsLabelSelectorOpen((v) => !v)}
                    title="Manage or add labels"
                  >
                    <PlusIcon size={11} />
                    <span>Labels</span>
                  </button>
                )}

                {isLabelSelectorOpen && (
                  <LabelSelectorPopover
                    popoverRef={labelSelectorRef}
                    align="right"
                    selectedLabels={editingTask.labels || []}
                    allLabels={allLabels}
                    onToggleLabel={(labelName) => {
                      const isAssigned = (editingTask.labels || []).includes(labelName);
                      handleToggleTaskLabel(editingTask.id, labelName, !isAssigned);
                    }}
                    onCreateLabel={(name, color) =>
                      handleCreateWorkspaceLabel(name, color, editingTask.id)
                    }
                    onClose={() => setIsLabelSelectorOpen(false)}
                  />
                )}
              </div>
            </div>

            {/* Metadata Footer */}
            <div className="detail-section-title">System & CRDT</div>
            <div style={{ fontSize: 11, color: 'var(--text-muted)', lineHeight: 1.6 }}>
              <div>ID: <code style={{ fontSize: 10 }}>{editingTask.id}</code></div>
              <div>Sort Key: <code style={{ fontSize: 10 }}>{editingTask.sortKey}</code></div>
              {editingTask.createdAt && <div>Created: {formatLocalDate(editingTask.createdAt)}</div>}
              {editingTask.updatedAt && <div>Updated: {formatLocalDate(editingTask.updatedAt)}</div>}
            </div>
          </div>
        </aside>
      )}

      <ProjectModals editProjectColor={editProjectColor} editProjectDesc={editProjectDesc} editProjectName={editProjectName} editProjectParent={editProjectParent} editingProject={editingProject} handleCreateProject={handleCreateProject} handleDeleteProject={handleDeleteProject} handleUpdateProject={handleUpdateProject} newProjectColor={newProjectColor} newProjectDesc={newProjectDesc} newProjectName={newProjectName} newProjectParent={newProjectParent} projects={projects} setEditProjectColor={setEditProjectColor} setEditProjectDesc={setEditProjectDesc} setEditProjectName={setEditProjectName} setEditProjectParent={setEditProjectParent} setEditingProject={setEditingProject} setNewProjectColor={setNewProjectColor} setNewProjectDesc={setNewProjectDesc} setNewProjectName={setNewProjectName} setNewProjectParent={setNewProjectParent} setShowAddProjectModal={setShowAddProjectModal} showAddProjectModal={showAddProjectModal} validEditParentCandidates={validEditParentCandidates} />
      <SettingsModal apiToken={apiToken} backendMode={backendMode} bridgeUrl={bridgeUrl} handleInstallClick={handleInstallClick} installPrompt={installPrompt} isStandalone={isStandalone} loadData={loadData} serverUrl={serverUrl} setApiToken={setApiToken} setBackendMode={setBackendMode} setBridgeUrl={setBridgeUrl} setServerUrl={setServerUrl} setShowApiToken={setShowApiToken} setShowSettingsModal={setShowSettingsModal} setTzOverride={setTzOverride} setWorkspaceId={setWorkspaceId} showApiToken={showApiToken} showSettingsModal={showSettingsModal} tzOverride={tzOverride} workspaceId={workspaceId} />
      <WorkspaceModals canManageWorkspaceMembers={canManageWorkspaceMembers} currentUser={currentUser} fetchWorkspaceMembers={fetchWorkspaceMembers} handleCreateWorkspace={handleCreateWorkspace} handleInviteMember={handleInviteMember} handleRemoveMember={handleRemoveMember} handleUpdateMemberRole={handleUpdateMemberRole} inviteForm={inviteForm} isInvitingMember={isInvitingMember} loadingMembers={loadingMembers} memberActionError={memberActionError} memberActionSuccess={memberActionSuccess} newWorkspaceName={newWorkspaceName} setInviteForm={setInviteForm} setNewWorkspaceName={setNewWorkspaceName} setShowNewWorkspaceModal={setShowNewWorkspaceModal} setShowWorkspaceMembersModal={setShowWorkspaceMembersModal} showNewWorkspaceModal={showNewWorkspaceModal} showWorkspaceMembersModal={showWorkspaceMembersModal} workspaceId={workspaceId} workspaceMembers={workspaceMembers} workspaceMeta={workspaceMeta} workspacesList={workspacesList} />
    </>
  );
}
