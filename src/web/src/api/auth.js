import { parseJsonResponse } from './client.js';

export function attachMethods(TaskDbApiClient) {
  Object.assign(TaskDbApiClient.prototype, {
  async getMe() {
    const res = await fetch(`${this.baseUrl}/v1/me`, {
      method: 'GET',
      headers: this.buildHeaders(),
    });
    const data = await parseJsonResponse(res, 'user profile');
    if (data?.user) {
      data.user.isAdmin = Boolean(data.user.isAdmin ?? data.user.is_admin);
      data.user.is_admin = Boolean(data.user.isAdmin ?? data.user.is_admin);
      data.user.displayName = data.user.displayName || data.user.display_name || data.user.username;
    }
    return data;
  },

  async registerUser({ username, displayName, email, tokenName }) {
    const res = await fetch(`${this.baseUrl}/v1/users`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        username,
        display_name: displayName || username,
        email: email || null,
        token_name: tokenName || 'web-app',
      }),
    });
    return parseJsonResponse(res, 'user registration');
  },

  async getAuthStatus() {
    const res = await fetch(`${this.baseUrl}/v1/auth/status`, {
      method: 'GET',
    });
    return parseJsonResponse(res, 'authentication status check');
  },

  async loginUser({ username, password, token, tokenName }) {
    const res = await fetch(`${this.baseUrl}/v1/auth/login`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        username: username || undefined,
        password: password || undefined,
        token: token || undefined,
        token_name: tokenName || 'web-app',
      }),
    });
    return parseJsonResponse(res, 'user login');
  },

  async signupUser({ username, password, displayName, email, tokenName }) {
    const res = await fetch(`${this.baseUrl}/v1/auth/signup`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        username,
        password: password || null,
        display_name: displayName || username,
        email: email || null,
        token_name: tokenName || 'web-app',
      }),
    });
    return parseJsonResponse(res, 'account creation');
  },

  async changePassword({ currentPassword, newPassword }) {
    const res = await fetch(`${this.baseUrl}/v1/me/password`, {
      method: 'POST',
      headers: this.buildHeaders(),
      body: JSON.stringify({
        current_password: currentPassword || null,
        new_password: newPassword,
      }),
    });
    if (!res.ok) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}`);
    }
    return res.json();
  },

  async createApiToken(name) {
    const mutation = `
      mutation CreateToken($name: String!) {
        me {
          createApiToken(name: $name) {
            apiToken
            tokenPrefix
            name
            createdAt
          }
        }
      }
    `;
    const data = await this.graphql(mutation, { name });
    return data.me.createApiToken;
  },

  });
}
