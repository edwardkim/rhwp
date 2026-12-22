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
    for (const step of [readsForm, readsLongParagraph, followsSelection]) await step(page);
    await page.close();
  }
} catch (error) {
  console.error(error);
  process.exitCode = 1;
} finally {
  await closeBrowser(browser);
}
