// 실제 WASM 과 Studio 커서로, 글자처럼 취급한 그림이 있는 문단의 단어 이동을 확인한다.
// 주석 갱신 2026-12-27 16:34 KST · 직전 변경 6f66beffc76f 2026-12-27 12:38:37 +0900
// 기대값은 한/글 2022 에서 같은 글을 만들어 MoveNextWord·MovePrevWord 로 잰 자리다(그림 한 개 = 한 칸).
import { registerHooks } from 'node:module';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { pathToFileURL, fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';

const root = join(dirname(fileURLToPath(import.meta.url)), '../..');
const src = join(root, 'src');
const repo = join(root, '..');
registerHooks({ resolve(specifier, context, next) {
  if (specifier.endsWith('.json')) return next(specifier, context);
  if (specifier === '@wasm/rhwp.js') return { url: pathToFileURL(join(repo, 'pkg/rhwp.js')).href, shortCircuit: true };
  if (specifier.startsWith('@/')) return { url: pathToFileURL(join(src, specifier.slice(2) + '.ts')).href, shortCircuit: true };
  if (/^\.\.?\//.test(specifier) && !/\.[cm]?[tj]s$/.test(specifier)) {
    return { url: new URL(specifier + '.ts', context.parentURL).href, shortCircuit: true };
  }
  return next(specifier, context);
} });
globalThis.measureTextWidth ??= (_font, text) => text.length * 8;
const { initSync, HwpDocument } = await import(pathToFileURL(join(repo, 'pkg/rhwp.js')));
initSync({ module: readFileSync(join(repo, 'pkg/rhwp_bg.wasm')) });
const { WasmBridge } = await import(pathToFileURL(join(src, 'core/wasm-bridge.ts')));
const { CursorState } = await import(pathToFileURL(join(src, 'engine/cursor.ts')));

const png = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP4//8/AAX+Av4N70a4AAAAAElFTkSuQmCC', 'base64');

// P = 글자처럼 취급한 그림. next = 처음부터 오른쪽으로, prev = 끝에서 왼쪽으로 갈 때 멈춘 캐럿 자리.
// 보조 평면 문자도 그림처럼 캐럿 한 칸이다. 뒤 단어가 온전히 남는지 함께 확인한다.
const CASES = [
  ['P😀 다음', [3, 5], [3, 0]],
  ['가나 다라 마바', [3, 6, 8], [6, 3, 0]],
  ['가나 P다라 마바', [3, 7, 9], [7, 3, 0]],
  ['가나P 다라 마바', [4, 7, 9], [7, 4, 0]],
  ['가나P다라 마바', [6, 8], [6, 0]],
  ['P가나 다라', [4, 6], [4, 0]],
  ['가나 다라P', [3, 6], [3, 0]],
  ['가나 P 다라', [3, 5, 7], [5, 3, 0]],
  ['가나PP다라 마바', [7, 9], [7, 0]],
  ['가나 PP 다라', [3, 6, 8], [6, 3, 0]],
];

const failures = [];
for (const place of ['본문', '칸', '표 안의 표 칸']) {
  for (const [line, next, prev] of CASES) {
    const doc = HwpDocument.createEmpty();
    doc.createBlankDocument();
    const plain = line.replaceAll('P', '');
    // 그림이 들어갈 글자 자리(뒤에서부터 넣어 앞자리가 밀리지 않게)
    const slots = [];
    let chars = 0;
    for (const c of line) { if (c === 'P') slots.unshift(chars); else chars++; }

    let start;
    if (place === '본문') {
      doc.insertText(0, 0, 0, plain);
      for (const at of slots) {
        const r = JSON.parse(doc.insertPicture(0, 0, at, '', png, 1134, 567, 1, 1, 'png', ''));
        doc.setPictureProperties(0, r.paraIdx, r.controlIdx, JSON.stringify({ treatAsChar: true }));
      }
      start = { sectionIndex: 0, paragraphIndex: 0, charOffset: 0 };
    } else {
      const table = JSON.parse(doc.createTable(0, 0, 0, 2, 2));
      let cellPath = [{ controlIndex: table.controlIdx, cellIndex: 1, cellParaIndex: 0 }];
      if (place === '표 안의 표 칸') {
        doc.createTableInCellByPath(0, table.paraIdx, JSON.stringify(cellPath), 0,
          JSON.stringify({ rowCount: 2, colCount: 2, treatAsChar: true }));
        const inner = [0, 1].flatMap(cellParaIndex => {
          const outer = { ...cellPath[0], cellParaIndex };
          const candidate = [outer, { controlIndex: 0, cellIndex: 2, cellParaIndex: 0 }];
          try { doc.getCellParagraphLengthByPath(0, table.paraIdx, JSON.stringify(candidate)); return [candidate]; }
          catch { return []; }
        });
        assert.equal(inner.length, 1, '안쪽 표가 든 문단은 하나');
        cellPath = inner[0];
      }
      const path = JSON.stringify(cellPath);
      doc.insertTextInCellByPath(0, table.paraIdx, path, 0, plain);
      for (const at of slots) {
        const r = JSON.parse(doc.insertPictureInCell(0, table.paraIdx, at, path, png, 1134, 567, 1, 1, 'png', ''));
        doc.setCellPicturePropertiesByPath(0, table.paraIdx, path, r.controlIdx, JSON.stringify({ treatAsChar: true }));
      }
      start = {
        sectionIndex: 0, paragraphIndex: 0, charOffset: 0, parentParaIndex: table.paraIdx,
        ...cellPath[0], cellPath,
      };
    }

    const wasm = new WasmBridge();
    wasm.doc = doc;
    const length = [...line].length;
    const walk = (from, direction, steps) => {
      const cursor = new CursorState(wasm);
      cursor.moveTo({ ...start, charOffset: from });
      return Array.from({ length: steps }, () => {
        cursor.moveToWordBoundary(direction);
        return cursor.getPosition().charOffset;
      });
    };
    for (const [name, got, want] of [
      ['→', walk(0, 1, next.length), next],
      ['←', walk(length, -1, prev.length), prev],
    ]) {
      if (JSON.stringify(got) !== JSON.stringify(want)) failures.push(`${place} "${line}" ${name} ${got} (한/글 ${want})`);
    }
    if (line === 'P😀 다음') {
      const end = walk(0, 1, 1)[0];
      if (place === '본문') {
        wasm.deleteRange(0, 0, 0, 0, end, true);
        assert.equal(wasm.getTextRange(0, 0, 0, 2), '다음');
      } else {
        const path = JSON.stringify(start.cellPath);
        wasm.deleteRangeInCellByPath(0, start.parentParaIndex, path, 0, 0, 0, end, true);
        assert.equal(wasm.getTextInCellByPath(0, start.parentParaIndex, path, 0, 2), '다음');
      }
    }
    doc.free();
  }
}
assert.deepEqual(failures, [], failures.join('\n'));
console.log('WORD_MOVE_INLINE_OK');
