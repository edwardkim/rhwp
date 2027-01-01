/**
 * [#10643] 캔버스에 그린 본문과 편집 선택이 브라우저 접근성 트리에 도달하는지 검사한다.
 *
 * 화면 읽기 프로그램의 발화는 검사하지 않는다. 기본 렌더러와 CanvasKit software 렌더러에서
 * 같은 절차를 실행한다.
 */
import {
  assert, clickEditArea, closeBrowser, createNewDocument, createPage, launchBrowser, loadApp, loadHwpFile,
} from './helpers.mjs';

const FORM = 'issue5599_oracle/3191107_leave_request_form.hwpx';
const LONG = Array.from({ length: 600 }, (_, i) => `가${String(i).padStart(4, '0')}나다라 `).join('');
const compact = value => value.replace(/\s/g, '');

/** 브라우저가 보조 기술에 주는 트리에서 `#scroll-content` 아래의 노드만 문서 순서로 고른다. */
async function accessibleNodes(page) {
  const session = await page.createCDPSession();
  try {
    const { root } = await session.send('DOM.getDocument');
    const { nodeId } = await session.send('DOM.querySelector', { nodeId: root.nodeId, selector: '.page-text-layer' });
    const { node } = await session.send('DOM.describeNode', { nodeId });
    const { nodes } = await session.send('Accessibility.getFullAXTree');
    const byId = new Map(nodes.map(item => [item.nodeId, item]));
    const result = [];
    const visit = (item, path) => {
      const role = item.role?.value;
      const entry = { role, name: item.name?.value ?? '', path, ignored: item.ignored };
      if (!item.ignored) result.push(entry);
      const next = item.ignored ? path : [...path, role];
      for (const id of item.childIds ?? []) if (byId.has(id)) visit(byId.get(id), next);
    };
    const start = nodes.find(item => item.backendDOMNodeId === node.backendNodeId);
    if (start) visit(start, []);
    return result;
  } finally {
    await session.detach();
  }
}

const settle = (page, ms = 700) => page.evaluate(value => new Promise(resolve => setTimeout(resolve, value)), ms);

const input = page => page.evaluate(() => {
  const area = window.__inputHandler.textarea;
  return {
    focused: document.activeElement === area,
    value: area.value,
    start: area.selectionStart,
    end: area.selectionEnd,
    direction: area.selectionDirection,
    selected: area.value.slice(area.selectionStart, area.selectionEnd),
  };
});

const paragraph = page => page.evaluate(() => window.__wasm.getTextRange(0, 0, 0,
  window.__wasm.getParagraphLength(0, 0)));

async function press(page, key, ...modifiers) {
  for (const modifier of modifiers) await page.keyboard.down(modifier);
  await page.keyboard.press(key);
  for (const modifier of modifiers.reverse()) await page.keyboard.up(modifier);
  await settle(page, 60);
}

/** 실제 IME 경로. 브라우저가 조합 이벤트와 입력 요소의 값을 직접 만든다. */
async function compose(page, steps, commit) {
  const session = await page.createCDPSession();
  for (const text of steps) {
    await session.send('Input.imeSetComposition', {
      text, selectionStart: text.length, selectionEnd: text.length,
    });
    await settle(page, 60);
  }
  await session.send('Input.insertText', { text: commit });
  await session.detach();
  await settle(page, 200);
}

async function readsForm(page) {
  await loadHwpFile(page, FORM);
  await settle(page);
  const nodes = await accessibleNodes(page);
  const paragraphs = nodes.filter(node => node.role === 'paragraph' || node.role === 'StaticText');
  assert(paragraphs.some(node => node.name.includes('제9호')), '신청서 제목이 접근성 트리에 있다');
  const births = nodes.filter(node => node.role === 'StaticText' && compact(node.name) === '생년월일');
  assert(births.length === 2, `'생년월일' 셀 글이 둘이다 (${births.length})`);
  assert(births.every(node => node.path.includes('row') && node.path.filter(role => role === 'table').length >= 2),
    '두 셀은 중첩 표의 행·셀 아래에 있다');
}

async function readsLongParagraph(page) {
  await createNewDocument(page);
  await page.evaluate(text => {
    window.__wasm.insertText(0, 0, 0, text);
    window.__eventBus.emit('document-changed');
  }, LONG);
  await settle(page, 1200);
  const count = await page.evaluate(() => window.__wasm.pageCount);
  assert(count === 3, `긴 문단은 세 쪽이다 (${count})`);
  const joined = await page.evaluate(total => Array.from({ length: total },
    (_, at) => window.__wasm.getPageText(at).nodes.map(node => node.text).join('')).join(''), count);
  assert(joined === LONG, 'WASM의 세 쪽 글을 이으면 원문이다');

  const seen = [];
  for (let at = 0; at < count; at++) {
    await page.evaluate(index => {
      const view = window.__canvasView;
      document.querySelector('#scroll-container').scrollTop = view.getVirtualScroll().getPageOffset(index);
    }, at);
    await settle(page);
    seen.push(await page.evaluate(index =>
      document.querySelector(`[data-page-text="${index}"]`)?.textContent ?? null, at));
  }
  assert(seen.join('') === LONG, '스크롤하며 읽은 DOM도 원문과 같다');

  const before = await page.evaluate(() => {
    const element = document.querySelector('[data-page-text="2"] p');
    window.__keptParagraph = element;
    return element.getBoundingClientRect().height;
  });
  await page.evaluate(() => window.__canvasView.getViewportManager().setZoom(0.5));
  await settle(page, 1200);
  const zoomed = await page.evaluate(() => ({
    same: document.querySelector('[data-page-text="2"] p') === window.__keptParagraph,
    height: window.__keptParagraph.getBoundingClientRect().height,
    order: [...document.querySelectorAll('[data-page-text]')].map(item => Number(item.dataset.pageText)),
  }));
  assert(zoomed.same && zoomed.height < before, '확대 비율을 바꿔도 읽던 요소가 남고 위치만 바뀐다');
  assert(zoomed.order.every((value, at, all) => at === 0 || all[at - 1] < value), '쪽은 읽기 순서로 놓인다');
  await page.evaluate(() => window.__canvasView.getViewportManager().setZoom(1));
  // 끝쪽을 보던 채 이 헬퍼로 더 짧은 문서를 열면 첫 화면 확인이 실패한다(글 층과 무관한 기존 동작).
  await page.evaluate(() => { document.querySelector('#scroll-container').scrollTop = 0; });
  await settle(page, 1200);

  await loadHwpFile(page, FORM);
  await settle(page);
  const replaced = await page.evaluate(() => document.querySelector('.page-text-layer').textContent);
  assert(!replaced.includes('나다라') && replaced.includes('제9호'), '문서를 바꾸면 이전 글이 남지 않는다');
}

/** 수식·각주·머리말·캡션과 개요 제목이 브라우저 접근성 트리에서 제 역할과 순서를 갖는다. */
async function readsStructure(page) {
  await createNewDocument(page);
  const made = await page.evaluate(() => {
    const wasm = window.__wasm;
    const doc = wasm.doc;
    wasm.insertText(0, 0, 0, '앞글😀뒷글');
    doc.insertEquation(0, 0, 3, 'x over y', 1000, 0);
    const note = JSON.parse(doc.insertFootnote(0, 0, 1));
    doc.insertTextInFootnote(0, note.paraIdx ?? 0, note.controlIdx, 0, 0, '주석 글');
    doc.createHeaderFooter(0, true, 0);
    doc.insertTextInHeaderFooter(0, true, 0, 0, 0, '문서 머리말');
    window.__eventBus.emit('document-changed');
    return JSON.parse(doc.getPageTextRanges(0));
  });
  await settle(page, 1200);
  const nodes = await accessibleNodes(page);
  const at = name => nodes.findIndex(node => node.role === 'StaticText' && node.name === name);
  const header = nodes.findIndex(node => node.role === 'group' && node.name === '머리말');
  const equation = nodes.findIndex(node => node.role === 'image' && node.name === 'x over y');
  const notes = nodes.findIndex(node => node.role === 'group' && node.name === '각주');
  const order = [header, at('문서 머리말'), at('앞'), at('글😀'), equation, at('뒷글'), notes];
  assert(order.every((value, index) => value >= 0 && (index === 0 || value > order[index - 1])),
    `머리말, 문장 속 수식과 각주 번호, 각주가 읽는 순서로 있다 (${order.join(',')}) ${JSON.stringify(made.regions.map(item => item.key))}`);
  assert(nodes.filter(node => node.role === 'StaticText' && node.name.includes('주석 글')).length === 1,
    '각주 글은 한 번만 있다');
  assert(!nodes.some(node => node.role === 'note'), '모두 읽은 쪽에는 누락 안내가 없다');
}

/** 찾아가기의 제목 목록에서 키보드만으로 제목을 골라 이동한다. */
async function movesByHeading(page) {
  await loadHwpFile(page, 'hwpspec.hwp');
  await clickEditArea(page);
  await page.keyboard.down('Alt');
  await page.keyboard.press('g');
  await page.keyboard.up('Alt');
  await page.waitForSelector('.goto-dialog-body', { timeout: 10_000 });
  await page.evaluate(() => document.querySelectorAll('.goto-tab-btn')[1].focus());
  await page.keyboard.press('Enter');
  await page.waitForFunction(() => document.activeElement?.className === 'goto-heading-list');
  const target = await page.evaluate(() => {
    const entries = window.__wasm.getOutline();
    const index = entries.findIndex(entry => entry.title.includes('문서 요약'));
    const list = document.querySelector('.goto-heading-list');
    list.selectedIndex = index - 1;
    return { ...entries[index], count: entries.length, options: list.options.length };
  });
  await page.keyboard.press('ArrowDown');
  assert(target.count > 0 && target.options === target.count, `제목 ${target.count}개가 모두 있다`);
  await page.keyboard.press('Enter');
  await page.waitForSelector('.modal-overlay', { hidden: true, timeout: 10_000 });
  await settle(page, 600);
  const state = await page.evaluate(() => {
    const at = window.__inputHandler.getCursorPosition();
    const view = document.getElementById('scroll-container').getBoundingClientRect();
    const caret = document.querySelector('.caret').getBoundingClientRect();
    return { at, top: caret.top, bottom: caret.bottom, view: [view.top, view.bottom] };
  });
  assert(state.at.sectionIndex === target.section && state.at.paragraphIndex === target.paragraph,
    `고른 제목 문단에 커서가 있다 (${JSON.stringify(state.at)})`);
  assert(state.top >= state.view[0] && state.bottom <= state.view[1] + 1,
    `이동한 제목이 화면 안에 있다 (${JSON.stringify(state)})`);
}

async function followsSelection(page) {
  await createNewDocument(page);
  await clickEditArea(page);
  await page.keyboard.type('Hello 가😀나', { delay: 5 });
  await settle(page, 200);
  assert(await paragraph(page) === 'Hello 가😀나', '입력한 글이 문서와 같다');
  await press(page, 'Home', 'Control');
  let state = await input(page);
  assert(state.focused && state.value === 'Hello 가😀나' && state.start === 0 && state.end === 0,
    `Ctrl+Home 뒤 입력 요소에 문단과 캐럿이 있다 (${JSON.stringify(state)})`);
  await press(page, 'End', 'Shift');
  state = await input(page);
  assert(state.selected === 'Hello 가😀나' && state.end === 10 && state.direction === 'forward',
    `Shift+End 선택은 UTF-16 0~10이다 (${JSON.stringify(state)})`);
  await press(page, 'ArrowRight');
  await press(page, 'ArrowLeft', 'Shift');
  await press(page, 'ArrowLeft', 'Shift');
  state = await input(page);
  assert(state.selected === '😀나' && state.direction === 'backward', `역방향 선택과 이모지 (${JSON.stringify(state)})`);

  await page.keyboard.type('X');
  await settle(page, 200);
  assert(await paragraph(page) === 'Hello 가X', '비춘 선택 위에 입력해도 선택한 글만 바뀐다');
  // 선택 삭제와 글자 입력은 각각 한 번의 편집이다.
  await press(page, 'KeyZ', 'Control');
  await press(page, 'KeyZ', 'Control');
  assert(await paragraph(page) === 'Hello 가😀나', '실행 취소 뒤 문서가 돌아온다');
  state = await input(page);
  assert(state.value === 'Hello 가😀나', '실행 취소 뒤 입력 요소도 같은 문단이다');

  await press(page, 'Home');
  await compose(page, ['ㅎ', '하', '한'], '한');
  assert(await paragraph(page) === '한Hello 가😀나', `문단 앞의 한글 조합 (${await paragraph(page)})`);
  await compose(page, ['ㄱ', '그', '글'], '글');
  assert(await paragraph(page) === '한글Hello 가😀나', `이어지는 한글 조합 (${await paragraph(page)})`);
  await press(page, 'Home');
  await press(page, 'ArrowRight', 'Shift');
  await press(page, 'ArrowRight', 'Shift');
  await compose(page, ['ㅁ', '무', '문'], '문');
  assert(await paragraph(page) === '문Hello 가😀나', `선택을 바꾸는 한글 조합 (${await paragraph(page)})`);
  state = await input(page);
  assert(state.value === '문Hello 가😀나' && state.start === 1 && state.end === 1, '조합 뒤 캐럿이 이어진다');

  await press(page, 'End');
  await press(page, 'Backspace');
  await press(page, 'Backspace');
  assert(await paragraph(page) === '문Hello 가', 'Backspace는 이모지를 한 번에 지운다');
  await press(page, 'Enter');
  await page.keyboard.type('둘');
  await settle(page, 200);
  await press(page, 'Home', 'Control', 'Shift');
  state = await input(page);
  assert(state.selected === '문Hello 가\n둘' && state.direction === 'backward',
    `두 문단에 걸친 역방향 선택 (${JSON.stringify(state)})`);
  await settle(page);
  const texts = (await accessibleNodes(page)).filter(node => node.role === 'StaticText').map(node => node.name);
  assert(texts[0] === '문Hello 가' && texts[1] === '둘', `편집한 글이 본문 트리에 반영된다 (${JSON.stringify(texts)})`);
}

const browser = await launchBrowser();
try {
  for (const search of ['', '?renderer=skia&canvaskitSurface=software']) {
    console.log(`\n[${search || '기본 렌더러'}]`);
    const page = await createPage(browser);
    await loadApp(page, search);
    for (const step of [readsForm, readsLongParagraph, readsStructure, movesByHeading, followsSelection]) await step(page);
    await page.close();
  }
} catch (error) {
  console.error(error);
  process.exitCode = 1;
} finally {
  await closeBrowser(browser);
}
