import React from 'react';
import { Modal } from './Modal';
import { TaskComposer } from './TaskComposer';

export function AddTaskModal({
  isOpen,
  onClose,
  projects = [],
  allLabels = [],
  labelColorMap = {},
  currentProject = null,
  handleCreateWorkspaceLabel,
  onCreateTask,
}) {
  return (
    <Modal
      isOpen={isOpen}
      onClose={onClose}
      className="add-task-modal-content"
      contentStyle={{ maxWidth: 540, padding: 0, overflow: 'visible' }}
    >
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          padding: '14px 18px 0 18px',
        }}
      >
        <span style={{ fontSize: 15, fontWeight: 700, color: 'var(--text-main)' }}>
          Add task
        </span>
        <button
          type="button"
          className="modal-close-btn"
          style={{
            background: 'none',
            border: 'none',
            cursor: 'pointer',
            fontSize: 18,
            color: 'var(--text-muted)',
            padding: '2px 6px',
          }}
          onClick={onClose}
        >
          ✕
        </button>
      </div>

      <TaskComposer
        mode="modal"
        projects={projects}
        currentProject={currentProject}
        allLabels={allLabels}
        labelColorMap={labelColorMap}
        handleCreateWorkspaceLabel={handleCreateWorkspaceLabel}
        onSubmit={async (taskData) => {
          await onCreateTask(taskData);
          onClose();
        }}
        onCancel={onClose}
        autoFocus={true}
      />
    </Modal>
  );
}
