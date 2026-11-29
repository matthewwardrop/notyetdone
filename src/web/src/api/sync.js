export function attachMethods(TaskDbApiClient) {
  Object.assign(TaskDbApiClient.prototype, {
  async probeWorkspaceWatermark(workspaceId) {
    try {
      const query = `
        query WorkspaceWatermark($wsId: String!) {
          workspace(id: $wsId) {
            currentSeq
          }
        }
      `;
      const data = await this.graphql(query, { wsId: workspaceId });
      return data?.workspace?.currentSeq ?? null;
    } catch {
      return null;
    }
  },

  /**
   * Subscribes to real-time workspace change events via GraphQL WebSocket subscription.
   * Uses standard 'graphql-transport-ws' protocol with periodic keepalive pings.
   * Returns an unsubscribe function.
   */
  subscribeWorkspaceEvents(workspaceId, onEvent, onError) {
    let ws = null;
    let isClosed = false;
    let reconnectTimeout = null;
    let keepalivePingInterval = null;
    let reconnectDelay = 1000;
    const subId = `sub-${Math.random().toString(36).slice(2, 9)}`;

    const stopKeepalive = () => {
      if (keepalivePingInterval) {
        clearInterval(keepalivePingInterval);
        keepalivePingInterval = null;
      }
    };

    const startKeepalive = () => {
      stopKeepalive();
      keepalivePingInterval = setInterval(() => {
        try {
          if (ws && ws.readyState === WebSocket.OPEN) {
            ws.send(JSON.stringify({ type: 'ping' }));
          }
        } catch {}
      }, 20000);
    };

    const connect = () => {
      if (isClosed) return;
      try {
        const origin = this.baseUrl
          ? this.baseUrl.replace(/^http/, 'ws')
          : (typeof window !== 'undefined'
              ? `${window.location.protocol === 'https:' ? 'wss:' : 'ws:'}//${window.location.host}`
              : 'ws://127.0.0.1:4000');
        const params = new URLSearchParams();
        if (this.apiToken) {
          params.set('token', this.apiToken);
        } else if (this.userId) {
          params.set('user_id', this.userId);
        }
        const query = params.toString();
        const url = `${origin}/v1/graphql/ws${query ? `?${query}` : ''}`;

        ws = new WebSocket(url, 'graphql-transport-ws');

        ws.onopen = () => {
          reconnectDelay = 1000;
          startKeepalive();
          const authPayload = {};
          if (this.apiToken) {
            authPayload.token = this.apiToken;
            authPayload.authorization = `Bearer ${this.apiToken}`;
          }
          if (this.userId) {
            authPayload.user_id = this.userId;
            authPayload['x-user-id'] = this.userId;
          }

          console.log('[GraphQL WS] Connected to', url);
          ws.send(
            JSON.stringify({
              type: 'connection_init',
              payload: Object.keys(authPayload).length > 0 ? authPayload : undefined,
            })
          );
        };

        ws.onmessage = (ev) => {
          try {
            const msg = JSON.parse(ev.data);
            if (msg.type === 'ping') {
              ws.send(JSON.stringify({ type: 'pong' }));
            } else if (msg.type === 'pong') {
              // Keepalive acknowledged
            } else if (msg.type === 'connection_ack') {
              console.log('[GraphQL WS] Ack received, subscribing to workspace:', workspaceId);
              ws.send(
                JSON.stringify({
                  id: subId,
                  type: 'subscribe',
                  payload: {
                    query: `subscription WorkspaceEvents($wsId: String!) {
                      workspaceEvents(workspaceId: $wsId) {
                        workspaceId
                        eventType
                        entityId
                        currentSeq
                        timestamp
                      }
                    }`,
                    variables: { wsId: workspaceId },
                  },
                })
              );
            } else if ((msg.type === 'next' || msg.type === 'data') && msg.id === subId) {
              const event = msg.payload?.data?.workspaceEvents;
              if (event) {
                console.log('[GraphQL WS] Received workspace event:', event);
                if (onEvent) onEvent(event);
              }
            } else if (msg.type === 'error' && msg.id === subId) {
              console.warn('[GraphQL WS] Subscription error:', msg.payload);
              if (onError) onError(msg.payload);
            }
          } catch (e) {
            console.error('[GraphQL WS] Error handling message:', e);
          }
        };

        ws.onerror = (err) => {
          console.warn('[GraphQL WS] Socket error:', err);
          if (onError) onError(err);
        };

        ws.onclose = () => {
          stopKeepalive();
          if (!isClosed) {
            console.log('[GraphQL WS] Connection closed, reconnecting in', reconnectDelay, 'ms...');
            reconnectTimeout = setTimeout(() => {
              reconnectDelay = Math.min(reconnectDelay * 1.5, 15000);
              connect();
            }, reconnectDelay);
          }
        };
      } catch (err) {
        stopKeepalive();
        if (!isClosed) {
          reconnectTimeout = setTimeout(connect, reconnectDelay);
        }
      }
    };

    connect();

    return () => {
      isClosed = true;
      stopKeepalive();
      if (reconnectTimeout) clearTimeout(reconnectTimeout);
      if (ws) {
        try {
          if (ws.readyState === WebSocket.OPEN) {
            ws.send(JSON.stringify({ id: subId, type: 'complete' }));
          }
          ws.close();
        } catch {}
      }
    };
  },
  });
}
