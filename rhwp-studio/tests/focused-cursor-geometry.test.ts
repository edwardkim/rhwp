// 관계형 검사. 주석 갱신 2026-12-20T08:40:39+09:00.
// 직전 변경 2026-12-20T06:55:00+09:00 5ab1be42b2b7d0a4cb5714ff4ded287f05926c12.
// 합성 좌표로 두 조회 경로와 이동 승인 관계를 확인한다. 실제 문서의 인쇄 좌표를 고정하지 않는다.
import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

// 실제 CursorState를 로드해 #3137 one-shot/revision/fallback 계약을 행위로 검증한다.
const studioRoot = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const workDir = mkdtempSync(path.join(tmpdir(), 'rhwp-focused-cursor-'));
const driverPath = path.join(workDir, 'driver.mjs');

writeFileSync(driverPath, `
import { registerHooks } from 'node:module';
import { pathToFileURL } from 'node:url';

const srcRoot = ${JSON.stringify(pathToFileURL(path.join(studioRoot, 'src') + path.sep).href)};
registerHooks({
  resolve(specifier, context, nextResolve) {
    if (specifier.startsWith('@/')) return nextResolve(srcRoot + specifier.slice(2) + '.ts', context);
    if (/^\\.{1,2}\\//.test(specifier) && !/\\.[a-z]+$/.test(specifier)) {
      return nextResolve(specifier + '.ts', context);
    }
    return nextResolve(specifier, context);
  },
});

const { CursorState } = await import(srcRoot + 'engine/cursor.ts');

const pathEntry = { controlIndex: 2, cellIndex: 2, cellParaIndex: 5 };
const position = (charOffset) => ({
  sectionIndex: 0,
  paragraphIndex: 5,
  charOffset,
  parentParaIndex: 0,
  controlIndex: 2,
  cellIndex: 2,
  cellParaIndex: 5,
  cellPath: [{ ...pathEntry }],
});
const rect = (x) => ({
  pageIndex: 0,
  x,
  y: 40,
  height: 12,
  cellBounds: { x: 5, y: 20, w: 300, h: 100 },
  cellOverflowed: false,
});

const wasm = {
  nearCalls: 0,
  vertical: 0,
  nextRect: rect(90),
  getCellTextDirection() { return this.vertical; },
  getCursorRectByPathNear() {
    this.nearCalls += 1;
    return { ...this.nextRect };
  },
  getCursorRectByPath() {
    this.nearCalls += 1;
    return { ...this.nextRect };
  },
};
const cursor = new CursorState(wasm);
cursor.moveToHit({ ...position(130), cursorRect: rect(100) });

const transition = (baseRevision, revision, sourceOffset, targetOffset, deltaX) => ({
  baseRevision,
  revision,
  source: position(sourceOffset),
  target: position(targetOffset),
  deltaX,
});

const result = {};
result.firstPrepared = cursor.prepareFocusedCellCursorGeometry(
  transition(0, 1, 130, 131, 7.25),
);
cursor.moveTo(position(131));
result.first = { rect: cursor.getRect(), calls: wasm.nearCalls };

result.secondPrepared = cursor.prepareFocusedCellCursorGeometry(
  transition(1, 2, 131, 132, 8.5),
);
cursor.moveTo(position(132));
result.second = { rect: cursor.getRect(), calls: wasm.nearCalls };

// fast revision 2 위에 base 1을 다시 적용할 수 없다. prepare가 invalid 처리하고 exact fallback.
wasm.nextRect = rect(140);
result.stalePrepared = cursor.prepareFocusedCellCursorGeometry(
  transition(1, 3, 132, 133, 9),
);
cursor.moveTo(position(133));
result.stale = { rect: cursor.getRect(), calls: wasm.nearCalls };

// sync flush/commit invalidation 뒤에는 준비했던 transition도 소비하지 않는다.
result.flushPrepared = cursor.prepareFocusedCellCursorGeometry(
  transition(3, 4, 133, 134, 10),
);
cursor.invalidateFocusedCellCursorGeometry();
wasm.nextRect = rect(155);
cursor.moveTo(position(134));
result.flushed = { rect: cursor.getRect(), calls: wasm.nearCalls };

// vertical cell은 Rust delta가 있어도 horizontal x fast path를 사용하지 않는다.
wasm.vertical = 1;
result.verticalPrepared = cursor.prepareFocusedCellCursorGeometry(
  transition(4, 5, 134, 135, 11),
);
wasm.nextRect = rect(170);
cursor.moveTo(position(135));
result.vertical = { rect: cursor.getRect(), calls: wasm.nearCalls };

// 같은 셀의 ㅎ → 하 → 한은 첫 삽입 뒤 같은 offset에서 두 번 교체한다.
wasm.vertical = 0;
wasm.nearCalls = 0;
const anchor = position(131);
// 경로 조회의 줄 상자와 평면 조회의 기준선 좌표가 다르다. 같은 줄의
// 교체에서도 조합 시작 글자의 크기가 바뀌면 새로 받은 좌표를 써야 한다.
const ime = (base, source, target, dx, pos = anchor, x = 100, y = 40.8, height = 12) => ({
  ...transition(base, base + 1, source, target, dx),
  start: { position: pos, rect: { ...rect(x), y, height } },
});
cursor.moveToHit({ ...anchor, cursorRect: rect(100) });
result.ime = [];
for (const [base, source, dx, y, height] of [[10, 131, 8, 40.8, 12], [11, 132, 4, 41, 10], [12, 132, 2, 40.8, 12]]) {
  cursor.prepareFocusedCellCursorGeometry(ime(base, source, 132, dx, anchor, 100, y, height), anchor);
  const pending = cursor.getFocusedCompositionStart(anchor);
  cursor.moveTo(position(132));
  result.ime.push({ pending, origin: cursor.getFocusedCompositionStart(anchor), end: cursor.getRect() });
}
result.imeCalls = wasm.nearCalls;
result.differentAnchor = cursor.getFocusedCompositionStart(position(132));
result.differentCell = cursor.getFocusedCompositionStart({ ...anchor, cellPath: [{ ...pathEntry, cellIndex: 3 }] });
result.differentSection = cursor.getFocusedCompositionStart({ ...anchor, sectionIndex: 1 });
const next = position(132);
cursor.prepareFocusedCellCursorGeometry(ime(13, 132, 133, 6, next, 114), next);
cursor.moveTo(position(133));
result.next = cursor.getFocusedCompositionStart(next);
result.previous = cursor.getFocusedCompositionStart(anchor);
cursor.prepareFocusedCellCursorGeometry(ime(13, 133, 133, 2, next, 114), next);
cursor.moveTo(position(133));
result.afterStale = cursor.getFocusedCompositionStart(next);
cursor.prepareFocusedCellCursorGeometry(ime(15, 133, 134, 5, position(133)), position(133));
cursor.moveTo(position(134));
cursor.invalidateFocusedCellCursorGeometry();
result.afterFlush = cursor.getFocusedCompositionStart(position(133));

// target이 맞지 않거나 셀 밖으로 밀려 exact 조회한 이동에는 준비했던 시작점을 쓰지 않는다.
cursor.moveToHit({ ...anchor, cursorRect: rect(100) });
cursor.prepareFocusedCellCursorGeometry(ime(20, 131, 132, 8), anchor);
cursor.moveTo(position(133));
result.afterWrongTarget = cursor.getFocusedCompositionStart(anchor);
cursor.moveToHit({ ...anchor, cursorRect: rect(300) });
cursor.prepareFocusedCellCursorGeometry(ime(21, 131, 132, 8, anchor, 300), anchor);
cursor.moveTo(position(132));
result.afterOutOfBounds = cursor.getFocusedCompositionStart(anchor);

// 같은 offset을 다시 클릭해도 앞선 조합 위치를 물려받지 않는다.
cursor.moveToHit({ ...anchor, cursorRect: rect(100) });
cursor.prepareFocusedCellCursorGeometry(ime(22, 131, 132, 8), anchor);
cursor.moveTo(position(132));
cursor.moveToHit({ ...position(132), cursorRect: rect(225) });
cursor.prepareFocusedCellCursorGeometry(ime(23, 132, 132, 2), anchor);
cursor.moveTo(position(132));
result.afterPointer = cursor.getFocusedCompositionStart(anchor);

// 구버전은 deltaX만 준다. 잘못된 쪽·셀·시작 위치 역시 조합 좌표만 다시 조회한다.
const wrongPage = ime(30, 131, 132, 8);
wrongPage.start.rect.pageIndex = 1;
const otherCell = ime(30, 131, 132, 8);
otherCell.start.rect.cellBounds.x = 6;
const overflow = ime(30, 131, 132, 8);
overflow.start.rect.cellOverflowed = true;
result.missing = [];
for (const move of [transition(30, 31, 131, 132, 8), wrongPage, otherCell, overflow, ime(30, 131, 132, 8, next)]) {
  cursor.moveToHit({ ...anchor, cursorRect: rect(100) });
  cursor.prepareFocusedCellCursorGeometry(move, anchor);
  cursor.moveTo(next);
  result.missing.push([cursor.getFocusedCompositionStart(anchor), cursor.getRect().x]);
}
cursor.moveToHit({ ...anchor, cursorRect: rect(100) });
cursor.prepareFocusedCellCursorGeometry(ime(31, 131, 132, 8), anchor);
cursor.moveTo(next);
cursor.prepareFocusedCellCursorGeometry(transition(32, 33, 132, 132, 4), anchor);
cursor.moveTo(next);
result.lostStart = cursor.getFocusedCompositionStart(anchor);

process.stdout.write('###' + JSON.stringify(result) + '###');
`);

const run = spawnSync(
  process.execPath,
  ['--experimental-transform-types', '--no-warnings', driverPath],
  { cwd: studioRoot, encoding: 'utf8' },
);
rmSync(workDir, { recursive: true, force: true });

assert.equal(
  run.status,
  0,
  `focused cursor 행위 드라이버 실행 실패:\n${run.stdout}\n${run.stderr}`,
);
const captured = /###([\s\S]*)###/.exec(run.stdout);
assert.ok(captured, `focused cursor 결과 JSON 없음:\n${run.stdout}\n${run.stderr}`);
const observed = JSON.parse(captured[1]);

test('#3137 same-line transition은 exact query 없이 연속 revision으로 적용한다', () => {
  assert.equal(observed.firstPrepared, true);
  assert.equal(observed.first.calls, 0);
  assert.equal(observed.first.rect.x, 107.25);
  assert.equal(observed.secondPrepared, true);
  assert.equal(observed.second.calls, 0);
  assert.equal(observed.second.rect.x, 115.75);
});

test('#3137 한글 조합은 승인된 셀 이동마다 같은 앵커의 평면 조회 좌표를 쓴다', () => {
  assert.equal(observed.imeCalls, 0);
  assert.deepEqual(observed.ime.map((step) => step.pending), [null, null, null]);
  assert.deepEqual(observed.ime.map((step) => step.origin.x), [100, 100, 100]);
  assert.deepEqual(observed.ime.map((step) => [step.origin.y, step.origin.height]),
    [[40.8, 12], [41, 10], [40.8, 12]]);
  assert.deepEqual(observed.ime.map((step) => step.end.y), [40, 40, 40]);
  assert.deepEqual(observed.ime.map((step) => step.end.x), [108, 112, 114]);
  assert.equal(observed.ime[0].origin.cellBounds.w, 300);
  assert.equal(observed.differentAnchor, null);
  assert.equal(observed.differentCell, null);
  assert.equal(observed.differentSection, null);
  assert.equal(observed.next.x, 114);
  assert.equal(observed.previous, null);
  assert.equal(observed.afterStale, null);
  assert.equal(observed.afterFlush, null);
  assert.equal(observed.afterWrongTarget, null);
  assert.equal(observed.afterOutOfBounds, null);
  assert.equal(observed.afterPointer, null);
  assert.deepEqual(observed.missing, Array(5).fill([null, 108]));
  assert.equal(observed.lostStart, null);
});

test('#3137 revision mismatch와 flush/vertical 경계는 exact query로 fallback한다', () => {
  assert.equal(observed.stalePrepared, false);
  assert.equal(observed.stale.calls, 1);
  assert.equal(observed.stale.rect.x, 140);

  assert.equal(observed.flushPrepared, true);
  assert.equal(observed.flushed.calls, 2);
  assert.equal(observed.flushed.rect.x, 155);

  assert.equal(observed.verticalPrepared, false);
  assert.equal(observed.vertical.calls, 3);
  assert.equal(observed.vertical.rect.x, 170);
});
