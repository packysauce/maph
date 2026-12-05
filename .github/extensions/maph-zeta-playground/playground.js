const tabs = document.getElementById('tabs');
const frame = document.getElementById('view');
const status = document.getElementById('status');

let current = null;
let buttons = new Map();

function show(view) {
  current = view;
  frame.src = `/view/${view}`;
  for (const [id, button] of buttons) {
    button.setAttribute('aria-selected', String(id === view));
    button.tabIndex = id === view ? 0 : -1;
  }
  status.textContent = '';
}

async function select(view) {
  show(view);
  try {
    const response = await fetch('/api/select', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ view }),
    });
    if (!response.ok) {
      const body = await response.json().catch(() => ({}));
      status.textContent = body.error ?? `Could not save the view (${response.status}).`;
    }
  } catch (error) {
    status.textContent = `Could not save the view: ${error.message}`;
  }
}

function buildTabs(views, titles) {
  tabs.replaceChildren();
  buttons = new Map();
  for (const id of views) {
    const button = document.createElement('button');
    button.type = 'button';
    button.id = `tab-${id}`;
    button.setAttribute('role', 'tab');
    button.setAttribute('aria-controls', 'view');
    button.setAttribute('aria-selected', 'false');
    button.textContent = titles?.[id] ?? id;
    button.addEventListener('click', () => select(id));
    button.addEventListener('keydown', event => {
      if (event.key !== 'ArrowRight' && event.key !== 'ArrowLeft') return;
      event.preventDefault();
      const index = views.indexOf(current);
      const next = (index + (event.key === 'ArrowRight' ? 1 : views.length - 1)) % views.length;
      buttons.get(views[next])?.focus();
      select(views[next]);
    });
    tabs.append(button);
    buttons.set(id, button);
  }
}

async function start() {
  try {
    const response = await fetch('/api/state');
    const state = await response.json();
    buildTabs(state.views, state.titles);
    show(state.view);
    if (state.warning) status.textContent = state.warning;
  } catch (error) {
    status.textContent = `Could not load the playground: ${error.message}`;
  }
}

start();
