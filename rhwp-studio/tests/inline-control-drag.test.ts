// #10426. 본문 슬롯과 중첩 표 안 슬롯은 서로 다른 주소를 사용한다.
import assert from 'node:assert/strict';
import test from 'node:test';
import { inlineSource, inlineDestination, insideSource, inlinePosition } from '../src/engine/inline-control-drag.ts';

test('중첩 표 선택은 마지막 표 자체를, 그림 선택은 칸 문단의 그림을 가리킨다', () => {
  const cellPath = [
    { controlIndex: 2, cellIndex: 4, cellParaIndex: 0 },
    { controlIndex: 1, cellIndex: 0, cellParaIndex: 0 },
  ];
  const ref = { sec: 0, ppi: 1, ci: 2, cellPath };
  const table = inlineSource(ref, true);
  assert.deepEqual(table.owner.cellPath, [[2, 4, 0]]);
  assert.equal(table.controlIndex, 1);
  const picture = inlineSource({ ...ref, ci: 3 }, false);
  assert.deepEqual(picture.owner.cellPath, [[2, 4, 0], [1, 0, 0]]);
  assert.equal(picture.controlIndex, 3);
  const self = inlineDestination({ sectionIndex: 0, parentParaIndex: 1, paragraphIndex: 0, charOffset: 0, cellPath });
  assert.ok(self);
  assert.equal(insideSource(table, self), true);
  const sibling = inlineDestination({ sectionIndex: 0, parentParaIndex: 1, paragraphIndex: 0, charOffset: 1,
    cellPath: [{ controlIndex: 2, cellIndex: 5, cellParaIndex: 0 }] });
  assert.ok(sibling);
  assert.equal(insideSource(table, sibling), false);
  assert.deepEqual(inlinePosition({ changed: true, address: { owner: sibling.owner, controlIndex: 0 }, charOffset: 1 }), {
    sectionIndex: 0, parentParaIndex: 1, paragraphIndex: 0, charOffset: 1,
    controlIndex: 2, cellIndex: 5, cellParaIndex: 0, cellPath: [{ controlIndex: 2, cellIndex: 5, cellParaIndex: 0 }],
  });
});

test('본문과 표 칸을 구별하고 글상자는 드롭 대상으로 쓰지 않는다', () => {
  const text = { sectionIndex: 0, paragraphIndex: 2, charOffset: 3 };
  assert.deepEqual(inlineDestination(text), { owner: { kind: 'body', sectionIndex: 0, paragraphIndex: 2, cellPath: [] }, charOffset: 3 });
  assert.equal(inlineDestination({ ...text, isTextBox: true }), null);
  assert.equal(inlineDestination({ ...text, parentParaIndex: 1 }), null);
  assert.deepEqual(inlineDestination({ ...text, parentParaIndex: 1, controlIndex: 2, cellIndex: 3, cellParaIndex: 2 })?.owner.cellPath, [[2, 3, 2]]);
});
