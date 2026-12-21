// CI artifact contract: no document coordinates or rendering baseline expectations.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { runBrowserSuites, verifyCanvasWasm } from '../frontend-canvas-gates.mjs';

function fixture() {
  const root = mkdtempSync(path.join(os.tmpdir(), 'rhwp-canvas-artifact-'));
  mkdirSync(path.join(root, 'pkg'));
  const artifacts = {};
  for (const [name, bytes] of [['rhwp.js', 'test loader'], ['rhwp_bg.wasm', 'test wasm']]) {
    writeFileSync(path.join(root, 'pkg', name), bytes);
    artifacts[name] = { sha256: createHash('sha256').update(bytes).digest('hex') };
  }
  const manifestPath = path.join(root, 'build.json');
  const manifest = { success: true, profile: 'release', build_configuration: { build_mode: 'standard' },
    tool_commands: { 'wasm-opt': ['wasm-opt', '-Oz'] }, artifacts };
  const save = () => writeFileSync(manifestPath, JSON.stringify(manifest));
  save();
  return { root, manifestPath, manifest, save, cleanup: () => rmSync(root, { recursive: true, force: true }) };
}

test('accepts the exact successful optimized JS/WASM pair', () => {
  const f = fixture();
  try { assert.deepEqual(verifyCanvasWasm(f.manifestPath, f.root), f.manifest); }
  finally { f.cleanup(); }
});

test('rejects dev, failed and unoptimized artifacts before starting the browser', () => {
  for (const change of [m => { m.profile = 'dev'; }, m => { m.success = false; },
    m => { m.build_configuration.build_mode = 'cdylib'; },
    m => { delete m.tool_commands; }, m => { m.tool_commands['wasm-opt'] = []; }]) {
    const f = fixture();
    try {
      change(f.manifest); f.save();
      assert.throws(() => verifyCanvasWasm(f.manifestPath, f.root), /optimized release/);
    } finally { f.cleanup(); }
  }
});

test('rejects stale loader and stale WASM independently', () => {
  for (const name of ['rhwp.js', 'rhwp_bg.wasm']) {
    const f = fixture();
    try {
      writeFileSync(path.join(f.root, 'pkg', name), 'different bytes');
      assert.throws(() => verifyCanvasWasm(f.manifestPath, f.root), /artifact mismatch/);
    } finally { f.cleanup(); }
  }
});

test('rejects an absent artifact digest', () => {
  const f = fixture();
  try {
    delete f.manifest.artifacts['rhwp.js']; f.save();
    assert.throws(() => verifyCanvasWasm(f.manifestPath, f.root), /artifact mismatch/);
  } finally { f.cleanup(); }
});

const browsers = { CHROME_PATH: 'stable', CANVAS_CHROME_PATH: 'pinned', RHWP_WASM_BUILD_MANIFEST: 'build.json' };
const canvas = ['canvas-font-alias-issue9077.test.mjs', 'canvas-render-diff.test.mjs', 'renderer-baseline.mjs'];
const studio = ['undo-depth-issue5769.test.mjs', 'responsive.test.mjs', 'save-shortcut-browser-default.test.mjs'];

test('parallel mode shares Vite and WASM but keeps browser selection and Canvas order', async () => {
  const started = [];
  const result = runBrowserSuites('http://localhost:7700', 'output', true, browsers,
    async (command, [file, mode, ...args], cwd, env) => {
      const name = path.basename(file);
      started.push(name);
      assert.equal(command, process.execPath);
      assert.equal(path.dirname(file), path.join(cwd, 'e2e'));
      assert.equal(mode, '--mode=headless');
      assert.equal(env.VITE_URL, 'http://localhost:7700');
      assert.equal(env.RHWP_WASM_BUILD_MANIFEST, 'build.json');
      assert.equal(env.CHROME_PATH, canvas.includes(name) ? 'pinned' : 'stable');
      if (name === canvas[2]) assert.ok(args.includes('--readiness-only'));
    });
  assert.deepEqual(started, [canvas[0], ...studio]);
  assert.deepEqual(await result, canvas);
  assert.deepEqual(started, [canvas[0], ...studio, ...canvas.slice(1)]);
});

test('standalone Canvas keeps the caller browser and does not duplicate Studio checks', async () => {
  const started = [];
  await runBrowserSuites('url', 'output', false, { CHROME_PATH: 'local' }, async (_, [file], cwd, env) => {
    assert.equal(env.CHROME_PATH, 'local');
    started.push(path.basename(file));
  });
  assert.deepEqual(started, canvas);
});

test('parallel mode rejects missing browsers before launching any suite', async () => {
  for (const key of ['CHROME_PATH', 'CANVAS_CHROME_PATH']) {
    await assert.rejects(runBrowserSuites('url', 'output', true, { ...browsers, [key]: '' }, assert.fail),
      /required with --with-studio/);
  }
});

for (const failing of [...canvas, ...studio]) {
  test(`failure of ${failing} waits for siblings and fails the gate`, async () => {
    const finished = [];
    await assert.rejects(runBrowserSuites('url', 'output', true, browsers, async (_, [file]) => {
      const name = path.basename(file);
      if (name === failing) throw new Error('injected');
      await new Promise(resolve => setImmediate(resolve));
      finished.push(name);
    }), error => error instanceof AggregateError && error.errors.length === 1
      && error.errors[0].message.includes(failing) && error.errors[0].cause.message === 'injected');
    const expected = [...(canvas.includes(failing) ? canvas.slice(0, canvas.indexOf(failing)) : canvas), ...studio];
    assert.deepEqual(finished.sort(), expected.filter(name => name !== failing).sort());
  });
}
