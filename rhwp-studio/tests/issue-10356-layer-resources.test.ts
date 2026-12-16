import assert from 'node:assert/strict';
import test from 'node:test';
import { blake3 } from '@noble/hashes/blake3.js';
import { bytesToHex } from '@noble/hashes/utils.js';
import { LayerResourceStore } from '../src/core/layer-resource-store.ts';

function key(bytes: Uint8Array, kind = 'img'): string {
  return `${kind}:blake3:${bytes.length}:${bytesToHex(blake3(bytes))}`;
}

test('hydration decodes directly into caller buffers and copies only for ownership', t => {
  const store = new LayerResourceStore();
  const bytes = new Uint8Array(8191).fill(201);
  const imageKey = key(bytes);
  const encoded = Buffer.from(bytes).toString('base64');
  const numbers = [...bytes];
  const original = Uint8Array;
  const from = t.mock.method(original, 'from');
  const slice = t.mock.method(original.prototype, 'slice');
  const every = t.mock.fn(numbers.every);
  numbers.every = every;
  const atob = t.mock.method(globalThis, 'atob');
  let allocations = 0;
  // Exercise the portable decoder even on runtimes with native fromBase64.
  // Count only image-sized arrays, excluding hash scratch space.
  globalThis.Uint8Array = new Proxy(original, {
    get: (target, name, receiver) => name === 'fromBase64' ? undefined : Reflect.get(target, name, receiver),
    construct(target, args) {
      const value = Reflect.construct(target, args);
      if (value.length === bytes.length) allocations++;
      return value;
    },
  });
  try {
    const hydrated = store.hydrate({
      images: [encoded, numbers, bytes], imageKeys: [imageKey, imageKey, imageKey],
    })!;
    assert.deepEqual(hydrated.images, [bytes, bytes, bytes]);
    assert.equal(atob.mock.callCount(), 1);
  } finally {
    globalThis.Uint8Array = original;
  }
  const mapped = from.mock.calls.filter(call => call.arguments.length > 1 && call.result.length === bytes.length);
  const callbacks = (mapped.length + every.mock.callCount()) * bytes.length;
  allocations += slice.mock.calls.filter(call => call.result.length === bytes.length).length;
  t.diagnostic(`3 × ${bytes.length} B, per-byte callbacks=${callbacks}, image buffers=${allocations}`);
  assert.equal(callbacks, 0);
  assert.equal(allocations, 4, 'three caller buffers and one private copy for the shared key');
});

test('native base64 decoding keeps only the private cache copy and rechecks supplied content', () => {
  const store = new LayerResourceStore();
  const original = Uint8Array;
  const decoded = Uint8Array.of(0, 255);
  const imageKey = key(decoded);
  globalThis.Uint8Array = new Proxy(original, {
    get(target, name, receiver) {
      if (name === 'fromBase64') return (encoded: string) => {
        assert.equal(encoded, 'AP8=');
        return decoded;
      };
      return Reflect.get(target, name, receiver);
    },
  });
  try {
    const hydrated = store.hydrate({ images: ['AP8='], imageKeys: [imageKey] })!;
    assert.equal(hydrated.images![0], decoded);
  } finally {
    globalThis.Uint8Array = original;
  }
  decoded.fill(8);
  assert.throws(() => store.hydrate({ images: ['AP4='], imageKeys: [imageKey] }), /content-addressed/);
  const again = store.hydrate({ images: [undefined], imageKeys: [imageKey] })!;
  assert.deepEqual(again.images, [Uint8Array.of(0, 255)]);
});

test('Buffer subarrays, hydrated images and repeated hints all have independent ownership', () => {
  const store = new LayerResourceStore();
  const backing = Buffer.from([9, 1, 2, 3, 9]);
  const subarray = backing.subarray(1, 4);
  const imageKey = key(subarray);
  const first = store.hydrate({ images: [subarray], imageKeys: [imageKey] })!.images![0] as Uint8Array;
  backing.fill(0);
  assert.deepEqual(first, Uint8Array.of(1, 2, 3));
  first.fill(4);
  const hints = { images: [undefined, undefined], imageKeys: [imageKey, imageKey] };
  const [a, b] = store.hydrate(hints)!.images as Uint8Array[];
  a.fill(5);
  assert.deepEqual(b, Uint8Array.of(1, 2, 3));
  b.fill(6);
  assert.deepEqual(store.hydrate(hints)!.images, [Uint8Array.of(1, 2, 3), Uint8Array.of(1, 2, 3)]);
  assert.deepEqual(store.diagnostics(), { entries: 1, bytes: 3 });
});

test('numeric image bytes must be dense and hints must predate the entire table', () => {
  const store = new LayerResourceStore();
  for (const invalid of [new Array(1), [0.5], [-1], [256], [NaN]]) {
    assert.throws(() => store.hydrate({ images: [invalid] }), /invalid image/);
  }
  const imageKey = key(Uint8Array.of(7));
  assert.throws(() => store.hydrate({ images: [[7], undefined], imageKeys: [imageKey, imageKey] }), /missing img/);
  assert.deepEqual(store.knownImageKeys(), [], 'a rejected table must not publish hints');
});

test('hydration charges every repeated hint against the combined 64 MiB budget', () => {
  const store = new LayerResourceStore();
  const svg = 'a'.repeat(1024 * 1024);
  const svgKey = key(new TextEncoder().encode(svg), 'svg');
  store.hydrate({ svgFragments: [svg], svgKeys: [svgKey] });
  const hints = { svgFragments: Array(64).fill(undefined), svgKeys: Array(64).fill(svgKey) };
  assert.equal(store.hydrate(hints)!.svgFragments!.length, 64);
  assert.throws(() => store.hydrate({ ...hints, images: [[1]] }), /byte budget/);
  assert.throws(() => store.hydrate({ images: [undefined], imageKeys: [svgKey] }), /missing img/);
  assert.deepEqual(store.diagnostics(), { entries: 1, bytes: 1024 * 1024 });
});
