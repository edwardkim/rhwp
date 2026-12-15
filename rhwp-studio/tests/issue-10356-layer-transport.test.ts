import assert from 'node:assert/strict';
import test from 'node:test';
import { readCanvasLayerTree, readLayerTreeTransport } from '../src/core/layer-tree-transport.ts';
import { LayerResourceStore } from '../src/core/layer-resource-store.ts';

test('only a screen replay with a binary resolver can request omitted image bytes', () => {
  const calls: unknown[][] = [];
  const doc = {
    getPageLayerTreeWithProfile(...args: unknown[]) { calls.push(args); return '{}'; },
    getSourceImageBytes() { return Uint8Array.of(3); },
  };
  const store = new LayerResourceStore();
  const replay = { forScreenReplay: true };
  readLayerTreeTransport(doc, 0, 'screen', replay, store);
  readLayerTreeTransport(doc, 0, 'screen', {}, store);
  readLayerTreeTransport(doc, 0, 'print', replay, store);
  readLayerTreeTransport({ ...doc, getSourceImageBytes: undefined }, 0, 'screen', replay, store);
  assert.deepEqual(calls, [[0, 'screen', true, false], [0, 'screen', false, false],
    [0, 'print', false, false], [0, 'screen', false, false]]);
});

test('active Canvas geometry survives both capability fallback paths and print', () => {
  const doc = {
    getPageLayerTreeWithProfile() { throw new Error('portable query'); },
    getCanvasPageLayerTree(...args: unknown[]) { return JSON.stringify(['inline', ...args]); },
    getCanvasScreenLayerTreeByKey(...args: unknown[]) { assert.equal(this, doc); return JSON.stringify(['key', ...args]); },
    getSourceFontBytes() {},
    getSourceImageBytes() {},
  };
  const replay = { forScreenReplay: true };
  assert.deepEqual(readCanvasLayerTree(doc, 1, 'screen', replay), ['key', 1, true]);
  assert.deepEqual(readCanvasLayerTree(doc, 2, 'print', replay), ['inline', 2, 'print', true]);
  assert.deepEqual(readCanvasLayerTree(doc, 1, 'screen', {}), ['inline', 1, 'screen', true]);
  for (const legacy of [{ ...doc, getCanvasScreenLayerTreeByKey: undefined }, { ...doc, getSourceImageBytes: undefined }]) {
    assert.deepEqual(readCanvasLayerTree(legacy, 3, 'screen', replay), ['inline', 3, 'screen', true]);
  }
});
