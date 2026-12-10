// Run the Node CI contracts once and compare runner registrations with terminal events.
import { readdirSync } from 'node:fs';
import path from 'node:path';
import { run } from 'node:test';
import { tap } from 'node:test/reporters';
import { fileURLToPath } from 'node:url';

const directory = fileURLToPath(new URL('./tests/', import.meta.url));
const files = readdirSync(directory).filter(name => name.endsWith('.test.cjs'))
  .map(name => path.join(directory, name)).sort();
if (!files.length) throw new Error('No Node workflow contracts found');

const suite = run({ files });
const registered = new Set();
const finished = new Set();
const coveredFiles = new Set();
let skipped = 0;

function fail(message) {
  console.error(message);
  process.exitCode = 1;
}

suite.on('data', ({ type, data }) => {
  if (type === 'test:fail') fail(`Failed workflow contract: ${data.name}`);
  if (!['test:enqueue', 'test:pass', 'test:fail'].includes(type) || !data.file) return;
  // Node also enqueues each file as a wrapper, including files that contain zero tests.
  if (path.resolve(data.name) === path.resolve(data.file)) return;
  const id = JSON.stringify([path.relative(directory, data.file), data.line, data.column, data.name]);
  const seen = type === 'test:enqueue' ? registered : finished;
  if (seen.has(id)) fail(`Duplicate ${type}: ${id}`);
  seen.add(id);
  if (type !== 'test:enqueue') {
    coveredFiles.add(path.resolve(data.file));
    if (data.skip || data.todo) skipped++;
  }
});
suite.on('end', () => {
  for (const file of files) if (!coveredFiles.has(file)) fail(`No completed tests in ${file}`);
  for (const id of registered) if (!finished.has(id)) fail(`Missing result: ${id}`);
  for (const id of finished) if (!registered.has(id)) fail(`Unexpected result: ${id}`);
  console.error(`Workflow contracts: ${files.length} files, ${registered.size} IDs, ${finished.size} results, ${skipped} skipped/todo`);
});
suite.compose(tap).pipe(process.stdout);
