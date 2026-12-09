export function attachMethods(NydApiClient) {
  Object.assign(NydApiClient.prototype, {
  async createTask(workspaceId, { title, description = '', priority = null, projectId = null, parentId = null, assigneeId = null, labels = [], dueDate = null, deadline = null }) {
    const createMutation = `
      mutation CreateTask($wsId: String!, $input: GqlCreateTaskInput!) {
        workspace(id: $wsId) {
          createTask(input: $input) {
            id
            title
            description
            status
            isCompleted
            priority
            sortKey
            labels
            createdAt
            updatedAt
            project { id name }
            parent { id title }
            assignee { id username displayName }
          }
        }
      }
    `;
    const data = await this.graphql(createMutation, {
      wsId: workspaceId,
      input: {
        title,
        description,
        priority: priority ? Number(priority) : null,
        projectId: projectId || null,
        parentId: parentId || null,
        assigneeId: assigneeId || null,
      },
    });
    const created = data.workspace.createTask;
    const extraUpdates = {};
    if (labels && labels.length > 0) extraUpdates.addLabels = labels;
    if (dueDate) extraUpdates.dueDate = dueDate;
    if (deadline) extraUpdates.deadline = deadline;
    if (Object.keys(extraUpdates).length > 0) {
      return this.updateTask(workspaceId, created.id, extraUpdates);
    }
    return created;
  },

  async createLabel(workspaceId, name, color = null) {
    const mutation = `
      mutation CreateLabel($wsId: String!, $name: String!, $color: String) {
        workspace(id: $wsId) {
          createLabel(name: $name, color: $color) {
            name
            color
          }
        }
      }
    `;
    const res = await this.graphql(mutation, { wsId: workspaceId, name, color });
    return res?.workspace?.createLabel;
  },

  async deleteLabel(workspaceId, name) {
    const mutation = `
      mutation DeleteLabel($wsId: String!, $name: String!) {
        workspace(id: $wsId) {
          deleteLabel(name: $name)
        }
      }
    `;
    const res = await this.graphql(mutation, { wsId: workspaceId, name });
    return res?.workspace?.deleteLabel;
  },

  async updateTask(workspaceId, taskId, input) {
    const mutation = `
      mutation UpdateTask($wsId: String!, $taskId: String!, $input: GqlUpdateTaskInput!) {
        workspace(id: $wsId) {
          updateTask(id: $taskId, input: $input) {
            id
            title
            description
            status
            isCompleted
            priority
            sortKey
            startDate
            dueDate
            due {
              date
              datetime
              timezone
              string
              lang
              isRecurring
            }
            deadline {
              date
              lang
            }
            labels
            createdAt
            updatedAt
            project { id name }
            parent { id title }
            assignee { id username displayName }
          }
        }
      }
    `;
    const gqlInput = {};
    if (input.title !== undefined) gqlInput.title = input.title;
    if (input.description !== undefined) gqlInput.description = input.description;
    if (input.status !== undefined) gqlInput.status = input.status;
    if (input.priority !== undefined) gqlInput.priority = input.priority;
    if (input.projectId !== undefined) gqlInput.projectId = input.projectId;
    if (input.clearProject !== undefined) gqlInput.clearProject = Boolean(input.clearProject);
    if (input.parentId !== undefined) gqlInput.parentId = input.parentId;
    if (input.clearParent !== undefined) gqlInput.clearParent = Boolean(input.clearParent);
    if (input.sortKey !== undefined) gqlInput.sortKey = input.sortKey;
    if (input.dueDate !== undefined) gqlInput.dueDate = input.dueDate;
    if (input.dueDatetime !== undefined) gqlInput.dueDatetime = input.dueDatetime;
    if (input.dueTimezone !== undefined) gqlInput.dueTimezone = input.dueTimezone;
    if (input.dueString !== undefined) gqlInput.dueString = input.dueString;
    if (input.isRecurring !== undefined) gqlInput.isRecurring = input.isRecurring;
    if (input.deadline !== undefined) gqlInput.deadline = input.deadline;
    if (input.assigneeId !== undefined) gqlInput.assigneeId = input.assigneeId;
    if (input.addLabels !== undefined) gqlInput.addLabels = input.addLabels;
    if (input.removeLabels !== undefined) gqlInput.removeLabels = input.removeLabels;
    if (input.addTags !== undefined) gqlInput.addTags = input.addTags;
    if (input.removeTags !== undefined) gqlInput.removeTags = input.removeTags;

    const data = await this.graphql(mutation, {
      wsId: workspaceId,
      taskId,
      input: gqlInput,
    });
    return data.workspace.updateTask;
  },

  async deleteTask(workspaceId, taskId) {
    try {
      const mutation = `
        mutation DeleteTask($wsId: String!, $taskId: String!) {
          workspace(id: $wsId) {
            deleteTask(id: $taskId)
          }
        }
      `;
      const res = await this.graphql(mutation, { wsId: workspaceId, taskId });
      return res?.workspace?.deleteTask;
    } catch {
      const res = await fetch(`${this.baseUrl}/v1/workspaces/${workspaceId}/tasks/${taskId}`, {
        method: 'DELETE',
        headers: this.buildHeaders(),
      });
      return res.ok;
    }
  },

  async restoreTask(workspaceId, taskId) {
    try {
      const mutation = `
        mutation RestoreTask($wsId: String!, $taskId: String!) {
          workspace(id: $wsId) {
            restoreTask(id: $taskId) {
              id
              title
              status
              isCompleted
            }
          }
        }
      `;
      const res = await this.graphql(mutation, { wsId: workspaceId, taskId });
      return res?.workspace?.restoreTask;
    } catch {
      const res = await fetch(`${this.baseUrl}/v1/workspaces/${workspaceId}/tasks/${taskId}/restore`, {
        method: 'POST',
        headers: this.buildHeaders(),
      });
      return res.ok;
    }
  },

  async deleteProject(workspaceId, projectId) {
    try {
      const mutation = `
        mutation DeleteProject($wsId: String!, $projectId: String!) {
          workspace(id: $wsId) {
            deleteProject(id: $projectId)
          }
        }
      `;
      const res = await this.graphql(mutation, { wsId: workspaceId, projectId });
      return res?.workspace?.deleteProject;
    } catch {
      const res = await fetch(`${this.baseUrl}/v1/workspaces/${workspaceId}/projects/${projectId}`, {
        method: 'DELETE',
        headers: this.buildHeaders(),
      });
      return res.ok;
    }
  },

  async createProject(workspaceId, { name, description = '', parentId = null }) {
    const mutation = `
      mutation CreateProject($wsId: String!, $name: String!, $description: String!, $parentId: String) {
        workspace(id: $wsId) {
          createProject(name: $name, description: $description, parentId: $parentId) {
            id
            name
            description
            status
            priority
            sortKey
            hasCycleConflict
            parent { id name }
          }
        }
      }
    `;
    const data = await this.graphql(mutation, {
      wsId: workspaceId,
      name,
      description,
      parentId: parentId || null,
    });
    return data.workspace.createProject;
  },

  async updateProject(workspaceId, projectId, input) {
    const mutation = `
      mutation UpdateProject($wsId: String!, $projectId: String!, $input: GqlUpdateProjectInput!) {
        workspace(id: $wsId) {
          updateProject(id: $projectId, input: $input) {
            id
            name
            description
            status
            priority
            sortKey
            hasCycleConflict
            parent { id name }
          }
        }
      }
    `;
    const gqlInput = {};
    if (input.name !== undefined) gqlInput.name = input.name;
    if (input.description !== undefined) gqlInput.description = input.description;
    if (input.parentId !== undefined) gqlInput.parentId = input.parentId;
    if (input.clearParent !== undefined) gqlInput.clearParent = Boolean(input.clearParent);
    if (input.status !== undefined) gqlInput.status = input.status;
    if (input.priority !== undefined) gqlInput.priority = input.priority;
    if (input.sortKey !== undefined) gqlInput.sortKey = input.sortKey;

    const data = await this.graphql(mutation, {
      wsId: workspaceId,
      projectId,
      input: gqlInput,
    });
    return data.workspace.updateProject;
  },

  async createFilter(workspaceId, { name, query, color = null, sortKey = null }) {
    const mutation = `
      mutation CreateFilter($wsId: String!, $name: String!, $query: String!, $color: String, $sortKey: String) {
        workspace(id: $wsId) {
          createFilter(name: $name, query: $query, color: $color, sortKey: $sortKey) {
            id
            workspaceId
            name
            query
            color
            sortKey
            taskCount
            createdAt
            updatedAt
          }
        }
      }
    `;
    const data = await this.graphql(mutation, { wsId: workspaceId, name, query, color, sortKey });
    return data.workspace.createFilter;
  },

  async updateFilter(workspaceId, filterId, { name = null, query = null, color = null, sortKey = null }) {
    const mutation = `
      mutation UpdateFilter($wsId: String!, $id: String!, $name: String, $query: String, $color: String, $sortKey: String) {
        workspace(id: $wsId) {
          updateFilter(id: $id, name: $name, query: $query, color: $color, sortKey: $sortKey) {
            id
            workspaceId
            name
            query
            color
            sortKey
            taskCount
            createdAt
            updatedAt
          }
        }
      }
    `;
    const data = await this.graphql(mutation, { wsId: workspaceId, id: filterId, name, query, color, sortKey });
    return data.workspace.updateFilter;
  },

  async deleteFilter(workspaceId, filterId) {
    const mutation = `
      mutation DeleteFilter($wsId: String!, $id: String!) {
        workspace(id: $wsId) {
          deleteFilter(id: $id)
        }
      }
    `;
    const data = await this.graphql(mutation, { wsId: workspaceId, id: filterId });
    return data?.workspace?.deleteFilter;
  },

  });
}
