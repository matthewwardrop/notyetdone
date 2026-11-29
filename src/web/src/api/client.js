/**
 * NotYetDone API Client (GraphQL + REST + WebSocket Sync Watermark Monitor)
 */

export const DEFAULT_WORKSPACE_ID = '';
export const DEFAULT_USER_ID = '';

export async function parseJsonResponse(res, actionDescription = 'API request') {
  const contentType = res.headers.get('content-type') || '';
  if (!res.ok) {
    if (contentType.includes('application/json')) {
      const errBody = await res.json().catch(() => ({}));
      throw new Error(errBody.error || `HTTP ${res.status}: ${res.statusText}`);
    }
    const text = await res.text().catch(() => '');
    if (text.startsWith('<!doctype') || text.startsWith('<html') || text.startsWith('<!DOCTYPE')) {
      throw new Error(`Server returned HTML error (HTTP ${res.status}). Verify your server connection settings.`);
    }
    throw new Error(text.trim() || `HTTP ${res.status}: ${res.statusText}`);
  }

  if (!contentType.includes('application/json')) {
    const text = await res.text().catch(() => '');
    if (text.startsWith('<!doctype') || text.startsWith('<html') || text.startsWith('<!DOCTYPE')) {
      throw new Error(`Server returned HTML instead of JSON for ${actionDescription}. Please verify Server URL in Backend Settings.`);
    }
    try {
      return JSON.parse(text);
    } catch {
      throw new Error(`Invalid response format from server for ${actionDescription}.`);
    }
  }

  return res.json();
}

export class NydApiClient {
  constructor({ baseUrl = '', apiToken = '', userId = '' } = {}) {
    let clean = (baseUrl || '').trim().replace(/\/+$/, '');
    if (clean) {
      if (!clean.startsWith('http://') && !clean.startsWith('https://')) {
        // If it looks like host:port or IP or domain (e.g. nas:4000 or 100.121.83.35:4000)
        if (clean.includes(':') || clean.includes('.')) {
          const proto = (typeof window !== 'undefined' && window.location?.protocol) ? window.location.protocol : 'http:';
          clean = `${proto}//${clean}`;
        } else {
          // It's a stray word or invalid string (e.g. "automuu") -> disregard it and connect to current server
          clean = '';
        }
      }
      try {
        if (clean.startsWith('http://') || clean.startsWith('https://')) {
          const parsed = new URL(clean);
          const path = parsed.pathname.replace(/\/+$/, '');
          if (['/login', '/signin', '/auth/login', '/v1', '/v1/auth/login', '/v1/auth/status', '/'].includes(path)) {
            clean = parsed.origin;
          } else {
            clean = clean.replace(/\/v1$/, '').replace(/\/+$/, '');
          }
        }
      } catch {
        clean = '';
      }
    }
    this.baseUrl = clean;
    this.apiToken = apiToken.trim();
    this.userId = userId.trim();
  }

  buildHeaders() {
    const headers = {
      'Content-Type': 'application/json',
    };
    if (this.apiToken) {
      headers['Authorization'] = `Bearer ${this.apiToken}`;
    } else if (this.userId) {
      headers['x-user-id'] = this.userId;
    }
    return headers;
  }

  async graphql(query, variables = {}) {
    const res = await fetch(`${this.baseUrl}/v1/graphql`, {
      method: 'POST',
      headers: this.buildHeaders(),
      body: JSON.stringify({ query, variables }),
    });
    const payload = await parseJsonResponse(res, 'GraphQL query');
    if (payload.errors && payload.errors.length > 0) {
      throw new Error(payload.errors.map((e) => e.message).join('; '));
    }
    return payload.data;
  }
}

export const TaskDbApiClient = NydApiClient;
