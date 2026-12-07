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
import { LabelSelectorPopover, formatLocalDate } from './LabelSelectorPopover';
import { TaskComposer } from './TaskComposer';

export function MainContent({
  allLabels,
  activeSavedFilter = null,
  canEditWorkspace,
  collapsedGroups,
  completedTasksInView,
  currentProject,
  currentView,
  deletedTasks,
  errorMessage,
  filterError = '',
  filteredTasks,
  onSaveSearchAsFilter,
  searchQuery = '',
  setSearchQuery,
  groupBy,
  handleCreateTask,
  handleCreateWorkspaceLabel,
  handleNavigate,
  handleRestoreTask,
  handleToggleNewTaskLabel,
  isAddingTask,
  isCompletedSectionCollapsed,
  isNewTaskLabelSelectorOpen,
  isViewMenuOpen,
  labelColorMap,
  newTaskDesc,
  newTaskLabelSelectorRef,
  newTaskLabelTriggerBtnRef,
  newTaskLabels,
  newTaskPriority,
  newTaskProject,
  newTaskTitle,
  projectBreadcrumbs,
  projects,
  renderTaskItem,
  setErrorMessage,
  setIsAddingTask,
  setIsCompletedSectionCollapsed,
  setIsNewTaskLabelSelectorOpen,
  setIsViewMenuOpen,
  setNewTaskDesc,
  setNewTaskLabels,
  setNewTaskPriority,
  setNewTaskProject,
  setNewTaskTitle,
  setFilterContextMenu,
  setProjectContextMenu,
  showCompletedTasks,
  sortBy,
  sortDirection,
  taskGroups,
  tasks,
  toggleGroupCollapse,
  toggleShowCompletedTasks,
  toggleSortDirection,
  updateGroupBy,
  updateSortBy,
  viewMenuBtnRef,
  viewMenuRef,
}) {
  return (
    <>
      {/* Main Content Area */}
      <main className="main-content">
        <div className="content-inner">
          {errorMessage && (
            <div
              style={{
                background: '#fee2e2',
                color: '#b91c1c',
                padding: '10px 14px',
                borderRadius: 6,
                marginBottom: 20,
                fontSize: 13,
                display: 'flex',
                justifyContent: 'space-between',
              }}
            >
              <span>{errorMessage}</span>
              <button
                style={{ background: 'none', border: 'none', cursor: 'pointer', fontWeight: 'bold' }}
                onClick={() => setErrorMessage('')}
              >
                ×
              </button>
            </div>
          )}

          {/* View Title */}
          {filterError && (
            <div
              style={{
                background: '#fef3c7',
                color: '#92400e',
                padding: '8px 14px',
                borderRadius: 6,
                marginBottom: 16,
                fontSize: 13,
              }}
            >
              Filter syntax error: {filterError}
            </div>
          )}
          <div className="view-header">
            <div className="view-header-row">
              <div className="view-header-left">
                {projectBreadcrumbs.length > 1 && (
                  <div
                    style={{
                      display: 'flex',
                      alignItems: 'center',
                      gap: 6,
                      fontSize: 12,
                      color: 'var(--text-muted)',
                      marginBottom: 6,
                    }}
                  >
                    {projectBreadcrumbs.map((bc, idx) => (
                      <React.Fragment key={bc.id}>
                        {idx > 0 && <span>/</span>}
                        <span
                          style={{
                            cursor: idx < projectBreadcrumbs.length - 1 ? 'pointer' : 'default',
                            fontWeight: idx === projectBreadcrumbs.length - 1 ? 600 : 400,
                            color: idx === projectBreadcrumbs.length - 1 ? 'var(--text-main)' : 'inherit',
                          }}
                          onClick={() => {
                            if (idx < projectBreadcrumbs.length - 1) handleNavigate(bc.id);
                          }}
                        >
                          {bc.name}
                        </span>
                      </React.Fragment>
                    ))}
                  </div>
                )}
                <h1 className="view-title">
                  {currentView === 'search' && (
                    <span style={{ display: 'inline-flex', alignItems: 'center', gap: 8 }}>
                      <SearchIcon size={22} />
                      <span>Search</span>
                    </span>
                  )}
                  {currentView === 'inbox' && 'Inbox'}
                  {currentView === 'today' && 'Today'}
                  {currentView === 'upcoming' && 'Upcoming'}
                  {currentView === 'completed' && 'Completed'}
                  {currentView === 'trash' && 'Trash'}
                  {currentView.startsWith('label:') && (
                    <span style={{ display: 'inline-flex', alignItems: 'center', gap: 8 }}>
                      <FiltersLabelsIcon
                        size={22}
                        color={labelColorMap[currentView.replace('label:', '').toLowerCase()] || '#eb8909'}
                      />
                      <span>@{currentView.replace('label:', '')}</span>
                    </span>
                  )}
                  {currentView.startsWith('filter:') && activeSavedFilter && (
                    <span style={{ display: 'inline-flex', alignItems: 'center', gap: 8 }}>
                      <FiltersLabelsIcon
                        size={22}
                        color={activeSavedFilter.color || '#eb8909'}
                      />
                      <span>{activeSavedFilter.name}</span>
                    </span>
                  )}
                  {currentProject && (
                    <>
                      <HashIcon size={24} color={getProjectColor(currentProject.id)} />
                      <span>{currentProject.name}</span>
                      {currentProject.hasCycleConflict && (
                        <span
                          className="cycle-conflict-tag"
                          style={{ fontSize: 12, padding: '2px 8px' }}
                          title="Parent cycle broken by CRDT! Displayed as root project."
                        >
                          <WarningIcon size={12} />
                          cycle conflict resolved
                        </span>
                      )}
                    </>
                  )}
                </h1>
                <div className="view-subtitle">
                  {currentView === 'trash'
                    ? `${deletedTasks.length} deleted task${deletedTasks.length === 1 ? '' : 's'}`
                    : currentView === 'search' && !searchQuery.trim()
                    ? 'Enter a filter query to search tasks across your workspace'
                    : `${filteredTasks.length} task${filteredTasks.length === 1 ? '' : 's'}${
                        showCompletedTasks && completedTasksInView.length > 0
                          ? ` (${completedTasksInView.length} completed)`
                          : ''
                      }${currentProject?.description ? ` — ${currentProject.description}` : ''}${
                        activeSavedFilter ? ` — ${activeSavedFilter.query}` : ''
                      }`}
                </div>
              </div>

              {currentView !== 'trash' && (
                <div className="view-header-right">
                  {searchQuery.trim() && canEditWorkspace && onSaveSearchAsFilter && (
                    <button
                      type="button"
                      className="view-options-btn"
                      title="Save current search as a filter"
                      onClick={() => onSaveSearchAsFilter(searchQuery.trim())}
                    >
                      <FiltersLabelsIcon size={14} />
                      <span>Save Filter</span>
                    </button>
                  )}
                  {currentProject && canEditWorkspace && (
                    <button
                      className="view-options-btn"
                      title="Project options"
                      onClick={(e) => {
                        e.stopPropagation();
                        const rect = e.currentTarget.getBoundingClientRect();
                        setProjectContextMenu({
                          project: currentProject,
                          x: rect.left - 180,
                          y: rect.bottom + 4,
                        });
                      }}
                    >
                      <MoreHorizontalIcon size={15} />
                    </button>
                  )}
                  {activeSavedFilter && canEditWorkspace && setFilterContextMenu && (
                    <button
                      className="view-options-btn"
                      title="Filter options"
                      onClick={(e) => {
                        e.stopPropagation();
                        const rect = e.currentTarget.getBoundingClientRect();
                        setFilterContextMenu({
                          filter: activeSavedFilter,
                          x: rect.left - 180,
                          y: rect.bottom + 4,
                        });
                      }}
                    >
                      <MoreHorizontalIcon size={15} />
                    </button>
                  )}

                  <button
                    ref={viewMenuBtnRef}
                    className={`view-options-btn ${
                      groupBy !== 'none' || sortBy !== 'default' || showCompletedTasks ? 'active' : ''
                    }`}
                    onClick={() => setIsViewMenuOpen((v) => !v)}
                    title="View options: sort and group tasks"
                  >
                    <ViewOptionsIcon size={15} />
                    <span>View</span>
                    {(groupBy !== 'none' || sortBy !== 'default' || showCompletedTasks) && (
                      <span className="view-options-active-dot" />
                    )}
                  </button>

                  {isViewMenuOpen && (
                    <div ref={viewMenuRef} className="view-options-dropdown">
                      <div className="view-menu-section">
                        <div className="view-menu-header">Group by</div>
                        <select
                          className="view-menu-select"
                          value={groupBy}
                          onChange={(e) => updateGroupBy(e.target.value)}
                        >
                          <option value="none">None (Default)</option>
                          <option value="priority">Priority</option>
                          <option value="status">Status</option>
                          <option value="dueDate">Due Date</option>
                          <option value="deadline">Deadline</option>
                          <option value="createdAt">Date Created</option>
                          <option value="project">Project</option>
                        </select>
                      </div>

                      <div className="view-menu-divider" />

                      <div className="view-menu-section">
                        <div className="view-menu-header">Sort by</div>
                        <select
                          className="view-menu-select"
                          value={sortBy}
                          onChange={(e) => updateSortBy(e.target.value)}
                        >
                          <option value="default">Manual (sortKey)</option>
                          <option value="priority">Priority</option>
                          <option value="dueDate">Due Date</option>
                          <option value="deadline">Deadline</option>
                          <option value="title">Title (Alphabetical)</option>
                          <option value="createdAt">Date Created</option>
                        </select>
                      </div>

                      <div className="view-menu-divider" />

                      <div className="view-menu-section">
                        <div className="view-menu-header">Ordering</div>
                        <div className="view-order-toggle">
                          <button
                            className={`view-order-btn ${sortDirection === 'asc' ? 'active' : ''}`}
                            onClick={() => toggleSortDirection('asc')}
                          >
                            Ascending
                          </button>
                          <button
                            className={`view-order-btn ${sortDirection === 'desc' ? 'active' : ''}`}
                            onClick={() => toggleSortDirection('desc')}
                          >
                            Descending
                          </button>
                        </div>
                      </div>

                      <div className="view-menu-divider" />

                      <div className="view-menu-section">
                        <label className="view-menu-checkbox-row">
                          <input
                            type="checkbox"
                            checked={showCompletedTasks}
                            onChange={toggleShowCompletedTasks}
                          />
                          <span>Show completed tasks</span>
                        </label>
                      </div>
                    </div>
                  )}
                </div>
              )}
            </div>
          </div>

          {/* Tasks List */}
          {currentView === 'trash' ? (
            <div className="task-list">
              {deletedTasks.map((task) => (
                <div key={task.id} className="task-item task-item-deleted">
                  <div className="task-checkbox-container" style={{ cursor: 'default' }}>
                    <div
                      className="task-checkbox priority-4"
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        justifyContent: 'center',
                        borderColor: 'var(--text-muted)',
                      }}
                    >
                      <TrashIcon size={12} color="var(--text-muted)" />
                    </div>
                  </div>

                  <div className="task-body">
                    <div
                      className="task-title"
                      style={{
                        textDecoration: 'line-through',
                        color: 'var(--text-muted)',
                      }}
                    >
                      {task.title}
                    </div>

                    <div className="task-meta">
                      {task.projectName && (
                        <span className="task-tag">
                          <HashIcon size={12} color={getProjectColor(task.projectId)} />
                          {task.projectName}
                        </span>
                      )}

                      {(task.labels || []).map((l) => {
                        const color = labelColorMap[l.toLowerCase()];
                        return (
                          <span
                            key={l}
                            className="task-tag"
                            style={
                              color
                                ? {
                                    color,
                                    borderColor: `${color}44`,
                                    backgroundColor: `${color}14`,
                                  }
                                : {}
                            }
                          >
                            @{l}
                          </span>
                        );
                      })}

                      {task.updatedAt && (
                        <span className="task-due" title="Last modified / deleted">
                          Deleted: {formatLocalDate(task.updatedAt)}
                        </span>
                      )}
                    </div>
                  </div>

                  <div className="task-actions" style={{ opacity: 1 }}>
                    <button
                      className="restore-task-btn"
                      onClick={() => handleRestoreTask(task.id)}
                      title="Restore task"
                    >
                      Restore
                    </button>
                  </div>
                </div>
              ))}

              {deletedTasks.length === 0 && (
                <div
                  style={{
                    padding: '48px 0',
                    textAlign: 'center',
                    color: 'var(--text-muted)',
                    fontSize: 14,
                  }}
                >
                  Trash is empty. Tasks you delete will appear here and can be restored anytime.
                </div>
              )}
            </div>
          ) : (
            <>
              {currentView === 'search' && (
                <div style={{ marginBottom: 20 }}>
                  <div className="search-view-box">
                    <SearchIcon size={16} color="var(--text-muted)" />
                    <input
                      type="text"
                      className="search-view-input"
                      placeholder="Filter tasks... (e.g. ##Engineering & (@urgent | p1) & !complete)"
                      value={searchQuery}
                      onChange={(e) => setSearchQuery && setSearchQuery(e.target.value)}
                      autoFocus
                    />
                    {searchQuery && (
                      <button
                        type="button"
                        className="search-view-clear-btn"
                        title="Clear search"
                        onClick={() => setSearchQuery && setSearchQuery('')}
                      >
                        ×
                      </button>
                    )}
                  </div>
                  <div style={{ fontSize: 11.5, color: 'var(--text-muted)', marginTop: 8 }}>
                    Supports <code>&amp;</code>, <code>|</code>, <code>!</code>, <code>()</code>,{' '}
                    <code>#project</code>, <code>##project</code>, <code>@label</code>,{' '}
                    <code>p1</code>–<code>p4</code>, <code>!due</code>,{' '}
                    <code>created before: -4 hours</code>, <code>today at 3pm</code>, and text search.
                    Completed tasks are hidden by default unless you include <code>complete</code>.
                  </div>
                </div>
              )}

              <div className="task-list">
            {taskGroups.map((group) => {
              const isGroupCollapsed = Boolean(collapsedGroups[group.key]);
              return (
                <div key={group.key} className="task-group-section">
                  {group.title && (
                    <div
                      className="task-group-header"
                      onClick={() => toggleGroupCollapse(group.key)}
                    >
                      <button
                        className="tree-expander-btn"
                        tabIndex={-1}
                        onClick={(e) => {
                          e.stopPropagation();
                          toggleGroupCollapse(group.key);
                        }}
                      >
                        <ChevronIcon size={12} expanded={!isGroupCollapsed} />
                      </button>
                      {group.icon}
                      <span
                        className="task-group-title"
                        style={{ color: group.color || 'inherit' }}
                      >
                        {group.title}
                      </span>
                      <span className="task-group-count">{group.count}</span>
                      <div className="task-group-line" />
                    </div>
                  )}

                  {!isGroupCollapsed && (
                    <div className="task-group-items">
                      {group.tasks.map((task) => renderTaskItem(task))}
                      {group.title && group.tasks.length === 0 && (
                        <div className="task-group-empty">No tasks in this section</div>
                      )}
                    </div>
                  )}
                </div>
              );
            })}

            {filteredTasks.length === 0 && !isAddingTask && (
              <div
                style={{
                  padding: '48px 0',
                  textAlign: 'center',
                  color: 'var(--text-muted)',
                  fontSize: 14,
                }}
              >
                {currentView === 'search' && !searchQuery.trim()
                  ? 'Enter a filter query above to search tasks.'
                  : currentView.startsWith('filter:') || currentView === 'search' || searchQuery.trim()
                  ? 'No tasks match this filter.'
                  : 'No tasks here right now. Click "Add task" below to create one!'}
              </div>
            )}
          </div>

          {/* Quick Add Task Section (hidden in filtered/search views) */}
          {!currentView.startsWith('filter:') && currentView !== 'search' && !searchQuery.trim() && (canEditWorkspace ? (
            isAddingTask ? (
              <TaskComposer
                mode="inline"
                projects={projects}
                currentProject={currentProject}
                allLabels={allLabels}
                labelColorMap={labelColorMap}
                handleCreateWorkspaceLabel={handleCreateWorkspaceLabel}
                onSubmit={handleCreateTask}
                onCancel={() => setIsAddingTask(false)}
                autoFocus={true}
              />
            ) : (
              <button
                className="add-task-trigger"
                onClick={() => {
                  if (currentProject) {
                    setNewTaskProject(currentProject.id);
                  }
                  setIsAddingTask(true);
                }}
              >
                <div className="plus-circle">
                  <PlusIcon size={16} />
                </div>
                <span>Add task</span>
              </button>
            )
          ) : (
            <div
              className="viewer-readonly-notice"
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: 8,
                padding: '12px 16px',
                marginTop: 16,
                fontSize: 13,
                color: 'var(--text-muted)',
                background: 'var(--bg-secondary)',
                borderRadius: 8,
                border: '1px solid var(--border-color)',
              }}
            >
              <EyeIcon size={16} />
              <span>You have view-only access to this workspace.</span>
            </div>
          ))}

          {/* Completed items section below all the tasks and the "Add Task" button */}
          {showCompletedTasks && currentView !== 'completed' && completedTasksInView.length > 0 && (
            <div className="completed-section">
              <div
                className="completed-section-header"
                onClick={() => setIsCompletedSectionCollapsed((v) => !v)}
              >
                <button
                  className="tree-expander-btn"
                  tabIndex={-1}
                  onClick={(e) => {
                    e.stopPropagation();
                    setIsCompletedSectionCollapsed((v) => !v);
                  }}
                >
                  <ChevronIcon size={12} expanded={!isCompletedSectionCollapsed} />
                </button>
                <CompletedIcon size={15} color="#058527" />
                <span className="completed-section-title">Completed</span>
                <span className="completed-section-count">{completedTasksInView.length}</span>
                <div className="completed-section-line" />
              </div>

              {!isCompletedSectionCollapsed && (
                <div className="completed-section-items">
                  {completedTasksInView.map((task) => renderTaskItem(task))}
                </div>
              )}
            </div>
          )}
            </>
          )}
        </div>
      </main>

    </>
  );
}
