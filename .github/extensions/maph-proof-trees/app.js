import { drawTree, parseTree } from './graph.mjs';

const status = document.querySelector('#status');
const refreshButton = document.querySelector('#refresh');
const diagram = document.querySelector('#diagram');
const viewDescription = document.querySelector('#view-description');
const switches = document.querySelectorAll('.switch');
let current = null;
let view = 'type';

function showTree() {
  if (!current) return;
  const tree = view === 'type' ? current.typeTree : current.valueTree;
  drawTree(diagram, tree);
  document.querySelector('#raw-tree').textContent = tree;
  document.querySelector('#debug-tree').textContent = view === 'type' ? current.typeDebug : current.valueDebug;
  document.querySelector('#debug-title').textContent = view === 'type' ? 'Full Rust type name' : 'Rust Debug output';
  viewDescription.textContent = view === 'type'
    ? 'A walk through the proof’s nested Rust types, without a proof value.'
    : 'A walk through the fields of the actual proof value.';
  for (const button of switches) button.setAttribute('aria-pressed', String(button.dataset.view === view));
}

async function update(refresh, quiet = false) {
  if (!quiet) {
    refreshButton.disabled = true;
    status.dataset.error = 'false';
    status.textContent = refresh ? 'Running the Rust example…' : 'Loading the proof…';
  }
  try {
    const response = await fetch(refresh ? '/api/refresh' : '/api/state', {
      method: refresh ? 'POST' : 'GET',
    });
    const data = await response.json();
    if (!response.ok) throw new Error(data.error);
    if (!current || data.typeTree !== current.typeTree || data.valueTree !== current.valueTree
        || data.typeDebug !== current.typeDebug || data.valueDebug !== current.valueDebug) {
      parseTree(data.typeTree);
      parseTree(data.valueTree);
      const previous = current;
      current = data;
      try {
        showTree();
      } catch (error) {
        current = previous;
        throw error;
      }
    } else {
      current = data;
    }
    status.textContent = 'Two views, one proof';
    status.dataset.error = 'false';
  } catch (error) {
    status.dataset.error = 'true';
    status.textContent = `${error.message}${current ? ' Showing the last result.' : ''}`;
  } finally {
    if (!quiet) refreshButton.disabled = false;
  }
}

for (const button of switches) {
  button.addEventListener('click', () => {
    view = button.dataset.view;
    try {
      showTree();
    } catch (error) {
      status.dataset.error = 'true';
      status.textContent = error.message;
    }
  });
}
refreshButton.addEventListener('click', () => update(true));
update(false);
setInterval(() => { if (!refreshButton.disabled) update(false, true); }, 5000);
