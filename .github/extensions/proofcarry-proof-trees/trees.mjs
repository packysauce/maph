import { execFile } from 'node:child_process';
import { promisify } from 'node:util';

const execFileAsync = promisify(execFile);

export function parseExample(output) {
  const typeMarker = '\n\ntype tree:\n';
  const valueMarker = '\n\nvalue tree:\n';
  const typeDebugMarker = '\n\ntype debug:\n';
  const valueDebugMarker = '\n\nvalue debug:\n';
  const leanMarker = '\n\ntheorem ';
  const typeStart = output.indexOf(typeMarker);
  const valueStart = output.indexOf(valueMarker, typeStart + typeMarker.length);
  const typeDebugStart = output.indexOf(typeDebugMarker, valueStart + valueMarker.length);
  const valueDebugStart = output.indexOf(valueDebugMarker, typeDebugStart + typeDebugMarker.length);
  const leanStart = output.indexOf(leanMarker, valueDebugStart + valueDebugMarker.length);
  if (typeStart < 0 || valueStart < 0 || typeDebugStart < 0 || valueDebugStart < 0 || leanStart < 0) {
    throw new Error('The Rust example output is missing an expected tree, debug output, or Lean theorem.');
  }
  const title = output.slice(0, typeStart);
  const typeTree = output.slice(typeStart + typeMarker.length, valueStart);
  const valueTree = output.slice(valueStart + valueMarker.length, typeDebugStart);
  const typeDebug = output.slice(typeDebugStart + typeDebugMarker.length, valueDebugStart);
  const valueDebug = output.slice(valueDebugStart + valueDebugMarker.length, leanStart);
  if (!title.startsWith('and_or_distrib — ') || !typeTree || !valueTree || !typeDebug || !valueDebug) {
    throw new Error('The Rust example output contains an empty or unexpected proof.');
  }
  return { title, typeTree, valueTree, typeDebug, valueDebug };
}

export async function loadTrees(workspace) {
  let stdout;
  try {
    ({ stdout } = await execFileAsync('cargo', ['run', '--quiet', '-p', 'and_or_distrib'], {
      cwd: workspace,
      encoding: 'utf8',
      timeout: 120_000,
      maxBuffer: 1024 * 1024,
    }));
  } catch (error) {
    throw new Error(`Could not run the Rust proof example: ${error.stderr || error.message}`);
  }
  return parseExample(stdout);
}
