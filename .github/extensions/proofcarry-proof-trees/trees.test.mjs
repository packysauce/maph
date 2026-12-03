import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { loadTrees, parseExample } from './trees.mjs';
import { describeConclusion, describeRule, layoutTree, parseTree } from './graph.mjs';

const workspace = fileURLToPath(new URL('../../../', import.meta.url));

test('reads actual Rust renderings', async () => {
  const result = await loadTrees(workspace);
  assert.match(result.typeTree, /Cases ⊢ type/);
  assert.match(result.typeTree, /PhantomData/);
  assert.match(result.typeTree, /and_or_distrib::P, and_or_distrib::R/);
  assert.match(result.typeTree, /and_or_distrib::P, and_or_distrib::Q/);
  assert.equal(describeConclusion('other: core::marker::PhantomData<proofcarry::claims::And<and_or_distrib::P, and_or_distrib::R>>'), 'other option: P and R');
  assert.match(result.valueTree, /left_name = "hq"/);
  assert.match(result.typeDebug, /typed::Cases</);
  assert.match(result.valueDebug, /Cases \{/);
  assert.notEqual(result.typeTree, result.valueTree);
});

test('reports mismatched renderings and rejects malformed output', () => {
  const output = 'and_or_distrib — P\n\ntype tree:\na\n\nvalue tree:\nb\n\ntype debug:\ntype-debug\n\nvalue debug:\nvalue-debug\n\ntheorem proof';
  const parsed = parseExample(output);
  assert.equal(parsed.typeDebug, 'type-debug');
  assert.equal(parsed.valueDebug, 'value-debug');
  assert.throws(() => parseExample(output.replace('\n\nvalue debug:\n', '\n')), /missing an expected/);
  assert.throws(() => parseExample('no proof'), /missing an expected/);
});

test('maps the actual rendered tree into connected, readable steps', async () => {
  const { valueTree } = await loadTrees(workspace);
  const root = parseTree(valueTree);
  assert.equal(describeRule(root.rule), 'Consider both cases');
  assert.match(describeConclusion(root.conclusion), /hq/);
  assert.deepEqual(root.children.map(child => child.rule), ['TakeSecond', 'ChooseLeft', 'ChooseRight']);
  const layout = layoutTree(root);
  assert.equal(layout.nodes.length, 15);
  assert.equal(layout.edges.length, 14);
  assert.equal(layout.leaves, 5);
  assert.equal(layout.maxDepth, 5);
});

test('rejects malformed or disconnected graph input', () => {
  assert.throws(() => parseTree('not a tree'), /line 1/);
  assert.throws(() => parseTree('root ⊢ P\n│  └─ child ⊢ Q'), /depth/);
  assert.throws(() => parseTree('root ⊢ P\nanother ⊢ Q'), /depth/);
});
