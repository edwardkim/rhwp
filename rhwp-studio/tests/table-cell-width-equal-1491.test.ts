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

for (const [commandId, axis] of [['table:cell-width-equal', 'width'], ['table:cell-height-equal', 'height']]) {
  test(`${commandId}은 저장 가능한 엔진 경로로 실행한다`, () => {
    const block = commandBlock(commandId);
    assert.match(block, /canExecute:\s*hasMultiCellSelection/);
    assert.ok(block.includes(`equalizeSelectedCellBlock(services, '${axis}')`));
    assert.doesNotMatch(block, /showToast|localResize|renderWidth|renderHeight|resizeTableCells/);
  });
}

test('균등화는 경로판, 셀 인덱스 이관, 무변경 undo 계약을 사용한다', () => {
  const tableCmd = source('src/command/commands/table.ts');
  const operation = tableCmd.slice(tableCmd.indexOf('function equalizeSelectedCellBlock'), tableCmd.indexOf('export const tableCommands'));
  assert.match(operation, /equalizeTableCellSizesByPath/);
  assert.match(operation, /equalizeTableCellSizes\(/);
  assert.match(operation, /if \(!result.changed\) return null/);
  assert.match(operation, /result.cellMap\[oldCell\]/);
  assert.doesNotMatch(operation, /localResize|renderWidth|renderHeight|resizeTableCells/);
});
