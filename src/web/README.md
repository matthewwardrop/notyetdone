# NotYetDone Web App

A responsive web application for **NotYetDone** (`nyd`) built with React 19 and Vite.

It supports two connection modes (switchable live via the top navigation bar):
1. **Direct `nyd-server` API** (default): Talks directly to `nyd-server` via GraphQL (`/v1/graphql`) and REST endpoints with real-time WebSocket sync watermark monitoring.
2. **Local `nyd-sdk` UniFFI Bridge**: Connects to a local SQLite replica managed by the Rust/Python UniFFI bindings (`python/bridge.py`), giving full offline-first CRDT capabilities.

---

## Quick Start

### Option A: All-in-One Bundled Server (Zero Node.js dependency at runtime)

Compile and run `nyd-server` with the optional `bundle-ui` feature:
```bash
cargo run -p nyd-server --features bundle-ui
```
Open **`http://localhost:4000`** in your browser. The React UI and backend APIs are served directly from a single self-contained binary!

You can also pass `--no-ui` or set `NYD_SERVE_UI=0` to run without serving the bundled frontend.

---

### Option B: Separate Backend & Frontend (Development Mode)

#### 1. Ensure `nyd-server` is running

In one terminal:
```bash
cargo run -p nyd-server
```
By default, this listens on `http://127.0.0.1:4000`.

---

#### 2. Run the Web Application

In another terminal, start Vite in dev mode:
```bash
cd src/web
npm run dev
```
Open **`http://localhost:5173`** in your browser.

---

### 3. Optional: Running via the Local UniFFI Rust/Python Bridge

If you want the web app to be backed directly by a local SQLite + Automerge CRDT replica using the Rust UniFFI bindings:

1. Launch the local bridge:
   ```bash
   python3 python/bridge.py --port 5174
   ```
2. In the web app header, click the connection badge (`Server API` / `UniFFI Bridge`) and choose **UniFFI Python Bridge**.
3. Mutations will now commit to the local SQLite database via `TaskDbClient` and synchronize over WebSocket when you click the sync button or call `/api/sync`.

---

## Features

- **Clean Task UI**:
  - Top navigation header with quick search and quick-add task trigger.
  - Collapsible sidebar with standard views: **Inbox**, **Today**, **Upcoming**, **Completed**, plus **Projects** and **Labels**.
  - Priority checkboxes (`P1` red, `P2` orange, `P3` blue, `P4` grey) with hover actions.
  - In-line task composer with priority picker, project selector, and label tags.
- **Cycle Conflict Detection**: Project hierarchy cycle detection flags rendered directly in the UI.
- **Dual Backend Support**: Seamless toggle between direct server API and local offline UniFFI client bridge.
