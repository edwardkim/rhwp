import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { ViewportFontPreparation } from '../src/core/viewport-font-preparation.ts';
import { selectCollectionFont } from '../src/core/sfnt-names.ts';

const file = readFileSync(new URL('../../tests/fixtures/fonts/RHWPExactFaceSmoke.ttc', import.meta.url));
const collection = file.buffer.slice(file.byteOffset, file.byteOffset + file.byteLength) as ArrayBuffer;

test('두 워커와 단독 실행은 지정한 TTC face를 같은 바이트와 순서로 공급한다', async () => {
  const otherCollection = collection.slice(0);
  const fonts = ['RHWPExactFaceOne-Regular', 'RHWPExactFaceZero-Regular', 'RHWPExactFaceOne-Regular', 'Missing']
    .map((postscriptName, i) => ({ family: 'Family ' + i, bytes: i === 3 ? otherCollection : collection, postscriptName }));
  const expected = await new ViewportFontPreparation(0).prepare(fonts);
  assert.equal(expected.length, 3);
  assert.notDeepEqual(expected[0].bytes, expected[1].bytes);
  for (const count of [1, 2] as const) {
    let created = 0, dispatched = 0, active = 0, high = 0;
    const pool = new ViewportFontPreparation(count, () => {
      created++;
      const worker = {
        onmessage: (_: { data: (ArrayBuffer | null)[] }) => {},
        postMessage(msg: { bytes: ArrayBuffer; postscriptNames: string[] }) {
          dispatched++; active++; high = Math.max(active, high);
          setTimeout(() => {
            active--;
            worker.onmessage({ data: msg.postscriptNames.map(name => selectCollectionFont(msg.bytes, name)?.bytes ?? null) });
          }, 1);
        },
        terminate() {},
      };
      return worker as unknown as Worker;
    });
    const plain = { family: 'web', bytes: new ArrayBuffer(12) };
    assert.deepEqual(await pool.prepare([plain]), [plain]);
    assert.equal(created, 0);
    assert.deepEqual(await pool.prepare(fonts), expected);
    assert.equal(dispatched, 2);
    assert.equal(created, count);
    assert.equal(high, count);
    pool.close();
  }
});

test('워커 시작 실패 시 같은 소스로 복구하고 다른 글꼴을 선택하지 않는다', async () => {
  const fonts = [{ family: 'second', postscriptName: 'RHWPExactFaceOne-Regular', bytes: collection }];
  const fallback = new ViewportFontPreparation(2, () => { throw new Error('blocked worker'); });
  assert.deepEqual(await fallback.prepare(fonts), await new ViewportFontPreparation(0).prepare(fonts));
  fallback.close();
});
