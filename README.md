# NotYetDone (`nyd`)

**NotYetDone (`nyd`)** is a modern, local-first, multi-user task management system and sync engine. It combines the speed, privacy, and offline capabilities of local SQLite storage with the collaborative power of Automerge Conflict-Free Replicated Data Types (CRDTs) and a robust synchronization server backed by PostgreSQL or SQLite.

> [!WARNING]
> This project is in early beta form, and has been cowritten using AI. While this
> AI has been guided fairly closely, many details (especially the UI components)
> have not yet been thoroughly reviewed (though the functionality has been
> somewhat tested).

---

## Highlights

- **Local-First & Offline-First**: Instant sub-millisecond local reads and writes with zero network latency. Operates fully offline and synchronizes automatically upon reconnecting.
- **Collaborative Conflict-Free Merging**: Powered by Automerge CRDTs. Concurrent edits—including character-level Markdown descriptions, tag collections, and ordering—converge deterministically without data loss.
- **Hierarchical Projects with Cycle Prevention**: Deterministic parent-pointer hierarchy CTEs that automatically detect and break cyclic moves without blocking user mutations.
- **Fractional Index Reordering**: Lexicographical fractional indexing enables infinite reordering of tasks without re-indexing sibling items.
- **Multi-User Workspaces & RBAC**: Real-time multi-user collaboration with strict role-based access control (`Owner`, `Admin`, `Editor`, `Viewer`).
- **Comprehensive Extensibility**:
  - **CLI (`nyd`)**: Rich CLI with colored terminal output, raw JSON piping, offline mode, and automatic remote sync.
  - **Plugins**: Extensible import/export plugin framework supporting JSON and Todoist (including live API fetch and sync).
  - **Web Application**: Responsive progressive web application with offline service worker.
  - **Home Assistant Integration**: Native Home Assistant `todo` platform component with UI config flow and auto-discovery.
  - **Nix & NixOS**: Flake with declarative NixOS module (`services.nyd-server`), overlays, and packages.
  - **Multi-Language SDK**: Mozilla UniFFI bindings for Python, C, Swift, and Kotlin.

---

## Workspace Structure

```
├── src/
│   ├── crates/
│   │   ├── nyd-core/       # Pure Automerge CRDT data model, sync protocol, recurrence engine, fractional indexing
│   │   ├── nyd-sdk/        # Client library, local SQLite cache, FTS5 search, and UniFFI bindings
│   │   ├── nyd-server/     # Axum server, Diesel migrations, PostgreSQL/SQLite store, REST, GraphQL, Web UI
│   │   └── nyd-cli/        # 'nyd' command-line binary with subcommands and plugin registry
│   └── web/                # React + Vite Progressive Web App frontend
├── nix/
│   └── modules/        # NixOS service module for nyd-server
├── docker-compose.yml  # Multi-container production stack (PostgreSQL 16 + nyd-server)
└── flake.nix           # Nix flake providing packages, NixOS modules, and dev shells
```

---

## Quickstart

### 1. Using the CLI (`nyd`)

Install via Nix or Cargo:
```bash
# Run directly via Nix Flake
nix run github:matthewwardrop/notyetdone -- --help

# Or compile and install locally
cargo install --path src/crates/nyd-cli
```

Basic CLI commands:
```bash
# Create and view tasks locally
nyd task create "Ship v1 release" --desc "Complete Nix flake & documentation" --priority 1 --due today
nyd task list
nyd task complete <TASK_ID>

# Manage projects
nyd project create "Work" --desc "Work projects and deliverables"
nyd task create "Prepare roadmap" --project "Work"

# Import & Export
nyd export json -o backup.json
nyd import json backup.json

# Todoist Import / Export (with automatic priority mapping and idempotency)
nyd import todoist backup_todoist.json --project "Work"
nyd import todoist --token "<TODOIST_TOKEN>" --sync
nyd export todoist -a -o todoist_export.json

# Authenticate with remote server and synchronize
nyd auth login --username alice --password secret --server http://localhost:4000
nyd sync
```

---

### 2. Running the Server (`nyd-server`)

The server provides WebSocket sync, REST API, GraphQL, and the bundled Web UI:

```bash
# Run with SQLite (standalone)
cargo run -p nyd-server -- serve --port 4000 --db nyd.db

# Run with PostgreSQL
NYD_DB_URL="postgres://nyd:secret@localhost:5432/nyd" cargo run -p nyd-server -- serve --port 4000
```

Or use the pre-built container image from GitHub Container Registry (`ghcr.io/matthewwardrop/notyetdone`), which bundles both `nyd-server` and the Web UI so no local build is required.

#### Option A: Standalone Docker (SQLite)

```bash
docker run -d \
  --name nyd-server \
  --restart unless-stopped \
  -p 4000:4000 \
  -v nyd-data:/data \
  ghcr.io/matthewwardrop/notyetdone:latest
```

To pin a specific release tag, replace `:latest` with a version tag (e.g. `:0.1.0`), or use `:unstable` to track the latest build from `main`. You can also pass configuration flags via `-e`, for example to disable public registration or point at an external PostgreSQL instance:

```bash
docker run -d \
  --name nyd-server \
  --restart unless-stopped \
  -p 4000:4000 \
  -e NYD_DB_URL="postgres://nyd:secret@db-host:5432/nyd" \
  -e NYD_ALLOW_REGISTRATION=false \
  ghcr.io/matthewwardrop/notyetdone:latest
```

#### Option B: Docker Compose (PostgreSQL)

Use the provided [`docker-compose.yml`](docker-compose.yml) and [`.env.example`](.env.example) to run `nyd-server` with PostgreSQL 16:

```bash
# 1. Copy the example environment file and customize passwords/settings
cp .env.example .env

# 2. Start the stack (pulls the pre-built image from ghcr.io)
docker compose up -d
```

To upgrade to a newer image later:
```bash
docker compose pull && docker compose up -d
```

#### Server Environment Variables

| Variable | Default | Description |
| --- | --- | --- |
| `NYD_BIND_ADDR` | `0.0.0.0:4000` | Address and port the server listens on |
| `NYD_DB_URL` | `nyd.db` (`sqlite:///data/nyd.db` in Docker) | Database connection URL (`sqlite:///...`, `postgres://...`, or SQLite file path) |
| `NYD_SERVE_UI` | `1` | Serve the bundled Web UI (`1`/`true` or `0`/`false`) |
| `NYD_ENABLE_GRAPHIQL` | `0` | Enable GraphiQL playground at `/graphiql` (`1`/`true` or `0`/`false`) |
| `NYD_ALLOW_REGISTRATION` | `true` | Allow public account self-registration (`true` or `false`) |

Access the web dashboard at `http://localhost:4000` or (if `NYD_ENABLE_GRAPHIQL=1`) the GraphiQL playground at `http://localhost:4000/graphiql`.

---

### 3. Nix & NixOS Deployment

#### In your `flake.nix`:
```nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    nyd.url = "github:matthewwardrop/notyetdone";
  };

  outputs = { self, nixpkgs, nyd }: {
    nixosConfigurations.my-server = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        nyd.nixosModules.nyd-server

        {
          # Configure NotYetDone server
          services.nyd-server = {
            enable = true;
            port = 4000;
            openFirewall = true;
            databaseUrl = "postgresql://nyd:secret@localhost:5432/nyd";
          };

          # Install CLI system-wide
          environment.systemPackages = [ nyd.packages.x86_64-linux.nyd ];
        }
      ];
    };
  };
}
```

---

## Database Migrations

Database schema migrations are managed with Diesel for both PostgreSQL and SQLite:
- Run migrations: automatically executed on server startup, or via `diesel migration run`.
- Generate migrations: run `./src/crates/nyd-server/migrations/new-migration.sh <migration_name>` to generate paired SQLite and PostgreSQL SQL files.

---

## License

Licensed under the Apache License, Version 2.0 ([LICENSE](LICENSE)).
