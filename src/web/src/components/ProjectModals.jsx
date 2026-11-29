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

export function ProjectModals({
  editProjectColor,
  editProjectDesc,
  editProjectName,
  editProjectParent,
  editingProject,
  handleCreateProject,
  handleDeleteProject,
  handleUpdateProject,
  newProjectColor,
  newProjectDesc,
  newProjectName,
  newProjectParent,
  projects,
  setEditProjectColor,
  setEditProjectDesc,
  setEditProjectName,
  setEditProjectParent,
  setEditingProject,
  setNewProjectColor,
  setNewProjectDesc,
  setNewProjectName,
  setNewProjectParent,
  setShowAddProjectModal,
  showAddProjectModal,
  validEditParentCandidates,
}) {
  return (
    <>
      {/* Add Project Modal */}
      <Modal isOpen={showAddProjectModal} onClose={() => setShowAddProjectModal(false)}>
        <div className="modal-header">
              <h2 className="modal-title">Add project</h2>
              <button
                style={{ background: 'none', border: 'none', cursor: 'pointer', fontSize: 18 }}
                onClick={() => setShowAddProjectModal(false)}
              >
                ✕
              </button>
            </div>
            <form onSubmit={handleCreateProject}>
              <div style={{ marginBottom: 14 }}>
                <label style={{ fontSize: 12, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                  Name
                </label>
                <input
                  type="text"
                  autoFocus
                  required
                  placeholder="Project name"
                  value={newProjectName}
                  onChange={(e) => setNewProjectName(e.target.value)}
                  style={{
                    width: '100%',
                    padding: '8px 10px',
                    borderRadius: 6,
                    border: '1px solid var(--border-strong)',
                  }}
                />
              </div>

              <div style={{ marginBottom: 14 }}>
                <label style={{ fontSize: 12, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                  Description
                </label>
                <textarea
                  placeholder="Optional description"
                  value={newProjectDesc}
                  onChange={(e) => setNewProjectDesc(e.target.value)}
                  style={{
                    width: '100%',
                    padding: '8px 10px',
                    borderRadius: 6,
                    border: '1px solid var(--border-strong)',
                    minHeight: 60,
                  }}
                />
              </div>

              <div style={{ marginBottom: 20 }}>
                <label style={{ fontSize: 12, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                  Parent Project (optional)
                </label>
                <select
                  value={newProjectParent}
                  onChange={(e) => setNewProjectParent(e.target.value)}
                  style={{
                    width: '100%',
                    padding: '8px 10px',
                    borderRadius: 6,
                    border: '1px solid var(--border-strong)',
                  }}
                >
                  <option value="">(None - Root Project)</option>
                  {projects.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.name}
                    </option>
                  ))}
                </select>
              </div>

              <div style={{ marginBottom: 20 }}>
                <label style={{ fontSize: 12, fontWeight: 600, display: 'block', marginBottom: 8 }}>
                  Color
                </label>
                <div style={{ display: 'flex', gap: 8, alignItems: 'center', flexWrap: 'wrap' }}>
                  {PROJECT_COLORS.map((c) => {
                    const isSelected = newProjectColor.toLowerCase() === c.toLowerCase();
                    const meta = PROJECT_COLOR_META.find(
                      (m) => m.color.toLowerCase() === c.toLowerCase()
                    );
                    return (
                      <button
                        key={c}
                        type="button"
                        className={`context-color-btn ${isSelected ? 'active' : ''}`}
                        style={{ backgroundColor: c, width: 26, height: 26 }}
                        title={meta?.name || c}
                        onClick={() => setNewProjectColor(c)}
                      >
                        {isSelected && <CheckIcon size={14} color="#ffffff" />}
                      </button>
                    );
                  })}

                  {/* Custom color selector dot */}
                  <label
                    className={`context-color-btn custom-color-btn ${
                      !PROJECT_COLORS.some((c) => c.toLowerCase() === newProjectColor.toLowerCase())
                        ? 'active'
                        : ''
                    }`}
                    style={
                      !PROJECT_COLORS.some((c) => c.toLowerCase() === newProjectColor.toLowerCase())
                        ? { backgroundColor: newProjectColor, width: 26, height: 26 }
                        : { width: 26, height: 26 }
                    }
                    title="Custom color selector"
                  >
                    <input
                      type="color"
                      value={
                        newProjectColor.startsWith('#') && newProjectColor.length === 7
                          ? newProjectColor
                          : '#7c3aed'
                      }
                      onChange={(e) => setNewProjectColor(e.target.value)}
                      style={{ position: 'absolute', opacity: 0, width: 0, height: 0, pointerEvents: 'none' }}
                    />
                    {!PROJECT_COLORS.some((c) => c.toLowerCase() === newProjectColor.toLowerCase()) ? (
                      <CheckIcon size={14} color="#ffffff" />
                    ) : (
                      <span
                        style={{
                          fontSize: 14,
                          fontWeight: 700,
                          color: '#ffffff',
                          textShadow: '0 1px 2px rgba(0,0,0,0.8)',
                          lineHeight: 1,
                        }}
                      >
                        +
                      </span>
                    )}
                  </label>
                </div>
              </div>

              <div style={{ display: 'flex', justifyContent: 'flex-end', gap: 10 }}>
                <button
                  type="button"
                  className="btn-secondary"
                  onClick={() => setShowAddProjectModal(false)}
                >
                  Cancel
                </button>
                <button type="submit" className="btn-primary">
                  Add project
                </button>
              </div>
            </form>
      </Modal>

      {/* Edit Project Modal */}
      <Modal isOpen={Boolean(editingProject)} onClose={() => setEditingProject(null)}>
        <div className="modal-header">
              <h2 className="modal-title">Edit project</h2>
              <button
                style={{ background: 'none', border: 'none', cursor: 'pointer', fontSize: 18 }}
                onClick={() => setEditingProject(null)}
              >
                ✕
              </button>
            </div>
            <form onSubmit={handleUpdateProject}>
              <div style={{ marginBottom: 14 }}>
                <label style={{ fontSize: 12, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                  Name
                </label>
                <input
                  type="text"
                  autoFocus
                  required
                  placeholder="Project name"
                  value={editProjectName}
                  onChange={(e) => setEditProjectName(e.target.value)}
                  style={{
                    width: '100%',
                    padding: '8px 10px',
                    borderRadius: 6,
                    border: '1px solid var(--border-strong)',
                  }}
                />
              </div>

              <div style={{ marginBottom: 14 }}>
                <label style={{ fontSize: 12, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                  Description
                </label>
                <textarea
                  placeholder="Optional description"
                  value={editProjectDesc}
                  onChange={(e) => setEditProjectDesc(e.target.value)}
                  style={{
                    width: '100%',
                    padding: '8px 10px',
                    borderRadius: 6,
                    border: '1px solid var(--border-strong)',
                    minHeight: 60,
                  }}
                />
              </div>

              <div style={{ marginBottom: 14 }}>
                <label style={{ fontSize: 12, fontWeight: 600, display: 'block', marginBottom: 4 }}>
                  Parent Project
                </label>
                <select
                  value={editProjectParent}
                  onChange={(e) => setEditProjectParent(e.target.value)}
                  style={{
                    width: '100%',
                    padding: '8px 10px',
                    borderRadius: 6,
                    border: '1px solid var(--border-strong)',
                  }}
                >
                  <option value="">(None - Root Project)</option>
                  {validEditParentCandidates.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.name}
                    </option>
                  ))}
                </select>
              </div>

              <div style={{ marginBottom: 20 }}>
                <label style={{ fontSize: 12, fontWeight: 600, display: 'block', marginBottom: 8 }}>
                  Color
                </label>
                <div style={{ display: 'flex', gap: 8, alignItems: 'center', flexWrap: 'wrap' }}>
                  {PROJECT_COLORS.map((c) => {
                    const isSelected = editProjectColor.toLowerCase() === c.toLowerCase();
                    const meta = PROJECT_COLOR_META.find(
                      (m) => m.color.toLowerCase() === c.toLowerCase()
                    );
                    return (
                      <button
                        key={c}
                        type="button"
                        className={`context-color-btn ${isSelected ? 'active' : ''}`}
                        style={{ backgroundColor: c, width: 26, height: 26 }}
                        title={meta?.name || c}
                        onClick={() => setEditProjectColor(c)}
                      >
                        {isSelected && <CheckIcon size={14} color="#ffffff" />}
                      </button>
                    );
                  })}

                  {/* Custom color selector dot */}
                  <label
                    className={`context-color-btn custom-color-btn ${
                      !PROJECT_COLORS.some((c) => c.toLowerCase() === editProjectColor.toLowerCase())
                        ? 'active'
                        : ''
                    }`}
                    style={
                      !PROJECT_COLORS.some((c) => c.toLowerCase() === editProjectColor.toLowerCase())
                        ? { backgroundColor: editProjectColor, width: 26, height: 26 }
                        : { width: 26, height: 26 }
                    }
                    title="Custom color selector"
                  >
                    <input
                      type="color"
                      value={
                        editProjectColor.startsWith('#') && editProjectColor.length === 7
                          ? editProjectColor
                          : '#7c3aed'
                      }
                      onChange={(e) => setEditProjectColor(e.target.value)}
                      style={{ position: 'absolute', opacity: 0, width: 0, height: 0, pointerEvents: 'none' }}
                    />
                    {!PROJECT_COLORS.some((c) => c.toLowerCase() === editProjectColor.toLowerCase()) ? (
                      <CheckIcon size={14} color="#ffffff" />
                    ) : (
                      <span
                        style={{
                          fontSize: 14,
                          fontWeight: 700,
                          color: '#ffffff',
                          textShadow: '0 1px 2px rgba(0,0,0,0.8)',
                          lineHeight: 1,
                        }}
                      >
                        +
                      </span>
                    )}
                  </label>
                </div>
              </div>

              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                <button
                  type="button"
                  className="btn-secondary"
                  style={{ color: '#d1453b', borderColor: 'rgba(209, 69, 59, 0.3)' }}
                  onClick={() => {
                    const toDeleteId = editingProject.id;
                    setEditingProject(null);
                    handleDeleteProject(toDeleteId);
                  }}
                >
                  Delete project
                </button>
                <div style={{ display: 'flex', gap: 10 }}>
                  <button
                    type="button"
                    className="btn-secondary"
                    onClick={() => setEditingProject(null)}
                  >
                    Cancel
                  </button>
                  <button type="submit" className="btn-primary">
                    Save
                  </button>
                </div>
              </div>
            </form>
      </Modal>

    </>
  );
}
