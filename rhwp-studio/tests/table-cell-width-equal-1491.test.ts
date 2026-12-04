import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const rootDir = dirname(dirname(fileURLToPath(import.meta.url)));

function source(path: string): string {
  return readFileSync(join(rootDir, path), 'utf8');
}

function commandBlock(commandId: string): string {
  const tableCmd = source('src/command/commands/table.ts');
  const start = tableCmd.indexOf(`id: '${commandId}'`);
  assert.notEqual(start, -1, `${commandId} command not found`);
  const end = tableCmd.indexOf('\n  {', start + 1);
  assert.notEqual(end, -1, `${commandId} command end not found`);
  return tableCmd.slice(start, end);
}

// 셀 너비/높이를 같게는 저장할 수 없는 행·열별 projection(localResize) 대신, 한컴처럼
// 블록 밖 셀을 제자리에 둔 채 격자를 다시 나누는 엔진 API(equalizeTableCellSizes)를 쓴다.
for (const [commandId, axis] of [['table:cell-width-equal', 'width'], ['table:cell-height-equal', 'height']]) {
  test(`${commandId}은 셀 블록에서 격자를 다시 나누는 엔진 경로를 쓴다`, () => {
    const block = commandBlock(commandId);
    assert.match(block, /canExecute: \(ctx\) => ctx\.inCellSelectionMode/);
    assert.match(block, new RegExp(`equalizeSelectedCellBlock\\('${axis}'\\)`));
    assert.doesNotMatch(block, /showToast|localResize|renderWidth|renderHeight|resizeTableCells/);
  });
}

test('셀 블록 균등화는 snapshot 으로 기록하고 cellMap 으로 캐럿을 옮긴다', () => {
  const src = source('src/engine/input-handler-cell-block.ts');
  const fn = src.slice(src.indexOf('export function equalizeSelectedCellBlock'), src.indexOf('export function moveCellBlockEdge'));
  assert.match(fn, /wasm\.equalizeTableCellSizes\(/);
  const regrid = src.slice(src.indexOf('function runRegrid'), src.indexOf('export function equalizeSelectedCellBlock'));
  assert.match(regrid, /kind: 'snapshot'/);
  assert.match(regrid, /result\.cellMap\[before\.cellIndex\]/);
  assert.match(regrid, /restoreCellSelection\(/);
});
