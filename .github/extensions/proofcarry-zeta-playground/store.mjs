import { createHash } from 'node:crypto';
import { mkdir, readFile, rename, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

const FORMAT = 'proofcarry-zeta-playground';
const VERSION = 1;

/** A tiny versioned record store, keyed by workspace, written atomically. */
export function storeFor(copilotHome, workspace, views) {
  const dir = join(copilotHome, 'extension-data', 'proofcarry-zeta-playground');
  const key = createHash('sha256').update(workspace).digest('hex').slice(0, 24);
  const file = join(dir, `${key}.json`);
  const known = new Set(views);

  return {
    async read() {
      let raw;
      try {
        raw = await readFile(file, 'utf8');
      } catch (error) {
        if (error.code === 'ENOENT') return { view: views[0] };
        return { view: views[0], warning: `Could not read the saved view: ${error.message}` };
      }
      let data;
      try {
        data = JSON.parse(raw);
      } catch {
        return { view: views[0], warning: 'The saved view is not valid JSON; showing the first view.' };
      }
      if (data?.format !== FORMAT || data?.version !== VERSION) {
        return { view: views[0], warning: 'The saved view has an unrecognised format; showing the first view.' };
      }
      if (typeof data.view !== 'string' || !known.has(data.view)) {
        return { view: views[0], warning: 'The saved view is not one of the known views; showing the first view.' };
      }
      return { view: data.view };
    },

    async write(view) {
      if (!known.has(view)) throw new Error(`Unknown view: ${view}`);
      await mkdir(dir, { recursive: true });
      const body = JSON.stringify({ format: FORMAT, version: VERSION, workspace, view }, null, 2);
      const temp = `${file}.${process.pid}.${Date.now()}.tmp`;
      await writeFile(temp, body, 'utf8');
      await rename(temp, file);
    },
  };
}
