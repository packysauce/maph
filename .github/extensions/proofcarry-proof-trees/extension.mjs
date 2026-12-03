import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { CanvasError, createCanvas, joinSession } from '@github/copilot-sdk/extension';
import declaration from './extension.json' with { type: 'json' };
import { loadTrees } from './trees.mjs';

const workspace = fileURLToPath(new URL('../../../', import.meta.url));
const assetNames = {
  '/': ['index.html', 'text/html; charset=utf-8'],
  '/style.css': ['style.css', 'text/css; charset=utf-8'],
  '/app.js': ['app.js', 'text/javascript; charset=utf-8'],
  '/graph.mjs': ['graph.mjs', 'text/javascript; charset=utf-8'],
};
const assets = new Map(await Promise.all(Object.entries(assetNames).map(async ([route, [name, type]]) => [
  route, { type, body: await readFile(new URL(name, import.meta.url)) },
])));
const instances = new Map();

function send(response, status, type, body) {
  response.writeHead(status, {
    'Content-Type': type,
    'Cache-Control': 'no-store',
    'X-Content-Type-Options': 'nosniff',
    'Content-Security-Policy': "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'",
  });
  response.end(body);
}

function sendJson(response, status, body) {
  send(response, status, 'application/json; charset=utf-8', JSON.stringify(body));
}

async function startInstance() {
  const instance = { state: await loadTrees(workspace), pending: null, server: null, url: null };
  instance.refresh = async () => {
    if (!instance.pending) {
      instance.pending = loadTrees(workspace).then(state => {
        instance.state = state;
        return state;
      }).finally(() => { instance.pending = null; });
    }
    return instance.pending;
  };
  instance.server = createServer(async (request, response) => {
    const asset = assets.get(request.url);
    if (request.method === 'GET' && asset) {
      send(response, 200, asset.type, asset.body);
    } else if (request.method === 'GET' && request.url === '/api/state') {
      sendJson(response, 200, instance.state);
    } else if (request.method === 'POST' && request.url === '/api/refresh') {
      if (request.headers.origin !== instance.url || request.headers['content-length'] > 0) {
        sendJson(response, 403, { error: 'Refresh must come from this canvas.' });
        return;
      }
      try {
        sendJson(response, 200, await instance.refresh());
      } catch (error) {
        sendJson(response, 500, { error: error.message });
      }
    } else {
      sendJson(response, 404, { error: 'Not found.' });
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
  if (!pending) throw new CanvasError('not_found', 'The proof tree canvas is not open.');
  return pending;
}

const handlers = {
  refresh: async ({ instanceId }) => {
    const instance = await getInstance(instanceId);
    try {
      return await instance.refresh();
    } catch (error) {
      throw new CanvasError('render_failed', error.message);
    }
  },
};

await joinSession({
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
        throw new CanvasError('render_failed', error.message);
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
