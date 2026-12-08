import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(fileURLToPath(new URL('..', import.meta.url)));

const JS_NAME = /^\s*#\[wasm_bindgen\(js_name\s*=\s*([A-Za-z0-9_]+)\)\]/;

/**
 * `js_name` export 이름을, 기본 feature 로 나오는 것과 feature 뒤에 있는 것으로 가른다.
 *
 * [#4580] `pkg/rhwp.d.ts` 는 기본 feature 로 만든 산출물이므로 feature 뒤의 export 는 애초에
 * 거기 없다. 그것까지 요구하면 이 게이트가 거짓으로 빨개진다 — 실제로 `subsecond-dev` 의 두
 * export 가 `#[cfg_attr(feature = …, wasm_bindgen(…))]` 라는 항상 참인 형태였다가 평범한
 * `#[wasm_bindgen]` 으로 바뀌자 이 정규식에 걸려 그렇게 됐다. 종전에는 그 형태가 우연히
 * 정규식을 비켜 가고 있었을 뿐이다.
 */
function partitionExportNames(source) {
  const lines = source.split('\n');
  const always = new Set();
  const featureGated = new Set();

  lines.forEach((line, index) => {
    const match = JS_NAME.exec(line);
    if (!match) return;
    // 바로 위에 붙어 있는 특성 줄들만 본다. `#[cfg(… feature = "x" …)]` 가 있으면 이 export 는
    // 그 feature 로 빌드했을 때만 존재한다.
    let gated = false;
    for (let above = index - 1; above >= 0; above -= 1) {
      const text = lines[above].trim();
      if (!text.startsWith('#[')) break;
      if (text.includes('feature = ')) gated = true;
    }
    (gated ? featureGated : always).add(match[1]);
  });

  return { always, featureGated };
}

test('generated WASM declarations contain every explicit js_name export', () => {
  const source = readFileSync(path.join(ROOT, 'src/wasm_api.rs'), 'utf8');
  const declarations = readFileSync(path.join(ROOT, 'pkg/rhwp.d.ts'), 'utf8');
  const { always, featureGated } = partitionExportNames(source);

  // 정규식이 아무것도 못 잡으면 아래 단언이 공짜로 통과한다.
  assert.ok(always.size > 0, 'src/wasm_api.rs 에서 js_name export 를 한 건도 읽지 못했다');

  const missing = [...always]
    .filter((name) => !new RegExp(`\\b${name}\\b`).test(declarations))
    .sort();

  assert.deepEqual(
    missing,
    [],
    `pkg/rhwp.d.ts is stale; rebuild WASM before frontend gates: ${missing.join(', ')}`,
  );

  const leaked = [...featureGated]
    .filter((name) => new RegExp(`\\b${name}\\b`).test(declarations))
    .sort();

  assert.deepEqual(
    leaked,
    [],
    `feature 뒤에 있어야 할 export 가 기본 빌드 산출물에 나왔다 — pkg 를 feature 를 켜고 만들었는가: ${leaked.join(', ')}`,
  );
});

// Reopen both formats to exercise the public JS bindings with real saved cell addresses.
for (const format of ['Hwp', 'Hwpx']) {
  test(`cell edit bindings reject missing and invalid addresses after ${format} reopen`, async () => {
    const { HwpDocument, initSync } = await import('../pkg/rhwp.js');
    if (initSync) initSync({ module: readFileSync(path.join(ROOT, 'pkg/rhwp_bg.wasm')) });
    const exportName = `export${format}`;
    const seed = HwpDocument.createEmpty();
    let source;
    let table;
    try {
      seed.createBlankDocument();
      const { paraIdx, controlIdx } = JSON.parse(seed.createTable(0, 0, 0, 2, 3));
      table = { sectionIdx: 0, parentParaIdx: paraIdx, controlIdx };
      for (const [cell, text] of ['first', 'second😀', 'third', 'fourth', 'fifth', 'last'].entries()) {
        seed.insertTextInCell(0, paraIdx, controlIdx, cell, 0, 0, text);
      }
      seed.insertClickHereFieldInCell(0, paraIdx, controlIdx, 0, 0, 0, false, 'guide', '', 'first-field', true);
      source = seed[exportName]();
    } finally {
      seed.free();
    }

    const doc = new HwpDocument(source);
    try {
      const baseline = doc[exportName]();
      const cell = { ...table, cellIdx: 1, cellParaIdx: 0 };
      const read = { ...cell, charOffset: 0, count: 20 };
      const range = {
        ...table, cellIdx: 1, startCellParaIdx: 0, startCharOffset: 0, endCellParaIdx: 0, endCharOffset: 6,
      };
      const grid = { ...table, startRow: 1, startCol: 1, endRow: 1, endCol: 2 };
      const split = { ...table, row: 1, col: 2, nRows: 1, mCols: 2 };
      const style = {
        secIdx: 0, parentParaIdx: table.parentParaIdx, controlIdx: table.controlIdx, cellIdx: 1,
        cellParaIdx: 0, startOffset: 0, endOffset: 1,
      };
      const position = { ...cell, charOffset: 0 };
      const path = JSON.stringify([{ controlIndex: table.controlIdx, cellIndex: 1, cellParaIndex: 0 }]);
      const { controlIdx: _control, cellIdx: _cell, ...pathRange } = range;

      const assertBadOptions = (operation, options, fields) => {
        for (const key of fields) {
          const missing = { ...options };
          delete missing[key];
          const payloads = [missing, ...[null, -1, 1.25, '0', 2 ** 32].map(value => ({ ...options, [key]: value }))];
          for (const payload of payloads) {
            assert.throws(() => doc[operation](JSON.stringify(payload)), error => String(error).toLowerCase().includes(key.toLowerCase()),
              `${operation}: ${key}=${String(payload[key])}`);
          }
        }
      };

      assertBadOptions('getTextInCellEx', read, [...Object.keys(cell), 'count']);
      assertBadOptions('deleteTextInCellEx', read, ['cellIdx', 'count']);
      assertBadOptions('insertTextInCellEx', { ...position, text: 'new' }, ['cellIdx', 'cellParaIdx']);
      assertBadOptions('pasteHtmlInCellEx', { ...position, html: '<b>new</b>' }, ['cellIdx', 'cellParaIdx']);
      for (const operation of ['getSelectionRectsInCellEx', 'deleteRangeInCellEx', 'copySelectionInCellEx',
        'exportSelectionInCellHtmlEx']) {
        assertBadOptions(operation, range, ['cellIdx', 'startCharOffset']);
      }
      assertBadOptions('getSelectionRectsInCellByPathEx', { ...pathRange, path }, ['sectionIdx', 'parentParaIdx']);
      assertBadOptions('applyCharFormatInCellEx', { ...style, props: { bold: true } }, ['secIdx', 'cellIdx']);
      assertBadOptions('setCharShapeIdInCellEx', { ...style, charShapeId: 0 }, ['cellIdx', 'charShapeId']);
      assertBadOptions('mergeTableCellsEx', grid, Object.keys(grid));
      assertBadOptions('splitTableCellIntoEx', split, Object.keys(split));
      assertBadOptions('splitTableCellsInRangeEx', { ...grid, nRows: 1, mCols: 2 }, Object.keys(grid));
      assertBadOptions('insertClickHereFieldInCellEx', { ...position, name: 'new-field' }, ['cellIdx', 'cellParaIdx']);
      const fieldByPath = { sectionIdx: 0, parentParaIdx: table.parentParaIdx, path, name: 'new-field' };
      assertBadOptions('insertClickHereFieldByPathEx', fieldByPath, ['sectionIdx', 'parentParaIdx', 'path']);

      const missingCell = JSON.stringify({ ...position, cellIdx: undefined });
      assert.deepEqual(JSON.parse(doc.getFieldInfoAtInCellEx(missingCell)), { inField: false });
      assert.equal(doc.setActiveFieldInCellEx(missingCell), false);
      assert.equal(JSON.parse(doc.removeFieldAtInCellEx(missingCell)).ok, false);
      assert.throws(() => doc.insertTextInCellEx(JSON.stringify({ ...position, charOffset: null, text: 'new' })));
      assert.throws(() => doc.mergeTableCellsEx(JSON.stringify({ ...grid, startRow: 2 ** 16 })));
      assert.throws(() => doc.splitTableCellIntoEx(JSON.stringify({ ...split, mCols: 2 ** 16 + 2 })));
      assert.throws(() => doc.splitTableCellInto(0, table.parentParaIdx, table.controlIdx, 1, 2, 1, 2 ** 16 + 2, false, false));
      assert.throws(() => doc.applyCharFormatInCellEx(JSON.stringify({ ...style, props: [] })));
      assert.throws(() => doc.getTextInCellEx(JSON.stringify({ ...read, cellIdx: undefined, nested: { cellIdx: 1 } })));
      assert.deepEqual(doc[exportName](), baseline);

      assert.equal(doc.getTextInCellEx(JSON.stringify({ ...read, charOffset: undefined })), 'second😀');
      assert.match(doc.exportSelectionInCellHtmlEx(JSON.stringify(range)), /second/u);
      assert.equal(JSON.parse(doc.copySelectionInCellEx(JSON.stringify(range))).ok, true);
      assert.equal(doc.getClipboardText(), 'second');
      assert.equal(JSON.parse(doc.insertTextInCellEx(JSON.stringify({ ...cell, text: 'target ' }))).ok, true);
      const saved = new HwpDocument(doc[exportName]());
      try {
        assert.equal(saved.getTextInCellEx(JSON.stringify(read)), 'target second😀');
        assert.equal(saved.getTextInCellEx(JSON.stringify({ ...read, cellIdx: 0 })), 'first');
      } finally {
        saved.free();
      }
    } finally {
      doc.free();
    }
  });
}

// #9630: a caret before an inline shape is outside the memo that follows it.
test('memo boundaries at an inline shape survive HWP and HWPX edits and reopens', async () => {
  const { HwpDocument, initSync } = await import('../pkg/rhwp.js');
  if (initSync) initSync({ module: readFileSync(path.join(ROOT, 'pkg/rhwp_bg.wasm')) });
  const formats = ['exportHwp', 'exportHwpx'];
  const seed = HwpDocument.createEmpty();
  let sources;
  try {
    seed.createBlankDocument();
    seed.insertText(0, 0, 0, '한ac');
    assert.equal(JSON.parse(seed.createShapeControl(JSON.stringify({
      sectionIdx: 0, paraIdx: 0, charOffset: 0, width: 3000, height: 2000,
      horzOffset: 0, vertOffset: 0, treatAsChar: true, textWrap: 'Square',
    }))).ok, true);
    assert.equal(JSON.parse(seed.insertMemo(0, 0, 0, 1, JSON.stringify({
      author: 'tester', text: 'memo',
    }))).ok, true);
    sources = formats.map((format) => seed[format]());
  } finally {
    seed.free();
  }

  function check(doc, expectedText, anchor, shapePosition) {
    const target = JSON.stringify({ section: 0, para: 0, cellPath: [] });
    assert.equal(JSON.parse(doc.getHyperlinkContext(target)).text, expectedText);
    assert.deepEqual(JSON.parse(doc.getMemoList()).map(({ startCharIdx, endCharIdx, text }) =>
      [startCharIdx, endCharIdx, text]), [[...anchor, 'memo']]);
    const shapes = JSON.parse(doc.getControls()).filter(({ ctrlId }) => ctrlId === 'gso');
    assert.equal(shapes.length, 1);
    assert.equal(shapes[0].props.TreatAsChar, 1);
    assert.equal(JSON.parse(doc.getControlTextPositions(0, 0))[shapes[0].controlIndex], shapePosition);
  }

  for (const source of sources) {
    for (const [edit, expectedText, anchor, shapePosition] of [
      [(doc) => doc.insertText(0, 0, 0, 'c'), 'c한ac', [1, 2], 1],
      [(doc) => doc.replaceBodyTextLocal(0, 0, 0, 1, '새글'), '새글ac', [0, 2], 0],
    ]) {
      const doc = new HwpDocument(source);
      try {
        assert.equal(JSON.parse(edit(doc)).ok, true);
        check(doc, expectedText, anchor, shapePosition);
        for (const format of formats) {
          let bytes = doc[format]();
          for (let pass = 0; pass < 2; pass++) {
            const reopened = new HwpDocument(bytes);
            try {
              check(reopened, expectedText, anchor, shapePosition);
              bytes = reopened[format]();
            } finally {
              reopened.free();
            }
          }
        }
      } finally {
        doc.free();
      }
    }
  }
});

// #9630: replacing a memo anchor must leave the following link's start after the new text.
test('replacing a memo anchor keeps the next link outside the replacement', async () => {
  const { HwpDocument, initSync } = await import('../pkg/rhwp.js');
  if (initSync) initSync({ module: readFileSync(path.join(ROOT, 'pkg/rhwp_bg.wasm')) });
  const target = { section: 0, para: 0, cellPath: [] };
  const uri = 'https://example.com/memo-boundary';
  const formats = ['exportHwp', 'exportHwpx'];

  for (const [prefix, anchor, replacement] of [
    ['', '한', '새글'],
    ['앞 ', '메모', '글'],
    ['앞 ', '한', '😀'],
  ]) {
    const start = [...prefix].length;
    const end = start + [...anchor].length;
    const nextLinkStart = start + [...replacement].length;
    const seed = HwpDocument.createEmpty();
    let sources;
    try {
      seed.createBlankDocument();
      seed.insertText(0, 0, 0, prefix + anchor + '링크');
      seed.insertHyperlinkEx(JSON.stringify({ target, start: end, end: end + 2, uri }));
      assert.equal(JSON.parse(seed.insertMemo(0, 0, start, end, JSON.stringify({
        author: 'tester', text: 'memo',
      }))).ok, true);
      sources = formats.map((format) => seed[format]());
    } finally {
      seed.free();
    }

    const check = (doc, label) => {
      const { text, links } = JSON.parse(doc.getHyperlinkContext(JSON.stringify(target)));
      assert.equal(text, prefix + replacement + '링크', label);
      assert.deepEqual(links.map(({ start, end, text, uri }) => [start, end, text, uri]),
        [[nextLinkStart, nextLinkStart + 2, '링크', uri]], label);
      assert.deepEqual(JSON.parse(doc.getMemoList()).map(({ startCharIdx, endCharIdx, text }) =>
        [startCharIdx, endCharIdx, text]), [[start, nextLinkStart, 'memo']], label);
    };

    for (const [input, source] of sources.entries()) {
      const doc = new HwpDocument(source);
      try {
        assert.equal(JSON.parse(doc.replaceBodyTextLocal(0, 0, start, end - start, replacement)).ok, true);
        check(doc, 'before save');
        for (const format of formats) {
          let bytes = doc[format]();
          for (let pass = 0; pass < 2; pass++) {
            const reopened = new HwpDocument(bytes);
            try {
              check(reopened, `${formats[input]} to ${format}, reopen ${pass + 1}`);
              bytes = reopened[format]();
            } finally {
              reopened.free();
            }
          }
        }
      } finally {
        doc.free();
      }
    }
  }
});
