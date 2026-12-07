#!/usr/bin/env python3
"""
TaskDB Python Example Client (powered by Mozilla UniFFI bindings for `taskdb-sdk`).

Supports running multiple separate instances (each backed by its own local SQLite +
Automerge CRDT database) and synchronizing them via `taskdb-server` over the
Two-Tier Multiplexed WebSocket Sync Protocol (`/v1/ws/sync`).

Usage examples:
  # Terminal 1 (auto-selects client-instance-1.db):
  python3 python/client.py

  # Terminal 2 (auto-selects client-instance-2.db while instance 1 is running):
  python3 python/client.py

  # Or specify explicit database files / instance numbers:
  python3 python/client.py --db alice.db
  python3 python/client.py --db bob.db

  # One-shot CLI subcommands:
  python3 python/client.py --db alice.db add "Draft RFC" -d "Initial CRDT design" -p 1
  python3 python/client.py --db alice.db sync
  python3 python/client.py --db bob.db sync
  python3 python/client.py --db bob.db list

  # Run automated two-instance convergence verification:
  python3 python/client.py test-two-instances
"""

from __future__ import annotations

import argparse
import base64
import datetime
import fcntl
import hashlib
import json
import os
import shlex
import socket
import ssl
import struct
import sys
import tempfile
import time
import urllib.parse
import uuid
from pathlib import Path
from typing import List, Optional, Set, Tuple

# Ensure `python/` directory is on sys.path so `import nyd_sdk` always succeeds
PYTHON_DIR = Path(__file__).resolve().parent
if str(PYTHON_DIR) not in sys.path:
    sys.path.insert(0, str(PYTHON_DIR))

from nyd_sdk import (  # noqa: E402
    CreateProjectInput,
    CreateTaskInput,
    NydClient,
    ProjectView,
    SyncResult,
    TaskDeadlineView,
    TaskDueView,
    TaskFilter,
    TaskView,
    UpdateProjectInput,
    UpdateTaskInput,
)

TaskDbClient = NydClient

DEFAULT_SERVER_URL = os.environ.get("NYD_SERVER_URL") or os.environ.get("TASKDB_SERVER_URL", "http://127.0.0.1:4000")
DEFAULT_WORKSPACE_ID = os.environ.get("NYD_WORKSPACE_ID") or os.environ.get(
    "TASKDB_WORKSPACE_ID", "00000000-0000-0000-0000-000000000001"
)
DEFAULT_USER_ID = os.environ.get("NYD_USER_ID") or os.environ.get(
    "TASKDB_USER_ID", "00000000-0000-0000-0000-000000000001"
)
DEFAULT_TOKEN = os.environ.get("TASKDB_TOKEN", None)

SUBCOMMANDS = {
    "sync",
    "list",
    "ls",
    "tasks",
    "add",
    "create-task",
    "edit",
    "update-task",
    "done",
    "complete",
    "delete",
    "delete-task",
    "restore",
    "restore-task",
    "splice",
    "search",
    "projects",
    "create-project",
    "info",
    "watch",
    "shell",
    "repl",
    "test-two-instances",
}


class SimpleWebSocket:
    """Minimal zero-dependency RFC 6455 WebSocket client using Python's standard library."""

    GUID = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11"

    def __init__(self, url: str, headers: Optional[dict] = None, timeout: float = 15.0):
        parsed = urllib.parse.urlparse(url)
        use_tls = parsed.scheme in ("wss", "https")
        host = parsed.hostname or "127.0.0.1"
        port = parsed.port or (443 if use_tls else 80)
        path = parsed.path or "/"
        if parsed.query:
            path = f"{path}?{parsed.query}"

        raw_sock = socket.create_connection((host, port), timeout=timeout)
        if use_tls:
            ctx = ssl.create_default_context()
            self.sock: socket.socket = ctx.wrap_socket(raw_sock, server_hostname=host)
        else:
            self.sock = raw_sock

        key = base64.b64encode(os.urandom(16)).decode("ascii")
        req_lines = [
            f"GET {path} HTTP/1.1",
            f"Host: {host}:{port}",
            "Upgrade: websocket",
            "Connection: Upgrade",
            f"Sec-WebSocket-Key: {key}",
            "Sec-WebSocket-Version: 13",
        ]
        if headers:
            for k, v in headers.items():
                req_lines.append(f"{k}: {v}")
        req_lines.append("\r\n")
        self.sock.sendall("\r\n".join(req_lines).encode("utf-8"))

        resp_buf = b""
        while b"\r\n\r\n" not in resp_buf:
            chunk = self.sock.recv(4096)
            if not chunk:
                raise ConnectionError("WebSocket handshake closed unexpectedly by server")
            resp_buf += chunk

        header_bytes, self._leftover = resp_buf.split(b"\r\n\r\n", 1)
        status_line = header_bytes.split(b"\r\n", 1)[0].decode("latin1")
        if " 101 " not in status_line:
            raise ConnectionError(f"WebSocket upgrade failed: {status_line}")

        expected_accept = base64.b64encode(
            hashlib.sha1((key + self.GUID).encode("ascii")).digest()
        ).decode("ascii")
        if expected_accept.encode("ascii") not in header_bytes:
            raise ConnectionError("Invalid Sec-WebSocket-Accept in handshake")

    def _recv_exact(self, n: int) -> bytes:
        buf = bytearray()
        if self._leftover:
            take = min(len(self._leftover), n)
            buf.extend(self._leftover[:take])
            self._leftover = self._leftover[take:]
        while len(buf) < n:
            chunk = self.sock.recv(n - len(buf))
            if not chunk:
                raise EOFError("WebSocket connection closed")
            buf.extend(chunk)
        return bytes(buf)

    def send_text(self, text: str) -> None:
        payload = text.encode("utf-8")
        mask_key = os.urandom(4)
        header = bytearray([0x81])  # FIN=1, opcode=1 (text)
        length = len(payload)
        if length < 126:
            header.append(0x80 | length)
        elif length < 65536:
            header.append(0x80 | 126)
            header.extend(struct.pack("!H", length))
        else:
            header.append(0x80 | 127)
            header.extend(struct.pack("!Q", length))
        header.extend(mask_key)
        masked = bytes(b ^ mask_key[i & 3] for i, b in enumerate(payload))
        self.sock.sendall(bytes(header) + masked)

    def recv_text(self) -> Optional[str]:
        fragments: List[bytes] = []
        while True:
            b1, b2 = self._recv_exact(2)
            fin = (b1 & 0x80) != 0
            opcode = b1 & 0x0F
            masked = (b2 & 0x80) != 0
            length = b2 & 0x7F
            if length == 126:
                (length,) = struct.unpack("!H", self._recv_exact(2))
            elif length == 127:
                (length,) = struct.unpack("!Q", self._recv_exact(8))
            mask_key = self._recv_exact(4) if masked else b""
            data = self._recv_exact(length)
            if masked:
                data = bytes(b ^ mask_key[i & 3] for i, b in enumerate(data))

            if opcode == 0x8:  # Close
                return None
            if opcode == 0x9:  # Ping -> reply Pong
                self._send_control(0xA, data)
                continue
            if opcode == 0xA:  # Pong
                continue
            if opcode in (0x1, 0x0):
                fragments.append(data)
                if fin:
                    return b"".join(fragments).decode("utf-8")

    def _send_control(self, opcode: int, payload: bytes = b"") -> None:
        mask_key = os.urandom(4)
        header = bytes([0x80 | opcode, 0x80 | len(payload)]) + mask_key
        masked = bytes(b ^ mask_key[i & 3] for i, b in enumerate(payload))
        try:
            self.sock.sendall(header + masked)
        except OSError:
            pass

    def close(self) -> None:
        try:
            self.sock.close()
        except OSError:
            pass


def build_ws_sync_url(
    server_url: str, actor_id: Optional[str], auth_token: Optional[str]
) -> str:
    trimmed = server_url.strip().rstrip("/")
    if trimmed.startswith("http://"):
        ws_base = "ws://" + trimmed[len("http://") :]
    elif trimmed.startswith("https://"):
        ws_base = "wss://" + trimmed[len("https://") :]
    elif trimmed.startswith(("ws://", "wss://")):
        ws_base = trimmed
    else:
        ws_base = "ws://" + trimmed

    if "?" in ws_base:
        without_query, existing_query = ws_base.split("?", 1)
    else:
        without_query, existing_query = ws_base, ""

    without_query = without_query.rstrip("/")
    endpoint = (
        without_query
        if without_query.endswith("/v1/ws/sync")
        else f"{without_query}/v1/ws/sync"
    )

    params: List[str] = [existing_query] if existing_query else []
    if auth_token and auth_token.strip():
        tok = auth_token.strip()
        try:
            uuid.UUID(tok)
            params.append(f"user_id={urllib.parse.quote(tok)}")
        except ValueError:
            params.append(f"token={urllib.parse.quote(tok)}")
    elif actor_id:
        params.append(f"user_id={urllib.parse.quote(actor_id)}")

    return f"{endpoint}?{'&'.join(params)}" if params else endpoint


def sync_sdk_client_over_ws(
    sdk: TaskDbClient,
    server_url: str,
    workspace_id: str,
    auth_token: Optional[str] = None,
) -> SyncResult:
    """Executes the Two-Tier Multiplexed Automerge Sync Protocol over `/v1/ws/sync`
    using UniFFI `TaskDbClient` sync methods."""
    actor_id = sdk.actor_user_id()
    primary_url = build_ws_sync_url(server_url, actor_id, auth_token)
    try:
        return _run_ws_sync_session(sdk, primary_url, workspace_id, auth_token)
    except RuntimeError as exc:
        if auth_token is None and "is not a member of workspace" in str(exc):
            fallback_url = build_ws_sync_url(server_url, None, None)
            return _run_ws_sync_session(sdk, fallback_url, workspace_id, None)
        raise


def _run_ws_sync_session(
    sdk: TaskDbClient,
    ws_url: str,
    workspace_id: str,
    auth_token: Optional[str],
) -> SyncResult:
    headers = {}
    if auth_token and auth_token.strip().startswith("tdb_"):
        headers["Authorization"] = f"Bearer {auth_token.strip()}"

    ws = SimpleWebSocket(ws_url, headers=headers)
    try:
        sentinel_json = json.dumps(
            {
                "type": "ClientHello",
                "workspace_id": workspace_id,
                "last_seen_workspace_seq": (1 << 63) - 1,
                "dirty_documents": [],
            }
        )
        hello_json = sdk.build_client_hello_json(workspace_id)

        frames_sent = 1
        frames_received = 0

        ws.send_text(hello_json)
        ws.send_text(sentinel_json)

        active_docs: List[dict] = []
        got_primary_catalog = False
        server_initiated_docs: Set[str] = set()
        outgoing: List[str] = []
        latest_server_seq = 0

        while True:
            raw = ws.recv_text()
            if raw is None:
                break
            msg = json.loads(raw)
            msg_type = msg.get("type")

            if msg_type == "ServerDeltaCatalog":
                seq = int(msg.get("server_workspace_seq", 0))
                latest_server_seq = max(latest_server_seq, seq)
                if not got_primary_catalog:
                    got_primary_catalog = True
                    frames_received += 1
                    active_docs = msg.get("active_documents", [])
                else:
                    break
            elif msg_type == "DocSyncFrame":
                frames_received += 1
                doc_id = msg["document_id"]
                server_initiated_docs.add(doc_id)
                reply = sdk.receive_server_frame_json(raw)
                if reply is not None:
                    outgoing.append(reply)
            elif msg_type == "DocSyncAck":
                frames_received += 1
                sdk.receive_server_frame_json(raw)
            elif msg_type == "SyncErrorFrame":
                raise RuntimeError(f"Server sync error: {msg.get('message')}")

        for doc_ref in active_docs:
            doc_id = doc_ref["document_id"]
            entity_type = doc_ref["entity_type"]
            if doc_id not in server_initiated_docs:
                frame = sdk.generate_doc_sync_frame_json(workspace_id, doc_id, entity_type)
                if frame is not None:
                    outgoing.append(frame)

        for _round in range(16):
            if not outgoing:
                break
            batch = outgoing
            outgoing = []
            for frame_json in batch:
                ws.send_text(frame_json)
                frames_sent += 1
            ws.send_text(sentinel_json)

            while True:
                raw = ws.recv_text()
                if raw is None:
                    break
                msg = json.loads(raw)
                msg_type = msg.get("type")
                if msg_type == "ServerDeltaCatalog":
                    seq = int(msg.get("server_workspace_seq", 0))
                    latest_server_seq = max(latest_server_seq, seq)
                    break
                elif msg_type == "DocSyncFrame":
                    frames_received += 1
                    reply = sdk.receive_server_frame_json(raw)
                    if reply is not None:
                        outgoing.append(reply)
                elif msg_type == "DocSyncAck":
                    frames_received += 1
                    sdk.receive_server_frame_json(raw)
                elif msg_type == "SyncErrorFrame":
                    raise RuntimeError(f"Server sync error: {msg.get('message')}")

        if latest_server_seq > 0:
            sdk.advance_workspace_seq(workspace_id, latest_server_seq)

        last_seq = sdk.last_seen_workspace_seq(workspace_id)
        return SyncResult(
            workspace_id=workspace_id,
            last_seen_workspace_seq=last_seq,
            active_documents_count=len(active_docs),
            frames_sent=frames_sent,
            frames_received=frames_received,
        )
    finally:
        ws.close()


class InstanceLock:
    """Holds an advisory file lock so concurrent `python3 python/client.py` invocations
    without `--db` automatically pick distinct instance database files."""

    def __init__(self, instance_num: int, db_path: Path, lock_file):
        self.instance_num = instance_num
        self.db_path = db_path
        self._lock_file = lock_file

    def close(self) -> None:
        if self._lock_file is not None:
            try:
                fcntl.flock(self._lock_file.fileno(), fcntl.LOCK_UN)
            except OSError:
                pass
            try:
                self._lock_file.close()
            except OSError:
                pass
            self._lock_file = None


def acquire_auto_instance_db(base_dir: Path) -> InstanceLock:
    for idx in range(1, 100):
        db_path = base_dir / f"client-instance-{idx}.db"
        lock_path = base_dir / f".client-instance-{idx}.lock"
        f = open(lock_path, "w")
        try:
            fcntl.flock(f.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
            f.write(f"{os.getpid()}\n")
            f.flush()
            return InstanceLock(idx, db_path, f)
        except BlockingIOError:
            f.close()
            continue
    fallback = base_dir / f"client-pid-{os.getpid()}.db"
    return InstanceLock(os.getpid(), fallback, None)


class TaskDbPythonClient:
    """High-level wrapper around UniFFI `TaskDbClient` with sync and CLI helpers."""

    def __init__(
        self,
        db_path: str,
        server_url: str = DEFAULT_SERVER_URL,
        workspace_id: str = DEFAULT_WORKSPACE_ID,
        user_id: str = DEFAULT_USER_ID,
        token: Optional[str] = DEFAULT_TOKEN,
        auto_sync: bool = False,
    ):
        self.db_path = db_path
        self.server_url = server_url.rstrip("/")
        self.workspace_id = workspace_id
        self.user_id = user_id
        self.token = token
        self.auto_sync = auto_sync
        self.sdk = TaskDbClient.open(db_path, user_id)

    def sync(self) -> SyncResult:
        return sync_sdk_client_over_ws(
            self.sdk, self.server_url, self.workspace_id, self.token
        )

    def last_seen_seq(self) -> int:
        return self.sdk.last_seen_workspace_seq(self.workspace_id)

    def dirty_count(self) -> int:
        return self.sdk.dirty_document_count(self.workspace_id)

    def list_tasks(
        self,
        project_id: Optional[str] = None,
        include_descendants: bool = False,
        status: Optional[str] = None,
        include_deleted: bool = False,
        filter_expr: Optional[str] = None,
    ) -> List[TaskView]:
        parts = []
        if filter_expr:
            parts.append(f"({filter_expr})")
        if project_id:
            field = "projects" if include_descendants else "project"
            parts.append(f"{field}:`{project_id}`")
        if status:
            parts.append(f"status:`{status}`")
        combined_filter = " & ".join(parts) if parts else None
        return self.sdk.query_tasks(
            TaskFilter(
                workspace_id=self.workspace_id,
                include_deleted=include_deleted,
                filter=combined_filter,
            )
        )

    def filter_tasks(self, filter_expr: str) -> List[TaskView]:
        return self.sdk.filter_tasks(self.workspace_id, filter_expr)

    def list_saved_filters(self):
        return self.sdk.list_saved_filters(self.workspace_id)

    def create_saved_filter(self, name: str, query: str, color: Optional[str] = None):
        return self.sdk.create_saved_filter(self.workspace_id, name, query, color)

    def update_saved_filter(
        self,
        filter_id: str,
        name: Optional[str] = None,
        query: Optional[str] = None,
        color: Optional[str] = None,
    ):
        return self.sdk.update_saved_filter(self.workspace_id, filter_id, name, query, color)

    def delete_saved_filter(self, filter_id: str) -> bool:
        return self.sdk.delete_saved_filter(self.workspace_id, filter_id)

    def count_filters(self, queries: List[str]) -> List[int]:
        return self.sdk.count_filters(self.workspace_id, queries)

    def list_projects(self, include_deleted: bool = False) -> List[ProjectView]:
        return self.sdk.list_projects(self.workspace_id, include_deleted)

    def create_project(
        self,
        name: str,
        description: str = "",
        parent_project_id: Optional[str] = None,
    ) -> ProjectView:
        proj = self.sdk.create_project(
            CreateProjectInput(
                workspace_id=self.workspace_id,
                name=name,
                description=description,
                parent_project_id=parent_project_id,
                created_at=None,
                updated_at=None,
            )
        )
        if self.auto_sync:
            self._try_auto_sync()
        return proj

    def create_task(
        self,
        title: str,
        description: str = "",
        priority: Optional[int] = None,
        project_id: Optional[str] = None,
        due_date: Optional[str] = None,
        labels: Optional[List[str]] = None,
    ) -> TaskView:
        task = self.sdk.create_task(
            CreateTaskInput(
                workspace_id=self.workspace_id,
                project_id=project_id,
                section_id=None,
                parent_task_id=None,
                title=title,
                description=description,
                priority=priority,
                due_date=due_date,
                due=None,
                deadline=None,
                duration=None,
                labels=labels or [],
                assignee_id=None,
                url=None,
                created_at=None,
                updated_at=None,
            )
        )
        if self.auto_sync:
            self._try_auto_sync()
        return task

    def update_task(
        self,
        task_id: str,
        title: Optional[str] = None,
        description: Optional[str] = None,
        status: Optional[str] = None,
        is_completed: Optional[bool] = None,
        priority: Optional[int] = None,
        project_id: Optional[str] = None,
        clear_project: bool = False,
        sort_key: Optional[str] = None,
        due_date: Optional[str] = None,
        due: Optional[TaskDueView] = None,
        recurrence: Optional[str] = None,
        deadline: Optional[str] = None,
        add_labels: Optional[List[str]] = None,
        remove_labels: Optional[List[str]] = None,
    ) -> TaskView:
        resolved_id = self.resolve_task_id(task_id)
        if recurrence is not None and due is None:
            existing = self.get_task(resolved_id)
            current_date = due_date or (existing.due.date if existing and existing.due else datetime.date.today().isoformat())
            due = TaskDueView(
                date=current_date,
                datetime=None,
                timezone=None,
                string=recurrence,
                lang="en",
                is_recurring=True,
            )
        task = self.sdk.update_task(
            UpdateTaskInput(
                workspace_id=self.workspace_id,
                task_id=resolved_id,
                title=title,
                description=description,
                project_id=project_id,
                clear_project=clear_project,
                section_id=None,
                clear_section=False,
                status=status,
                is_completed=is_completed,
                priority=priority,
                day_order=None,
                is_collapsed=None,
                assignee_id=None,
                assigner_id=None,
                sort_key=sort_key,
                due_date=due_date,
                due=due,
                deadline=TaskDeadlineView(date=deadline, lang=None) if deadline else None,
                duration=None,
                url=None,
                created_at=None,
                updated_at=None,
                add_tags=[],
                remove_tags=[],
                add_labels=add_labels or [],
                remove_labels=remove_labels or [],
                add_assignees=[],
                remove_assignees=[],
            )
        )
        if self.auto_sync:
            self._try_auto_sync()
        return task

    def update_project(
        self,
        project_id: str,
        name: Optional[str] = None,
        description: Optional[str] = None,
        parent_project_id: Optional[str] = None,
        clear_parent_project: bool = False,
        status: Optional[str] = None,
        priority: Optional[int] = None,
        sort_key: Optional[str] = None,
    ) -> ProjectView:
        resolved_id = self.resolve_project_id(project_id)
        proj = self.sdk.update_project(
            UpdateProjectInput(
                workspace_id=self.workspace_id,
                project_id=resolved_id,
                name=name,
                description=description,
                parent_project_id=parent_project_id,
                clear_parent_project=clear_parent_project,
                status=status,
                priority=priority,
                sort_key=sort_key,
                created_at=None,
                updated_at=None,
            )
        )
        if self.auto_sync:
            self._try_auto_sync()
        return proj

    def splice_description(
        self, task_id: str, start_char: int, delete_chars: int, insert_text: str
    ) -> TaskView:
        resolved_id = self.resolve_task_id(task_id)
        task = self.sdk.splice_task_description(
            self.workspace_id, resolved_id, start_char, delete_chars, insert_text
        )
        if self.auto_sync:
            self._try_auto_sync()
        return task

    def delete_task(self, task_id: str, reason: Optional[str] = None) -> TaskView:
        resolved_id = self.resolve_task_id(task_id)
        task = self.sdk.delete_task(self.workspace_id, resolved_id, reason)
        if self.auto_sync:
            self._try_auto_sync()
        return task

    def restore_task(self, task_id: str) -> TaskView:
        resolved_id = self.resolve_task_id(task_id)
        task = self.sdk.restore_task(self.workspace_id, resolved_id)
        if self.auto_sync:
            self._try_auto_sync()
        return task

    def search_tasks(self, query: str) -> List[TaskView]:
        return self.sdk.search_tasks(self.workspace_id, query)

    def resolve_task_id(self, selector: str) -> str:
        """Resolves a full UUID, UUID prefix, or 1-based list index (`1` or `#1`) to a task ID."""
        sel = selector.strip()
        try:
            uuid.UUID(sel)
            return sel
        except ValueError:
            pass

        tasks = self.list_tasks(include_deleted=True)
        idx_str = sel[1:] if sel.startswith("#") else sel
        if idx_str.isdigit():
            idx = int(idx_str)
            active_tasks = [t for t in tasks if not t.deleted]
            if 1 <= idx <= len(active_tasks):
                return active_tasks[idx - 1].id

        matches = [t.id for t in tasks if t.id.startswith(sel.lower())]
        if len(matches) == 1:
            return matches[0]
        if len(matches) > 1:
            raise ValueError(
                f"Ambiguous task prefix '{selector}' matches {len(matches)} tasks: {matches}"
            )
        raise ValueError(f"No task found matching '{selector}'")

    def resolve_project_id(self, selector: str) -> str:
        """Resolves a full UUID, UUID prefix, project name, or 1-based list index (`1` or `#1`) to a project ID."""
        sel = selector.strip()
        try:
            uuid.UUID(sel)
            return sel
        except ValueError:
            pass

        projects = self.list_projects(include_deleted=True)
        idx_str = sel[1:] if sel.startswith("#") else sel
        if idx_str.isdigit():
            idx = int(idx_str)
            active_projects = [p for p in projects if not p.deleted]
            if 1 <= idx <= len(active_projects):
                return active_projects[idx - 1].id

        matches = [p.id for p in projects if p.id.startswith(sel.lower())]
        if len(matches) == 1:
            return matches[0]
        if len(matches) > 1:
            raise ValueError(
                f"Ambiguous project prefix '{selector}' matches {len(matches)} projects: {matches}"
            )
        name_matches = [p.id for p in projects if p.name.lower() == sel.lower()]
        if len(name_matches) == 1:
            return name_matches[0]
        raise ValueError(f"No project found matching '{selector}'")

    def delete_project(self, project_id: str, reason: Optional[str] = None) -> ProjectView:
        resolved_id = self.resolve_project_id(project_id)
        proj = self.sdk.delete_project(self.workspace_id, resolved_id, reason)
        if self.auto_sync:
            self._try_auto_sync()
        return proj

    def _try_auto_sync(self) -> None:
        try:
            res = self.sync()
            print(
                f"  [auto-sync] synced (seq={res.last_seen_workspace_seq}, "
                f"active_docs={res.active_documents_count}, "
                f"sent={res.frames_sent}, recv={res.frames_received})"
            )
        except Exception as exc:
            print(f"  [auto-sync] offline / skipped ({exc})")


def format_task_row(index: int, t: TaskView) -> str:
    check = "x" if t.is_completed or t.status == "Done" else " "
    prio = f"P{t.priority}" if t.priority is not None else "  "
    short_id = t.id[:8]
    deleted_tag = " [DELETED]" if t.deleted else ""
    labels_tag = f" labels={t.labels}" if t.labels else ""
    proj_tag = f" proj={t.project_id[:8]}" if t.project_id else ""
    desc = f" — {t.description}" if t.description else ""
    return (
        f"  #{index:<2} [{check}] {short_id} ({t.status:<10} {prio}) "
        f"{t.title}{desc}{proj_tag}{labels_tag}{deleted_tag}"
    )


def print_tasks(client: TaskDbPythonClient, include_deleted: bool = False) -> None:
    tasks = client.list_tasks(include_deleted=include_deleted)
    dirty = client.dirty_count()
    seq = client.last_seen_seq()
    print(
        f"Tasks ({len(tasks)}) | watermark seq={seq} | dirty_docs={dirty} | db={Path(client.db_path).name}:"
    )
    if not tasks:
        print("  (no tasks)")
        return
    for i, t in enumerate(tasks, start=1):
        print(format_task_row(i, t))


def print_projects(client: TaskDbPythonClient, include_deleted: bool = False) -> None:
    projects = client.list_projects(include_deleted=include_deleted)
    print(f"Projects ({len(projects)}):")
    if not projects:
        print("  (no projects)")
        return
    for i, p in enumerate(projects, start=1):
        parent = f" parent={p.effective_parent_id[:8]}" if p.effective_parent_id else ""
        cycle = " [CYCLE-BROKEN]" if p.has_cycle_conflict else ""
        desc = f" — {p.description}" if p.description else ""
        print(f"  #{i:<2} {p.id[:8]} ({p.status}) {p.name}{desc}{parent}{cycle}")


def print_repl_help() -> None:
    print(
        """Available commands:
  sync                                      Sync with taskdb-server over WebSocket (/v1/ws/sync)
  list | ls | tasks                         List local tasks
  add <title> [-d <desc>] [-p <1-4>]        Create a new task locally
  edit <id|#n> [-t <title>] [-d <desc>]     Update a task's title/description (CRDT diff-to-splice)
  status <id|#n> <Todo|InProgress|Done>     Update task status
  done <id|#n>                              Mark a task completed
  priority <id|#n> <1-4>                    Set task priority
  splice <id|#n> <start> <del> <text>       Character-level splice on task description
  delete <id|#n>                            Soft-delete a task (tombstone)
  restore <id|#n>                           Restore a soft-deleted task
  search <fts_query>                        Full-text search tasks locally (SQLite FTS5)
  projects                                  List projects
  create-project <name> [-d <desc>]         Create a new project
  info                                      Show sync watermark, dirty count, and config
  autosync [on|off]                         Toggle automatic sync after every local mutation
  watch [seconds]                           Continuously sync & display changes every N seconds
  help                                      Show this help message
  quit | exit                               Exit client"""
    )


def parse_kv_flags(tokens: List[str]) -> Tuple[List[str], dict]:
    """Parses simple `-d/--description`, `-t/--title`, `-p/--priority`, `--status` flags in REPL."""
    positional: List[str] = []
    opts: dict = {}
    i = 0
    while i < len(tokens):
        tok = tokens[i]
        if tok in ("-d", "--description", "--desc") and i + 1 < len(tokens):
            opts["description"] = tokens[i + 1]
            i += 2
        elif tok in ("-t", "--title") and i + 1 < len(tokens):
            opts["title"] = tokens[i + 1]
            i += 2
        elif tok in ("-p", "--priority") and i + 1 < len(tokens):
            opts["priority"] = int(tokens[i + 1])
            i += 2
        elif tok in ("-s", "--status") and i + 1 < len(tokens):
            opts["status"] = tokens[i + 1]
            i += 2
        elif tok in ("--project",) and i + 1 < len(tokens):
            opts["project_id"] = tokens[i + 1]
            i += 2
        else:
            positional.append(tok)
            i += 1
    return positional, opts


def run_interactive_shell(
    client: TaskDbPythonClient, instance_label: str = ""
) -> int:
    banner_title = (
        f"TaskDB Python Client (UniFFI) - {instance_label}"
        if instance_label
        else "TaskDB Python Client (UniFFI)"
    )
    print("=" * 72)
    print(f"  {banner_title}")
    print(f"  Local DB  : {client.db_path}")
    print(f"  Server    : {client.server_url}")
    print(f"  Workspace : {client.workspace_id}")
    print(f"  User ID   : {client.user_id}")
    print(f"  Auto-Sync : {'ON' if client.auto_sync else 'OFF'}")
    print("=" * 72)

    try:
        res = client.sync()
        print(
            f"Initial sync complete: watermark seq={res.last_seen_workspace_seq}, "
            f"active_docs={res.active_documents_count}"
        )
    except Exception as exc:
        print(f"Initial sync skipped (working offline): {exc}")

    print_tasks(client)
    print("Type 'help' for commands, 'add <title>' to create a task, 'sync' to synchronize.\n")

    prompt_prefix = Path(client.db_path).stem
    while True:
        try:
            dirty_marker = f"*{client.dirty_count()}" if client.dirty_count() > 0 else ""
            line = input(f"taskdb[{prompt_prefix}{dirty_marker}]> ").strip()
        except (EOFError, KeyboardInterrupt):
            print()
            break

        if not line:
            continue

        try:
            tokens = shlex.split(line)
        except ValueError as exc:
            print(f"Parse error: {exc}")
            continue

        cmd = tokens[0].lower()
        rest = tokens[1:]

        try:
            if cmd in ("quit", "exit", "q"):
                break
            elif cmd in ("help", "h", "?"):
                print_repl_help()
            elif cmd == "sync":
                res = client.sync()
                print(
                    f"Synced with {client.server_url}: "
                    f"seq={res.last_seen_workspace_seq}, "
                    f"active_docs={res.active_documents_count}, "
                    f"frames_sent={res.frames_sent}, frames_received={res.frames_received}"
                )
                print_tasks(client)
            elif cmd in ("list", "ls", "tasks"):
                include_del = "--all" in rest or "-a" in rest
                print_tasks(client, include_deleted=include_del)
            elif cmd in ("add", "create-task", "new"):
                pos, opts = parse_kv_flags(rest)
                if not pos and "title" not in opts:
                    print("Usage: add <title> [-d <description>] [-p <priority>]")
                    continue
                if "|" in line and "description" not in opts:
                    after_cmd = line.split(None, 1)[1]
                    parts = [p.strip() for p in after_cmd.split("|", 1)]
                    title = parts[0]
                    description = parts[1] if len(parts) > 1 else ""
                else:
                    title = opts.get("title") or pos[0]
                    description = opts.get("description") or (
                        " ".join(pos[1:]) if len(pos) > 1 else ""
                    )
                task = client.create_task(
                    title=title,
                    description=description,
                    priority=opts.get("priority"),
                    project_id=opts.get("project_id"),
                )
                print(f"Created task {task.id} ('{task.title}')")
                print_tasks(client)
            elif cmd in ("edit", "update-task", "desc"):
                pos, opts = parse_kv_flags(rest)
                if not pos:
                    print("Usage: edit <id|#n> [-t <title>] [-d <description>] [-p <priority>] [-s <status>]")
                    continue
                selector = pos[0]
                if "description" not in opts and "title" not in opts and len(pos) > 1:
                    opts["description"] = " ".join(pos[1:])
                task = client.update_task(
                    task_id=selector,
                    title=opts.get("title"),
                    description=opts.get("description"),
                    priority=opts.get("priority"),
                    status=opts.get("status"),
                )
                print(
                    f"Updated task {task.id[:8]}: title='{task.title}', "
                    f"desc='{task.description}', status={task.status}, priority={task.priority}"
                )
            elif cmd == "title":
                if len(rest) < 2:
                    print("Usage: title <id|#n> <new_title>")
                    continue
                task = client.update_task(rest[0], title=" ".join(rest[1:]))
                print(f"Updated title on {task.id[:8]} -> '{task.title}'")
            elif cmd == "status":
                if len(rest) < 2:
                    print("Usage: status <id|#n> <Todo|InProgress|Done>")
                    continue
                task = client.update_task(rest[0], status=rest[1])
                print(f"Updated status on {task.id[:8]} -> {task.status}")
            elif cmd in ("done", "complete"):
                if not rest:
                    print("Usage: done <id|#n>")
                    continue
                task = client.update_task(rest[0], is_completed=True)
                if task.due and task.due.is_recurring:
                    print(
                        f"Completed recurring task {task.id[:8]} ('{task.title}') -> rescheduled to {task.due_date or task.due.date}"
                    )
                else:
                    print(f"Completed task {task.id[:8]} ('{task.title}')")
            elif cmd in ("recur", "repeat"):
                if len(rest) < 2:
                    print("Usage: recur <id|#n> <every day | every week | every! 2 weeks | ...>")
                    continue
                rule_str = " ".join(rest[1:])
                task = client.update_task(rest[0], recurrence=rule_str)
                print(
                    f"Set recurrence on {task.id[:8]} -> '{rule_str}' (next due: {task.due_date or (task.due and task.due.date)})"
                )
            elif cmd == "priority":
                if len(rest) < 2:
                    print("Usage: priority <id|#n> <1-4>")
                    continue
                task = client.update_task(rest[0], priority=int(rest[1]))
                print(f"Updated priority on {task.id[:8]} -> P{task.priority}")
            elif cmd == "splice":
                if len(rest) < 4:
                    print("Usage: splice <id|#n> <start_char> <delete_chars> <insert_text>")
                    continue
                task = client.splice_description(
                    rest[0], int(rest[1]), int(rest[2]), " ".join(rest[3:])
                )
                print(f"Spliced description on {task.id[:8]} -> '{task.description}'")
            elif cmd in ("delete", "delete-task", "rm"):
                if not rest:
                    print("Usage: delete <id|#n>")
                    continue
                reason = " ".join(rest[1:]) if len(rest) > 1 else None
                task = client.delete_task(rest[0], reason=reason)
                print(f"Deleted task {task.id[:8]} ('{task.title}')")
            elif cmd in ("restore", "restore-task"):
                if not rest:
                    print("Usage: restore <id|#n>")
                    continue
                task = client.restore_task(rest[0])
                print(f"Restored task {task.id[:8]} ('{task.title}')")
            elif cmd == "search":
                if not rest:
                    print("Usage: search <fts_query>")
                    continue
                hits = client.search_tasks(" ".join(rest))
                print(f"Search results ({len(hits)}):")
                for i, t in enumerate(hits, start=1):
                    print(format_task_row(i, t))
            elif cmd == "projects":
                print_projects(client, include_deleted="--all" in rest)
            elif cmd == "create-project":
                pos, opts = parse_kv_flags(rest)
                if not pos:
                    print("Usage: create-project <name> [-d <description>]")
                    continue
                proj = client.create_project(
                    name=pos[0],
                    description=opts.get("description")
                    or (" ".join(pos[1:]) if len(pos) > 1 else ""),
                )
                print(f"Created project {proj.id} ('{proj.name}')")
            elif cmd == "info":
                print(f"  Local DB          : {client.db_path}")
                print(f"  Server URL        : {client.server_url}")
                print(f"  Workspace ID      : {client.workspace_id}")
                print(f"  Actor User ID     : {client.user_id}")
                print(f"  Watermark Seq     : {client.last_seen_seq()}")
                print(f"  Dirty Documents   : {client.dirty_count()}")
                print(f"  Auto-Sync         : {'ON' if client.auto_sync else 'OFF'}")
            elif cmd == "autosync":
                if not rest:
                    client.auto_sync = not client.auto_sync
                else:
                    client.auto_sync = rest[0].lower() in ("on", "true", "1", "yes")
                print(f"Auto-sync is now {'ON' if client.auto_sync else 'OFF'}")
            elif cmd == "watch":
                interval = float(rest[0]) if rest else 2.0
                watch_loop(client, interval)
            else:
                print(f"Unknown command '{cmd}'. Type 'help' for available commands.")
        except Exception as exc:
            print(f"Error: {exc}")

    return 0


def watch_loop(client: TaskDbPythonClient, interval: float = 2.0) -> None:
    print(f"Watching and syncing with {client.server_url} every {interval:.1f}s (Ctrl+C to stop)...")
    last_snapshot: Optional[str] = None
    try:
        while True:
            res = client.sync()
            tasks = client.list_tasks()
            snapshot = json.dumps(
                [
                    (t.id, t.title, t.description, t.status, t.priority, t.is_completed)
                    for t in tasks
                ]
            )
            if snapshot != last_snapshot:
                last_snapshot = snapshot
                print(
                    f"\n[{time.strftime('%H:%M:%S')}] Synced (seq={res.last_seen_workspace_seq}):"
                )
                print_tasks(client)
            time.sleep(interval)
    except KeyboardInterrupt:
        print("\nStopped watch mode.")


def run_two_instance_verification(
    server_url: str,
    workspace_id: str,
    user_id: str,
    token: Optional[str],
) -> int:
    """Runs an end-to-end verification of two separate TaskDbClient instances syncing via taskdb-server."""
    with tempfile.TemporaryDirectory(prefix="taskdb_py_test_") as tmpdir:
        db_a = os.path.join(tmpdir, "instance_a.db")
        db_b = os.path.join(tmpdir, "instance_b.db")

        print(f"Opening Instance A ({db_a})")
        print(f"Opening Instance B ({db_b})")
        client_a = TaskDbPythonClient(
            db_path=db_a,
            server_url=server_url,
            workspace_id=workspace_id,
            user_id=user_id,
            token=token,
        )
        client_b = TaskDbPythonClient(
            db_path=db_b,
            server_url=server_url,
            workspace_id=workspace_id,
            user_id=user_id,
            token=token,
        )

        # 1. Instance A creates a project and a task offline, then syncs to server
        proj = client_a.create_project("Python SDK Launch", "UniFFI sync test project")
        created = client_a.create_task(
            title="Verify two-instance sync",
            description="Replace the bathroom plumbing.",
            priority=3,
            project_id=proj.id,
        )
        print(f"[Instance A] Created task {created.id[:8]}: '{created.title}'")

        res_a1 = client_a.sync()
        print(f"[Instance A] Synced -> seq={res_a1.last_seen_workspace_seq}, dirty={client_a.dirty_count()}")
        assert client_a.dirty_count() == 0, "Instance A should have 0 dirty docs after sync"

        # 2. Instance B syncs from server and verifies it received both project and task
        res_b1 = client_b.sync()
        print(f"[Instance B] Synced -> seq={res_b1.last_seen_workspace_seq}, dirty={client_b.dirty_count()}")
        tasks_b = [t for t in client_b.list_tasks() if t.id == created.id]
        assert len(tasks_b) == 1, "Instance B must receive the task created on Instance A"
        assert tasks_b[0].title == "Verify two-instance sync"
        assert tasks_b[0].description == "Replace the bathroom plumbing."

        # 3. Concurrent offline edits on Instance A and Instance B
        print("[Offline] Instance A and Instance B concurrently edit the same task...")
        client_a.update_task(
            created.id,
            description="Replace the bathroom plumbing and fittings.",
            priority=1,
        )
        client_b.update_task(
            created.id,
            description="Replace the bathroom plumbing before December.",
            status="InProgress",
        )

        # 4. Sync A -> Server, B -> Server, then A -> Server so both converge
        client_a.sync()
        client_b.sync()
        client_a.sync()

        final_a = [t for t in client_a.list_tasks() if t.id == created.id][0]
        final_b = [t for t in client_b.list_tasks() if t.id == created.id][0]

        print(f"[Instance A] Converged task: status={final_a.status}, priority=P{final_a.priority}, desc='{final_a.description}'")
        print(f"[Instance B] Converged task: status={final_b.status}, priority=P{final_b.priority}, desc='{final_b.description}'")

        assert final_a == final_b, "Instance A and Instance B must converge to identical TaskView state"
        assert final_a.priority == 1
        assert final_a.status == "InProgress"
        assert "and fittings" in final_a.description
        assert "before December" in final_a.description
        assert client_a.dirty_count() == 0
        assert client_b.dirty_count() == 0

        print("SUCCESS: Both instances converged identically via Automerge CRDT WebSocket sync!")
        return 0


def build_arg_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="TaskDB Python Client (UniFFI + Two-Tier Automerge WebSocket Sync)"
    )
    parser.add_argument(
        "--db",
        "-d",
        help="Path to local SQLite replica file (auto-selected per running instance if omitted in interactive mode)",
    )
    parser.add_argument(
        "--instance",
        "-i",
        type=str,
        help="Instance name or number (uses python/client-instance-<name>.db)",
    )
    parser.add_argument(
        "--server",
        "-s",
        default=DEFAULT_SERVER_URL,
        help=f"taskdb-server URL (default: {DEFAULT_SERVER_URL})",
    )
    parser.add_argument(
        "--workspace",
        "-w",
        default=DEFAULT_WORKSPACE_ID,
        help=f"Workspace UUID (default: {DEFAULT_WORKSPACE_ID})",
    )
    parser.add_argument(
        "--user-id",
        "-u",
        default=DEFAULT_USER_ID,
        help=f"Actor user UUID (default: {DEFAULT_USER_ID})",
    )
    parser.add_argument(
        "--token",
        "-t",
        default=DEFAULT_TOKEN,
        help="Optional tdb_... API bearer token",
    )
    parser.add_argument(
        "--auto-sync",
        action="store_true",
        help="Automatically sync with server after every local mutation",
    )
    parser.add_argument(
        "args",
        nargs=argparse.REMAINDER,
        help="Optional command (sync, list, add, edit, done, delete, search, projects, watch, test-two-instances) or db path",
    )
    return parser


def main(argv: Optional[List[str]] = None) -> int:
    parser = build_arg_parser()
    ns = parser.parse_args(argv)

    rem = list(ns.args)
    if rem and rem[0] == "--":
        rem = rem[1:]

    positional_db: Optional[str] = None
    if rem and rem[0] not in SUBCOMMANDS and (
        rem[0].endswith(".db") or rem[0].endswith(".sqlite") or rem[0] in ("1", "2", "3", "4")
    ):
        first = rem.pop(0)
        if first.isdigit():
            ns.instance = first
        else:
            positional_db = first

    if rem and rem[0] == "test-two-instances":
        return run_two_instance_verification(
            server_url=ns.server,
            workspace_id=ns.workspace,
            user_id=ns.user_id,
            token=ns.token,
        )

    instance_lock: Optional[InstanceLock] = None
    instance_label = ""
    if ns.db:
        db_path = ns.db
        instance_label = f"DB: {Path(db_path).name}"
    elif positional_db:
        db_path = positional_db
        instance_label = f"DB: {Path(db_path).name}"
    elif ns.instance:
        db_path = str(PYTHON_DIR / f"client-instance-{ns.instance}.db")
        instance_label = f"Instance #{ns.instance}"
    elif not rem or rem[0] in ("shell", "repl", "watch"):
        instance_lock = acquire_auto_instance_db(PYTHON_DIR)
        db_path = str(instance_lock.db_path)
        instance_label = f"Instance #{instance_lock.instance_num}"
    else:
        db_path = str(PYTHON_DIR / "client-instance-1.db")
        instance_label = "Instance #1"

    try:
        client = TaskDbPythonClient(
            db_path=db_path,
            server_url=ns.server,
            workspace_id=ns.workspace,
            user_id=ns.user_id,
            token=ns.token,
            auto_sync=ns.auto_sync,
        )

        if not rem or rem[0] in ("shell", "repl"):
            return run_interactive_shell(client, instance_label=instance_label)

        cmd = rem[0].lower()
        cmd_args = rem[1:]

        if cmd == "sync":
            res = client.sync()
            print(
                f"Synced {Path(db_path).name} with {client.server_url}: "
                f"seq={res.last_seen_workspace_seq}, "
                f"active_docs={res.active_documents_count}, "
                f"sent={res.frames_sent}, recv={res.frames_received}"
            )
            print_tasks(client)
            return 0

        if cmd in ("list", "ls", "tasks"):
            print_tasks(client, include_deleted="--all" in cmd_args or "-a" in cmd_args)
            return 0

        if cmd in ("add", "create-task"):
            pos, opts = parse_kv_flags(cmd_args)
            if not pos and "title" not in opts:
                print("Error: title is required. Usage: add <title> [-d <desc>] [-p <priority>]", file=sys.stderr)
                return 1
            title = opts.get("title") or pos[0]
            desc = opts.get("description") or (" ".join(pos[1:]) if len(pos) > 1 else "")
            task = client.create_task(
                title=title,
                description=desc,
                priority=opts.get("priority"),
                project_id=opts.get("project_id"),
            )
            print(f"Created task {task.id}: '{task.title}'")
            return 0

        if cmd in ("edit", "update-task"):
            pos, opts = parse_kv_flags(cmd_args)
            if not pos:
                print("Error: task ID or #index required.", file=sys.stderr)
                return 1
            selector = pos[0]
            if "description" not in opts and "title" not in opts and len(pos) > 1:
                opts["description"] = " ".join(pos[1:])
            task = client.update_task(
                task_id=selector,
                title=opts.get("title"),
                description=opts.get("description"),
                priority=opts.get("priority"),
                status=opts.get("status"),
            )
            print(f"Updated task {task.id}: title='{task.title}', desc='{task.description}', status={task.status}")
            return 0

        if cmd in ("done", "complete"):
            if not cmd_args:
                print("Error: task ID or #index required.", file=sys.stderr)
                return 1
            task = client.update_task(cmd_args[0], is_completed=True)
            print(f"Completed task {task.id}: '{task.title}'")
            return 0

        if cmd in ("delete", "delete-task"):
            if not cmd_args:
                print("Error: task ID or #index required.", file=sys.stderr)
                return 1
            reason = " ".join(cmd_args[1:]) if len(cmd_args) > 1 else None
            task = client.delete_task(cmd_args[0], reason=reason)
            print(f"Deleted task {task.id}: '{task.title}'")
            return 0

        if cmd in ("restore", "restore-task"):
            if not cmd_args:
                print("Error: task ID or #index required.", file=sys.stderr)
                return 1
            task = client.restore_task(cmd_args[0])
            print(f"Restored task {task.id}: '{task.title}'")
            return 0

        if cmd == "splice":
            if len(cmd_args) < 4:
                print("Usage: splice <id|#n> <start_char> <delete_chars> <insert_text>", file=sys.stderr)
                return 1
            task = client.splice_description(
                cmd_args[0], int(cmd_args[1]), int(cmd_args[2]), " ".join(cmd_args[3:])
            )
            print(f"Spliced task {task.id}: desc='{task.description}'")
            return 0

        if cmd == "search":
            hits = client.search_tasks(" ".join(cmd_args))
            print(f"Search results ({len(hits)}):")
            for i, t in enumerate(hits, start=1):
                print(format_task_row(i, t))
            return 0

        if cmd == "projects":
            print_projects(client, include_deleted="--all" in cmd_args)
            return 0

        if cmd == "create-project":
            pos, opts = parse_kv_flags(cmd_args)
            if not pos:
                print("Error: project name required.", file=sys.stderr)
                return 1
            proj = client.create_project(
                name=pos[0],
                description=opts.get("description") or (" ".join(pos[1:]) if len(pos) > 1 else ""),
            )
            print(f"Created project {proj.id}: '{proj.name}'")
            return 0

        if cmd == "info":
            print(f"Local DB        : {client.db_path}")
            print(f"Server URL      : {client.server_url}")
            print(f"Workspace ID    : {client.workspace_id}")
            print(f"Actor User ID   : {client.user_id}")
            print(f"Watermark Seq   : {client.last_seen_seq()}")
            print(f"Dirty Documents : {client.dirty_count()}")
            return 0

        if cmd == "watch":
            interval = float(cmd_args[0]) if cmd_args else 2.0
            watch_loop(client, interval)
            return 0

        print(f"Unknown command: {cmd}", file=sys.stderr)
        return 1
    finally:
        if instance_lock is not None:
            instance_lock.close()


if __name__ == "__main__":
    sys.exit(main())
