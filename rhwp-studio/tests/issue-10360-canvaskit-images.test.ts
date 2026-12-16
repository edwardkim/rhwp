// 관계형. 원본 버퍼의 소유권과 문서 세대 경계를 확인한다.
// 근거 mydocs/working/task_m100_10360_stage1.md. 주석 갱신 2026-12-16T13:24:30+09:00.
// 직전 파일 커밋 2026-12-16T11:01:39+09:00 (`6774193b719`).
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import test, { after, before } from 'node:test';
import { fileURLToPath } from 'node:url';
import { crc32 } from 'node:zlib';
import { blake3 } from '@noble/hashes/blake3.js';
import { bytesToHex } from '@noble/hashes/utils.js';
import CanvasKitInit from 'canvaskit-wasm';
import { createServer, type ViteDevServer } from 'vite';

// The two valid, same-sized PNGs from the FNV collision regression.
const a = 'iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAAFElEQVR4AQEJAPb/ALjHZwCHKJKlEgEDzUwrqc8AAAAASUVORK5CYII=';
const b = 'iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAAFElEQVR4AQEJAPb/AB3Rhl4tN/FbDzgDg0NfIYUAAAAASUVORK5CYII=';
const key = (bytes: Uint8Array) => `img:blake3:${bytes.byteLength}:${bytesToHex(blake3(bytes))}`;

// Keep the input above Noble's 1 KiB short-message path so the digest()
// counter observes both one-shot hashes and incremental fingerprints.
function withDescription(png: string): string {
  const bytes = Buffer.from(png, 'base64');
  const text = Buffer.from('Description\0' + 'x'.repeat(2048));
  const chunk = Buffer.alloc(12 + text.length);
  chunk.writeUInt32BE(text.length);
  chunk.write('tEXt', 4);
  chunk.set(text, 8);
  chunk.writeUInt32BE(crc32(chunk.subarray(4, -4)), chunk.length - 4);
  return Buffer.concat([bytes.subarray(0, 33), chunk, bytes.subarray(33)]).toString('base64');
}

let vite: ViteDevServer;
let renderer: () => any;

before(async () => {
  vite = await createServer({ root: fileURLToPath(new URL('..', import.meta.url)),
    appType: 'custom', logLevel: 'silent', server: { middlewareMode: true } });
  const { CanvasKitLayerRenderer } = await vite.ssrLoadModule('/src/view/canvaskit-renderer.ts');
  const directory = dirname(createRequire(import.meta.url).resolve('canvaskit-wasm'));
  const kit = await CanvasKitInit({ locateFile: name => join(directory, name) });
  renderer = () => new CanvasKitLayerRenderer(kit, 'default', 'software', null, null);
});
after(async () => { await vite?.close(); });

test('CanvasKit preparation and replay share the immutable encoding and its digest', t => {
  const view = renderer();
  t.after(() => view.dispose());
  const atob = t.mock.method(globalThis, 'atob');
  const hashes = t.mock.method(Object.getPrototypeOf(blake3.create()), 'digest');
  const encoded = withDescription(a);
  const op = { type: 'image', mime: 'image/png', base64: encoded };
  const tree = { root: { kind: 'leaf', ops: [op, { ...op }] } };
  assert.equal(view.preparePageResources(tree, undefined, 10), null);
  const first = view.imageForOp(op);
  assert.equal(first.width(), 2);
  assert.equal(view.imageForOp({ ...op }), first);
  const stats = view.getImageDiagnostics();
  t.diagnostic(`4 lookups, atob=${atob.mock.callCount()}, BLAKE3=${hashes.mock.callCount()}, decoded=${stats.imagesDecoded}`);
  assert.equal(atob.mock.callCount(), 1);
  assert.equal(hashes.mock.callCount(), 1);
  assert.equal(stats.imagesDecoded, 1);
  assert.equal(stats.cacheHits, 3);

  op.base64 = b;
  assert.notEqual(view.imageForOp(op), first);
  op.base64 = encoded;
  assert.equal(view.imageForOp(op), first);
  assert.equal(view.preparePageResources(tree, undefined, 11), null);
  assert.ok(first.isDeleted());
  assert.equal(atob.mock.callCount(), 3, 'a new document must prepare the encoding again');
});

test('source buffers live only until the prepared page is released or superseded', t => {
  const view = renderer();
  t.after(() => view.dispose());
  const bytes = new Uint8Array(Buffer.from(a, 'base64'));
  const sourceImageKey = 'bin:0:1:src';
  const op = { type: 'image', sourceImageKey, mime: 'image/png' };
  const tree = { root: { kind: 'leaf', ops: [op] } };
  let generation = 0;
  const prepare = () => {
    assert.equal(view.preparePageResources(tree, () => bytes, ++generation, true), null);
    assert.equal(view.encodings.get(sourceImageKey), bytes);
    assert.equal(view.encodings.bytes, bytes.length + sourceImageKey.length * 2);
  };

  assert.equal(view.preparePageResources(tree, () => bytes, ++generation), null);
  assert.equal(view.encodings.bytes, 0, 'caller retains ownership by default');
  const backing = new Uint8Array(bytes.length + 1);
  backing.set(bytes);
  assert.equal(view.preparePageResources(tree, () => backing.subarray(0, -1), ++generation, true), null);
  assert.equal(view.encodings.bytes, 0, 'a subarray would pin an unrelated backing store');
  prepare();
  view.cancelDocumentPreparation();
  assert.equal(view.encodings.bytes, 0);
  prepare();
  view.releaseLayerTree(tree);
  assert.equal(view.encodings.bytes, 0);
  prepare();
  view.syncDocumentGeneration(++generation);
  assert.equal(view.encodings.bytes, 0);
  prepare();
  view.resetDocumentResources();
  assert.equal(view.encodings.bytes, 0);
});

test('resource keys are checked on string hits and on every mutable buffer lookup', t => {
  const view = renderer();
  t.after(() => view.dispose());
  const encodedA = withDescription(a);
  const encodedB = withDescription(b);
  const backing = Buffer.concat([Buffer.of(0), Buffer.from(encodedA, 'base64'), Buffer.of(1)]);
  const bytes = backing.subarray(1, -1);
  const keyA = key(bytes);
  const keyB = key(Buffer.from(encodedB, 'base64'));
  const op = { type: 'image', imageRef: 0 };
  const resources = { images: [encodedA] as (string | Uint8Array)[], imageKeys: [keyA] };
  view.currentResources = resources;
  const first = view.imageForOp(op);
  assert.ok(first);
  resources.imageKeys[0] = keyB;
  assert.equal(view.imageForOp(op), null, 'same string with a different hint is not verified');
  resources.imageKeys[0] = keyA;
  resources.images[0] = bytes;
  const hashes = t.mock.method(Object.getPrototypeOf(blake3.create()), 'digest');
  assert.equal(view.imageForOp(op), first);
  bytes.set(Buffer.from(encodedB, 'base64'));
  assert.equal(view.imageForOp(op), null, 'mutated subarray must not return the cached image');
  resources.imageKeys[0] = keyB;
  const second = view.imageForOp(op);
  assert.ok(second && second !== first);
  t.diagnostic(`3 mutable lookups, BLAKE3=${hashes.mock.callCount()}`);
  assert.equal(hashes.mock.callCount(), 3);
});

test('image failure and effect keys cannot hide a changed payload with the same producer ID', () => {
  const view = renderer();
  const op = { type: 'image', sourceImageKey: 'bin:0:1:src', base64: 'AQID' };
  assert.equal(view.imageForOp(op), null);
  assert.equal(view.imageForOp(op), null);
  assert.equal(view.getImageDiagnostics().failureCacheHits, 1);
  op.base64 = a;
  const first = view.imageForOp(op);
  assert.ok(first);
  assert.equal(view.imageForOp({ ...op, effect: 'unknown' }), null);
  op.base64 = b;
  const second = view.imageForOp(op);
  assert.ok(second && second !== first);
  view.dispose();
  assert.ok(first.isDeleted() && second.isDeleted());
});
