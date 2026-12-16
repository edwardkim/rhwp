import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import test, { after, before } from 'node:test';
import { fileURLToPath } from 'node:url';
import { blake3 } from '@noble/hashes/blake3.js';
import CanvasKitInit, { type CanvasKit } from 'canvaskit-wasm';
import { createServer, type ViteDevServer } from 'vite';

let vite: ViteDevServer;
let kit: CanvasKit;
let renderer: () => any;

before(async () => {
  vite = await createServer({ root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true } });
  const { CanvasKitLayerRenderer } = await vite.ssrLoadModule('/src/view/canvaskit-renderer.ts');
  const directory = dirname(createRequire(import.meta.url).resolve('canvaskit-wasm'));
  kit = await CanvasKitInit({ locateFile: name => join(directory, name) });
  renderer = () => new CanvasKitLayerRenderer(kit, 'default', 'software', null, null);
});
after(async () => { await vite?.close(); });

function scene() {
  const view = renderer();
  const target = { width: 64, height: 64 };
  const surface = kit.MakeSurface(64, 64)!;
  view.makeSurface = () => ({ surface, canvas: target });
  function group(x: number, fillColor: string) {
    const bbox = { x, y: 0, width: 10, height: 10 };
    const op = { type: 'rectangle', bbox, style: { fillColor } };
    return { kind: 'group', bounds: bbox, cacheHint: 'auto', groupKind: {},
      children: [{ kind: 'leaf', bounds: bbox, ops: [op] }] };
  }
  const left = group(0, '#ff0000');
  const right = group(10, '#0000ff');
  const tree = { pageWidth: 64, pageHeight: 64, profile: 'screen',
    root: { kind: 'group', children: [left, right] } };
  function paint(scale = 1) {
    view.renderPage(tree, target, scale);
    const image = surface.makeImageSnapshot();
    try {
      return [5, 15].map(x => Array.from(image.readPixels(x * scale, 5 * scale, {
        width: 1, height: 1, colorType: kit.ColorType.RGBA_8888,
        alphaType: kit.AlphaType.Unpremul, colorSpace: kit.ColorSpace.SRGB,
      })!));
    } finally { image.delete(); }
  }
  return { view, tree, left, right, paint, surface };
}

const red = [255, 0, 0, 255], blue = [0, 0, 255, 255], green = [0, 255, 0, 255];

test('pages without recorded groups skip the page fingerprint', t => {
  const { view, paint } = scene();
  t.after(() => view.dispose());
  const hashes = t.mock.method(Object.getPrototypeOf(blake3.create()), 'digest');
  assert.deepEqual(paint(), [red, blue]);
  t.diagnostic(`plain page digests=${hashes.mock.callCount()}`);
  assert.equal(hashes.mock.callCount(), 0);
  assert.equal(view.staticPictures.size, 0);
});

test('one page fingerprint covers both groups across all replay planes', t => {
  const { view, tree, left, right, paint } = scene();
  t.after(() => view.dispose());
  left.cacheHint = 'staticSubtree';
  right.cacheHint = 'preferVectorRecording';
  const hashes = t.mock.method(Object.getPrototypeOf(blake3.create()), 'digest');
  assert.deepEqual(paint(), [red, blue]);
  const entries = view.staticPictures.size;
  assert.ok(entries >= 2);
  assert.deepEqual(paint(), [red, blue]);
  assert.equal(view.staticPictures.hits, entries);
  t.diagnostic(`two renders, pictures=${entries}, digests=${hashes.mock.callCount()}`);
  assert.equal(hashes.mock.callCount(), 2);

  // Reusing a JS object is not proof of unchanged contents.
  left.children[0].ops[0].style.fillColor = '#00ff00';
  assert.deepEqual(paint(), [green, blue]);
  assert.deepEqual(paint(2), [green, blue]);
  assert.equal(view.staticPictures.hits, entries);
  view.releaseLayerTree(tree);
  assert.equal(view.staticPictures.size, 0);
});

test('device transforms, output options and inherited layers remain picture dependencies', t => {
  const { view, tree, left, right, paint, surface } = scene();
  t.after(() => view.dispose());
  left.cacheHint = 'staticSubtree';
  right.cacheHint = 'staticSubtree';
  Object.assign(right.groupKind, { paintTransform: [1, 0, 0, 1, 0, 0] });
  assert.deepEqual(paint(), [red, blue]);
  const canvas = surface.getCanvas();
  canvas.save();
  canvas.translate(10, 0);
  assert.deepEqual(paint(), [[255, 255, 255, 255], red]);
  canvas.restore();
  Object.assign(tree, { outputOptions: { showControlCodes: true } });
  assert.deepEqual(paint(), [red, blue]);
  Object.assign(tree.root, { layer: { textWrap: 'behindText', zOrder: 0, stableIndex: 0 } });
  assert.deepEqual(paint(), [red, blue]);
  assert.equal(view.staticPictures.hits, 0);
});
