import assert from 'node:assert/strict';
import test from 'node:test';
import { CanvasKitSurfaceCache, type CanvasKitSurfaceTarget } from '../src/view/canvaskit/surface-cache.ts';

function fixture() {
  const cache = new CanvasKitSurfaceCache();
  const freed: string[] = [];
  const released: string[] = [];
  function target(id: string, backend: CanvasKitSurfaceTarget['backend'] = 'software', size = 100) {
    const canvas = { width: size, height: size } as HTMLCanvasElement;
    return () => cache.get(canvas, () => ({
      canvas, backend, fallbackReason: null, releaseContext: () => released.push(id),
      surface: { dispose: () => freed.push(id), delete: () => assert.fail('dispose owns pixel storage') } as unknown as CanvasKitSurfaceTarget['surface'],
    }));
  }
  return { cache, freed, released, target };
}

test('two page canvases share the software budget and leave the least recently used first', () => {
  const { cache, target, freed, released } = fixture();
  const a = target('a'), b = target('b'), c = target('c');
  const first = a();
  b();
  assert.equal(a(), first);
  assert.equal(cache.created, 2);
  assert.equal(cache.reused, 1);
  c();
  assert.deepEqual(freed, ['b']);
  first.canvas.height++;
  assert.notEqual(a(), first);
  assert.deepEqual(freed, ['b', 'a']);
  cache.clear();
  cache.clear();
  assert.deepEqual(freed, ['b', 'a', 'c', 'a']);
  assert.deepEqual(released, freed);
});

test('oversized pairs and GPU contexts never extend the two-page software pool', () => {
  const { cache, target, freed, released } = fixture();
  const a = target('a', 'software', 1100), b = target('b', 'software', 1100);
  a(); b(); a();
  assert.equal(cache.reused, 0);
  assert.deepEqual(freed, ['a', 'b']);
  const gl = target('gl', 'default'), webgpu = target('gpu', 'webgpu');
  gl(); gl(); webgpu(); webgpu();
  assert.equal(cache.reused, 1);
  cache.clear();
  assert.deepEqual(freed, ['a', 'b', 'a', 'gl', 'gpu', 'gpu']);
  assert.deepEqual(released, freed);
});
