import test from 'node:test';
import assert from 'node:assert/strict';
import {
  readWholePageText,
  scalarToUtf16,
  utf16ToScalar,
  type PageText,
  type PageTextCellLayout,
  type PageTextNode,
  type PageTextRegion,
} from '../src/core/page-text.ts';
import { buildPageTextTree, pageTextShape } from '../src/view/page-text-tree.ts';
import { PageTextAccessibility } from '../src/view/page-text-accessibility.ts';

const layout = (row: number, column: number, extra: Partial<PageTextCellLayout> = {}): PageTextCellLayout =>
  ({ row, column, rowSpan: 1, columnSpan: 1, rowCount: 2, columnCount: 2, ...extra });

function node(text: string, paragraph: number, path: [number, number, number][] = [], layouts: PageTextCellLayout[] = []): PageTextNode {
  const cellPath = path.map(([control, cell, itsParagraph]) => ({ control, cell, paragraph: itsParagraph }));
  const at = (scalarOffset: number) => ({ section: 0, paragraph, scalarOffset, cellPath });
  return {
    key: [`s0:p${paragraph}`, ...path.map(([c, cell, p]) => `t${c}:c${cell}:p${p}`)].join(':'),
    start: at(0), end: at([...text].length), text, textComplete: true,
    pageBounds: [{ x: 10, y: 20, width: 30, height: 12 }], cellLayouts: layouts,
    fragment: {
      paragraphLength: [...text].length, continuedFromPreviousPage: false, continuesOnNextPage: false,
      repeatedHeader: false, inlineOffsets: [],
    },
  };
}

const page = (nodes: PageTextNode[], extra: Partial<PageText> = {}): PageText =>
  ({ page: 0, nodes, complete: true, truncated: false, limitations: [], nextNodeOffset: null, ...extra });

test('스칼라와 UTF-16 위치를 한글·이모지·결합 문자에서 왕복한다', () => {
  const text = '가😀e\u0301나👩‍💻';
  const scalars = [...text].length;
  for (let scalar = 0; scalar <= scalars; scalar++) {
    assert.equal(utf16ToScalar(text, scalarToUtf16(text, scalar)), scalar);
  }
  assert.equal(scalarToUtf16(text, 2), 3);
  assert.equal(utf16ToScalar(text, 2), null, '서로게이트 쌍의 가운데');
  assert.equal(utf16ToScalar(text, text.length + 1), null);
  assert.equal(scalarToUtf16(text, scalars + 5), text.length);
});

test('한도에 걸린 쪽은 이어 읽어 하나로 만들고 해소된 한도는 뺀다', () => {
  const offsets: number[] = [];
  const whole = readWholePageText(offset => {
    offsets.push(offset);
    return offset === 0
      ? page([node('가', 0)], { complete: false, truncated: true, limitations: ['nodeLimit', 'notes'], nextNodeOffset: 1 })
      : page([node('나', 1)], { complete: false, limitations: ['notes'] });
  });
  assert.deepEqual(offsets, [0, 1]);
  assert.deepEqual(whole.nodes.map(value => value.text), ['가', '나']);
  assert.deepEqual(whole.limitations, ['notes']);
  assert.equal(whole.truncated, false);
  assert.equal(whole.complete, false);
});

test('이어 읽을 위치가 늘지 않는 응답에서 멈추고 한도를 남긴다', () => {
  let calls = 0;
  const whole = readWholePageText(() => {
    calls++;
    return page([node('가', 0)], { complete: false, truncated: true, limitations: ['nodeLimit'], nextNodeOffset: 1 });
  });
  assert.equal(calls, 2);
  assert.deepEqual(whole.limitations, ['nodeLimit']);
  assert.equal(whole.truncated, true);
});

test('중첩 표는 바깥 셀 안에 놓이고 행·열은 번호 순서를 따른다', () => {
  const outer = (column: number) => layout(1, column);
  const blocks = buildPageTextTree([
    node('제목', 0),
    node('왼쪽 이름', 1, [[0, 3, 0], [0, 0, 0]], [outer(0), layout(0, 0, { columnSpan: 2 })]),
    node('오른쪽 이름', 1, [[0, 4, 0], [0, 0, 0]], [outer(1), layout(0, 0)]),
    node('첫 행', 1, [[0, 0, 0]], [layout(0, 0)]),
    node('끝', 2),
  ]);
  assert.deepEqual(blocks.map(block => block.kind), ['paragraph', 'table', 'paragraph']);
  const table = blocks[1];
  assert.ok(table.kind === 'table');
  assert.deepEqual(table.rows.map(row => [row.row, row.cells.length]), [[0, 1], [1, 2]]);
  const nested = table.rows[1].cells[0].blocks[0];
  assert.ok(nested.kind === 'table');
  assert.equal(nested.rows[0].cells[0].layout.columnSpan, 2);
  const leaf = nested.rows[0].cells[0].blocks[0];
  assert.ok(leaf.kind === 'paragraph' && leaf.node.text === '왼쪽 이름');
});

test('글상자 안의 양식은 표를 만들지 않고 글상자가 놓인 칸에서 읽는다', () => {
  const position = { section: 0, paragraph: 0, scalarOffset: 0,
    cellPath: [{ control: 0, cell: 0, paragraph: 0 }, { control: 1, cell: 0, paragraph: 0 }] };
  const blocks = buildPageTextTree([node('칸', 0, [[0, 0, 0]], [layout(0, 0)])], [{
    kind: 'form', key: 'form', nodeIndex: 1, items: [], pageBounds: [],
    anchor: { position, control: 0, inline: true, cellLayouts: [layout(0, 0)] },
  }]);
  assert.equal(blocks.length, 1);
  assert.ok(blocks[0].kind === 'table');
  assert.deepEqual(blocks[0].rows[0].cells[0].blocks.map(block => block.kind), ['paragraph', 'region']);
});

test('구조 비교는 글이 아니라 표 구성과 빈 문단 여부만 본다', () => {
  const shape = (nodes: PageTextNode[]) => pageTextShape(buildPageTextTree(nodes));
  const cell = (text: string, extra = {}) => node(text, 0, [[0, 0, 0]], [layout(0, 0, extra)]);
  assert.equal(shape([cell('가')]), shape([cell('나다')]));
  assert.notEqual(shape([cell('가')]), shape([cell('')]));
  assert.notEqual(shape([cell('가')]), shape([cell('가', { columnSpan: 2 })]));
});

class FakeElement {
  children: FakeElement[] = [];
  parentElement: FakeElement | null = null;
  attributes = new Map<string, string>();
  dataset: Record<string, string> = {};
  style: Record<string, string> = {};
  className = '';
  private own = '';
  readonly tag: string;
  constructor(tag: string) { this.tag = tag; }
  get textContent(): string { return this.own + this.children.map(child => child.textContent).join(''); }
  set textContent(value: string) { this.own = value; this.children = []; }
  id = '';
  removeAttribute(name: string): void { this.attributes.delete(name); }
  setAttribute(name: string, value: string): void { this.attributes.set(name, value); }
  getAttribute(name: string): string | null { return this.attributes.get(name) ?? null; }
  append(...items: (FakeElement | string)[]): void {
    for (const item of items) {
      if (typeof item !== 'string') { this.insertBefore(item, null); continue; }
      const text = new FakeElement('#text');
      text.textContent = item;
      this.insertBefore(text, null);
    }
  }
  replaceChildren(...items: (FakeElement | string)[]): void {
    this.own = '';
    for (const child of this.children) child.parentElement = null;
    this.children = [];
    this.append(...items);
  }
  insertBefore(item: FakeElement, before: FakeElement | null): void {
    item.remove();
    this.children.splice(before ? this.children.indexOf(before) : this.children.length, 0, item);
    item.parentElement = this;
  }
  remove(): void {
    if (!this.parentElement) return;
    this.parentElement.children = this.parentElement.children.filter(child => child !== this);
    this.parentElement = null;
  }
}

function layer(t: { after: (work: () => void) => void }, read: (page: number) => PageText | null | Promise<PageText | null>) {
  const previous = globalThis.document;
  (globalThis as { document: unknown }).document = { createElement: (tag: string) => new FakeElement(tag) };
  t.after(() => { (globalThis as { document: unknown }).document = previous; });
  const queue: (() => void)[] = [];
  const text = new PageTextAccessibility({
    read,
    place: index => ({ left: '0px', top: `${index * 100}px`, width: 100, height: 90, scale: 2 }),
    pageLabel: index => `${index + 1}쪽`,
    regionName: kind => `<${kind}>`,
    limitationNote: () => '누락 있음',
    schedule: work => {
      queue.push(work);
      return () => { queue.splice(queue.indexOf(work), 1); };
    },
    onError: () => {},
  });
  return {
    text,
    root: text.element as unknown as FakeElement,
    flush: () => { while (queue.length) queue.shift()!(); },
  };
}

test('보이는 쪽을 먼저 읽어도 DOM은 쪽 순서이고 벗어난 쪽은 사라진다', t => {
  const reads: number[] = [];
  const { text, root, flush } = layer(t, index => {
    reads.push(index);
    return page([node(`${index}쪽 글`, index)]);
  });
  text.show([2, 1, 3]);
  flush();
  assert.deepEqual(reads, [2, 1, 3]);
  assert.deepEqual(root.children.map(child => child.textContent), ['1쪽 글', '2쪽 글', '3쪽 글']);
  text.show([3, 4]);
  flush();
  assert.deepEqual(reads, [2, 1, 3, 4], '이미 읽은 쪽은 스크롤로 다시 읽지 않는다');
  assert.deepEqual(root.children.map(child => child.attributes.get('aria-label')), ['4쪽', '5쪽']);
});

test('편집 뒤 구조가 같으면 문단 요소를 유지하고 글만 바꾼다', t => {
  let words = ['가', '나'];
  const { text, root, flush } = layer(t, () => page(words.map((word, index) => node(word, index))));
  text.show([0]);
  flush();
  const [first, second] = root.children[0].children;
  words = ['가', '나다😀'];
  text.invalidate();
  assert.equal(second.textContent, '나', '새 글이 준비될 때까지 이전 글을 남긴다');
  flush();
  assert.equal(root.children[0].children[0], first);
  assert.equal(root.children[0].children[1], second);
  assert.equal(second.textContent, '나다😀');
});

test('문서를 바꾸면 이전 글이 바로 사라지고 예약한 조회도 실행되지 않는다', t => {
  let reads = 0;
  const { text, root, flush } = layer(t, () => { reads++; return page([node('이전', 0)]); });
  text.show([0]);
  flush();
  text.invalidate();
  text.clear();
  assert.equal(root.children.length, 0);
  flush();
  assert.equal(reads, 1);
});

test('누락 안내는 제한이 있을 때만 쪽 끝에 놓인다', t => {
  let limitations: string[] = ['headersFooters'];
  const { text, root, flush } = layer(t, () => page([node('본문', 0)], { limitations }));
  text.show([0]);
  flush();
  assert.equal(root.children[0].children.at(-1)?.attributes.get('role'), 'note');
  limitations = [];
  text.invalidate();
  flush();
  assert.equal(root.children[0].textContent, '본문');
});

test('조회에 실패한 쪽은 옛 글을 남기지 않고 다음 변경까지 다시 시도하지 않는다', t => {
  let fail = false;
  let reads = 0;
  const { text, root, flush } = layer(t, () => {
    reads++;
    if (fail) throw new Error('범위 초과');
    return page([node('본문', 0)]);
  });
  text.show([0]);
  flush();
  fail = true;
  text.invalidate();
  flush();
  assert.equal(root.textContent, '');
  assert.equal(reads, 2);
  fail = false;
  text.invalidate();
  flush();
  assert.equal(root.textContent, '본문');
});

const turn = () => new Promise(resolve => setImmediate(resolve));

test('워커가 늦게 보낸 답은 문서가 바뀌었거나 쪽이 벗어났으면 버린다', async t => {
  const answers: ((text: PageText) => void)[] = [];
  const { text, root, flush } = layer(t, () => new Promise<PageText>(resolve => { answers.push(resolve); }));
  text.show([0, 1]);
  flush();
  assert.equal(answers.length, 1, '한 번에 한 쪽만 요청한다');
  text.invalidate();
  flush();
  answers[0](page([node('옛 글', 0)]));
  await turn();
  assert.equal(root.textContent, '');
  answers[1](page([node('새 글', 0)]));
  await turn();
  flush();
  assert.equal(root.textContent, '새 글');
  text.show([0]);
  answers[2](page([node('벗어난 쪽', 1)]));
  await turn();
  assert.equal(root.textContent, '새 글');
});

test('다른 요청에 밀려 취소된 조회는 오류로 보지 않고 다시 읽는다', async t => {
  let reads = 0;
  const { text, root, flush } = layer(t, () => ++reads === 1
    ? Promise.reject(new DOMException('대체됨', 'AbortError')) : Promise.resolve(page([node('본문', 0)])));
  text.show([0]);
  flush();
  await turn();
  flush();
  await turn();
  assert.equal(reads, 2);
  assert.equal(root.textContent, '본문');
});

test('비동기 조회의 실패는 다음 변경까지 다시 시도하지 않는다', async t => {
  let reads = 0;
  const { text, flush } = layer(t, () => { reads++; return Promise.reject(new Error('워커 오류')); });
  text.show([0]);
  flush();
  await turn();
  flush();
  assert.equal(reads, 1);
});

const bounds = [{ x: 10, y: 40, width: 30, height: 12 }];
function region(kind: PageTextRegion['kind'], extra: Partial<PageTextRegion> & {
  at?: [paragraph: number, control: number, offset: number]; inline?: boolean; texts?: string[];
} = {}): PageTextRegion {
  const { at, inline = false, texts = [], ...rest } = extra;
  return {
    kind, key: `${kind}:${at?.join(':') ?? ''}`, pageBounds: bounds,
    nodeIndex: at ? at[0] + 1 : kind === 'header' ? 0 : 99,
    items: texts.map(text => ({ kind: 'paragraph', text, pageBounds: bounds })),
    ...(at && { anchor: {
      position: { section: 0, paragraph: at[0], scalarOffset: at[2], cellPath: [] },
      control: at[1], inline, cellLayouts: [],
    } }),
    ...rest,
  };
}

/** 보조 기술이 읽을 순서의 `역할(이름): 글`. */
function outline(element: FakeElement): string[] {
  const role = element.attributes.get('role');
  const name = element.attributes.get('aria-label');
  const own = role || name ? [`${role}${name ? `(${name})` : ''}`] : [];
  if (element.tag === 'p' || element.tag === '#text') {
    const direct = element.children.length === 0 ? [element.textContent] : [];
    return [...own, ...direct, ...element.children.flatMap(outline)];
  }
  if (element.tag === 'sup') return [`^${element.textContent}`];
  return [...own, ...element.children.flatMap(outline)];
}

test('머리말·개체·각주는 읽는 순서로 한 번씩 놓인다', t => {
  const { text, root, flush } = layer(t, () => page([node('앞글', 0), node('뒷글', 1)], { regions: [
    region('header', { texts: ['문서 제목'] }),
    region('textBox', { at: [0, 0, 1], texts: ['상자 글'] }),
    region('picture', { at: [1, 0, 2], label: '월별 매출' }),
    region('footnotes', { texts: ['1) 주석'] }),
    region('footer', { texts: ['- 1 -'] }),
  ] }));
  text.show([0]);
  flush();
  assert.deepEqual(outline(root.children[0]).slice(1), [
    'group(<header>)', '문서 제목', '앞글', 'group(<textBox>)', '상자 글', '뒷글', 'img(월별 매출)',
    'group(<footnotes>)', '1) 주석', 'group(<footer>)', '- 1 -',
  ]);
});

test('글줄 안의 수식과 각주 번호는 문장 속 제자리에 놓인다', t => {
  let label = 'x over y';
  const { text, root, flush } = layer(t, () => page([node('가😀나다', 0)], { regions: [
    region('noteReference', { at: [0, 1, 4], inline: true, label: '1)' }),
    region('equation', { at: [0, 0, 2], inline: true, label }),
  ] }));
  text.show([0]);
  flush();
  const paragraph = root.children[0].children[0];
  assert.deepEqual(outline(paragraph), ['가😀', 'img(x over y)', '나다', '^1)']);
  const equation = paragraph.children[1];
  text.invalidate();
  flush();
  assert.equal(paragraph.children[1], equation, '내용이 같으면 읽던 요소를 바꾸지 않는다');
  label = 'z';
  text.invalidate();
  flush();
  assert.equal(root.children[0].children[0], paragraph);
  assert.deepEqual(outline(paragraph), ['가😀', 'img(z)', '나다', '^1)']);
});

test('캡션은 자기 표와 그림의 이름이 되고 글은 한 번만 놓인다', t => {
  const { text, root, flush } = layer(t, () => page([node('', 0), node('셀', 0, [[0, 0, 0]], [layout(0, 0)])], { regions: [
    region('table', { at: [0, 0, 0], label: '표 설명' }),
    region('caption', { at: [0, 0, 0], texts: ['표 1'] }),
    region('picture', { at: [0, 1, 0], inline: true, nodeIndex: 2 }),
    region('caption', { at: [0, 1, 0], texts: ['그림 1'], nodeIndex: 2 }),
    region('caption', { at: [0, 2, 0], texts: ['다른 쪽 개체의 캡션'], nodeIndex: 2 }),
  ] }));
  text.show([0]);
  flush();
  assert.deepEqual(outline(root.children[0]).slice(1), [
    'table', 'caption', '표 1', 'row', 'cell', '셀',
    'figure', 'img(<picture>)', 'caption', '그림 1', 'group(<caption>)', '다른 쪽 개체의 캡션',
  ]);
  const [table, figure] = root.children[0].children;
  assert.equal(table.attributes.get('aria-labelledby'), table.children[0].id);
  assert.equal(table.attributes.get('aria-description'), '표 설명');
  assert.equal(figure.attributes.get('aria-labelledby'), figure.children[1].id);
  assert.notEqual(table.children[0].id, figure.children[1].id);
});

test('개요 문단은 제목으로, 이어지는 번호 문단은 한 목록으로 묶는다', t => {
  const nodes = [
    { ...node('제목', 0), headingLevel: 2, marker: '1.' },
    { ...node('하나', 1), listLevel: 1, marker: '가.' },
    { ...node('둘', 2), listLevel: 2, marker: '①' },
    node('본문', 3),
  ];
  const { text, root, flush } = layer(t, () => page(nodes));
  text.show([0]);
  flush();
  assert.deepEqual(outline(root.children[0]).slice(1),
    ['heading', '1. 제목', 'list', 'listitem', '가. 하나', 'listitem', '① 둘', '본문']);
  assert.equal(root.children[0].children[0].attributes.get('aria-level'), '2');
  const heading = root.children[0].children[0];
  nodes[0] = { ...nodes[0], headingLevel: 1 };
  text.invalidate();
  flush();
  assert.notEqual(root.children[0].children[0], heading, '수준이 바뀌면 요소를 새로 만든다');
});

test('양식 개체는 역할·상태·값을 갖고 값이 바뀌어도 요소를 유지한다', t => {
  let value = 0;
  const form = (type: 'checkBox' | 'edit', at: number, extra: object): PageTextRegion => ({
    kind: 'form', key: `object:${at}`, nodeIndex: 0, items: [], pageBounds: [], label: type === 'edit' ? '이름' : '동의',
    anchor: {
      position: { section: 0, paragraph: 0, scalarOffset: at, cellPath: [] }, control: at, inline: true, cellLayouts: [],
    },
    form: { type, enabled: true, readOnly: false, password: false, multiLine: false, ...extra },
  } as PageTextRegion);
  const { text, root, flush } = layer(t, () => page([node('가나', 0)], {
    regions: [form('checkBox', 0, { value }), form('edit', 1, { text: '홍' })],
  }));
  text.show([0]);
  flush();
  const find = (role: string) => {
    const stack = [root];
    for (const item of stack) {
      if (item.attributes.get('role') === role) return item;
      stack.push(...item.children);
    }
    throw new Error(role);
  };
  const box = find('checkbox');
  assert.equal(box.attributes.get('aria-label'), '동의');
  assert.equal(box.attributes.get('aria-checked'), 'false');
  assert.equal(box.attributes.get('aria-disabled'), 'true', '조작할 수 없는 뷰어');
  assert.equal(find('textbox').textContent, '홍');
  assert.equal(find('textbox').attributes.get('aria-readonly'), 'true');
  value = 1;
  text.invalidate();
  flush();
  assert.equal(find('checkbox').attributes.get('aria-checked'), 'true');
});
