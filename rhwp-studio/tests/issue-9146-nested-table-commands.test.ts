// 관계형: 중첩 표(cellPath 깊이 2+)에서 Studio 표 명령·Undo 커맨드·커서 보정이
// 바깥 표 평면 API 대신 ByPath API로 라우팅되고, 미지원 명령은 바깥 표를 건드리지
// 않는지 검증한다. 실물 px 고정 검사가 아니다.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { createServer } from 'vite';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { clampedCellAfterDelete } from '../src/engine/table-cell-clamp.ts';
import type { CellPathEntry, DocumentPosition } from '../src/core/types.ts';
import type { CommandDef, CommandServices } from '../src/command/types.ts';
import type { WasmBridge } from '../src/core/wasm-bridge.ts';

const NESTED_PATH: CellPathEntry[] = [
  { controlIndex: 1, cellIndex: 2, cellParaIndex: 0 },
  { controlIndex: 0, cellIndex: 3, cellParaIndex: 0 },
];

function nestedPos(): DocumentPosition {
  return {
    sectionIndex: 0,
    paragraphIndex: 0,
    charOffset: 0,
    parentParaIndex: 4,
    controlIndex: 1,
    cellIndex: 2,
    cellParaIndex: 0,
    cellPath: NESTED_PATH.map((e) => ({ ...e })),
  };
}

function makeMockServices(options: {
  pos?: DocumentPosition;
  selectedRange?: { startRow: number; startCol: number; endRow: number; endCol: number } | null;
  excludedCell?: boolean;
  selectedTableRef?: { sec: number; ppi: number; ci: number; cellPath?: CellPathEntry[] } | null;
} = {}) {
  const calls: Array<{ method: string; args: unknown[] }> = [];
  const record = (method: string, ret: unknown) => (...args: unknown[]) => {
    calls.push({ method, args });
    return ret;
  };
  let lastCursorResult: DocumentPosition | undefined;
  const pos = options.pos ?? nestedPos();
  const wasm = {
    getCellInfo: record('getCellInfo', { row: 0, col: 0, rowSpan: 1, colSpan: 1 }),
    getCellInfoByPath: (sec: number, ppi: number, pathJson: string) => {
      const path: CellPathEntry[] = JSON.parse(pathJson);
      const index = path.at(-1)!.cellIndex;
      const cell = { row: Math.floor(index / 2), col: index % 2, rowSpan: 1, colSpan: 1 };
      return record('getCellInfoByPath', cell)(sec, ppi, pathJson);
    },
    getTableCellBboxes: record('getTableCellBboxes', []),
    getTableDimensionsByPath: record('getTableDimensionsByPath', { rowCount: 1, colCount: 2, cellCount: 2 }),
    getTableCellBboxesByPath: record('getTableCellBboxesByPath', [
      { row: 0, col: 0, rowSpan: 1, colSpan: 1, cellIdx: 0 },
      { row: 0, col: 1, rowSpan: 1, colSpan: 1, cellIdx: 1 },
    ]),
    insertTableRow: record('insertTableRow', { ok: true, rowCount: 3, colCount: 2 }),
    insertTableRowByPath: record('insertTableRowByPath', { ok: true, rowCount: 3, colCount: 2 }),
    insertTableColumn: record('insertTableColumn', { ok: true, rowCount: 2, colCount: 3 }),
    insertTableColumnByPath: record('insertTableColumnByPath', { ok: true, rowCount: 2, colCount: 3 }),
    deleteTableRow: record('deleteTableRow', { ok: true, rowCount: 1, colCount: 2 }),
    deleteTableRowByPath: record('deleteTableRowByPath', { ok: true, rowCount: 1, colCount: 2 }),
    deleteTableColumn: record('deleteTableColumn', { ok: true, rowCount: 2, colCount: 1 }),
    deleteTableColumnByPath: record('deleteTableColumnByPath', { ok: true, rowCount: 2, colCount: 1 }),
    mergeTableCells: record('mergeTableCells', { ok: true, cellCount: 3 }),
    mergeTableCellsByPath: record('mergeTableCellsByPath', { ok: true, cellCount: 3 }),
    deleteTableControl: record('deleteTableControl', { ok: true }),
    deleteCellTableControlByPath: record('deleteCellTableControlByPath', { ok: true }),
    mergeTableWithNext: record('mergeTableWithNext', { ok: true, rowCount: 4 }),
    mergeTableWithNextByPath: record('mergeTableWithNextByPath', { ok: true, rowCount: 4 }),
    splitTable: record('splitTable', { ok: true, frontRows: 1, backParaIdx: 6 }),
    splitTableByPath: record('splitTableByPath', { ok: true, frontRows: 1, backCellParaIdx: 2 }),
    getTableDimensions: record('getTableDimensions', { rowCount: 1, colCount: 2, cellCount: 2 }),
    getTableProperties: record('getTableProperties', { hasCaption: false }),
    setTableProperties: record('setTableProperties', { ok: true }),
    getCellParagraphLength: record('getCellParagraphLength', 4),
    getTextInCell: record('getTextInCell', '1234'),
    deleteTextInCell: record('deleteTextInCell', { ok: true }),
    insertTextInCell: record('insertTextInCell', { ok: true }),
  } as unknown as WasmBridge;

  const ih = {
    getCursorPosition: () => pos,
    getSelectedCellRange: () => options.selectedRange ?? null,
    getResolvedCellSelection: () => options.selectedRange
      ? { range: options.selectedRange, cellIndices: [0, 1] }
      : null,
    isInCellSelectionMode: () => Boolean(options.selectedRange),
    hasExcludedCellSelection: () => Boolean(options.excludedCell),
    getCellTableContext: () => ({
      sec: pos.sectionIndex,
      ppi: pos.parentParaIndex!,
      ci: pos.controlIndex!,
      cellPath: pos.cellPath,
    }),
    getSelectedTableRef: () => options.selectedTableRef ?? null,
    isInTableObjectSelection: () => Boolean(options.selectedTableRef),
    exitCellSelectionMode: () => {},
    exitTableObjectSelection: () => {},
    executeOperation: (op: { operation: (w: WasmBridge) => DocumentPosition }) => {
      lastCursorResult = op.operation(wasm);
    },
  };

  const services = {
    wasm,
    eventBus: { emit: () => {} },
    getInputHandler: () => ih,
  } as unknown as CommandServices;

  return { services, calls, getLastCursor: () => lastCursorResult };
}

test('clampedCellAfterDelete: 화면 조각 번호 대신 안쪽 셀 모델 번호를 선택한다', () => {
  const path: CellPathEntry[] = [
    { controlIndex: 1, cellIndex: 2, cellParaIndex: 0 },
    { controlIndex: 0, cellIndex: 5, cellParaIndex: 1 },
  ];
  let flatCalled = false;
  const lookedUp: CellPathEntry[][] = [];
  const wasm = {
    getTableCellBboxes: () => {
      flatCalled = true;
      return [];
    },
    getTableCellBboxesByPath: () => assert.fail('화면 조각 순서는 편집 주소가 아니다'),
    getTableDimensionsByPath: () => ({ cellCount: 2 }),
    getCellInfoByPath: (_sec: number, _ppi: number, pathJson: string) => {
      const cellPath: CellPathEntry[] = JSON.parse(pathJson);
      lookedUp.push(cellPath);
      return { row: 0, col: cellPath[1].cellIndex, rowSpan: 1, colSpan: 1 };
    },
  } as unknown as CommandServices['wasm'];

  const corrected = clampedCellAfterDelete(wasm, 0, 4, 1, 1, 1, 1, 2, path);
  assert.equal(flatCalled, false);
  assert.deepEqual(lookedUp, [
    [path[0], { ...path[1], cellIndex: 0, cellParaIndex: 0 }],
    [path[0], { ...path[1], cellIndex: 1, cellParaIndex: 0 }],
  ]);
  assert.deepEqual(corrected, {
    cellIndex: 2,
    cellParaIndex: 0,
    paragraphIndex: 0,
    cellPath: [
      { controlIndex: 1, cellIndex: 2, cellParaIndex: 0 },
      { controlIndex: 0, cellIndex: 1, cellParaIndex: 0 },
    ],
  });
});

await test('#9146 중첩 표 Studio 표 명령과 Undo 커맨드 경로판 라우팅', async (t) => {
  const studio = resolve(join(dirname(fileURLToPath(import.meta.url)), '..'));
  const src = join(studio, 'src');
  const core = resolve(join(studio, '../pkg'));
  const binding = join(core, 'rhwp.js');
  const vite = await createServer({
    configFile: false,
    root: studio,
    appType: 'custom',
    logLevel: 'error',
    optimizeDeps: { noDiscovery: true },
    resolve: { alias: { '@': src, '@wasm/rhwp.js': binding, '@wasm': core } },
    server: { middlewareMode: true },
  });
  try {
    const { tableCommands } = await vite.ssrLoadModule('/src/command/commands/table.ts') as {
      tableCommands: CommandDef[];
    };
    const { SetCellBorderFillCommand } = await vite.ssrLoadModule('/src/engine/command.ts');
    const { WasmBridge: WasmBridgeCtor } = await vite.ssrLoadModule('/src/core/wasm-bridge.ts');
    const { CommandHistory } = await vite.ssrLoadModule('/src/engine/history.ts');

    const findCmd = (id: string) => {
      const cmd = tableCommands.find((c) => c.id === id);
      assert.ok(cmd, `command ${id} not found`);
      return cmd;
    };

    await t.test('줄·칸 삽입/삭제 명령은 중첩 표에서 평면 호출 대신 ByPath를 부른다', () => {
      const cases: Array<[string, string, string]> = [
        ['table:insert-row-above', 'insertTableRowByPath', 'insertTableRow'],
        ['table:insert-row-below', 'insertTableRowByPath', 'insertTableRow'],
        ['table:insert-col-left', 'insertTableColumnByPath', 'insertTableColumn'],
        ['table:insert-col-right', 'insertTableColumnByPath', 'insertTableColumn'],
        ['table:delete-row', 'deleteTableRowByPath', 'deleteTableRow'],
        ['table:delete-col', 'deleteTableColumnByPath', 'deleteTableColumn'],
      ];

      for (const [cmdId, expectedByPath, forbiddenFlat] of cases) {
        const { services, calls } = makeMockServices();
        findCmd(cmdId).execute(services);
        const methods = calls.map((c) => c.method);
        assert.ok(methods.includes('getCellInfoByPath'), `${cmdId}: getCellInfoByPath 사용 필요`);
        assert.ok(!methods.includes('getCellInfo'), `${cmdId}: 평면 getCellInfo 금지`);
        assert.ok(methods.includes(expectedByPath), `${cmdId}: ${expectedByPath} 호출 필요`);
        assert.ok(!methods.includes(forbiddenFlat), `${cmdId}: 평면 ${forbiddenFlat} 호출 금지`);
      }
    });

    await t.test('셀 합치기는 같은 안쪽 표를 고치고 합쳐진 칸으로 캐럿을 옮긴다', () => {
      const selectedRange = { startRow: 0, startCol: 0, endRow: 0, endCol: 1 };
      const { services, calls, getLastCursor } = makeMockServices({ selectedRange });
      findCmd('table:cell-merge').execute(services);
      const methods = calls.map((c) => c.method);
      assert.ok(methods.includes('mergeTableCellsByPath'));
      assert.ok(!methods.includes('mergeTableCells'));
      assert.ok(!methods.includes('getCellInfo'));
      assert.deepEqual(getLastCursor()?.cellPath, [NESTED_PATH[0], { ...NESTED_PATH[1], cellIndex: 0 }]);
      assert.equal(getLastCursor()?.cellIndex, NESTED_PATH[0].cellIndex);
      assert.equal(getLastCursor()?.charOffset, 0);

      const excluded = makeMockServices({ selectedRange, excludedCell: true });
      findCmd('table:cell-merge').execute(excluded.services);
      assert.deepEqual(excluded.calls, []);
    });

    await t.test('표 지우기(table:delete)는 중첩 표에서 deleteCellTableControlByPath를 부르고 부모 셀로 복귀한다', () => {
      const { services, calls, getLastCursor } = makeMockServices({
        selectedTableRef: { sec: 0, ppi: 4, ci: 1, cellPath: NESTED_PATH },
      });
      findCmd('table:delete').execute(services);
      const delCall = calls.find((c) => c.method === 'deleteCellTableControlByPath');
      assert.ok(delCall, 'deleteCellTableControlByPath 호출 필요');
      assert.deepEqual(delCall!.args, [0, 4, [NESTED_PATH[0]], 0]);
      assert.ok(!calls.some((c) => c.method === 'deleteTableControl'));
      assert.deepEqual(getLastCursor(), {
        sectionIndex: 0,
        paragraphIndex: 0,
        charOffset: 0,
        parentParaIndex: 4,
        controlIndex: 1,
        cellIndex: 2,
        cellParaIndex: 0,
        cellPath: [NESTED_PATH[0]],
      });
    });

    await t.test('세 겹 표 삭제는 바깥 셀 번호와 부모 문단 번호를 각각 유지한다', () => {
      const parent = { ...NESTED_PATH[1], cellParaIndex: 5 };
      const cellPath = [NESTED_PATH[0], parent, { controlIndex: 2, cellIndex: 0, cellParaIndex: 0 }];
      const { services, calls, getLastCursor } = makeMockServices({
        pos: { ...nestedPos(), cellPath },
        selectedTableRef: { sec: 0, ppi: 4, ci: 1, cellPath },
      });
      findCmd('table:delete').execute(services);
      assert.deepEqual(calls.find(call => call.method === 'deleteCellTableControlByPath')?.args,
        [0, 4, [NESTED_PATH[0], parent], 2]);
      assert.equal(getLastCursor()?.paragraphIndex, 5);
      assert.equal(getLastCursor()?.cellIndex, NESTED_PATH[0].cellIndex);
      assert.equal(getLastCursor()?.cellParaIndex, NESTED_PATH[0].cellParaIndex);
      assert.deepEqual(getLastCursor()?.cellPath, [NESTED_PATH[0], parent]);
    });

    await t.test('표 나누기는 중첩 표에서 splitTableByPath를 부르고 캐럿을 같은 바깥 칸의 뒤 표로 옮긴다', () => {
      // NESTED_PATH 마지막 칸 3 = 안쪽 2칸 표의 1번 줄 1번 칸(모의 getCellInfoByPath).
      const { services, calls, getLastCursor } = makeMockServices();
      findCmd('table:split').execute(services);
      const split = calls.find((c) => c.method === 'splitTableByPath');
      assert.ok(split, 'splitTableByPath 호출 필요');
      assert.deepEqual(split!.args, [0, 4, NESTED_PATH, 1]);
      for (const flat of ['splitTable', 'getCellInfo', 'getTableDimensions']) {
        assert.ok(!calls.some((c) => c.method === flat), `평면 ${flat} 호출 금지`);
      }
      assert.deepEqual(getLastCursor()?.cellPath, [
        { ...NESTED_PATH[0], cellParaIndex: 2 },
        { controlIndex: 0, cellIndex: 1, cellParaIndex: 0 },
      ]);
      assert.equal(getLastCursor()?.parentParaIndex, 4);
      assert.equal(getLastCursor()?.controlIndex, 1);
      assert.equal(getLastCursor()?.cellIndex, NESTED_PATH[0].cellIndex);
      assert.equal(getLastCursor()?.cellParaIndex, 2);

      // 첫 줄에서는 snapshot 을 뜨기 전에 막는다.
      const firstRow = makeMockServices({
        pos: { ...nestedPos(), cellPath: [NESTED_PATH[0], { ...NESTED_PATH[1], cellIndex: 1 }] },
      });
      findCmd('table:split').execute(firstRow.services);
      assert.ok(!firstRow.calls.some((c) => c.method === 'splitTableByPath' || c.method === 'splitTable'));
    });

    await t.test('표 붙이기는 중첩 표(셀 커서·선택 표)에서 mergeTableWithNextByPath를 부른다', () => {
      const cursor = makeMockServices();
      findCmd('table:attach').execute(cursor.services);
      assert.deepEqual(cursor.calls.find((c) => c.method === 'mergeTableWithNextByPath')?.args, [0, 4, NESTED_PATH]);
      assert.ok(!cursor.calls.some((c) => c.method === 'mergeTableWithNext'));

      const selected = makeMockServices({
        selectedTableRef: { sec: 0, ppi: 4, ci: 1, cellPath: NESTED_PATH },
      });
      findCmd('table:attach').execute(selected.services);
      assert.deepEqual(selected.calls.find((c) => c.method === 'mergeTableWithNextByPath')?.args, [0, 4, NESTED_PATH]);
      assert.ok(!selected.calls.some((c) => c.method === 'mergeTableWithNext'));
    });

    await t.test('미지원 명령(캡션·숫자 서식)은 중첩 표에서 바깥 표를 건드리지 않는다', () => {
      for (const id of ['table:caption-toggle']) {
        const { services, calls } = makeMockServices({
          selectedTableRef: { sec: 0, ppi: 4, ci: 1, cellPath: NESTED_PATH },
        });
        findCmd(id).execute(services);
        assert.equal(calls.length, 0, `${id} (선택 표): 중첩 표에서 아무 호출도 하지 않아야 함`);
      }

      for (const id of ['table:caption-toggle', 'table:thousand-sep', 'table:decimal-add', 'table:decimal-remove']) {
        const { services, calls } = makeMockServices();
        findCmd(id).execute(services);
        assert.equal(calls.length, 0, `${id} (셀 커서): 중첩 표에서 아무 호출도 하지 않아야 함`);
      }
    });

    await t.test('SetCellBorderFillCommand: 중첩 표는 execute·undo 모두 ByPath 경로로 동작한다', () => {
      const calls: string[] = [];
      const wasm = {
        hasCellBorderFillInverse: (nested?: boolean) => {
          calls.push(`probe:${Boolean(nested)}`);
          return true;
        },
        captureSectionRaw: () => 42,
        discardSectionRaw: () => {},
        restoreSectionRaw: (id: number) => calls.push(`restoreRaw:${id}`),
        removeBorderFillTails: () => calls.push('removeTails'),
        runInBatch: (fn: () => void) => fn(),
        setCellProperties: () => { throw new Error('flat setCellProperties must not be called'); },
        setCellPropertiesByPath: () => {
          calls.push('setCellPropertiesByPath');
          return {
            ok: true,
            changes: [{ cellIdx: 3, beforeId: 1, afterId: 2 }],
            zones: [],
            borderFillLenBefore: 5,
            docInfoDirtyBefore: false,
          };
        },
        applyCellBorderFillIds: () => { throw new Error('flat applyCellBorderFillIds must not be called'); },
        applyCellBorderFillIdsByPath: () => {
          calls.push('applyCellBorderFillIdsByPath');
          return { ok: true };
        },
      } as unknown as WasmBridge;

      const cmd = new SetCellBorderFillCommand(
        0, 4, 1,
        { kind: 'cells', cellIdxes: [3] },
        { fillType: 'solid', fillColor: '#ff0000' },
        nestedPos(),
        NESTED_PATH,
      );
      cmd.execute(wasm);
      cmd.undo(wasm);
      assert.deepEqual(calls, [
        'probe:true',
        'setCellPropertiesByPath',
        'applyCellBorderFillIdsByPath',
        'removeTails',
        'restoreRaw:42',
      ]);
    });

    await t.test('실제 WASM: 중첩 표 줄·칸 삽입, 셀 테두리/배경 Undo·Redo, HWP/HWPX 2회 저장, 중첩 표 삭제', async () => {
      const { default: init, HwpDocument } = await import(pathToFileURL(binding).href);
      await init({ module_or_path: readFileSync(join(core, 'rhwp_bg.wasm')) });

      const doc = HwpDocument.createEmpty();
      try {
        doc.createBlankDocument();
        const html =
          '<table><tr><td><p>outer-0</p>'
          + '<table><tr><td><p>inner-00</p></td><td><p>inner-01</p></td></tr>'
          + '<tr><td><p>inner-10</p></td><td><p>inner-11</p></td></tr></table>'
          + '</td></tr></table>';
        doc.pasteHtml(0, 0, 0, html);

        const match = JSON.parse(doc.searchAllText('inner-00', false, true))[0];
        assert.ok(match && Array.isArray(match.cellPath) && match.cellPath.length === 2);
        const sec: number = match.sec;
        const ppi: number = match.para;
        const path: CellPathEntry[] = match.cellPath;
        const outerCi = path[0].controlIndex;
        const outerCellIdx = path[0].cellIndex;
        const innerCellIdx = path[1].cellIndex;

        const wasm = Object.create(WasmBridgeCtor.prototype) as WasmBridge & { doc: any };
        wasm.doc = doc;
        const history = new CommandHistory();

        let currentPos: DocumentPosition = {
          sectionIndex: sec,
          paragraphIndex: path[0].cellParaIndex,
          charOffset: 0,
          parentParaIndex: ppi,
          controlIndex: outerCi,
          cellIndex: outerCellIdx,
          cellParaIndex: path[0].cellParaIndex,
          cellPath: path.map((e) => ({ ...e })),
        };
        const services = {
          wasm,
          eventBus: { emit: () => {} },
          getInputHandler: () => ({
            getCursorPosition: () => currentPos,
            getSelectedCellRange: () => null,
            getResolvedCellSelection: () => null,
            getCellTableContext: () => ({
              sec,
              ppi,
              ci: outerCi,
              cellPath: currentPos.cellPath,
            }),
            getSelectedTableRef: () => null,
            isInTableObjectSelection: () => false,
            exitCellSelectionMode: () => {},
            exitTableObjectSelection: () => {},
            executeOperation: (op: any) => {
              if (op?.kind === 'command') {
                history.execute(op.command, wasm);
              } else if (typeof op?.operation === 'function') {
                const nextPos = op.operation(wasm);
                if (nextPos) currentPos = nextPos;
              }
            },
          }),
        } as unknown as CommandServices;

        const tableGrid = (bboxes: Array<{ row: number; col: number; rowSpan: number; colSpan: number }>) => ({
          rows: bboxes.reduce((m, b) => Math.max(m, b.row + b.rowSpan), 0),
          cols: bboxes.reduce((m, b) => Math.max(m, b.col + b.colSpan), 0),
          cells: bboxes.length,
        });

        const outerBefore = tableGrid(wasm.getTableCellBboxes(sec, ppi, outerCi));
        const innerBefore = tableGrid(wasm.getTableCellBboxesByPath(sec, ppi, JSON.stringify(path)));
        assert.deepEqual(outerBefore, { rows: 1, cols: 1, cells: 1 });
        assert.deepEqual(innerBefore, { rows: 2, cols: 2, cells: 4 });

        // 1. 중첩 표 줄·칸 삽입은 안쪽 표만 3x3으로 키우고 바깥 표(1x1)는 유지한다.
        findCmd('table:insert-row-below').execute(services);
        findCmd('table:insert-col-right').execute(services);
        assert.deepEqual(tableGrid(wasm.getTableCellBboxes(sec, ppi, outerCi)), { rows: 1, cols: 1, cells: 1 });
        assert.deepEqual(tableGrid(wasm.getTableCellBboxesByPath(sec, ppi, JSON.stringify(path))), { rows: 3, cols: 3, cells: 9 });

        // 1b. 중첩 표 속성 변경은 안쪽 표 cellSpacing만 바꾸고 바깥 표는 유지한다.
        const outerPropsBefore = wasm.getTableProperties(sec, ppi, outerCi);
        wasm.setTablePropertiesByPath(sec, ppi, path, { cellSpacing: 200 });
        assert.equal(wasm.getTablePropertiesByPath(sec, ppi, path).cellSpacing, 200);
        assert.equal(wasm.getTableProperties(sec, ppi, outerCi).cellSpacing, outerPropsBefore.cellSpacing);

        // 2. SetCellBorderFillCommand: 안쪽 셀 배경색 적용 → Undo 원복 → Redo 재적용, 바깥 셀 불변
        const outerCellBefore = wasm.getCellOwnProperties(sec, ppi, outerCi, outerCellIdx);
        const innerCellBefore = wasm.getCellOwnPropertiesByPath(sec, ppi, path, innerCellIdx);
        const borderCmd = new SetCellBorderFillCommand(
          sec, ppi, outerCi,
          { kind: 'cells', cellIdxes: [innerCellIdx] },
          { fillType: 'solid', fillColor: '#DDEEFF' },
          currentPos,
          path,
        );
        history.execute(borderCmd, wasm);
        assert.equal(
          wasm.getCellOwnPropertiesByPath(sec, ppi, path, innerCellIdx).fillColor?.toUpperCase(),
          '#DDEEFF',
        );
        assert.equal(
          wasm.getCellOwnProperties(sec, ppi, outerCi, outerCellIdx).fillColor,
          outerCellBefore.fillColor,
        );
        history.undo(wasm);
        assert.equal(
          wasm.getCellOwnPropertiesByPath(sec, ppi, path, innerCellIdx).fillColor,
          innerCellBefore.fillColor,
        );
        history.redo(wasm);
        assert.equal(
          wasm.getCellOwnPropertiesByPath(sec, ppi, path, innerCellIdx).fillColor?.toUpperCase(),
          '#DDEEFF',
        );

        // 3. HWP / HWPX 2회 왕복 저장 뒤에도 중첩 표 3x3·배경색·셀 간격과 바깥 표 1x1이 보존된다.
        for (const exportName of ['exportHwp', 'exportHwpx'] as const) {
          const bytes1 = doc[exportName]();
          const doc1 = new HwpDocument(bytes1);
          try {
            const bytes2 = doc1[exportName]();
            const doc2 = new HwpDocument(bytes2);
            try {
              const m2 = JSON.parse(doc2.searchAllText('inner-00', false, true))[0];
              assert.ok(m2 && m2.cellPath.length === 2, `${exportName}: 2회 왕복 후 중첩 셀 발견`);
              const w2 = Object.create(WasmBridgeCtor.prototype) as WasmBridge & { doc: any };
              w2.doc = doc2;
              assert.deepEqual(
                tableGrid(w2.getTableCellBboxes(m2.sec, m2.para, m2.cellPath[0].controlIndex)),
                { rows: 1, cols: 1, cells: 1 },
              );
              assert.deepEqual(
                tableGrid(w2.getTableCellBboxesByPath(m2.sec, m2.para, JSON.stringify(m2.cellPath))),
                { rows: 3, cols: 3, cells: 9 },
              );
              assert.equal(w2.getTablePropertiesByPath(m2.sec, m2.para, m2.cellPath).cellSpacing, 200);
              assert.equal(
                w2.getCellOwnPropertiesByPath(m2.sec, m2.para, m2.cellPath, m2.cellPath[1].cellIndex).fillColor?.toUpperCase(),
                '#DDEEFF',
              );
            } finally {
              doc2.free();
            }
          } finally {
            doc1.free();
          }
        }

        // 4. table:delete는 안쪽 중첩 표만 지우고 바깥 표를 보존하며 부모 셀로 복귀한다.
        findCmd('table:delete').execute(services);
        assert.deepEqual(tableGrid(wasm.getTableCellBboxes(sec, ppi, outerCi)), { rows: 1, cols: 1, cells: 1 });
        assert.equal(JSON.parse(doc.searchAllText('inner-00', false, true)).length, 0);
        assert.equal(JSON.parse(doc.searchAllText('outer-0', false, true)).length, 1);
        assert.equal(currentPos.cellPath?.length, 1);
        assert.equal(currentPos.cellIndex, outerCellIdx);

        history.clear(wasm);
      } finally {
        doc.free();
      }
    });
  } finally {
    await vite.close();
  }
});
