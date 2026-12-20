// 관계형: 표 안의 표 칸(cellPath 깊이 2 이상)의 Home/End·조합 오버레이·스타일이 경로판 엔진 API
// (`getLineInfoInCellByPath`·`getCursorRectOnLineByPath`·`getCellStyleAtByPath`·`applyCellStyleByPath`)를
// 쓰고, 깊이 1 칸은 기존 평면 API 를 그대로 쓰는지 검사한다(#9748).
// 주석 갱신: 2026-12-11 KST (+09:00). 새 파일.
// UI 라우팅 계약 검사이며 문서 배치나 px 좌표를 측정하지 않는다. 줄 경계 기대값(End·End·Home →
// 6·6·0)은 한/글 2022 의 같은 동작 값이며, 엔진 쪽 대조는
// `tests/cases/issue_9748_nested_cell_line_style_by_path.rs` 에 있다.
import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { codeOnly, functionBodyFrom } from './support/source-guard.ts';

const studioRoot = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const workDir = mkdtempSync(path.join(tmpdir(), 'rhwp-nested-line-'));
const driverPath = path.join(workDir, 'driver.mjs');

// 실제 CursorState 로 Home/End 를 누르고, 모의 wasm 이 받은 호출을 적는다.
// 모의 문단의 줄 처음 자리는 한/글 2022 견본 안쪽 B2 문단 0 의 값(0, 6, 13, …)이다.
writeFileSync(driverPath, `
import { registerHooks } from 'node:module';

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

const STARTS = [0, 6, 13, 19, 25, 32];
const LEN = 38;
function lineInfo(offset) {
  let line = 0;
  for (let i = 1; i < STARTS.length; i++) if (offset >= STARTS[i]) line = i;
  return {
    lineIndex: line,
    lineCount: STARTS.length,
    charStart: STARTS[line],
    charEnd: line + 1 < STARTS.length ? STARTS[line + 1] : LEN,
  };
}

function run(cellPath) {
  const calls = [];
  const rect = { pageIndex: 0, x: 10, y: 20, height: 12 };
  const wasm = {
    getLineInfo(...a) { calls.push(['getLineInfo', ...a]); return lineInfo(a[2]); },
    getLineInfoInCell(...a) { calls.push(['getLineInfoInCell', ...a]); return lineInfo(a[5]); },
    getLineInfoInCellByPath(...a) { calls.push(['getLineInfoInCellByPath', ...a]); return lineInfo(a[3]); },
    getCursorRectOnLine(...a) { calls.push(['getCursorRectOnLine', ...a]); return { ...rect }; },
    getCursorRectOnLineByPath(...a) { calls.push(['getCursorRectOnLineByPath', ...a]); return { ...rect }; },
    getCursorRect() { return { ...rect }; },
    getCursorRectInCell() { return { ...rect }; },
    getCursorRectByPath() { return { ...rect }; },
    getCursorRectByPathNear() { return { ...rect }; },
    getCellTextDirection() { return 0; },
  };
  const cursor = new CursorState(wasm);
  const first = cellPath[0];
  cursor.moveTo({
    sectionIndex: 0, paragraphIndex: 1, charOffset: 2,
    parentParaIndex: 1, controlIndex: first.controlIndex, cellIndex: first.cellIndex,
    cellParaIndex: first.cellParaIndex, cellPath,
  });
  const offsets = [];
  cursor.moveToLineEnd(); offsets.push(cursor.getPosition().charOffset);
  cursor.moveToLineEnd(); offsets.push(cursor.getPosition().charOffset);
  cursor.moveToLineStart(); offsets.push(cursor.getPosition().charOffset);
  return { offsets, calls };
}

const nested = [
  { controlIndex: 0, cellIndex: 0, cellParaIndex: 1 },
  { controlIndex: 0, cellIndex: 4, cellParaIndex: 0 },
];
const flat = [{ controlIndex: 0, cellIndex: 1, cellParaIndex: 0 }];
process.stdout.write('###' + JSON.stringify({ nested: run(nested), flat: run(flat), nestedPath: JSON.stringify(nested) }) + '###');
`);

const driver = spawnSync(
  process.execPath,
  ['--experimental-transform-types', '--no-warnings', driverPath],
  { cwd: studioRoot, encoding: 'utf8' },
);
rmSync(workDir, { recursive: true, force: true });

function observed(): {
  nested: { offsets: number[]; calls: unknown[][] };
  flat: { offsets: number[]; calls: unknown[][] };
  nestedPath: string;
} {
  assert.equal(driver.status, 0, `Home/End 행위 드라이버 실행 실패:\n${driver.stdout}\n${driver.stderr}`);
  const captured = /###([\s\S]*)###/.exec(driver.stdout);
  assert.ok(captured, driver.stdout);
  return JSON.parse(captured[1]);
}

test('표 안의 표 칸 End·End·Home 은 경로판 줄 정보·줄 캐럿을 쓴다(한/글: 6·6·0)', () => {
  const { nested, nestedPath } = observed();
  assert.deepEqual(nested.offsets, [6, 6, 0]);
  const names = new Set(nested.calls.map((c) => c[0]));
  assert.ok(!names.has('getLineInfoInCell'), '평면 줄 정보는 바깥 칸 문단을 읽는다');
  assert.ok(!names.has('getCursorRectOnLine'), '평면 줄 캐럿은 바깥 칸 문단을 지목한다');
  const info = nested.calls.filter((c) => c[0] === 'getLineInfoInCellByPath');
  assert.ok(info.length > 0);
  for (const c of info) assert.equal(c[3], nestedPath, '전체 셀 경로를 넘긴다');
  const rects = nested.calls.filter((c) => c[0] === 'getCursorRectOnLineByPath');
  // End 두 번은 줄 0 끝, Home 은 줄 0 처음.
  assert.deepEqual(rects.map((c) => [c[3], c[4], c[5]]), [
    [nestedPath, 0, true],
    [nestedPath, 0, true],
    [nestedPath, 0, false],
  ]);
});

test('깊이 1 칸 Home/End 는 평면 API 를 그대로 쓴다', () => {
  const { flat } = observed();
  assert.deepEqual(flat.offsets, [6, 6, 0]);
  const names = new Set(flat.calls.map((c) => c[0]));
  assert.ok(names.has('getLineInfoInCell'));
  assert.ok(names.has('getCursorRectOnLine'));
  assert.ok(!names.has('getLineInfoInCellByPath'));
  assert.ok(!names.has('getCursorRectOnLineByPath'));
});

const handler = codeOnly(readFileSync(path.join(studioRoot, 'src/engine/input-handler.ts'), 'utf8'));
const flatten = (src: string) => src.replace(/\s+/g, ' ');

test('스타일 적용은 중첩 셀 문단을 applyCellStyleByPath 로 같은 스냅숏 안에서 적용한다', () => {
  const body = flatten(functionBodyFrom(handler, 'applyStyle(styleId: number)'));
  assert.doesNotMatch(body, /target\.kind === 'cellPath'\s*\)\s*\)\s*return/, '중첩 셀에서 조용히 멈추지 않는다');
  assert.match(
    body,
    /target\.kind === 'cellPath'\) \{ wasm\.applyCellStyleByPath\(target\.sec, target\.parentPara, JSON\.stringify\(target\.path\), styleId\);/,
  );
  assert.match(body, /executeOperation\(\{ kind: 'snapshot', operationType: 'applyStyle', operation \}\)/);
});

test('현재 스타일 읽기(드롭다운·개요 수준·스타일 대화상자)는 중첩 셀에서 경로판을 쓴다', () => {
  for (const from of ['private emitCursorFormatState(', 'changeOutlineLevel(delta: number)', 'getCurrentStyleId()']) {
    const body = flatten(functionBodyFrom(handler, from));
    assert.match(body, /cellPath\?\.length \?\? 0\) > 1 \? this\.wasm\.getCellStyleAtByPath\(/, from);
    assert.match(body, /this\.wasm\.getCellStyleAt\(/, `${from}: 깊이 1 은 평면 그대로`);
  }
});

test('wasm 브리지는 네 경로판을 노출하고 스타일 적용은 변이로 등록된다', () => {
  const bridge = codeOnly(readFileSync(path.join(studioRoot, 'src/core/wasm-bridge.ts'), 'utf8'));
  for (const name of ['getLineInfoInCellByPath', 'getCursorRectOnLineByPath', 'getCellStyleAtByPath', 'applyCellStyleByPath']) {
    assert.match(bridge, new RegExp(`\\b${name}\\(sec: number, parentPara: number, pathJson: string|\\b${name}\\(\\s*sec: number,\\s*parentPara: number,\\s*pathJson: string`), name);
  }
  const registry = readFileSync(path.join(studioRoot, 'src/core/mutation-method-registry.ts'), 'utf8');
  assert.match(registry, /'applyCellStyleByPath'/);
});
