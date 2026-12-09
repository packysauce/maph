import { createServer } from 'node:http';
import { access, readFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { CanvasError, createCanvas, joinSession } from '@github/copilot-sdk/extension';
import declaration from './extension.json' with { type: 'json' };
import { storeFor } from './store.mjs';

const workspace = fileURLToPath(new URL('../../../', import.meta.url));
const copilotHome = process.env.COPILOT_HOME?.trim() || join(homedir(), '.copilot');

const VIEWS = [
  { id: 'plane', title: 'Plane', file: 'domain-coloring.html' },
  { id: 'curtain', title: 'Curtain', file: 'zeta-curtain.html' },
  { id: 'landscape', title: 'Landscape', file: 'zeta-landscape.html' },
  { id: 'horizon', title: 'Horizon', file: 'zeta-horizon.html' },
  { id: 'sphere', title: 'Sphere', file: 'zeta-sphere.html' },
  { id: 'ribbon', title: 'Ribbon', file: 'zeta-meridian.html' },
  { id: 'emission', title: 'Emission', file: 'zeta-emission.html' },
];
const viewIds = VIEWS.map(view => view.id);

const shell = new Map(await Promise.all([
  ['/', ['playground.html', 'text/html; charset=utf-8']],
  ['/playground.css', ['playground.css', 'text/css; charset=utf-8']],
  ['/playground.js', ['playground.js', 'text/javascript; charset=utf-8']],
].map(async ([route, [name, type]]) => [route, { type, body: await readFile(new URL(name, import.meta.url)) }])));

const instances = new Map();

function send(response, status, type, body, csp) {
  response.writeHead(status, {
    'Content-Type': type,
    'Cache-Control': 'no-store',
    'X-Content-Type-Options': 'nosniff',
    'Content-Security-Policy': csp,
  });
  response.end(body);
}

function sendJson(response, status, body) {
  send(response, status, 'application/json; charset=utf-8', JSON.stringify(body),
    "default-src 'none'; connect-src 'self'");
}

const SHELL_CSP = "default-src 'none'; script-src 'self'; style-src 'self'; frame-src 'self'; connect-src 'self'";
const VIEW_CSP = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:";

async function readBody(request, limit = 4096) {
  let size = 0;
  const chunks = [];
  for await (const chunk of request) {
    size += chunk.length;
    if (size > limit) throw new Error('Request body is too large.');
    chunks.push(chunk);
  }
  return Buffer.concat(chunks).toString('utf8');
}

async function startInstance() {
  const store = storeFor(copilotHome, workspace, viewIds);
  const instance = { server: null, url: null };

  async function state() {
    const saved = await store.read();
    return { views: viewIds, titles: Object.fromEntries(VIEWS.map(v => [v.id, v.title])), ...saved };
  }

  instance.server = createServer(async (request, response) => {
    try {
      const url = new URL(request.url, 'http://127.0.0.1');
      const asset = shell.get(url.pathname);
      if (request.method === 'GET' && asset) {
        send(response, 200, asset.type, asset.body, SHELL_CSP);
        return;
      }
      if (request.method === 'GET' && url.pathname.startsWith('/view/')) {
        const view = VIEWS.find(v => v.id === url.pathname.slice('/view/'.length));
        if (!view) {
          sendJson(response, 404, { error: 'Unknown view.' });
          return;
        }
        const body = await readFile(join(workspace, 'web', view.file));
        send(response, 200, 'text/html; charset=utf-8', body, VIEW_CSP);
        return;
      }
      if (request.method === 'GET' && url.pathname === '/api/state') {
        sendJson(response, 200, await state());
        return;
      }
      if (request.method === 'POST' && (url.pathname === '/api/select' || url.pathname === '/api/refresh')) {
        if (request.headers.origin !== instance.url) {
          sendJson(response, 403, { error: 'This request must come from the playground.' });
          return;
        }
        if (url.pathname === '/api/refresh') {
          const available = [];
          for (const view of VIEWS) {
            try {
              await access(join(workspace, 'web', view.file));
              available.push(view.id);
            } catch {
              // Missing files simply report as unavailable.
            }
          }
          sendJson(response, 200, { ...(await state()), available });
          return;
        }
        let input;
        try {
          input = JSON.parse(await readBody(request));
        } catch (error) {
          sendJson(response, 400, { error: error.message });
          return;
        }
        if (typeof input?.view !== 'string' || !viewIds.includes(input.view)) {
          sendJson(response, 400, { error: 'Choose one of: ' + viewIds.join(', ') });
          return;
        }
        try {
          await store.write(input.view);
        } catch (error) {
          sendJson(response, 500, { error: `Could not save the view: ${error.message}` });
          return;
        }
        sendJson(response, 200, await state());
        return;
      }
      sendJson(response, 404, { error: 'Not found.' });
    } catch (error) {
      sendJson(response, 500, { error: error.message });
    }
  });

  await new Promise((resolve, reject) => {
    instance.server.once('error', reject);
    instance.server.listen(0, '127.0.0.1', resolve);
  });
  instance.url = `http://127.0.0.1:${instance.server.address().port}`;
  return instance;
}

async function getInstance(instanceId) {
  const pending = instances.get(instanceId);
  if (!pending) throw new CanvasError('not_found', 'The playground is not open.');
  return pending;
}

const handlers = {
  refresh: async ({ instanceId }) => {
    const instance = await getInstance(instanceId);
    const available = [];
    for (const view of VIEWS) {
      try {
        await access(join(workspace, 'web', view.file));
        available.push(view.id);
      } catch {
        // Missing files simply report as unavailable.
      }
    }
    try {
      const store = storeFor(copilotHome, workspace, viewIds);
      const saved = await store.read();
      return { views: viewIds, titles: Object.fromEntries(VIEWS.map(v => [v.id, v.title])), ...saved, available, url: instance.url };
    } catch (error) {
      throw new CanvasError('refresh_failed', error.message);
    }
  },
  select_view: async ({ instanceId, input }) => {
    await getInstance(instanceId);
    if (typeof input?.view !== 'string' || !viewIds.includes(input.view)) {
      throw new CanvasError('invalid_view', 'Choose one of: ' + viewIds.join(', '));
    }
    try {
      const store = storeFor(copilotHome, workspace, viewIds);
      await store.write(input.view);
      const saved = await store.read();
      return { views: viewIds, titles: Object.fromEntries(VIEWS.map(v => [v.id, v.title])), ...saved };
    } catch (error) {
      throw new CanvasError('save_failed', error.message);
    }
  },
};

const session = await joinSession({
  canvases: declaration.canvases.map(canvas => createCanvas({
    ...canvas,
    actions: canvas.actions.map(action => ({ ...action, handler: handlers[action.name] })),
    open: async ({ instanceId }) => {
      if (!instances.has(instanceId)) {
        instances.set(instanceId, startInstance());
      }
      try {
        const instance = await instances.get(instanceId);
        return { url: instance.url };
      } catch (error) {
        instances.delete(instanceId);
        session.log(`Playground failed to start: ${error.message}`);
        throw new CanvasError('start_failed', error.message);
      }
    },
    onClose: async ({ instanceId }) => {
      const pending = instances.get(instanceId);
      instances.delete(instanceId);
      if (pending) {
        const instance = await pending;
        await new Promise((resolve, reject) => instance.server.close(error => error ? reject(error) : resolve()));
      }
    },
  })),
});
