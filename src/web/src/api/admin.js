import { parseJsonResponse } from './client.js';

export function attachMethods(TaskDbApiClient) {
  Object.assign(TaskDbApiClient.prototype, {
  async adminListUsers() {
    const res = await fetch(`${this.baseUrl}/v1/admin/users`, {
      method: 'GET',
      headers: this.buildHeaders(),
    });
    if (!res.ok) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}`);
    }
    return res.json();
  },

  async adminCreateUser({ username, password, displayName, email, isAdmin, tokenName }) {
    const res = await fetch(`${this.baseUrl}/v1/admin/users`, {
      method: 'POST',
      headers: this.buildHeaders(),
      body: JSON.stringify({
        username,
        password: password || null,
        display_name: displayName || username,
        email: email || null,
        is_admin: Boolean(isAdmin),
        token_name: tokenName || 'admin-created',
      }),
    });
    if (!res.ok) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}`);
    }
    return res.json();
  },

  async adminSetUserPassword(userId, password) {
    const res = await fetch(`${this.baseUrl}/v1/admin/users/${userId}/password`, {
      method: 'POST',
      headers: this.buildHeaders(),
      body: JSON.stringify({ password }),
    });
    if (!res.ok) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}`);
    }
    return res.json();
  },

  async adminUpdateUser(userId, { displayName, email, isAdmin, isActive, password }) {
    const body = {};
    if (displayName !== undefined) body.display_name = displayName;
    if (email !== undefined) body.email = email;
    if (isAdmin !== undefined) body.is_admin = isAdmin;
    if (isActive !== undefined) body.is_active = isActive;
    if (password !== undefined) body.password = password;

    const res = await fetch(`${this.baseUrl}/v1/admin/users/${userId}`, {
      method: 'PATCH',
      headers: this.buildHeaders(),
      body: JSON.stringify(body),
    });
    if (!res.ok) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}`);
    }
    return res.json();
  },

  async adminDeleteUser(userId) {
    const res = await fetch(`${this.baseUrl}/v1/admin/users/${userId}`, {
      method: 'DELETE',
      headers: this.buildHeaders(),
    });
    if (!res.ok) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}`);
    }
    return res.json();
  },

  async adminCreateUserToken(userId, name = 'admin-issued') {
    const res = await fetch(`${this.baseUrl}/v1/admin/users/${userId}/tokens`, {
      method: 'POST',
      headers: this.buildHeaders(),
      body: JSON.stringify({ name }),
    });
    if (!res.ok) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}`);
    }
    return res.json();
  },

  async adminGetConfig() {
    const res = await fetch(`${this.baseUrl}/v1/admin/config`, {
      method: 'GET',
      headers: this.buildHeaders(),
    });
    if (!res.ok) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}`);
    }
    return res.json();
  },

  async adminUpdateConfig({ allowRegistration }) {
    const res = await fetch(`${this.baseUrl}/v1/admin/config`, {
      method: 'PATCH',
      headers: this.buildHeaders(),
      body: JSON.stringify({
        allow_registration: allowRegistration,
      }),
    });
    if (!res.ok) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}`);
    }
    return res.json();
  },

  });
}
