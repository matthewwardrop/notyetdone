import { parseJsonResponse } from './client.js';

export function attachMethods(NydApiClient) {
  Object.assign(NydApiClient.prototype, {
  async listWorkspaces() {
    try {
      const query = `
        query UserWorkspaces {
          me {
            workspaces(first: 100) {
              nodes {
                id
                name
              }
            }
          }
        }
      `;
      const data = await this.graphql(query);
      return data.me?.workspaces?.nodes || [];
    } catch {
      // Fallback to REST GET /v1/workspaces
      const res = await fetch(`${this.baseUrl}/v1/workspaces`, {
        method: 'GET',
        headers: this.buildHeaders(),
      });
      if (res.ok) {
        const payload = await res.json();
        return Array.isArray(payload) ? payload : (payload.workspaces || []);
      }
      return [];
    }
  },

  async fetchWorkspaceSnapshot(workspaceId, tzOffset = null, viewQueries = []) {
    const query = `
      query WorkspaceData($wsId: String!, $tzOffset: Int, $queries: [String!]!) {
        me {
          id
          username
          displayName
          email
          isAdmin
          isActive
          defaultWorkspace {
            id
            name
          }
          workspaces(first: 100) {
            nodes {
              id
              name
              role
            }
          }
          apiTokens {
            tokenPrefix
            name
            createdAt
          }
        }
        workspace(id: $wsId) {
          id
          name
          currentSeq
          role
          members {
            role
            user {
              id
              username
              displayName
            }
          }
          labels {
            name
            color
          }
          filters(tzOffset: $tzOffset) {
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
          filterCounts(queries: $queries, tzOffset: $tzOffset)
          projects(first: 500) {
            totalCount
            nodes {
              id
              name
              description
              status
              priority
              sortKey
              hasCycleConflict
              tags
              parent {
                id
                name
              }
              rawParent {
                id
                name
              }
            }
          }
          tasks(first: 2000) {
            totalCount
            nodes {
              id
              title
              description
              status
              isCompleted
              priority
              sortKey
              dayOrder
              isCollapsed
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
              completedAt
              labels
              tags
              url
              createdAt
              updatedAt
              project {
                id
                name
              }
              parent {
                id
                title
              }
              assignee {
                id
                username
                displayName
              }
              creator {
                id
                username
                displayName
              }
            }
          }
          deletedTasks {
            id
            title
            description
            status
            isCompleted
            priority
            sortKey
            dayOrder
            isCollapsed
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
            completedAt
            labels
            tags
            url
            createdAt
            updatedAt
            project {
              id
              name
            }
            parent {
              id
              title
            }
            assignee {
              id
              username
              displayName
            }
            creator {
              id
              username
              displayName
            }
          }
        }
      }
    `;
    return this.graphql(query, { wsId: workspaceId, tzOffset, queries: viewQueries });
  },

  async fetchFilteredTasks(workspaceId, filter, tzOffset = null) {
    const query = `
      query FilteredTasks($wsId: String!, $filter: String, $tzOffset: Int) {
        workspace(id: $wsId) {
          id
          tasks(filter: $filter, tzOffset: $tzOffset, first: 2000) {
            totalCount
            nodes {
              id
              title
              description
              status
              isCompleted
              priority
              sortKey
              dayOrder
              isCollapsed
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
              completedAt
              labels
              tags
              url
              createdAt
              updatedAt
              project {
                id
                name
              }
              parent {
                id
                title
              }
              assignee {
                id
                username
                displayName
              }
              creator {
                id
                username
                displayName
              }
            }
          }
        }
      }
    `;
    const data = await this.graphql(query, { wsId: workspaceId, filter, tzOffset });
    return data?.workspace?.tasks?.nodes || [];
  },

  async fetchFilterCounts(workspaceId, queries = [], tzOffset = null) {
    const query = `
      query FilterCounts($wsId: String!, $queries: [String!]!, $tzOffset: Int) {
        workspace(id: $wsId) {
          id
          filters(tzOffset: $tzOffset) {
            id
            taskCount
          }
          filterCounts(queries: $queries, tzOffset: $tzOffset)
        }
      }
    `;
    const data = await this.graphql(query, { wsId: workspaceId, queries, tzOffset });
    return {
      filters: data?.workspace?.filters || [],
      queryCounts: data?.workspace?.filterCounts || [],
    };
  },

  async createWorkspace(name) {
    const mutation = `
      mutation CreateWorkspace($name: String!) {
        createWorkspace(name: $name) {
          id
          name
        }
      }
    `;
    const data = await this.graphql(mutation, { name });
    return data.createWorkspace;
  },

  async listWorkspaceMembers(workspaceId) {
    const res = await fetch(`${this.baseUrl}/v1/workspaces/${workspaceId}/members`, {
      method: 'GET',
      headers: this.buildHeaders(),
    });
    if (!res.ok) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}`);
    }
    return res.json();
  },

  async inviteWorkspaceMember(workspaceId, { identifier, role = 'Editor' }) {
    const res = await fetch(`${this.baseUrl}/v1/workspaces/${workspaceId}/members`, {
      method: 'POST',
      headers: this.buildHeaders(),
      body: JSON.stringify({ identifier, role }),
    });
    if (!res.ok) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}`);
    }
    return res.json();
  },

  async updateWorkspaceMemberRole(workspaceId, targetUserId, role) {
    const res = await fetch(`${this.baseUrl}/v1/workspaces/${workspaceId}/members/${targetUserId}`, {
      method: 'PATCH',
      headers: this.buildHeaders(),
      body: JSON.stringify({ role }),
    });
    if (!res.ok) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}`);
    }
    return res.json();
  },

  async removeWorkspaceMember(workspaceId, targetUserId) {
    const res = await fetch(`${this.baseUrl}/v1/workspaces/${workspaceId}/members/${targetUserId}`, {
      method: 'DELETE',
      headers: this.buildHeaders(),
    });
    if (!res.ok) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}`);
    }
    return res.json();
  },

  async addWorkspaceMember(workspaceId, identifierOrUserId, role = 'Editor') {
    const isUuid = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(identifierOrUserId);
    const body = isUuid
      ? { user_id: identifierOrUserId, role }
      : { identifier: identifierOrUserId, role };
    const res = await fetch(`${this.baseUrl}/v1/workspaces/${workspaceId}/members`, {
      method: 'POST',
      headers: this.buildHeaders(),
      body: JSON.stringify(body),
    });
    if (!res.ok) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}`);
    }
    return res.json();
  },

  async importWorkspace(workspaceId, format, data) {
    const body = typeof data === 'string' ? data : JSON.stringify(data);
    const res = await fetch(`${this.baseUrl}/v1/workspaces/${workspaceId}/import/${encodeURIComponent(format)}`, {
      method: 'POST',
      headers: {
        ...this.buildHeaders(),
        'content-type': 'application/json',
      },
      body,
    });
    return parseJsonResponse(res, 'Import workspace');
  },

  async exportWorkspace(workspaceId, format = 'json') {
    const res = await fetch(`${this.baseUrl}/v1/workspaces/${workspaceId}/export/${encodeURIComponent(format)}`, {
      method: 'GET',
      headers: this.buildHeaders(),
    });
    if (!res.ok) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}`);
    }
    return res.text();
  },

  /**
   * Queries the current workspace watermark (`currentSeq`). Uses GraphQL query directly.
   */
  });
}
