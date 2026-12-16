import assert from 'node:assert/strict';
import test from 'node:test';
import { readCanvasLayerTree, readLayerTreeTransport } from '../src/core/layer-tree-transport.ts';
import { LayerResourceStore } from '../src/core/layer-resource-store.ts';
import { ScreenLayerCache } from '../src/core/screen-layer-cache.ts';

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

test('screen reuse follows live core slot identity, document, metrics and font capability', () => {
  const cache = new ScreenLayerCache();
  let reads = 0;
  let slot: string | undefined;
  const doc = {
    getScreenLayerTreeRevision(page: number, omit: boolean) {
      assert.equal(page, 0);
      assert.equal(omit, typeof this.getSourceFontBytes === 'function');
      return slot;
    },
    getPageLayerTreeWithProfile() {},
    getCanvasScreenLayerTreeByKey() {},
    getSourceImageBytes() {},
    getSourceFontBytes: undefined as undefined | (() => void),
  };
  // A first read populates the slot. Later reads can query it without another JSON transfer.
  const load = () => { slot ??= '1'; return { generation: ++reads }; };
  const read = (canvas = false, document = doc) => cache.read(document, 0, canvas, load);
  const first = read();
  assert.equal(read(), first);
  assert.equal(reads, 1);
  slot = undefined;
  assert.notEqual(read(), first);
  slot = '2';
  assert.equal(read().generation, 3);
  assert.equal(read(true).generation, 4);
  doc.getSourceFontBytes = () => {};
  assert.equal(read(true).generation, 5);
  assert.equal(read(true).generation, 5);
  assert.equal(read(true, { ...doc }).generation, 6);
  assert.equal(read(true).generation, 7);
  cache.clear();
  assert.equal(read(true).generation, 8);
});

test('four most recently read slots survive, missing capabilities and oversized entries bypass reuse', () => {
  const cache = new ScreenLayerCache();
  const doc = {
    getScreenLayerTreeRevision(page: number) { return page === 8 ? undefined : String(page); },
    getPageLayerTreeWithProfile() {},
    getSourceImageBytes() {},
  };
  let reads = 0;
  const read = (p: number, source: object = doc, canvas = false) =>
    cache.read(source, p, canvas, () => ({ generation: ++reads }));
  const first = read(0);
  const second = read(1);
  read(2); read(3);
  assert.equal(read(0), first);
  read(4);
  assert.notEqual(read(1), second);
  assert.notEqual(read(8), read(8));
  assert.notEqual(read(1, doc, true), read(1, doc, true));
  for (const legacy of [{ ...doc, getScreenLayerTreeRevision: undefined },
    { ...doc, getSourceImageBytes: undefined }, { ...doc, getPageLayerTreeWithProfile: undefined }]) {
    assert.notEqual(read(0, legacy), read(0, legacy));
  }
});
