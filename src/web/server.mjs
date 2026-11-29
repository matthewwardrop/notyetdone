#!/usr/bin/env node
/**
 * Zero-dependency static + API proxy server for the built `dist/` bundle.
 * Proxies `/v1/*` and `/health` to `TASKDB_SERVER_URL` (default `http://127.0.0.1:4000`).
 */
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const DIST_DIR = path.join(__dirname, 'dist');
const PORT = Number(process.env.PORT || 5173);
const TARGET = new URL(process.env.TASKDB_SERVER_URL || 'http://127.0.0.1:4000');

const MIME_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.ico': 'image/x-icon',
};

const server = http.createServer((req, res) => {
  if (req.url.startsWith('/v1') || req.url.startsWith('/health')) {
    const proxyReq = http.request(
      {
        hostname: TARGET.hostname,
        port: TARGET.port || 80,
        path: req.url,
        method: req.method,
        headers: { ...req.headers, host: TARGET.host },
      },
      (proxyRes) => {
        res.writeHead(proxyRes.statusCode || 502, proxyRes.headers);
        proxyRes.pipe(res, { end: true });
      }
    );
    proxyReq.on('error', (err) => {
      res.writeHead(502, { 'content-type': 'application/json' });
      res.end(JSON.stringify({ error: `Upstream nyd-server unreachable: ${err.message}` }));
    });
    req.pipe(proxyReq, { end: true });
    return;
  }

  const cleanUrl = req.url.split('?')[0];
  let filePath = path.join(DIST_DIR, cleanUrl === '/' ? 'index.html' : cleanUrl);
  if (!fs.existsSync(filePath) || fs.statSync(filePath).isDirectory()) {
    filePath = path.join(DIST_DIR, 'index.html');
  }

  try {
    const content = fs.readFileSync(filePath);
    const ext = path.extname(filePath);
    res.writeHead(200, { 'content-type': MIME_TYPES[ext] || 'application/octet-stream' });
    res.end(content);
  } catch {
    res.writeHead(404, { 'content-type': 'text/plain' });
    res.end('Not found. Run `npm run build` first.');
  }
});

server.listen(PORT, '0.0.0.0', () => {
  console.log(`NotYetDone Web App listening on http://127.0.0.1:${PORT} (proxying API to ${TARGET.origin})`);
});
