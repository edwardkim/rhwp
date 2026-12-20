// 관계형: 실제 키 처리(`onKeyDown`)와 실제 `CursorState` 로 ←/→ 를 누를 때, 글자처럼 취급한 표를 지나는
// 자리에서는 엔진 조회 `getHorizontalTableStep` 의 답으로 표 안팎에 들어가고 나오며, 그 밖의 자리·Shift
// 선택·글상자는 기존 이동(`navigateNextEditable`·칸 안 이동)을 그대로 쓰는지 검사한다(#9748).
// 주석 갱신: 2026-12-14 KST (+09:00). 새 파일.
// UI 라우팅 계약 검사이며 문서 배치나 px 좌표를 측정하지 않는다. 모의 엔진의 답(들어갈 칸·나올 자리)은
// 한/글 2022 의 MoveRight·MoveLeft 길에서 온 값이고, 엔진 쪽 대조는
// `tests/cases/issue_9748_tac_table_arrow_step.rs` 에 있다.
import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const studioRoot = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const workDir = mkdtempSync(path.join(tmpdir(), 'rhwp-tac-arrow-'));
const driverPath = path.join(workDir, 'driver.mjs');

writeFileSync(driverPath, `
import { registerHooks } from 'node:module';

globalThis.__rhwpTestPlatformKind = 'other';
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

const { onKeyDown } = await import(srcRoot + 'engine/input-handler-keyboard.ts');
const { CursorState } = await import(srcRoot + 'engine/cursor.ts');

// 모의 엔진: 「가[표]나」 본문 문단 1(표 = 컨트롤 0, 논리 자리 1), 바깥 칸 0 문단 1 안에 안쪽 표(컨트롤 0).
// 표를 지나는 자리의 답은 한/글 2022 길(nav_tac_nested)과 같은 모양이다.
const P = (c, i, p) => ({ controlIndex: c, cellIndex: i, cellParaIndex: p });
const STEPS = {
  // 본문 표 앞 → : 바깥 표 첫 칸 처음
  [JSON.stringify([1, [], 1, 1])]: { moved: true, kind: 'enter', parentParaIndex: 1, cellPath: [P(0, 0, 0)], charOffset: 0 },
  // 안쪽 표 마지막 칸 끝 → : 바깥 칸 문단 1 의 안쪽 표 뒤
  [JSON.stringify([1, [P(0, 1, 1), P(0, 3, 0)], 3, 1])]: { moved: true, kind: 'exit', parentParaIndex: 1, cellPath: [P(0, 1, 1)], charOffset: 1 },
  // 바깥 표 첫 칸 처음 ← (평면 필드만 있는 자리) : 본문 표 앞
  [JSON.stringify([1, [P(0, 0, 0)], 0, -1])]: { moved: true, kind: 'exit', parentParaIndex: 1, cellPath: [], charOffset: 1 },
};

function run(start, keys) {
  const calls = [];
  const rect = { pageIndex: 0, x: 10, y: 20, height: 12 };
  const wasm = {
    getHorizontalTableStep(sec, parentPara, pathJson, offset, delta) {
      calls.push(['getHorizontalTableStep', parentPara, pathJson, offset, delta]);
      return STEPS[JSON.stringify([parentPara, JSON.parse(pathJson), offset, delta])] ?? { moved: false };
    },
    navigateNextEditable(sec, para, offset, delta) {
      calls.push(['navigateNextEditable', para, offset, delta]);
      return { type: 'text', sec, para, charOffset: offset + delta, context: [] };
    },
    getCellParagraphLengthByPath(...a) { calls.push(['getCellParagraphLengthByPath', ...a]); return 3; },
    getCellParagraphLength(...a) { calls.push(['getCellParagraphLength', ...a]); return 3; },
    getCellParagraphCountByPath() { return 1; },
    getCellParagraphCount() { return 1; },
    getTableCellBboxesByPath(...a) { calls.push(['getTableCellBboxesByPath', ...a]); return []; },
    getTableCellBboxes(...a) { calls.push(['getTableCellBboxes', ...a]); return []; },
    getParagraphCount: () => 3,
    getCellTextDirection: () => 0,
    getCursorRect: () => ({ ...rect }),
    getCursorRectInCell: () => ({ ...rect }),
    getCursorRectByPath: () => ({ ...rect }),
    getCursorRectByPathNear: () => ({ ...rect }),
    getCursorRectInTextBox: () => ({ ...rect }),
  };
  const cursor = new CursorState(wasm);
  cursor.moveTo(start);
  const handler = {
    active: true, cursor, wasm, isComposing: false,
    textarea: { value: '', focus() {} },
    caret: { hideComposition() {} },
    updateCaret() {}, updateSelection() {}, afterEdit() {},
    flushDeferredPaginationIfNeeded() {}, resetRawTextMutationEffects() {},
    executeOperation() { throw new Error('←/→ 는 문서를 바꾸지 않는다'); },
    eventBus: { emit() {} },
  };
  for (const [key, shiftKey] of keys) {
    onKeyDown.call(handler, {
      key, code: key, keyCode: key === 'ArrowLeft' ? 37 : 39, isComposing: false, repeat: false,
      shiftKey: !!shiftKey, ctrlKey: false, metaKey: false, altKey: false, preventDefault() {},
    });
  }
  return { position: cursor.getPosition(), calls };
}

const out = {
  enterBody: run({ sectionIndex: 0, paragraphIndex: 1, charOffset: 1 }, [['ArrowRight']]),
  exitNested: run({
    sectionIndex: 0, paragraphIndex: 0, charOffset: 3, parentParaIndex: 1,
    controlIndex: 0, cellIndex: 1, cellParaIndex: 1, cellPath: [P(0, 1, 1), P(0, 3, 0)],
  }, [['ArrowRight']]),
  exitFlat: run({
    sectionIndex: 0, paragraphIndex: 0, charOffset: 0, parentParaIndex: 1,
    controlIndex: 0, cellIndex: 0, cellParaIndex: 0,
  }, [['ArrowLeft']]),
  plainBody: run({ sectionIndex: 0, paragraphIndex: 0, charOffset: 1 }, [['ArrowRight'], ['ArrowLeft']]),
  plainCell: run({
    sectionIndex: 0, paragraphIndex: 0, charOffset: 1, parentParaIndex: 1,
    controlIndex: 0, cellIndex: 0, cellParaIndex: 0, cellPath: [P(0, 0, 0)],
  }, [['ArrowRight']]),
  shift: run({ sectionIndex: 0, paragraphIndex: 1, charOffset: 1 }, [['ArrowRight', true]]),
  textBox: run({
    sectionIndex: 0, paragraphIndex: 0, charOffset: 1, parentParaIndex: 1,
    controlIndex: 2, cellIndex: 0, cellParaIndex: 0, isTextBox: true,
  }, [['ArrowRight']]),
};
process.stdout.write('###' + JSON.stringify(out) + '###');
`);

const driver = spawnSync(
  process.execPath,
  ['--experimental-transform-types', '--no-warnings', driverPath],
  { cwd: studioRoot, encoding: 'utf8' },
);
rmSync(workDir, { recursive: true, force: true });

type Run = { position: Record<string, unknown>; calls: unknown[][] };
function observed(): Record<string, Run> {
  assert.equal(driver.status, 0, `←/→ 행위 드라이버 실행 실패:\n${driver.stdout}\n${driver.stderr}`);
  const captured = /###([\s\S]*)###/.exec(driver.stdout);
  assert.ok(captured, driver.stdout);
  return JSON.parse(captured[1]);
}
const names = (r: Run) => r.calls.map((c) => c[0]);

test('본문 표 앞에서 → 는 표 첫 칸 처음으로 들어간다(글자 이동을 하지 않는다)', () => {
  const { enterBody } = observed();
  assert.deepEqual(enterBody.calls, [['getHorizontalTableStep', 1, '[]', 1, 1]]);
  assert.deepEqual(enterBody.position, {
    sectionIndex: 0, paragraphIndex: 0, charOffset: 0, parentParaIndex: 1,
    controlIndex: 0, cellIndex: 0, cellParaIndex: 0,
    cellPath: [{ controlIndex: 0, cellIndex: 0, cellParaIndex: 0 }],
  });
});

test('안쪽 표 마지막 칸 끝에서 → 는 바깥 칸의 그 표 뒤로 나온다(본문으로 튀지 않는다)', () => {
  const { exitNested } = observed();
  assert.deepEqual(names(exitNested), ['getHorizontalTableStep'], '다음 칸·표 밖 이동을 하지 않는다');
  assert.equal(exitNested.calls[0][2], JSON.stringify([
    { controlIndex: 0, cellIndex: 1, cellParaIndex: 1 }, { controlIndex: 0, cellIndex: 3, cellParaIndex: 0 },
  ]), '전체 셀 경로를 넘긴다');
  assert.deepEqual(exitNested.position, {
    sectionIndex: 0, paragraphIndex: 1, charOffset: 1, parentParaIndex: 1,
    controlIndex: 0, cellIndex: 1, cellParaIndex: 1,
    cellPath: [{ controlIndex: 0, cellIndex: 1, cellParaIndex: 1 }],
  });
});

test('평면 필드만 있는 칸 자리도 경로로 묻고, 첫 칸 처음 ← 는 본문 표 앞으로 나온다', () => {
  const { exitFlat } = observed();
  assert.deepEqual(exitFlat.calls, [['getHorizontalTableStep', 1, '[{"controlIndex":0,"cellIndex":0,"cellParaIndex":0}]', 0, -1]]);
  assert.deepEqual(exitFlat.position, { sectionIndex: 0, paragraphIndex: 1, charOffset: 1 });
});

test('표를 지나지 않는 자리는 기존 이동을 그대로 쓴다', () => {
  const { plainBody, plainCell } = observed();
  assert.deepEqual(plainBody.calls, [
    ['getHorizontalTableStep', 0, '[]', 1, 1],
    ['navigateNextEditable', 0, 1, 1],
    ['getHorizontalTableStep', 0, '[]', 2, -1],
    ['navigateNextEditable', 0, 2, -1],
  ]);
  assert.equal(plainBody.position.charOffset, 1);
  assert.equal(names(plainCell)[0], 'getHorizontalTableStep');
  assert.ok(names(plainCell).includes('getCellParagraphLengthByPath'), '칸 안 글자 이동');
  assert.equal(plainCell.position.charOffset, 2);
});

test('Shift 선택과 글상자 안 글은 조회하지 않고 기존 이동을 쓴다', () => {
  const { shift, textBox } = observed();
  assert.deepEqual(names(shift), ['navigateNextEditable']);
  assert.deepEqual(names(textBox), ['navigateNextEditable']);
});
