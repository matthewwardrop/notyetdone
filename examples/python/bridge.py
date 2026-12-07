#!/usr/bin/env python3
"""
Lightweight HTTP Bridge exposing local `taskdb-sdk` Python UniFFI bindings to web clients.
Runs on port 5174 (default) so the React web UI can seamlessly switch between:
1. Direct `taskdb-server` (REST + GraphQL)
2. Local `taskdb-sdk` (UniFFI local offline SQLite CRDT replica + WebSocket sync)
"""

from __future__ import annotations

import argparse
import json
import sys
import urllib.parse
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

PYTHON_DIR = Path(__file__).resolve().parent
if str(PYTHON_DIR) not in sys.path:
    sys.path.insert(0, str(PYTHON_DIR))

from client import TaskDbPythonClient  # noqa: E402


class BridgeHandler(BaseHTTPRequestHandler):
    client: TaskDbPythonClient

    def _send_cors(self):
        self.send_header('Access-Control-Allow-Origin', '*')
        self.send_header('Access-Control-Allow-Methods', 'GET, POST, PATCH, DELETE, OPTIONS')
        self.send_header('Access-Control-Allow-Headers', 'Content-Type, Authorization, x-user-id')

    def do_OPTIONS(self):
        self.send_response(204)
        self._send_cors()
        self.end_headers()

    def _send_json(self, status: int, data: any):
        body = json.dumps(data).encode('utf-8')
        self.send_response(status)
        self._send_cors()
        self.send_header('Content-Type', 'application/json')
        self.send_header('Content-Length', str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        url = self.path.split('?')[0].rstrip('/')
        if url in ('', '/api/info', '/info'):
            return self._send_json(200, {
                'mode': 'uniffi-sdk',
                'dbPath': self.client.db_path,
                'serverUrl': self.client.server_url,
                'workspaceId': self.client.workspace_id,
                'userId': self.client.user_id,
                'lastSeenSeq': self.client.last_seen_seq(),
                'dirtyCount': self.client.dirty_count(),
            })
        elif url in ('/api/tasks', '/tasks'):
            parsed = urllib.parse.urlparse(self.path)
            qs = urllib.parse.parse_qs(parsed.query)
            filter_expr = (qs.get('filter') or [None])[0]
            try:
                if filter_expr and filter_expr.strip():
                    tasks = [self._task_dict(t) for t in self.client.filter_tasks(filter_expr)]
                else:
                    tasks = [self._task_dict(t) for t in self.client.list_tasks()]
                return self._send_json(200, tasks)
            except Exception as exc:
                return self._send_json(400, {'error': str(exc)})
        elif url in ('/api/filters', '/filters'):
            filters = [self._filter_dict(f) for f in self.client.list_saved_filters()]
            return self._send_json(200, filters)
        elif url in ('/api/projects', '/projects'):
            projects = [self._proj_dict(p) for p in self.client.list_projects()]
            return self._send_json(200, projects)
        elif url in ('/api/workspaces', '/workspaces'):
            return self._send_json(200, [{
                'id': self.client.workspace_id,
                'name': f"Local UniFFI ({Path(self.client.db_path).stem})",
            }])
        elif url in ('/api/snapshot', '/snapshot'):
            tasks = [self._task_dict(t) for t in self.client.list_tasks()]
            projects = [self._proj_dict(p) for p in self.client.list_projects()]
            return self._send_json(200, {
                'info': {
                    'mode': 'uniffi-sdk',
                    'dbPath': Path(self.client.db_path).name,
                    'serverUrl': self.client.server_url,
                    'workspaceId': self.client.workspace_id,
                    'userId': self.client.user_id,
                    'lastSeenSeq': self.client.last_seen_seq(),
                    'dirtyCount': self.client.dirty_count(),
                },
                'tasks': tasks,
                'projects': projects,
                'filters': [self._filter_dict(f) for f in self.client.list_saved_filters()],
                'workspaces': [{
                    'id': self.client.workspace_id,
                    'name': f"Local UniFFI ({Path(self.client.db_path).stem})",
                }],
            })
        else:
            self._send_json(404, {'error': f'Route {url} not found'})

    def do_POST(self):
        url = self.path.split('?')[0].rstrip('/')
        length = int(self.headers.get('Content-Length', 0))
        body = json.loads(self.rfile.read(length).decode('utf-8')) if length > 0 else {}

        try:
            if url in ('/api/sync', '/sync'):
                res = self.client.sync()
                return self._send_json(200, {
                    'ok': True,
                    'workspaceId': res.workspace_id,
                    'lastSeenSeq': res.last_seen_workspace_seq,
                    'activeDocsCount': res.active_documents_count,
                    'framesSent': res.frames_sent,
                    'framesReceived': res.frames_received,
                    'dirtyCount': self.client.dirty_count(),
                })
            elif url in ('/api/tasks', '/tasks'):
                task = self.client.create_task(
                    title=body.get('title', 'Untitled'),
                    description=body.get('description', ''),
                    priority=body.get('priority'),
                    project_id=body.get('projectId'),
                    due_date=body.get('dueDate'),
                    labels=body.get('labels'),
                )
                return self._send_json(201, self._task_dict(task))
            elif url in ('/api/projects', '/projects'):
                proj = self.client.create_project(
                    name=body.get('name', 'Untitled Project'),
                    description=body.get('description', ''),
                    parent_project_id=body.get('parentId'),
                )
                return self._send_json(201, self._proj_dict(proj))
            elif url in ('/api/filters', '/filters'):
                flt = self.client.create_saved_filter(
                    name=body.get('name', ''),
                    query=body.get('query', ''),
                    color=body.get('color'),
                )
                return self._send_json(201, self._filter_dict(flt))
            elif url in ('/api/filter-counts', '/filter-counts'):
                queries = body.get('queries') or []
                counts = self.client.count_filters(queries)
                return self._send_json(200, {'counts': counts})
            else:
                self._send_json(404, {'error': f'Route {url} not found'})
        except Exception as exc:
            self._send_json(400, {'error': str(exc)})

    def do_PATCH(self):
        parts = self.path.split('?')[0].strip('/').split('/')
        # /api/tasks/<task_id>
        if len(parts) >= 3 and parts[0] == 'api' and parts[1] == 'tasks':
            task_id = parts[2]
            length = int(self.headers.get('Content-Length', 0))
            body = json.loads(self.rfile.read(length).decode('utf-8')) if length > 0 else {}
            try:
                task = self.client.update_task(
                    task_id=task_id,
                    title=body.get('title'),
                    description=body.get('description'),
                    status=body.get('status'),
                    is_completed=body.get('isCompleted'),
                    priority=body.get('priority'),
                    project_id=body.get('projectId'),
                    clear_project=body.get('clearProject', False),
                    sort_key=body.get('sortKey'),
                    due_date=body.get('dueDate'),
                    deadline=body.get('deadline'),
                    add_labels=body.get('addLabels'),
                    remove_labels=body.get('removeLabels'),
                )
                return self._send_json(200, self._task_dict(task))
            except Exception as exc:
                return self._send_json(400, {'error': str(exc)})
        # /api/projects/<project_id>
        elif len(parts) >= 3 and parts[0] == 'api' and parts[1] == 'projects':
            project_id = parts[2]
            length = int(self.headers.get('Content-Length', 0))
            body = json.loads(self.rfile.read(length).decode('utf-8')) if length > 0 else {}
            try:
                proj = self.client.update_project(
                    project_id=project_id,
                    name=body.get('name'),
                    description=body.get('description'),
                    parent_project_id=body.get('parentId'),
                    clear_parent_project=body.get('clearParent', False),
                    status=body.get('status'),
                    priority=body.get('priority'),
                    sort_key=body.get('sortKey'),
                )
                return self._send_json(200, self._proj_dict(proj))
            except Exception as exc:
                return self._send_json(400, {'error': str(exc)})
        # /api/filters/<filter_id>
        elif len(parts) >= 3 and parts[0] == 'api' and parts[1] == 'filters':
            filter_id = parts[2]
            length = int(self.headers.get('Content-Length', 0))
            body = json.loads(self.rfile.read(length).decode('utf-8')) if length > 0 else {}
            try:
                flt = self.client.update_saved_filter(
                    filter_id=filter_id,
                    name=body.get('name'),
                    query=body.get('query'),
                    color=body.get('color'),
                )
                return self._send_json(200, self._filter_dict(flt))
            except Exception as exc:
                return self._send_json(400, {'error': str(exc)})
        self._send_json(404, {'error': f'Route {self.path} not found'})

    def do_DELETE(self):
        parts = self.path.split('?')[0].strip('/').split('/')
        if len(parts) >= 3 and parts[0] == 'api' and parts[1] == 'tasks':
            task_id = parts[2]
            try:
                task = self.client.delete_task(task_id)
                return self._send_json(200, self._task_dict(task))
            except Exception as exc:
                return self._send_json(400, {'error': str(exc)})
        elif len(parts) >= 3 and parts[0] == 'api' and parts[1] == 'projects':
            project_id = parts[2]
            try:
                proj = self.client.delete_project(project_id)
                return self._send_json(200, self._proj_dict(proj))
            except Exception as exc:
                return self._send_json(400, {'error': str(exc)})
        elif len(parts) >= 3 and parts[0] == 'api' and parts[1] == 'filters':
            filter_id = parts[2]
            try:
                deleted = self.client.delete_saved_filter(filter_id)
                return self._send_json(200, {'deleted': deleted})
            except Exception as exc:
                return self._send_json(400, {'error': str(exc)})
        self._send_json(404, {'error': f'Route {self.path} not found'})

    def _task_dict(self, t):
        return {
            'id': t.id,
            'workspaceId': t.workspace_id,
            'projectId': t.project_id,
            'sectionId': t.section_id,
            'parentTaskId': t.parent_task_id,
            'title': t.title,
            'description': t.description,
            'status': t.status,
            'isCompleted': t.is_completed,
            'priority': t.priority,
            'sortKey': t.sort_key,
            'dueDate': t.due_date,
            'deadline': t.deadline.date if t.deadline else None,
            'labels': t.labels,
            'tags': t.tags,
            'createdAt': t.created_at,
            'updatedAt': t.updated_at,
            'deleted': t.deleted,
        }

    def _proj_dict(self, p):
        return {
            'id': p.id,
            'workspaceId': p.workspace_id,
            'rawParentId': p.raw_parent_id,
            'effectiveParentId': p.effective_parent_id,
            'hasCycleConflict': p.has_cycle_conflict,
            'name': p.name,
            'description': p.description,
            'status': p.status,
            'priority': p.priority,
            'sortKey': p.sort_key,
            'tags': p.tags,
            'deleted': p.deleted,
        }

    def _filter_dict(self, f):
        return {
            'id': f.id,
            'workspaceId': f.workspace_id,
            'name': f.name,
            'query': f.query,
            'color': f.color,
            'taskCount': f.task_count,
            'createdAt': f.created_at,
            'updatedAt': f.updated_at,
        }

def run_bridge(db_path: str, port: int = 5174, server_url: str = 'http://127.0.0.1:4000'):
    client = TaskDbPythonClient(
        db_path=db_path,
        server_url=server_url,
    )
    BridgeHandler.client = client
    server = HTTPServer(('0.0.0.0', port), BridgeHandler)
    print(f"TaskDB UniFFI SDK Local Bridge running on http://127.0.0.1:{port}")
    print(f"Local SQLite DB: {db_path} | Server Sync Target: {server_url}")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nStopping bridge server...")

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description="TaskDB UniFFI Python SDK Bridge Server")
    parser.add_argument('--db', default=str(PYTHON_DIR / 'client-instance-1.db'), help="Path to local SQLite file")
    parser.add_argument('--port', type=int, default=5174, help="Port to listen on (default: 5174)")
    parser.add_argument('--server', default='http://127.0.0.1:4000', help="taskdb-server URL")
    args = parser.parse_args()
    run_bridge(args.db, args.port, args.server)
