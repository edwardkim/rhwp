// 관계형: 셀 안 단 나누기·새 번호 명령이 셀 경로 API로 가는 배선을 대조한다. 실물 px 고정 검사가 아니다.
// 주석 갱신: 2026-12-10 KST (+0900). API·배선 계약이며 Native/fresh WASM 시각 수치는 비대상이다.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

// [#9747] 셀 안의 커서 위치에서 paragraphIndex 는 셀 문단 번호다. 단 나누기(Ctrl+Shift+Enter)가
// 이 값을 본문 `insertColumnBreak` 에 넘기면 셀이 아니라 같은 번호의 본문 문단이 나뉜다.
// 새 번호는 표 안에서 메뉴가 막혀 있었다. 한/글 2022는 두 동작 모두 그 셀 문단에 넣는다.
// 실제 저장값 대조는 Rust `tests/cases/issue_9747_cell_column_break_new_number.rs` 와 브라우저 왕복이 맡는다.

const rootDir = dirname(dirname(fileURLToPath(import.meta.url)));
const src = (rel: string): string => readFileSync(join(rootDir, rel), 'utf8');
const pageSrc = src('src/command/commands/page.ts');
const dialogSrc = src('src/ui/new-number-dialog.ts');

/** `id: '<id>'` 명령 정의부터 다음 명령 정의 전까지. */
function commandBlock(id: string): string {
  const start = pageSrc.indexOf(`id: '${id}'`);
  assert.notEqual(start, -1, `${id} 명령을 찾지 못함`);
  const next = pageSrc.indexOf('\n  {\n    id:', start);
  return next === -1 ? pageSrc.slice(start) : pageSrc.slice(start, next);
}

test('셀 안 단 나누기는 셀 경로 API 를 쓰고 본문 API 보다 먼저 갈린다', () => {
  const block = commandBlock('page:column-break');
  const cellBranch = block.indexOf('pos.parentParaIndex !== undefined');
  const byPath = block.indexOf('insertColumnBreakByPath(');
  const body = block.indexOf('insertColumnBreak(pos.sectionIndex');
  assert.ok(cellBranch >= 0, '셀 위치 분기');
  assert.ok(byPath > cellBranch, '셀 분기 안에서 insertColumnBreakByPath 호출');
  assert.ok(body > byPath, '본문 insertColumnBreak 는 셀 분기 뒤(본문 위치에서만)');
  assert.match(block, /cellPathForEdit\(pos\)/, '편집과 같은 셀 경로 규약');
  assert.match(block, /pos\.parentParaIndex!/, '경로 API 의 문단 인자는 표를 가진 본문 문단');
  assert.match(block, /cellParagraphPosition\(pos,\s*result\.cellParaIndex/, '커서는 나뉜 뒤 셀 문단으로');
  assert.equal((block.match(/operationType:\s*'columnBreak'/g) ?? []).length, 2, '두 갈래 모두 snapshot 라우팅');
});

test('새 번호는 표 안에서도 열리고 셀이면 경로를 넘긴다', () => {
  const block = commandBlock('page:new-page-num');
  assert.doesNotMatch(block, /!ctx\.inTable/, '표 안에서 막지 않는다');
  assert.match(block, /para:\s*inCell \? pos\.parentParaIndex! : pos\.paragraphIndex/, '셀이면 본문 문단 = 표를 가진 문단');
  assert.match(block, /cellPath:\s*inCell \? cellPathForEdit\(pos\) : undefined/, '셀이면 셀 경로');
});

test('새 번호 대화상자는 셀 경로가 있으면 insertNewNumberByPath 로 간다', () => {
  assert.match(dialogSrc, /cellPath\?\.length\s*\n?\s*\?\s*this\.wasm\.insertNewNumberByPath\(/, '셀 경로 분기');
  assert.match(dialogSrc, /:\s*this\.wasm\.insertNewNumber\(sec, para, offset, num\)/, '본문은 종전 API');
  assert.match(dialogSrc, /operationType:\s*'insertNewNumber'/, '같은 snapshot 라우팅');
});
