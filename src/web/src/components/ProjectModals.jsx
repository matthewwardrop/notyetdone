import React from 'react';
import { Modal } from './Modal';
import { ColorSelector } from './ColorPicker';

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
                <ColorSelector
                  color={newProjectColor}
                  size={26}
                  onSelectPreset={setNewProjectColor}
                  onChangeCustom={setNewProjectColor}
                  applyTitle="Done"
                />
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
                <ColorSelector
                  color={editProjectColor}
                  size={26}
                  onSelectPreset={setEditProjectColor}
                  onChangeCustom={setEditProjectColor}
                  applyTitle="Done"
                />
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
