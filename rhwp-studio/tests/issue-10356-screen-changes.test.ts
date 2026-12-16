import assert from 'node:assert/strict';
import test from 'node:test';
import { readScreenPageChanges } from '../src/core/screen-page-changes.ts';

test('large cursors stay decimal strings and partial updates have strictly increasing pages', () => {
  const since = '9007199254740992';
  const reply = { revision: '9007199254740993', full: false, pageCount: 4, pages: [0, 3] };
  const read = (patch: object) => readScreenPageChanges({
    getScreenPageChanges(value: string) {
      assert.equal(value, since);
      return JSON.stringify({ ...reply, ...patch });
    },
  }, since);
  assert.deepEqual(read({}), reply);
  for (const pages of [[0, 0], [2, 1], [4], [-1], [2.5], null]) assert.equal(read({ pages }), null);
  for (const revision of [12, '1e20', '18446744073709551616', '0', since]) assert.equal(read({ revision }), null);
  assert.equal(read({ full: true }), null);
  assert.equal(read({ full: true, pages: [] })?.full, true);
});

test('unsupported, broken, or missing baselines cannot authorize partial reuse', () => {
  const reply = { revision: '0', full: false, pageCount: 1, pages: [] };
  for (const doc of [null, {}, { getScreenPageChanges() { throw new Error('old document'); } },
    { getScreenPageChanges: () => 'null' }, { getScreenPageChanges: () => JSON.stringify(reply) }]) {
    assert.equal(readScreenPageChanges(doc, ''), null);
  }
  assert.equal(readScreenPageChanges({
    getScreenPageChanges: () => JSON.stringify({ ...reply, full: true }),
  }, '')?.full, true);
});
