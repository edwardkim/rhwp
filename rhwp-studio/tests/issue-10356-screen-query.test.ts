import assert from 'node:assert/strict';
import test from 'node:test';
import { ScreenQueryCache } from '../src/core/screen-query-cache.ts';

test('only the same live page and exact point avoid a second query, preserving nested ownership', () => {
  const cache = new ScreenQueryCache();
  let revision = '42';
  let hits = 0;
  let layouts = 0;
  const doc = {
    getScreenQueryRevision() { return revision; },
    hitTest() { hits++; return '{"cellPath":[{"cellIndex":2}]}'; },
    getPageControlLayout() { layouts++; return '{"controls":[{"stableIndex":5}]}'; },
  };
  const point = () => cache.hitTest(doc, 1, 2.25, 4);
  const controls = () => cache.controls(doc, 1).controls;
  point().cellPath[0].cellIndex = 0;
  controls().pop();
  assert.equal(point().cellPath[0].cellIndex, 2);
  assert.equal(controls()[0].stableIndex, 5);
  assert.deepEqual([hits, layouts], [1, 1]);
  cache.hitTest(doc, 1, 2.25001, 4);
  cache.hitTest(doc, 2, 2.25001, 4);
  revision = '43';
  point(); controls();
  assert.deepEqual([hits, layouts], [4, 2]);
  cache.controls({ ...doc }, 1);
  point(); controls();
  cache.clear();
  point(); controls();
  assert.deepEqual([hits, layouts], [6, 5]);
});

test('legacy, uncommitted layout, oversized and nonfinite queries never reuse a reply', () => {
  const cache = new ScreenQueryCache();
  let reads = 0;
  const read = () => JSON.stringify({ index: ++reads });
  const legacy = { hitTest: read, getPageControlLayout: read };
  const active = { ...legacy, getScreenQueryRevision() { return '1'; } };
  const large = () => JSON.stringify({ index: ++reads, data: 'a'.repeat(256 * 1024) });
  for (const source of [legacy, { ...legacy, getScreenQueryRevision() { return undefined; } },
    { ...active, hitTest: large, getPageControlLayout: large }]) {
    for (let i = 0; i < 2; ++i) {
      cache.hitTest(source, 0, 1, 2);
      cache.controls(source, 0);
    }
  }
  cache.hitTest(active, 0, Infinity, 1);
  cache.hitTest(active, 0, Infinity, 1);
  assert.equal(reads, 14);
});
