/**
 * E2E 테스트 — 한컴 2022 단축키 번들(오타 수정 · 미배선 chord 복구 · 신규 매핑 · IME/상태 보호)
 *
 * 검증 항목:
 * 1. 두벌식 오타 수정: Alt+L('ㅣ')만 글자 모양을 열고 Alt+F('ㄹ')는 오발동하지 않는다;
 *    Ctrl+G,P('ㅔ')만 쪽 맞춤을 실행하고 'ㅍ'은 오발동하지 않는다
 * 2. 미배선 chord 복구 및 상태 보호: Ctrl+K,E(누름틀), Ctrl+M,T(표 만들기), Ctrl+M,E(미주),
 *    수정자 단독 키 유지, Escape 취소
 * 3. 신규 한컴 2022 단축키: Alt+Shift+P(위 첨자), Alt+Shift+S(아래 첨자),
 *    Ctrl+F10(문자표), Ctrl+Shift+Insert(문단 번호 토글)
 * 4. 부정 회귀: Ctrl+Shift+Delete가 선택 텍스트를 삭제하지 않는다
 * 5. 표 개체 선택 / F5 셀 블록에서 'P'가 선택 해제 없이 속성 대화상자를 연다
 */

import { runTest, createNewDocument, assert } from './helpers.mjs';

process.env.VITE_URL = process.env.VITE_URL || 'http://localhost:7700';

const settle = (page, ms = 220) => page.evaluate((delay) => new Promise((r) => setTimeout(r, delay)), ms);

const closeWelcomeModal = async (page) => {
  await page.evaluate(() => document.querySelector('.modal-overlay .dialog-btn-primary')?.click());
  await settle(page, 150);
};

const getOpenDialogState = (page) => page.evaluate(() => {
  const overlays = [...document.querySelectorAll('.modal-overlay, .dialog-overlay, [role="dialog"]')];
  const visible = overlays.filter((el) => {
    if (!(el instanceof HTMLElement)) return false;
    const style = window.getComputedStyle(el);
    return style.display !== 'none' && style.visibility !== 'hidden';
  });
  const top = visible[visible.length - 1] ?? null;
  const titleEl = top?.querySelector('.dialog-title') ?? null;
  const rawTitle = titleEl ? (titleEl.textContent ?? '').replace(/\u00D7/g, '').trim() : '';
  const activeTab = top?.querySelector('.dialog-tab.active')?.getAttribute('data-tab') ?? null;
  const hasQuickTableGrid = Boolean(document.querySelector('[data-row="0"][data-col="0"]'));
  return {
    open: Boolean(top) || hasQuickTableGrid,
    title: rawTitle,
    activeTab,
    hasQuickTableGrid,
  };
});

const hasOpenDialog = async (page) => (await getOpenDialogState(page)).open;

const pressCombo = async (page, modifiers, key) => {
  for (const mod of modifiers) await page.keyboard.down(mod);
  await page.keyboard.press(key);
  for (const mod of [...modifiers].reverse()) await page.keyboard.up(mod);
  await settle(page, 200);
};

const closeAnyModal = async (page) => {
  await page.keyboard.press('Escape');
  await settle(page, 120);
  await page.evaluate(() => {
    const closeBtn = document.querySelector('.modal-overlay .dialog-close, .modal-overlay .dialog-btn-cancel, .modal-overlay button');
    if (closeBtn instanceof HTMLElement) closeBtn.click();
    // TableCreateDialog 투명 오버레이(z-index:9998) 닫기
    for (const el of document.querySelectorAll('body > div')) {
      if (el instanceof HTMLElement && el.style.zIndex === '9998') el.click();
    }
  });
  await settle(page, 150);
};

runTest('한컴 2022 단축키 번들 E2E', async ({ page }) => {
  await createNewDocument(page);
  await closeWelcomeModal(page);
  await page.evaluate(() => window.__inputHandler.focus());
  await settle(page, 150);

  // ── TC1: 두벌식 오타 수정 검증 (Alt+L='ㅣ' vs Alt+F='ㄹ', Ctrl+G,P='ㅔ' vs 'ㅍ') ──
  // 글자 모양 대화상자는 선택 영역이 있어야 열린다(format.ts:260).
  await page.keyboard.type('가', { delay: 20 });
  await settle(page, 150);
  await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 });
    ih.cursor.setAnchor();
    ih.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 1 });
    ih.updateCaret();
    ih.updateSelection();
  });
  await settle(page, 120);
  const dubeolsikAltF = await page.evaluate(() => {
    const ih = window.__inputHandler;
    const ev = new KeyboardEvent('keydown', { key: 'ㄹ', code: 'KeyF', altKey: true, bubbles: true, cancelable: true });
    ih.textarea.dispatchEvent(ev);
    return ev.defaultPrevented;
  });
  await settle(page, 150);
  assert(!dubeolsikAltF && !(await hasOpenDialog(page)), 'TC1: 두벌식 Alt+F(ㄹ)가 글자 모양으로 오발동하지 않음');

  await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.textarea.dispatchEvent(new KeyboardEvent('keydown', { key: 'ㅣ', code: 'KeyL', altKey: true, bubbles: true, cancelable: true }));
  });
  await settle(page, 250);
  const charShapeDlg = await getOpenDialogState(page);
  assert(
    charShapeDlg.open && (charShapeDlg.title.includes('글자 모양') || charShapeDlg.title.includes('Character Formatting')),
    `TC1: 두벌식 Alt+L(ㅣ)로 글자 모양 대화상자 열림 (got ${JSON.stringify(charShapeDlg)})`,
  );
  await closeAnyModal(page);
  await createNewDocument(page);
  await closeWelcomeModal(page);
  await page.evaluate(() => window.__inputHandler.focus());
  await settle(page, 150);

  // Ctrl+G, P: 'ㅍ'은 무시되고 'ㅔ'가 쪽 맞춤을 실행한다
  const dispatchedG = await page.evaluate(() => {
    const ih = window.__inputHandler;
    const orig = ih.dispatcher.dispatch.bind(ih.dispatcher);
    const seen = [];
    ih.dispatcher.dispatch = (id, params) => {
      seen.push(id);
      return orig(id, params);
    };
    try {
      ih.textarea.dispatchEvent(new KeyboardEvent('keydown', { key: 'g', code: 'KeyG', ctrlKey: true, bubbles: true, cancelable: true }));
      ih.textarea.dispatchEvent(new KeyboardEvent('keydown', { key: 'ㅍ', bubbles: true, cancelable: true }));
      ih.textarea.dispatchEvent(new KeyboardEvent('keydown', { key: 'g', code: 'KeyG', ctrlKey: true, bubbles: true, cancelable: true }));
      ih.textarea.dispatchEvent(new KeyboardEvent('keydown', { key: 'ㅔ', bubbles: true, cancelable: true }));
      return seen;
    } finally {
      ih.dispatcher.dispatch = orig;
    }
  });
  assert(
    JSON.stringify(dispatchedG) === JSON.stringify(['view:zoom-fit-page']),
    `TC1: Ctrl+G,P에서 두벌식 'ㅍ'은 무시되고 'ㅔ'만 view:zoom-fit-page 실행 (got ${JSON.stringify(dispatchedG)})`,
  );

  // ── TC2: 미배선 chord(Ctrl+K,E · Ctrl+M,T · Ctrl+M,E) + 수정자 보호(Ctrl+M→Ctrl+S/F) + Escape 취소 ──
  await page.evaluate(() => window.__inputHandler.focus());
  await pressCombo(page, ['Control'], 'k');
  // Control 단독 keydown이 대기를 깨지 않는지 확인 후 무수정자 'e' 입력
  await page.keyboard.down('Control');
  await page.keyboard.up('Control');
  await page.keyboard.press('e');
  await settle(page, 250);
  const fieldDlg = await getOpenDialogState(page);
  assert(
    fieldDlg.open && (fieldDlg.title.includes('필드 입력') || fieldDlg.title.includes('Insert Field')),
    `TC2: Ctrl+K → Control 단독 → E 로 필드 입력(insert:field) 대화상자 열림 (got ${JSON.stringify(fieldDlg)})`,
  );
  await closeAnyModal(page);
  await page.evaluate(() => window.__inputHandler.focus());

  // Ctrl+M 직후 Ctrl+S는 page:hide가 아니라 file:save, Ctrl+F는 비활성 table:formula가 아니라 edit:find로 가야 한다
  const chordVsPrimary = await page.evaluate(() => {
    const ih = window.__inputHandler;
    const orig = ih.dispatcher.dispatch.bind(ih.dispatcher);
    const seen = [];
    ih.dispatcher.dispatch = (id) => { seen.push(id); };
    try {
      ih.textarea.dispatchEvent(new KeyboardEvent('keydown', { key: 'm', code: 'KeyM', ctrlKey: true, bubbles: true, cancelable: true }));
      ih.textarea.dispatchEvent(new KeyboardEvent('keydown', { key: 's', code: 'KeyS', ctrlKey: true, bubbles: true, cancelable: true }));
      ih.textarea.dispatchEvent(new KeyboardEvent('keydown', { key: 'm', code: 'KeyM', ctrlKey: true, bubbles: true, cancelable: true }));
      ih.textarea.dispatchEvent(new KeyboardEvent('keydown', { key: 'f', code: 'KeyF', ctrlKey: true, bubbles: true, cancelable: true }));
      return seen;
    } finally {
      ih.dispatcher.dispatch = orig;
    }
  });
  assert(
    JSON.stringify(chordVsPrimary) === JSON.stringify(['file:save', 'edit:find']),
    `TC2: Ctrl+M 직후 Ctrl+S/Ctrl+F는 저장·찾기로 유지 (got ${JSON.stringify(chordVsPrimary)})`,
  );

  // Ctrl+M → Escape → 't' 는 표 대화상자 대신 일반 글자 't'로 입력돼야 한다
  await pressCombo(page, ['Control'], 'm');
  await page.keyboard.press('Escape');
  await settle(page, 120);
  await page.keyboard.type('t', { delay: 20 });
  await settle(page, 150);
  const afterEscChord = await page.evaluate(() => {
    const wasm = window.__wasm;
    const len = wasm.getParagraphLength(0, 0);
    return len > 0 ? wasm.getTextRange(0, 0, 0, len) : '';
  });
  assert(
    !(await hasOpenDialog(page)) && afterEscChord === 't',
    `TC2: Ctrl+M → Escape 후 chord 취소되어 일반 입력 't' 진행 (got ${JSON.stringify(afterEscChord)})`,
  );

  // Ctrl+M, T → 표 만들기 대화상자
  await pressCombo(page, ['Control'], 'm');
  await page.keyboard.press('t');
  await settle(page, 250);
  const tableDlg = await getOpenDialogState(page);
  assert(
    tableDlg.open && (tableDlg.hasQuickTableGrid || tableDlg.title.includes('표 만들기') || tableDlg.title.includes('Insert Table')),
    `TC2: Ctrl+M, T 로 표 만들기 대화상자 열림 (got ${JSON.stringify(tableDlg)})`,
  );
  await closeAnyModal(page);
  await page.evaluate(() => window.__inputHandler.focus());

  // Ctrl+M, E → 미주 삽입 및 편집 모드 진입 (각주가 아닌 endnote임을 정확히 확인)
  await pressCombo(page, ['Control'], 'm');
  await page.keyboard.press('e');
  await settle(page, 250);
  const endnoteState = await page.evaluate(() => {
    const ih = window.__inputHandler;
    const inNote = ih.cursor.isInFootnote();
    const info = inNote
      ? ih.wasm.getNoteEditInfo(ih.cursor.fnSectionIdx, ih.cursor.fnParaIdx, ih.cursor.fnControlIdx)
      : null;
    return { inNote, kind: info?.kind ?? null, ok: info?.ok ?? false };
  });
  assert(
    endnoteState.inNote && endnoteState.ok && endnoteState.kind === 'endnote',
    `TC2: Ctrl+M, E 로 미주(endnote) 삽입 및 주석 편집 모드 진입 (got ${JSON.stringify(endnoteState)})`,
  );
  await page.keyboard.press('Escape');
  await settle(page, 200);

  // ── TC3: Ctrl+F10(문자표), Alt+Shift+P/S(위·아래 첨자), Ctrl+Shift+Insert(문단 번호) ──
  await createNewDocument(page);
  await closeWelcomeModal(page);
  await page.evaluate(() => window.__inputHandler.focus());
  await settle(page, 150);

  await pressCombo(page, ['Control'], 'F10');
  await settle(page, 250);
  const symbolsDlg = await getOpenDialogState(page);
  assert(
    symbolsDlg.open && (symbolsDlg.title.includes('문자표') || symbolsDlg.title.includes('Insert symbol')),
    `TC3: Ctrl+F10 으로 문자표 대화상자 열림 (got ${JSON.stringify(symbolsDlg)})`,
  );
  await closeAnyModal(page);
  await page.evaluate(() => window.__inputHandler.focus());

  // 위 첨자(Alt+Shift+P) · 아래 첨자(Alt+Shift+S) · 문단 번호(Ctrl+Shift+Insert) 디스패치 및 적용 확인
  await page.keyboard.type('H2O', { delay: 20 });
  await settle(page, 150);
  const fmtResult = await page.evaluate(() => {
    const ih = window.__inputHandler;
    // '2' 선택 (1..2)
    ih.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 1 });
    ih.cursor.setAnchor();
    ih.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 2 });
    ih.updateCaret();
    ih.updateSelection();
    ih.textarea.dispatchEvent(new KeyboardEvent('keydown', { key: 's', code: 'KeyS', altKey: true, shiftKey: true, bubbles: true, cancelable: true }));
    const subShape = ih.wasm.getCharPropertiesAt(0, 0, 1);

    // 'O' 선택 (2..3) 후 위 첨자 적용
    ih.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 2 });
    ih.cursor.setAnchor();
    ih.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 3 });
    ih.updateCaret();
    ih.updateSelection();
    ih.textarea.dispatchEvent(new KeyboardEvent('keydown', { key: 'p', code: 'KeyP', altKey: true, shiftKey: true, bubbles: true, cancelable: true }));
    const supShape = ih.wasm.getCharPropertiesAt(0, 0, 2);

    // Ctrl+Shift+Insert 문단 번호 토글 (None → Number → None)
    const beforePara = ih.wasm.getParaPropertiesAt(0, 0);
    ih.cursor.clearSelection();
    ih.textarea.dispatchEvent(new KeyboardEvent('keydown', { key: 'Insert', code: 'Insert', ctrlKey: true, shiftKey: true, bubbles: true, cancelable: true }));
    const afterPara = ih.wasm.getParaPropertiesAt(0, 0);
    ih.textarea.dispatchEvent(new KeyboardEvent('keydown', { key: 'Insert', code: 'Insert', ctrlKey: true, shiftKey: true, bubbles: true, cancelable: true }));
    const toggledBackPara = ih.wasm.getParaPropertiesAt(0, 0);
    return { subShape, supShape, beforePara, afterPara, toggledBackPara };
  });
  assert(
    fmtResult.subShape?.subscript === true,
    `TC3: Alt+Shift+S 로 아래 첨자 적용 (${JSON.stringify(fmtResult.subShape)})`,
  );
  assert(
    fmtResult.supShape?.superscript === true,
    `TC3: Alt+Shift+P 로 위 첨자 적용 (${JSON.stringify(fmtResult.supShape)})`,
  );
  assert(
    fmtResult.beforePara?.headType === 'None'
      && fmtResult.afterPara?.headType === 'Number'
      && fmtResult.toggledBackPara?.headType === 'None',
    `TC3: Ctrl+Shift+Insert 로 문단 번호 headType None→Number→None 토글 (got ${JSON.stringify({ before: fmtResult.beforePara?.headType, after: fmtResult.afterPara?.headType, back: fmtResult.toggledBackPara?.headType })})`,
  );

  // ── TC4: 부정 회귀 — Ctrl+Shift+Delete가 선택/본문 텍스트를 삭제하지 않는다 ──
  await createNewDocument(page);
  await closeWelcomeModal(page);
  await page.evaluate(() => window.__inputHandler.focus());
  await page.keyboard.type('보존할글자', { delay: 20 });
  await settle(page, 150);
  const afterCtrlShiftDel = await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 });
    ih.cursor.setAnchor();
    ih.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: 2 });
    ih.updateSelection();
    ih.textarea.dispatchEvent(new KeyboardEvent('keydown', { key: 'Delete', code: 'Delete', ctrlKey: true, shiftKey: true, bubbles: true, cancelable: true }));
    const len = ih.wasm.getParagraphLength(0, 0);
    return len > 0 ? ih.wasm.getTextRange(0, 0, 0, len) : '';
  });
  assert(
    afterCtrlShiftDel === '보존할글자',
    `TC4: Ctrl+Shift+Delete 가 Ctrl+Delete 단어 삭제로 오동작하지 않음 (got ${JSON.stringify(afterCtrlShiftDel)})`,
  );

  // ── TC5: F5 셀 블록 P(셀 속성) & 표 개체 선택 P(개체 속성) ──
  const tableReady = await page.evaluate(() => {
    const ih = window.__inputHandler;
    ih.cursor.clearSelection();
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
  assert(tableReady, 'TC5: 표 셀 진입');

  // 표 셀 내부에서 Ctrl+M, E 는 외부 본문에 미주를 잘못 삽입하지 않아야 한다
  await pressCombo(page, ['Control'], 'm');
  await page.keyboard.press('e');
  await settle(page, 180);
  const inEndnoteFromCell = await page.evaluate(() => window.__inputHandler.cursor.isInFootnote());
  assert(!inEndnoteFromCell, 'TC5: 표 셀 내부 Ctrl+M, E 는 본문 미주 오삽입 없이 차단됨');

  // F5 셀 블록 → Ctrl+Shift+Delete 는 선택 유지 무동작, 'P' → 셀 속성 대화상자('cell' 탭) 열림
  await page.keyboard.press('F5');
  await settle(page, 150);
  await page.evaluate(() => {
    window.__inputHandler.textarea.dispatchEvent(
      new KeyboardEvent('keydown', { key: 'Delete', code: 'Delete', ctrlKey: true, shiftKey: true, bubbles: true, cancelable: true }),
    );
  });
  await settle(page, 120);
  assert(
    await page.evaluate(() => window.__inputHandler.cursor.isInCellSelectionMode()),
    'TC5: F5 셀 블록에서 Ctrl+Shift+Delete가 셀 선택을 해제하지 않음',
  );
  await page.keyboard.press('p');
  await settle(page, 250);
  const cellPropsDlg = await getOpenDialogState(page);
  assert(
    cellPropsDlg.open
      && (cellPropsDlg.title.includes('표/셀 속성') || cellPropsDlg.title.includes('Table/Cell Properties'))
      && cellPropsDlg.activeTab === 'cell',
    `TC5: F5 셀 블록에서 P 키로 표/셀 속성(cell 탭) 대화상자 열림 (got ${JSON.stringify(cellPropsDlg)})`,
  );
  await closeAnyModal(page);

  // 표 개체 선택(Escape × 2) → Ctrl+Shift+Delete 로 표가 삭제되지 않고, 'P' 로 속성 대화상자('basic' 표 탭) 열림
  await page.evaluate(() => window.__inputHandler.focus());
  await page.keyboard.press('Escape');
  await settle(page, 120);
  await page.keyboard.press('Escape');
  await settle(page, 150);
  assert(
    await page.evaluate(() => window.__inputHandler.cursor.isInTableObjectSelection()),
    'TC5: 표 개체 선택 모드 진입',
  );
  await page.evaluate(() => {
    window.__inputHandler.textarea.dispatchEvent(
      new KeyboardEvent('keydown', { key: 'Delete', code: 'Delete', ctrlKey: true, shiftKey: true, bubbles: true, cancelable: true }),
    );
  });
  await settle(page, 150);
  assert(
    await page.evaluate(() => window.__inputHandler.cursor.isInTableObjectSelection()),
    'TC5: 표 개체 선택 상태에서 Ctrl+Shift+Delete가 표를 삭제하지 않음',
  );
  await page.keyboard.press('p');
  await settle(page, 250);
  const tablePropsDlg = await getOpenDialogState(page);
  assert(
    tablePropsDlg.open
      && (tablePropsDlg.title.includes('표/셀 속성') || tablePropsDlg.title.includes('Table/Cell Properties'))
      && tablePropsDlg.activeTab === 'basic',
    `TC5: 표 개체 선택 상태에서 P 키로 표/셀 속성(basic 표 탭) 대화상자 열림 (got ${JSON.stringify(tablePropsDlg)})`,
  );
  await closeAnyModal(page);
});
