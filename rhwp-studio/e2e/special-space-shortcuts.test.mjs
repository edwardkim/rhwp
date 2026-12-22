/**
 * E2E 테스트 — 한컴 호환 고정폭 빈칸(반띄움) · 묶음 빈칸 단축키 및 저장 왕복
 *
 * 검증 항목:
 * 1. 본문에서 Alt+Space / Alt+Shift+Space 가 고정폭 빈칸(U+2007)을 넣고,
 *    Ctrl+Alt+Space / Ctrl+Shift+Space 가 묶음 빈칸(U+00A0)을 넣는다
 * 2. macOS Option+Space 처럼 e.key='\u00A0'·code='Space' 이벤트도 NBSP 가 아니라
 *    고정폭 빈칸(U+2007)으로 가로채고 중복 입력을 막는다
 * 3. 고정폭 빈칸(U+2007)의 실제 렌더링 캐럿 전진폭이 일반 공백(U+0020)의 약 절반이다
 * 4. 선택 영역 치환과 실행 취소·다시 실행(단일 빈칸 원자 단위)이 동작한다
 * 5. 표 셀·머리말 편집 문맥에서도 Alt+Space 로 고정폭 빈칸이 들어가고 포커스가 유지된다
 * 6. HWPX 저장 시 U+2007 이 `<hp:fwSpace/>` 요소로 직렬화되고,
 *    HWP·HWPX 저장 → 다시 열기 → 재저장 → 다시 열기 뒤에도 두 빈칸이 보존된다
 */

import { inflateRawSync } from 'node:zlib';
import { runTest, createNewDocument, assert } from './helpers.mjs';

process.env.VITE_URL = process.env.VITE_URL || 'http://localhost:7700';

const settle = (page, ms = 250) => page.evaluate((delay) => new Promise((r) => setTimeout(r, delay)), ms);

/** 최소 ZIP 엔트리 추출 (외부 패키지 없이 HWPX Contents/section0.xml 검증) */
function readZipEntryUtf8(zipBytes, entryName) {
  const buf = Buffer.from(zipBytes);
  let eocd = -1;
  for (let i = buf.length - 22; i >= Math.max(0, buf.length - 65558); i--) {
    if (buf.readUInt32LE(i) === 0x06054b50) {
      eocd = i;
      break;
    }
  }
  if (eocd < 0) throw new Error('ZIP EOCD not found');
  const cdOffset = buf.readUInt32LE(eocd + 16);
  const cdCount = buf.readUInt16LE(eocd + 10);
  let ptr = cdOffset;
  for (let i = 0; i < cdCount; i++) {
    if (buf.readUInt32LE(ptr) !== 0x02014b50) throw new Error('Invalid ZIP central directory header');
    const method = buf.readUInt16LE(ptr + 10);
    const compSize = buf.readUInt32LE(ptr + 20);
    const nameLen = buf.readUInt16LE(ptr + 28);
    const extraLen = buf.readUInt16LE(ptr + 30);
    const commentLen = buf.readUInt16LE(ptr + 32);
    const localOffset = buf.readUInt32LE(ptr + 42);
    const name = buf.subarray(ptr + 46, ptr + 46 + nameLen).toString('utf8');
    ptr += 46 + nameLen + extraLen + commentLen;
    if (name !== entryName) continue;

    const localNameLen = buf.readUInt16LE(localOffset + 26);
    const localExtraLen = buf.readUInt16LE(localOffset + 28);
    const dataStart = localOffset + 30 + localNameLen + localExtraLen;
    const raw = buf.subarray(dataStart, dataStart + compSize);
    if (method === 0) return raw.toString('utf8');
    if (method === 8) return inflateRawSync(raw).toString('utf8');
    throw new Error(`Unsupported ZIP compression method: ${method}`);
  }
  throw new Error(`ZIP entry not found: ${entryName}`);
}

const readBodyPara = (page, paraIdx = 0) => page.evaluate((idx) => {
  const ih = window.__inputHandler;
  const wasm = window.__wasm;
  const len = wasm.getParagraphLength(0, idx);
  const text = len > 0 ? wasm.getTextRange(0, idx, 0, len) : '';
  const pos = ih.cursor.getPosition();
  const rect = ih.cursor.getRect();
  return {
    text,
    len,
    offset: pos.charOffset,
    caretX: rect?.x ?? null,
    editorFocused: document.activeElement === ih.textarea,
  };
}, paraIdx);

const pressCombo = async (page, modifiers, key = 'Space') => {
  for (const mod of modifiers) await page.keyboard.down(mod);
  await page.keyboard.press(key);
  for (const mod of [...modifiers].reverse()) await page.keyboard.up(mod);
  await settle(page, 200);
};

const closeWelcomeModal = async (page) => {
  await page.evaluate(() => document.querySelector('.modal-overlay .dialog-btn-primary')?.click());
  await settle(page, 150);
};

runTest('고정폭 빈칸(반띄움) · 묶음 빈칸 단축키 E2E', async ({ page }) => {
  // ── TC1: 본문 Alt+Space / Alt+Shift+Space / Ctrl+Alt+Space / Ctrl+Shift+Space ──
  await createNewDocument(page);
  await closeWelcomeModal(page);
  await page.evaluate(() => window.__inputHandler.focus());
  await settle(page, 150);

  await page.keyboard.type('A', { delay: 25 });
  await settle(page, 150);
  await pressCombo(page, ['Alt'], 'Space');
  await page.keyboard.type('B', { delay: 25 });
  await settle(page, 150);
  await pressCombo(page, ['Alt', 'Shift'], 'Space');
  await page.keyboard.type('C', { delay: 25 });
  await settle(page, 150);
  await pressCombo(page, ['Control', 'Alt'], 'Space');
  await page.keyboard.type('D', { delay: 25 });
  await settle(page, 150);
  await pressCombo(page, ['Control', 'Shift'], 'Space');
  await page.keyboard.type('E', { delay: 25 });
  await settle(page, 200);

  const tc1 = await readBodyPara(page, 0);
  assert(
    tc1.text === 'A\u2007B\u2007C\u00A0D\u00A0E',
    `TC1: 단축키 4종 삽입 일치 (got ${JSON.stringify(tc1.text)})`,
  );
  assert(tc1.editorFocused, 'TC1: 단축키 입력 후 편집기 포커스 유지');

  // ── TC2: macOS Option+Space (key='\u00A0', code='Space', altKey=true) ──
  const macHandled = await page.evaluate(() => {
    const ih = window.__inputHandler;
    const ev = new KeyboardEvent('keydown', {
      key: '\u00A0',
      code: 'Space',
      altKey: true,
      bubbles: true,
      cancelable: true,
    });
    ih.textarea.dispatchEvent(ev);
    return ev.defaultPrevented;
  });
  await settle(page, 150);
  const tc2 = await readBodyPara(page, 0);
  assert(macHandled === true, 'TC2: macOS Option+Space keydown defaultPrevented');
  assert(
    tc2.text === 'A\u2007B\u2007C\u00A0D\u00A0E\u2007',
    `TC2: Option+Space 가 NBSP 가 아니라 U+2007(반띄움)으로 삽입됨 (got ${JSON.stringify(tc2.text)})`,
  );

  // ── TC2b: Windows/Linux Ctrl+Space (한컴독스 웹 표준 · macOS에서는 가로채지 않음) ──
  const winCtrlSpaceResult = await page.evaluate(() => {
    const ih = window.__inputHandler;
    const prev = globalThis.__rhwpTestPlatformKind;
    try {
      globalThis.__rhwpTestPlatformKind = 'other';
      const evWin = new KeyboardEvent('keydown', {
        key: ' ',
        code: 'Space',
        ctrlKey: true,
        bubbles: true,
        cancelable: true,
      });
      ih.textarea.dispatchEvent(evWin);
      globalThis.__rhwpTestPlatformKind = 'mac';
      const evMac = new KeyboardEvent('keydown', {
        key: ' ',
        code: 'Space',
        ctrlKey: true,
        bubbles: true,
        cancelable: true,
      });
      ih.textarea.dispatchEvent(evMac);
      return { winPrevented: evWin.defaultPrevented, macPrevented: evMac.defaultPrevented };
    } finally {
      if (prev === undefined) delete globalThis.__rhwpTestPlatformKind;
      else globalThis.__rhwpTestPlatformKind = prev;
    }
  });
  await settle(page, 150);
  const tc2b = await readBodyPara(page, 0);
  assert(winCtrlSpaceResult.winPrevented === true, 'TC2b: Windows Ctrl+Space defaultPrevented');
  assert(winCtrlSpaceResult.macPrevented === false, 'TC2b: macOS Ctrl+Space 는 가로채지 않음');
  assert(
    tc2b.text === 'A\u2007B\u2007C\u00A0D\u00A0E\u2007\u2007',
    `TC2b: Windows Ctrl+Space 로 U+2007 1개만 추가됨 (got ${JSON.stringify(tc2b.text)})`,
  );

  // ── TC3: 실제 조판 폭 실측 ('가 가' vs '가 가' — 각 오프셋 X 좌표 확인) ──
  await createNewDocument(page);
  await closeWelcomeModal(page);
  await page.evaluate(() => window.__inputHandler.focus());
  await settle(page, 150);

  const xStart = (await readBodyPara(page, 0)).caretX;
  await page.keyboard.type('가', { delay: 25 });
  await settle(page, 150);
  const s0 = await readBodyPara(page, 0);
  await page.keyboard.press('Space');
  await settle(page, 150);
  const sSp = await readBodyPara(page, 0);
  await page.keyboard.type('가', { delay: 25 });
  await settle(page, 150);
  const sNormal = await readBodyPara(page, 0);

  await createNewDocument(page);
  await closeWelcomeModal(page);
  await page.evaluate(() => window.__inputHandler.focus());
  await settle(page, 150);
  const xFwStart = (await readBodyPara(page, 0)).caretX;
  await page.keyboard.type('가', { delay: 25 });
  await settle(page, 150);
  const sFw0 = await readBodyPara(page, 0);
  await pressCombo(page, ['Alt'], 'Space');
  const sFwSp = await readBodyPara(page, 0);
  await page.keyboard.type('가', { delay: 25 });
  await settle(page, 150);
  const sFw = await readBodyPara(page, 0);

  const gaW = s0.caretX - xStart;
  const normalSpW = sSp.caretX - s0.caretX;
  const fwSpW = sFwSp.caretX - sFw0.caretX;
  const diag = await page.evaluate(() => {
    const wasm = window.__wasm;
    const rects = [0, 1, 2, 3].map((off) => wasm.getCursorRect(0, 0, off));
    return { rects };
  });
  console.log(
    `  [TC3 metrics] xFwStart=${xFwStart} sFw0=${JSON.stringify(sFw0)} sFwSp=${JSON.stringify(sFwSp)} sFw=${JSON.stringify(sFw)}`,
  );
  console.log(
    `  [TC3 widths] ga=${gaW.toFixed(2)}px | normalSpace=${normalSpW.toFixed(2)}px (ratio=${(normalSpW / gaW).toFixed(3)})`
    + ` | fwSpace=${fwSpW.toFixed(2)}px (ratio=${(fwSpW / gaW).toFixed(3)}) | rects=${JSON.stringify(diag.rects.map(r => r?.x))}`,
  );
  assert(
    sNormal.text === '가 가' && sFw.text === '가\u2007가',
    `TC3: 대조 텍스트 일치 (normal=${JSON.stringify(sNormal.text)}, fw=${JSON.stringify(sFw.text)})`,
  );
  // rhwp #6597 계약: 고정폭 빈칸(U+2007)은 font_size * 0.25 (한글 '가' 전각 1em 의 1/4, 일반 공백의 절반)
  assert(
    fwSpW > 0 && Math.abs(fwSpW / gaW - 0.25) < 0.08,
    `TC3: 고정폭 빈칸 폭(${fwSpW.toFixed(2)}px)이 전각 '가'(${gaW.toFixed(2)}px)의 0.25em 계약과 일치 (ratio=${(fwSpW / gaW).toFixed(3)})`,
  );

  // ── TC4: 선택 영역 치환 + TC5: 원자적 Undo/Redo ──
  await createNewDocument(page);
  await closeWelcomeModal(page);
  await page.evaluate(() => window.__inputHandler.focus());
  await settle(page, 150);

  await page.keyboard.type('ABCD', { delay: 20 });
  await settle(page, 200);
  // 'BC' 선택 (offset 1..3)
  await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 1 });
    ih.cursor.setAnchor();
    ih.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 3 });
    ih.updateCaret();
    ih.updateSelection();
  });
  await settle(page, 150);
  await pressCombo(page, ['Alt'], 'Space');
  const tc4 = await readBodyPara(page, 0);
  assert(tc4.text === 'A\u2007D', `TC4: 선택 영역 'BC' 를 고정폭 빈칸으로 치환 (got ${JSON.stringify(tc4.text)})`);

  // 이어서 'X' + 즉시 Alt+Space + 'Y' 입력 후 Undo 가 반띄움만 원자적으로 되돌리는지 확인
  await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.cursor.clearSelection();
    ih.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 3 });
    ih.updateCaret();
  });
  await settle(page, 400);
  await page.keyboard.type('X', { delay: 20 });
  await pressCombo(page, ['Alt'], 'Space');
  await page.keyboard.type('Y', { delay: 20 });
  await settle(page, 150);
  assert((await readBodyPara(page, 0)).text === 'A\u2007DX\u2007Y', 'TC5: 연속 입력 확인');

  await pressCombo(page, ['Control'], 'z');
  assert((await readBodyPara(page, 0)).text === 'A\u2007DX\u2007', 'TC5: Undo 1회 → Y만 제거');
  await pressCombo(page, ['Control'], 'z');
  assert((await readBodyPara(page, 0)).text === 'A\u2007DX', 'TC5: Undo 2회 → 반띄움만 원자적으로 제거(X 유지)');
  await pressCombo(page, ['Control', 'Shift'], 'z');
  assert((await readBodyPara(page, 0)).text === 'A\u2007DX\u2007', 'TC5: Redo → 반띄움 복원');

  // Backspace 로 반띄움을 삭제한 뒤 Undo 로 복원해도 0.25em 고정폭 계약이 깨지지 않아야 한다
  await page.keyboard.press('Backspace');
  await settle(page, 150);
  assert((await readBodyPara(page, 0)).text === 'A\u2007DX', 'TC5: Backspace 로 반띄움 삭제');
  await pressCombo(page, ['Control'], 'z');
  const afterBsUndo = await readBodyPara(page, 0);
  assert(afterBsUndo.text === 'A\u2007DX\u2007', 'TC5: Backspace Undo 로 반띄움 복원');
  const bsUndoFwW = await page.evaluate(() => {
    const wasm = window.__wasm;
    const r0 = wasm.getCursorRect(0, 0, 4);
    const r1 = wasm.getCursorRect(0, 0, 5);
    return (r1?.x ?? 0) - (r0?.x ?? 0);
  });
  assert(
    bsUndoFwW > 0 && Math.abs(bsUndoFwW / gaW - 0.25) < 0.08,
    `TC5: Backspace+Undo 복원 후에도 0.25em 폭 유지 (${bsUndoFwW.toFixed(2)}px, ratio=${(bsUndoFwW / gaW).toFixed(3)})`,
  );

  // ── TC6: 표 셀 내부 Alt+Space ──
  const tableRef = await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.focus();
    const pos = ih.cursor.getPosition();
    let created = null;
    ih.executeOperation({
      kind: 'snapshot',
      operationType: 'insertTable',
      operation: (wasm) => {
        created = wasm.createTable(pos.sectionIndex, pos.paragraphIndex, pos.charOffset, 2, 2);
        return pos;
      },
    });
    return created;
  });
  await settle(page, 300);
  const enteredCell = await page.evaluate((ref) => {
    const ih = window.__inputHandler;
    if (!ref?.ok) return false;
    const bboxes = ih.wasm.getTableCellBboxes(0, ref.paraIdx, ref.controlIdx, 0) || [];
    if (!bboxes.length) return false;
    const c = bboxes[0];
    ih.cursor.moveTo({
      sectionIndex: 0,
      paragraphIndex: ref.paraIdx,
      parentParaIndex: ref.paraIdx,
      controlIndex: ref.controlIdx,
      cellIndex: c.cellIdx,
      cellParaIndex: 0,
      charOffset: 0,
    });
    ih.updateCaret();
    ih.focus();
    return ih.cursor.isInCell();
  }, tableRef);
  assert(enteredCell, 'TC6: 표 첫 셀 진입');
  await page.keyboard.type('셀', { delay: 25 });
  await settle(page, 150);
  await pressCombo(page, ['Alt'], 'Space');
  await page.keyboard.type('값', { delay: 25 });
  await settle(page, 150);
  const cellText = await page.evaluate(() => {
    const ih = window.__inputHandler;
    const p = ih.cursor.getPosition();
    return ih.wasm.getTextInCell(p.sectionIndex, p.parentParaIndex, p.controlIndex, p.cellIndex, p.cellParaIndex, 0, 10);
  });
  assert(cellText === '셀\u2007값', `TC6: 표 셀 내부 반띄움 삽입 (got ${JSON.stringify(cellText)})`);

  // ── TC7: 머리말 편집 모드 Alt+Space ──
  await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.focus();
    ih.dispatcher.dispatch('page:header-create');
  });
  await settle(page, 300);
  await page.keyboard.type('머', { delay: 25 });
  await settle(page, 150);
  await pressCombo(page, ['Alt'], 'Space');
  await page.keyboard.type('리', { delay: 25 });
  await settle(page, 150);
  const hfState = await page.evaluate(() => {
    const ih = window.__inputHandler;
    const c = ih.cursor;
    const para = JSON.parse(ih.wasm.getHeaderFooterParaInfo(c.hfSectionIdx, true, c.hfApplyTo, 0));
    return {
      inHf: c.isInHeaderFooter(),
      focused: document.activeElement === ih.textarea,
      text: para.text,
    };
  });
  assert(hfState.inHf && hfState.focused, `TC7: 머리말 편집 문맥·포커스 유지 (${JSON.stringify(hfState)})`);
  assert(hfState.text === '머\u2007리', `TC7: 머리말 내부 반띄움 삽입 (got ${JSON.stringify(hfState.text)})`);
  // 머리말 모드 정상 종료 후 새 문서 테스트로 넘어간다.
  await page.keyboard.press('Escape');
  await settle(page, 200);

  // ── TC8: 메뉴/커맨드 디스패처 직접 실행 + TC9: HWPX `<hp:fwSpace/>` 및 HWP 왕복 ──
  await createNewDocument(page);
  await closeWelcomeModal(page);
  await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.focus();
    ih.insertPlainText('가');
    ih.dispatcher.dispatch('insert:fixed-width-space');
    ih.insertPlainText('나');
    ih.dispatcher.dispatch('insert:non-breaking-space');
    ih.insertPlainText('다');
  });
  await settle(page, 250);
  const beforeExport = await readBodyPara(page, 0);
  assert(
    beforeExport.text === '가\u2007나\u00A0다',
    `TC8: 커맨드 디스패처 삽입 일치 (got ${JSON.stringify(beforeExport.text)})`,
  );

  // HWPX 바이트 추출 → ZIP 내부 Contents/section0.xml 의 <hp:fwSpace/> · <hp:nbSpace/> 직렬화 직접 검증
  const hwpxBytes = await page.evaluate(() => Array.from(window.__wasm.exportHwpx()));
  const section0Xml = readZipEntryUtf8(hwpxBytes, 'Contents/section0.xml');
  assert(
    section0Xml.includes('<hp:fwSpace/>'),
    'TC9: HWPX section0.xml 에 <hp:fwSpace/> 요소 존재',
  );
  assert(
    !section0Xml.includes('\u2007'),
    'TC9: HWPX section0.xml 에 리터럴 U+2007 이 남지 않고 <hp:fwSpace/> 로 직렬화됨',
  );
  assert(
    section0Xml.includes('<hp:nbSpace/>'),
    'TC9: HWPX section0.xml 에 <hp:nbSpace/> 요소 존재',
  );
  assert(
    !section0Xml.includes('\u00A0'),
    'TC9: HWPX section0.xml 에 리터럴 U+00A0 이 남지 않고 <hp:nbSpace/> 로 직렬화됨',
  );

  // HWP · HWPX 저장 → 다시 열기 → 재저장 → 다시 열기 왕복 + 반띄움 0.25em 폭 + 제어 요소 재직렬화 검증
  const roundtripResults = await page.evaluate(() => {
    const wasm = window.__wasm;
    const read = () => {
      const len = wasm.getParagraphLength(0, 0);
      const text = len > 0 ? wasm.getTextRange(0, 0, 0, len) : '';
      const r0 = wasm.getCursorRect(0, 0, 0);
      const r1 = wasm.getCursorRect(0, 0, 1);
      const r2 = wasm.getCursorRect(0, 0, 2);
      const ga = (r1?.x ?? 0) - (r0?.x ?? 0);
      const fw = (r2?.x ?? 0) - (r1?.x ?? 0);
      return { text, ga, fw };
    };
    const out = [];
    for (const [fmt, bytes] of [['hwpx', wasm.exportHwpx()], ['hwp', wasm.exportHwp()]]) {
      wasm.loadDocument(bytes, `special-space.${fmt}`);
      out.push({ label: `${fmt} 1차 재열기`, ...read() });
      const resaved = fmt === 'hwpx' ? wasm.exportHwpx() : wasm.exportHwp();
      wasm.loadDocument(resaved, `special-space-resaved.${fmt}`);
      const second = read();
      const verifyHwpx = Array.from(wasm.exportHwpx());
      out.push({ label: `${fmt} 2차 재저장 후 재열기`, ...second, verifyHwpx });
    }
    return out;
  });
  for (const item of roundtripResults) {
    assert(
      item.text === '가\u2007나\u00A0다',
      `TC9 ${item.label}: 고정폭·묶음 빈칸 보존 (got ${JSON.stringify(item.text)})`,
    );
    assert(
      item.ga > 0 && Math.abs(item.fw / item.ga - 0.25) < 0.08,
      `TC9 ${item.label}: 재열기 후 고정폭 빈칸 폭(${item.fw.toFixed(2)}px) 0.25em 유지 (ratio=${(item.fw / item.ga).toFixed(3)})`,
    );
    if (item.verifyHwpx) {
      const xml = readZipEntryUtf8(item.verifyHwpx, 'Contents/section0.xml');
      assert(
        xml.includes('<hp:fwSpace/>') && xml.includes('<hp:nbSpace/>'),
        `TC9 ${item.label}: 재직렬화 HWPX 에 <hp:fwSpace/>·<hp:nbSpace/> 제어 출처 유지`,
      );
    }
  }

  // ── TC10: 머리말 · 각주에서 두 빈칸 삭제 → Undo 뒤에도 <hp:fwSpace/> · <hp:nbSpace/> 출처 보존 ──
  await createNewDocument(page);
  await closeWelcomeModal(page);
  await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.focus();
    ih.dispatcher.dispatch('page:header-create');
  });
  await settle(page, 250);
  await page.keyboard.type('머', { delay: 20 });
  await pressCombo(page, ['Alt'], 'Space');
  await page.keyboard.type('리', { delay: 20 });
  await pressCombo(page, ['Control', 'Alt'], 'Space');
  await page.keyboard.type('말', { delay: 20 });
  await settle(page, 150);
  // '말' → nbSpace → '리' → fwSpace 순으로 Backspace 4회 삭제 후 Undo 4회 복원
  for (let i = 0; i < 4; i++) {
    await page.keyboard.press('Backspace');
    await settle(page, 120);
  }
  for (let i = 0; i < 4; i++) {
    await pressCombo(page, ['Control'], 'z');
  }
  const hfAfterUndo = await page.evaluate(() => {
    const ih = window.__inputHandler;
    const c = ih.cursor;
    return JSON.parse(ih.wasm.getHeaderFooterParaInfo(c.hfSectionIdx, true, c.hfApplyTo, 0)).text;
  });
  assert(
    hfAfterUndo === '머\u2007리\u00A0말',
    `TC10: 머리말 Backspace+Undo 복원 텍스트 일치 (got ${JSON.stringify(hfAfterUndo)})`,
  );
  await page.keyboard.press('Escape');
  await settle(page, 200);
  const hfUndoXml = readZipEntryUtf8(
    await page.evaluate(() => Array.from(window.__wasm.exportHwpx())),
    'Contents/section0.xml',
  );
  assert(
    hfUndoXml.includes('<hp:fwSpace/>') && hfUndoXml.includes('<hp:nbSpace/>')
      && !hfUndoXml.includes('\u2007') && !hfUndoXml.includes('\u00A0'),
    'TC10: 머리말 Delete+Undo 후에도 <hp:fwSpace/>·<hp:nbSpace/> 제어 출처 유지(리터럴 강등 0건)',
  );

  // 각주에서도 동일하게 Backspace+Undo 출처 보존 검증
  await createNewDocument(page);
  await closeWelcomeModal(page);
  await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.focus();
    ih.dispatcher.dispatch('insert:footnote');
  });
  await settle(page, 250);
  await page.keyboard.type('각', { delay: 20 });
  await pressCombo(page, ['Alt'], 'Space');
  await page.keyboard.type('주', { delay: 20 });
  await pressCombo(page, ['Control', 'Alt'], 'Space');
  await page.keyboard.type('글', { delay: 20 });
  await settle(page, 150);
  for (let i = 0; i < 4; i++) {
    await page.keyboard.press('Backspace');
    await settle(page, 120);
  }
  for (let i = 0; i < 4; i++) {
    await pressCombo(page, ['Control'], 'z');
  }
  await page.keyboard.press('Escape');
  await settle(page, 200);
  const fnUndoXml = readZipEntryUtf8(
    await page.evaluate(() => Array.from(window.__wasm.exportHwpx())),
    'Contents/section0.xml',
  );
  assert(
    fnUndoXml.includes('<hp:fwSpace/>') && fnUndoXml.includes('<hp:nbSpace/>')
      && !fnUndoXml.includes('\u2007') && !fnUndoXml.includes('\u00A0'),
    'TC10: 각주 Delete+Undo 후에도 <hp:fwSpace/>·<hp:nbSpace/> 제어 출처 유지(리터럴 강등 0건)',
  );

  // ── TC11: 내부 복사·붙여넣기(inherit_inserted_text_controls)에서도 0.25em 폭과 제어 출처 유지 ──
  await createNewDocument(page);
  await closeWelcomeModal(page);
  await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.focus();
    ih.insertPlainText('가\u001F나\u001E다');
  });
  await settle(page, 200);
  const pasteOk = await page.evaluate(() => {
    const wasm = window.__wasm;
    const clip = JSON.parse(wasm.copySelection(0, 0, 0, 0, 5));
    if (!clip?.ok) return { ok: false, reason: 'copySelection failed', clip };
    wasm.splitParagraph(0, 0, 5);
    const pasted = JSON.parse(wasm.pasteInternal(0, 1, 0));
    if (!pasted?.ok) return { ok: false, reason: 'pasteInternal failed', pasted };
    const text = wasm.getTextRange(0, 1, 0, wasm.getParagraphLength(0, 1));
    const r0 = wasm.getCursorRect(0, 1, 0);
    const r1 = wasm.getCursorRect(0, 1, 1);
    const r2 = wasm.getCursorRect(0, 1, 2);
    return {
      ok: true,
      text,
      ga: (r1?.x ?? 0) - (r0?.x ?? 0),
      fw: (r2?.x ?? 0) - (r1?.x ?? 0),
    };
  });
  assert(pasteOk.ok && pasteOk.text === '가\u2007나\u00A0다', `TC11: 내부 복사·붙여넣기 텍스트 보존 (${JSON.stringify(pasteOk)})`);
  assert(
    pasteOk.ga > 0 && Math.abs(pasteOk.fw / pasteOk.ga - 0.25) < 0.08,
    `TC11: 붙여넣은 문단에서도 반띄움 0.25em 폭 유지 (${pasteOk.fw.toFixed(2)}px, ratio=${(pasteOk.fw / pasteOk.ga).toFixed(3)})`,
  );
  const pasteXml = readZipEntryUtf8(
    await page.evaluate(() => Array.from(window.__wasm.exportHwpx())),
    'Contents/section0.xml',
  );
  const fwCount = (pasteXml.match(/<hp:fwSpace\/>/g) || []).length;
  const nbCount = (pasteXml.match(/<hp:nbSpace\/>/g) || []).length;
  assert(
    fwCount === 2 && nbCount === 2 && !pasteXml.includes('\u2007') && !pasteXml.includes('\u00A0'),
    `TC11: 붙여넣기 후 HWPX 원본·복사본 모두 <hp:fwSpace/>(2건)·<hp:nbSpace/>(2건) 보존 (fw=${fwCount}, nb=${nbCount})`,
  );
  // HWP 저장 → 재열기 뒤에도 붙여넣은 문단의 반띄움 폭(0.25em)과 HWP5 0x001F·0x001E 출처가 유지돼야 한다
  const pasteHwpRt = await page.evaluate(() => {
    const wasm = window.__wasm;
    const hwpBytes = wasm.exportHwp();
    wasm.loadDocument(hwpBytes, 'paste-roundtrip.hwp');
    const text = wasm.getTextRange(0, 1, 0, wasm.getParagraphLength(0, 1));
    const r0 = wasm.getCursorRect(0, 1, 0);
    const r1 = wasm.getCursorRect(0, 1, 1);
    const r2 = wasm.getCursorRect(0, 1, 2);
    const verifyHwpx = Array.from(wasm.exportHwpx());
    return {
      text,
      ga: (r1?.x ?? 0) - (r0?.x ?? 0),
      fw: (r2?.x ?? 0) - (r1?.x ?? 0),
      verifyHwpx,
    };
  });
  const pasteHwpXml = readZipEntryUtf8(pasteHwpRt.verifyHwpx, 'Contents/section0.xml');
  const hwpFwCount = (pasteHwpXml.match(/<hp:fwSpace\/>/g) || []).length;
  const hwpNbCount = (pasteHwpXml.match(/<hp:nbSpace\/>/g) || []).length;
  assert(
    pasteHwpRt.text === '가\u2007나\u00A0다'
      && pasteHwpRt.ga > 0 && Math.abs(pasteHwpRt.fw / pasteHwpRt.ga - 0.25) < 0.08
      && hwpFwCount === 2 && hwpNbCount === 2 && !pasteHwpXml.includes('\u2007') && !pasteHwpXml.includes('\u00A0'),
    `TC11: 붙여넣기 후 HWP 저장·재열기에서도 0.25em 폭(${pasteHwpRt.fw.toFixed(2)}px)과 제어 출처 유지 (fw=${hwpFwCount}, nb=${hwpNbCount})`,
  );

  // ── TC12: F5 셀 선택 · 표 개체 선택 중 특수 빈칸 단축키 및 비활성 H/W 선택 보호 ──
  await createNewDocument(page);
  await closeWelcomeModal(page);
  const cellSelReady = await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.focus();
    const pos = ih.cursor.getPosition();
    let created = null;
    ih.executeOperation({
      kind: 'snapshot',
      operationType: 'insertTable',
      operation: (wasm) => {
        created = wasm.createTable(pos.sectionIndex, pos.paragraphIndex, pos.charOffset, 2, 2);
        return pos;
      },
    });
    if (!created?.ok) return false;
    const bboxes = ih.wasm.getTableCellBboxes(0, created.paraIdx, created.controlIdx, 0) || [];
    if (!bboxes.length) return false;
    ih.cursor.moveTo({
      sectionIndex: 0,
      paragraphIndex: created.paraIdx,
      parentParaIndex: created.paraIdx,
      controlIndex: created.controlIdx,
      cellIndex: bboxes[0].cellIdx,
      cellParaIndex: 0,
      charOffset: 0,
    });
    ih.updateCaret();
    ih.focus();
    return ih.cursor.isInCell();
  });
  assert(cellSelReady, 'TC12: 표 첫 셀 진입');
  await page.keyboard.type('원본', { delay: 20 });
  await settle(page, 150);
  await page.keyboard.press('F5');
  await settle(page, 150);
  await pressCombo(page, ['Alt'], 'Space');
  await pressCombo(page, ['Control', 'Alt'], 'Space');
  await pressCombo(page, ['Control', 'Shift'], 'Space');
  await page.keyboard.press('h');
  await page.keyboard.press('w');
  await settle(page, 150);
  const f5State = await page.evaluate(() => {
    const ih = window.__inputHandler;
    const p = ih.cursor.getPosition();
    return {
      inCellSelection: ih.cursor.isInCellSelectionMode(),
      cellText: ih.wasm.getTextInCell(p.sectionIndex, p.parentParaIndex, p.controlIndex, p.cellIndex, p.cellParaIndex, 0, 20),
    };
  });
  assert(
    f5State.inCellSelection && f5State.cellText === '원본',
    `TC12: F5 셀 블록에서 빈칸 단축키·비활성 H/W 입력 시 블록 유지·텍스트 무변경 (${JSON.stringify(f5State)})`,
  );

  // 표 개체 선택 모드(Escape × 2)에서도 빈칸 단축키가 선택을 풀지 않아야 한다
  await page.keyboard.press('Escape');
  await settle(page, 120);
  await page.keyboard.press('Escape');
  await settle(page, 150);
  await pressCombo(page, ['Alt'], 'Space');
  await pressCombo(page, ['Control', 'Alt'], 'Space');
  const tableObjStillSelected = await page.evaluate(() => window.__inputHandler.cursor.isInTableObjectSelection());
  assert(tableObjStillSelected, 'TC12: 표 개체 선택 상태에서 특수 빈칸 단축키가 선택을 풀지 않고 소비됨');
  // 표 개체 선택 해제 후 다음 TC로 이동
  await page.keyboard.press('Escape');
  await settle(page, 120);

  // ── TC13: 한글 IME 조합 중 Alt+Space 반띄움 삽입(중복 음절·유령 NBSP 0건) + IME 중 Ctrl+G,P Undo 이력 보존 ──
  await createNewDocument(page);
  await closeWelcomeModal(page);
  const imeSpaceResult = await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.focus();
    const ta = ih.textarea;
    ta.dispatchEvent(new CompositionEvent('compositionstart', { data: '' }));
    ta.value = '가';
    ta.dispatchEvent(new InputEvent('input', { data: '가', inputType: 'insertCompositionText', isComposing: true }));
    const enabledBefore = ih.dispatcher.isEnabled('insert:fixed-width-space');
    const inTableObj = ih.cursor.isInTableObjectSelection();
    // 조합 도중 Alt+Space (IME Process/Space) 입력
    const ev = new KeyboardEvent('keydown', {
      key: 'Process',
      code: 'Space',
      altKey: true,
      isComposing: true,
      keyCode: 229,
      bubbles: true,
      cancelable: true,
    });
    ta.dispatchEvent(ev);
    // 브라우저가 뒤따라 보내는 유령 compositionend + ghost input 에도 중복 음절이 생기지 않아야 한다
    ta.dispatchEvent(new CompositionEvent('compositionend', { data: '가' }));
    ta.value = '가';
    ta.dispatchEvent(new InputEvent('input', { data: '가', inputType: 'insertFromComposition', isComposing: false }));
    const wasm = window.__wasm;
    const len = wasm.getParagraphLength(0, 0);
    const text = len > 0 ? wasm.getTextRange(0, 0, 0, len) : '';
    return { prevented: ev.defaultPrevented, text, enabledBefore, inTableObj };
  });
  await settle(page, 150);
  assert(
    imeSpaceResult.prevented && imeSpaceResult.text === '가\u2007',
    `TC13: IME 조합 중 Alt+Space → 중복 음절/유령 입력 없이 '가\\u2007' 삽입 (got ${JSON.stringify(imeSpaceResult)})`,
  );

  // Windows Chrome 한국어 IME 조합 중 Ctrl+Space + 뒤따르는 native compositionend + ghost input 에서도 중복 음절 0건
  await createNewDocument(page);
  await closeWelcomeModal(page);
  const imeWinCtrlSpaceResult = await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.focus();
    const ta = ih.textarea;
    const prev = globalThis.__rhwpTestPlatformKind;
    try {
      globalThis.__rhwpTestPlatformKind = 'other';
      ta.dispatchEvent(new CompositionEvent('compositionstart', { data: '' }));
      ta.value = '가';
      ta.dispatchEvent(new InputEvent('input', { data: '가', inputType: 'insertCompositionText', isComposing: true }));
      const ev = new KeyboardEvent('keydown', {
        key: 'Process',
        code: 'Space',
        ctrlKey: true,
        isComposing: true,
        keyCode: 229,
        bubbles: true,
        cancelable: true,
      });
      ta.dispatchEvent(ev);
      ta.dispatchEvent(new CompositionEvent('compositionend', { data: '가' }));
      ta.value = '가';
      ta.dispatchEvent(new InputEvent('input', { data: '가', inputType: 'insertFromComposition', isComposing: false }));
      const wasm = window.__wasm;
      const len = wasm.getParagraphLength(0, 0);
      const text = len > 0 ? wasm.getTextRange(0, 0, 0, len) : '';
      return { prevented: ev.defaultPrevented, text };
    } finally {
      if (prev === undefined) delete globalThis.__rhwpTestPlatformKind;
      else globalThis.__rhwpTestPlatformKind = prev;
    }
  });
  await settle(page, 150);
  assert(
    imeWinCtrlSpaceResult.prevented && imeWinCtrlSpaceResult.text === '가\u2007',
    `TC13b: Windows IME 조합 중 Ctrl+Space + 유령 input → 중복 없이 '가\\u2007' 유지 (got ${JSON.stringify(imeWinCtrlSpaceResult)})`,
  );

  // [#10395] 미리보기('ㅏ')와 다른 완성 음절('하')이 native compositionend.data에만 도착하는 IME에서도
  // 특수 빈칸 직전 음절을 잃지 않고 승격하며, 뒤따르는 유령 input('하')을 차단하고 Undo/Redo를 정합 유지한다.
  await createNewDocument(page);
  await closeWelcomeModal(page);
  const imeSyllableUpgrade = await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.focus();
    const ta = ih.textarea;
    const prev = globalThis.__rhwpTestPlatformKind;
    try {
      globalThis.__rhwpTestPlatformKind = 'other';
      ta.dispatchEvent(new CompositionEvent('compositionstart', { data: '' }));
      ta.value = 'ㅏ';
      ta.dispatchEvent(new InputEvent('input', { data: 'ㅏ', inputType: 'insertCompositionText', isComposing: true }));
      const ev = new KeyboardEvent('keydown', {
        key: 'Process',
        code: 'Space',
        ctrlKey: true,
        isComposing: true,
        keyCode: 229,
        bubbles: true,
        cancelable: true,
      });
      ta.dispatchEvent(ev);
      ta.dispatchEvent(new CompositionEvent('compositionend', { data: '하' }));
      ta.value = '하';
      ta.dispatchEvent(new InputEvent('input', { data: '하', inputType: 'insertFromComposition', isComposing: false }));
      const wasm = window.__wasm;
      const readPara = () => {
        const len = wasm.getParagraphLength(0, 0);
        return len > 0 ? wasm.getTextRange(0, 0, 0, len) : '';
      };
      const afterInsert = readPara();
      ih.dispatcher.dispatch('edit:undo');
      const afterUndo1 = readPara();
      ih.dispatcher.dispatch('edit:undo');
      const afterUndo2 = readPara();
      ih.dispatcher.dispatch('edit:redo');
      const afterRedo1 = readPara();
      ih.dispatcher.dispatch('edit:redo');
      const afterRedo2 = readPara();
      return { prevented: ev.defaultPrevented, afterInsert, afterUndo1, afterUndo2, afterRedo1, afterRedo2 };
    } finally {
      if (prev === undefined) delete globalThis.__rhwpTestPlatformKind;
      else globalThis.__rhwpTestPlatformKind = prev;
    }
  });
  await settle(page, 150);
  assert(
    imeSyllableUpgrade.prevented
      && imeSyllableUpgrade.afterInsert === '하\u2007'
      && imeSyllableUpgrade.afterUndo1 === '하'
      && imeSyllableUpgrade.afterUndo2 === ''
      && imeSyllableUpgrade.afterRedo1 === '하'
      && imeSyllableUpgrade.afterRedo2 === '하\u2007',
    `TC13c: [#10395] IME 미리보기 'ㅏ'→확정 '하' 승격 + 유령 input 차단 + Undo/Redo 일관성 (got ${JSON.stringify(imeSyllableUpgrade)})`,
  );

  // IME 조합 중 Ctrl+G, P 실행 후 실제 쪽 맞춤(fitPage) 뷰포트 적용과 기존 조합 음절의 Undo 이력 모두 확인
  await createNewDocument(page);
  await closeWelcomeModal(page);
  const imeChordUndo = await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.focus();
    const ta = ih.textarea;
    ih.viewportManager.setZoom(1.5, undefined, 'none');
    const zoomBefore = ih.viewportManager.getZoom();
    const fitModeBefore = ih.viewportManager.getZoomFitMode();
    ta.dispatchEvent(new CompositionEvent('compositionstart', { data: '' }));
    ta.value = '한';
    ta.dispatchEvent(new InputEvent('input', { data: '한', inputType: 'insertCompositionText', isComposing: true }));
    ta.dispatchEvent(new KeyboardEvent('keydown', { key: 'Process', code: 'KeyG', ctrlKey: true, isComposing: true, keyCode: 229, bubbles: true, cancelable: true }));
    ta.dispatchEvent(new KeyboardEvent('keydown', { key: 'Process', code: 'KeyP', isComposing: true, keyCode: 229, bubbles: true, cancelable: true }));
    ta.dispatchEvent(new CompositionEvent('compositionend', { data: '한' }));
    const zoomAfter = ih.viewportManager.getZoom();
    const fitModeAfter = ih.viewportManager.getZoomFitMode();
    const wasm = window.__wasm;
    const beforeUndo = wasm.getTextRange(0, 0, 0, wasm.getParagraphLength(0, 0));
    ih.dispatcher.dispatch('edit:undo');
    const afterUndoLen = wasm.getParagraphLength(0, 0);
    const afterUndo = afterUndoLen > 0 ? wasm.getTextRange(0, 0, 0, afterUndoLen) : '';
    return { zoomBefore, fitModeBefore, zoomAfter, fitModeAfter, beforeUndo, afterUndo };
  });
  assert(
    imeChordUndo.fitModeBefore === 'none'
      && imeChordUndo.fitModeAfter === 'fitPage'
      && imeChordUndo.zoomAfter !== imeChordUndo.zoomBefore
      && imeChordUndo.beforeUndo === '한'
      && imeChordUndo.afterUndo === '',
    `TC13: IME 조합 중 Ctrl+G,P 실행(실제 fitPage 배율 갱신)과 기존 조합 음절 Undo 이력 보존 (${JSON.stringify(imeChordUndo)})`,
  );
});
