#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -lt 1 ]; then
    echo "Usage: $0 <migration_name>"
    echo "Example: $0 add_task_review_status"
    echo ""
    echo "Optional environment variables:"
    echo "  MIGRATION_VERSION     Override UTC timestamp version (default: YYYY-MM-DD-HHMMSS)"
    echo "  SQLITE_DATABASE_URL   SQLite DB path/URL to diff against (default: temp DB with current migrations applied)"
    echo "  POSTGRES_DATABASE_URL Postgres URL to diff against (falls back to DATABASE_URL if postgres://; otherwise creates stub)"
    exit 1
fi

if ! command -v diesel >/dev/null 2>&1; then
    echo "Error: 'diesel' CLI not found in PATH. Run inside 'nix develop'." >&2
    exit 1
fi

NAME="$1"
VERSION="${MIGRATION_VERSION:-$(date -u +%Y-%m-%d-%H%M%S)}"

MIGRATIONS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SERVER_DIR="$(cd "${MIGRATIONS_DIR}/.." && pwd)"
SCHEMA_RS="${SERVER_DIR}/src/db/schema.rs"
PG_DIR="${MIGRATIONS_DIR}/postgres"
SQLITE_DIR="${MIGRATIONS_DIR}/sqlite"

# Resolve SQLite URL (or create an ephemeral SQLite DB with existing migrations applied)
TMP_SQLITE_DB=""
cleanup() {
    if [ -n "${TMP_SQLITE_DB}" ] && [ -f "${TMP_SQLITE_DB}" ]; then
        rm -f "${TMP_SQLITE_DB}"
    fi
}
trap cleanup EXIT

SQLITE_URL="${SQLITE_DATABASE_URL:-}"
if [ -z "${SQLITE_URL}" ] && [ -n "${DATABASE_URL:-}" ] && [[ "${DATABASE_URL}" != postgres://* ]] && [[ "${DATABASE_URL}" != postgresql://* ]]; then
    SQLITE_URL="${DATABASE_URL}"
fi
if [ -z "${SQLITE_URL}" ]; then
    TMP_SQLITE_DB="$(mktemp /tmp/nyd-diff-XXXXXX.db)"
    SQLITE_URL="${TMP_SQLITE_DB}"
    diesel migration run --migration-dir "${SQLITE_DIR}" --database-url "${SQLITE_URL}" >/dev/null
fi

diesel migration generate \
    --migration-dir "${SQLITE_DIR}" \
    --version "${VERSION}" \
    --diff-schema="${SCHEMA_RS}" \
    --database-url "${SQLITE_URL}" \
    "${NAME}"

# Resolve PostgreSQL URL if available
PG_URL="${POSTGRES_DATABASE_URL:-}"
if [ -z "${PG_URL}" ] && [ -n "${DATABASE_URL:-}" ] && { [[ "${DATABASE_URL}" == postgres://* ]] || [[ "${DATABASE_URL}" == postgresql://* ]]; }; then
    PG_URL="${DATABASE_URL}"
fi

if [ -n "${PG_URL}" ]; then
    diesel migration generate \
        --migration-dir "${PG_DIR}" \
        --version "${VERSION}" \
        --diff-schema="${SCHEMA_RS}" \
        --database-url "${PG_URL}" \
        "${NAME}"
else
    diesel migration generate \
        --migration-dir "${PG_DIR}" \
        --version "${VERSION}" \
        "${NAME}"
    echo "Note: POSTGRES_DATABASE_URL not set; generated empty PostgreSQL stubs (SQLite used --diff-schema)."
fi

echo "✓ Created Diesel migrations (version ${VERSION}):"
echo "  SQLite:     ${SQLITE_DIR}/${VERSION}_${NAME}/"
echo "  PostgreSQL: ${PG_DIR}/${VERSION}_${NAME}/"
