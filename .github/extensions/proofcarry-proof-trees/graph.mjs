const BRANCH = /^(?:(│  |   ))*(├─ |└─ )/u;

/** Read the preorder tree drawn by proofcarry::render. */
export function parseTree(text) {
  const lines = text.split('\n');
  if (lines.at(-1) === '') lines.pop();
  if (!lines.length) throw new Error('The rendered tree is empty.');
  const stack = [];
  let root;
  for (const [index, line] of lines.entries()) {
    const branch = line.match(BRANCH);
    const depth = branch ? (branch[0].length / 3) : 0;
    const content = branch ? line.slice(branch[0].length) : line;
    const separator = content.indexOf(' ⊢ ');
    if (separator < 0 || !content.slice(0, separator) || !content.slice(separator + 3)) {
      throw new Error(`Could not read proof tree line ${index + 1}.`);
    }
    if ((index === 0 && depth !== 0) || (index > 0 && (depth === 0 || depth > stack.length))) {
      throw new Error(`Invalid proof tree depth on line ${index + 1}.`);
    }
    const node = {
      rule: content.slice(0, separator),
      conclusion: content.slice(separator + 3),
      children: [],
    };
    if (depth === 0) root = node;
    else stack[depth - 1].children.push(node);
    stack.length = depth;
    stack.push(node);
  }
  return root;
}

export function describeRule(rule) {
  const steps = {
    Cases: 'Consider both cases',
    TakeFirst: 'Take the first part',
    TakeSecond: 'Take the second part',
    Pair: 'Put both parts together',
    ChooseLeft: 'Choose the left option',
    ChooseRight: 'Choose the right option',
    Given: 'Start with what we know',
    Local: 'Suppose this case is true',
    Outer: 'Return to the starting point',
  };
  if (steps[rule]) return steps[rule];
  if (rule.startsWith('consider cases ')) return 'Consider both cases';
  if (rule === 'take first') return 'Take the first part';
  if (rule === 'take second') return 'Take the second part';
  if (rule === 'pair') return 'Put both parts together';
  if (rule === 'choose left') return 'Choose the left option';
  if (rule === 'choose right') return 'Choose the right option';
  if (rule === 'given h') return 'Start with what we know';
  if (rule.startsWith('given ')) return 'Suppose this case is true';
  return rule;
}

export function describeConclusion(conclusion) {
  const short = conclusion
    .replaceAll('proofcarry::claims::', '')
    .replaceAll('core::marker::', '')
    .replaceAll('and_or_distrib::', '')
    .replace(/\s*∧\s*/gu, ' and ').replace(/\s*∨\s*/gu, ' or ');
  const otherPair = short.match(/^other: PhantomData<And<([^,<>]+),\s*([^<>]+)>>$/u);
  return otherPair ? `other option: ${otherPair[1]} and ${otherPair[2]}` : short;
}

function wrap(text, limit) {
  const lines = [];
  let line = '';
  for (const word of text.split(' ')) {
    if (line && line.length + word.length + 1 > limit) {
      lines.push(line);
      line = '';
    }
    let remaining = word;
    while (remaining.length > limit) {
      if (line) {
        lines.push(line);
        line = '';
      }
      lines.push(remaining.slice(0, limit));
      remaining = remaining.slice(limit);
    }
    line += (line ? ' ' : '') + remaining;
  }
  if (line) lines.push(line);
  return lines;
}

/** Return the actual tree's nodes and connections in a top-down layout. */
export function layoutTree(root) {
  const nodes = [];
  const edges = [];
  let leaves = 0;
  let maxDepth = 0;
  function visit(node, depth) {
    maxDepth = Math.max(maxDepth, depth);
    const position = { node, depth, x: 0 };
    nodes.push(position);
    const children = node.children.map(child => visit(child, depth + 1));
    position.x = children.length
      ? (children[0].x + children.at(-1).x) / 2
      : leaves++;
    for (const child of children) edges.push({ from: child, to: position });
    return position;
  }
  visit(root, 0);
  return { nodes, edges, leaves, maxDepth };
}

const svgNs = 'http://www.w3.org/2000/svg';
function svgElement(name, attrs = {}) {
  const element = document.createElementNS(svgNs, name);
  for (const [key, value] of Object.entries(attrs)) element.setAttribute(key, value);
  return element;
}

function textLines(group, lines, x, y, className, lineHeight) {
  for (const [index, line] of lines.entries()) {
    const text = svgElement('text', { x, y: y + index * lineHeight, class: className });
    text.textContent = line;
    group.append(text);
  }
}

function accessibleList(node) {
  const item = document.createElement('li');
  item.append(`${describeRule(node.rule)}: ${describeConclusion(node.conclusion)}.`);
  if (node.children.length) {
    const list = document.createElement('ul');
    for (const child of node.children) list.append(accessibleList(child));
    item.append(list);
  }
  return item;
}

export function drawTree(container, tree) {
  const root = parseTree(tree);
  const layout = layoutTree(root);
  const width = 190;
  const gap = 24;
  const labels = layout.nodes.map(({ node }) => ({
    heading: wrap(describeRule(node.rule).toUpperCase(), 25),
    formula: wrap(describeConclusion(node.conclusion), 25),
  }));
  const headingLines = Math.max(...labels.map(label => label.heading.length));
  const formulaLines = Math.max(...labels.map(label => label.formula.length));
  const height = 32 + headingLines * 13 + formulaLines * 18;
  const row = height + 58;
  const graphWidth = layout.leaves * (width + gap) - gap + 48;
  const graphHeight = layout.maxDepth * row + height + 48;
  const x = position => 24 + position.x * (width + gap);
  const y = position => 24 + position.depth * row;

  const svg = svgElement('svg', {
    class: 'graph', width: graphWidth, height: graphHeight,
    viewBox: `0 0 ${graphWidth} ${graphHeight}`, 'aria-hidden': 'true',
  });
  const defs = svgElement('defs');
  const marker = svgElement('marker', {
    id: 'arrow', viewBox: '0 0 8 8', refX: '7', refY: '4',
    markerWidth: '7', markerHeight: '7', orient: 'auto',
  });
  marker.append(svgElement('path', { d: 'M 0 0 L 8 4 L 0 8 z', class: 'arrow' }));
  defs.append(marker);
  svg.append(defs);
  for (const edge of layout.edges) {
    const fromX = x(edge.from) + width / 2;
    const fromY = y(edge.from);
    const toX = x(edge.to) + width / 2;
    const toY = y(edge.to) + height;
    const middle = (fromY + toY) / 2;
    svg.append(svgElement('path', {
      d: `M ${fromX} ${fromY} C ${fromX} ${middle}, ${toX} ${middle}, ${toX} ${toY + 2}`,
      class: 'edge', 'marker-end': 'url(#arrow)',
    }));
  }
  for (const [index, position] of layout.nodes.entries()) {
    const { node, depth } = position;
    const type = depth === 0 ? 'node-root' : node.children.length === 0 ? 'node-premise' : 'node-step';
    const group = svgElement('g', { class: type });
    group.append(svgElement('rect', { x: x(position), y: y(position), width, height, rx: 9, class: 'node-box' }));
    textLines(group, labels[index].heading, x(position) + 13, y(position) + 22, 'node-tag', 13);
    textLines(group, labels[index].formula, x(position) + 13, y(position) + 32 + headingLines * 13, 'node-formula', 18);
    svg.append(group);
  }
  const accessible = document.createElement('div');
  accessible.className = 'sr-only';
  const intro = document.createElement('p');
  intro.textContent = 'Proof map. Each step is followed by the steps it uses.';
  const list = document.createElement('ul');
  list.append(accessibleList(root));
  accessible.append(intro, list);
  container.replaceChildren(svg, accessible);
}
