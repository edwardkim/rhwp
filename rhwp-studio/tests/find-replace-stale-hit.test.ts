// 관계형 검사. 현재 문서에서 선택한 검색 결과만 바꾸기에 사용한다.
// 주석 갱신 2026-12-27T15:27:10+09:00, 직전 파일 커밋 2026-12-27T03:19:09+09:00 c7c81dfd26d35c2f3452e06cc8be5bd877a98b93.
// 2026-12-27 합성 입력에서 검색어·옵션·문서 교체 후 첫 클릭의 원문 보존과 재검색 뒤의 치환 위치를 확인한다.
// 명령의 호출 여부와 문자 위치를 비교하므로 쪽별 실루엣 측정은 적용하지 않는다.
// 근거 mydocs/pr/assets/dragonnite1221-20261227/correction/README.md
import test from 'node:test';
import assert from 'node:assert/strict';
import { EventBus } from '../src/core/event-bus.ts';
import { FindDialog } from '../src/ui/find-dialog.ts';
import type { CommandServices } from '../src/command/types.ts';

class Element {
  className = '';
  textContent = '';
  value = '';
  checked = false;
  hidden = false;
  id = '';
  title = '';
  htmlFor = '';
  type = '';
  style: Record<string, string> = {};
  dataset: Record<string, string> = {};
  children: Element[] = [];
  attrs = new Map<string, string>();
  handlers = new Map<string, (() => void)[]>();

  addEventListener(type: string, fn: () => void) {
    const list = this.handlers.get(type) ?? [];
    list.push(fn);
    this.handlers.set(type, list);
  }
  setAttribute(name: string, value: string) { this.attrs.set(name, value); }
  getAttribute(name: string) { return this.attrs.has(name) ? this.attrs.get(name)! : null; }
  appendChild(child: Element) { this.children.push(child); return child; }
  remove() {}
  focus() {}
  select() {}
  fire(type: string) { for (const fn of this.handlers.get(type) ?? []) fn(); }
  find(check: (value: Element) => boolean): Element | undefined {
    return check(this) ? this : this.children.map(child => child.find(check)).find(Boolean);
  }
}

function descendants(root: Element): Element[] {
  return root.children.flatMap(child => [child, ...descendants(child)]);
}

function findInputs(root: Element): Element[] {
  return descendants(root).filter(n => n.className === 'find-dialog-input');
}

function withFakeDocument(run: (body: Element) => void): void {
  const old = globalThis.document;
  const body = new Element();
  Object.defineProperty(globalThis, 'document', {
    configurable: true,
    writable: true,
    value: {
      createElement: () => new Element(),
      body,
      addEventListener() {},
      removeEventListener() {},
    },
  });
  try {
    run(body);
  } finally {
    Object.defineProperty(globalThis, 'document', { configurable: true, writable: true, value: old });
  }
}

function makeInput(wasm: unknown, options: { reachable?: boolean } = {}) {
  return {
    getCursorPosition: () => ({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 }),
    getSelection: () => null,
    moveCursorTo: () => options.reachable !== false,
    executeOperation: (op: { operation: (wasm: unknown) => unknown }) => op.operation(wasm),
  };
}

type Harness = {
  dialog: FindDialog;
  body: Element;
  replaced: number[];
  queries: string[];
  eventBus: EventBus;
  wasm: { documentGeneration: number };
};

function openDialog(options: { reachable?: boolean; search?: (q: string) => unknown } = {}): Harness {
  FindDialog.lastQuery = '';
  FindDialog.lastCaseSensitive = false;
  const eventBus = new EventBus();
  const replaced: number[] = [];
  const queries: string[] = [];
  const wasm = {
    documentGeneration: 1,
    searchText(query: string) {
      queries.push(query);
      if (options.search) return options.search(query);
      return { found: true, sec: 0, para: 0, charOffset: query === 'beta' ? 6 : 0, length: query.length, totalMatchCount: 1 };
    },
    replaceText(_s: number, _p: number, offset: number) {
      replaced.push(offset);
      return { ok: true };
    },
  };
  const input = makeInput(wasm, options);
  const dialog = new FindDialog({
    eventBus,
    getInputHandler: () => input,
    wasm,
  } as unknown as CommandServices, 'replace');
  return { dialog, body: globalThis.document.body as unknown as Element, replaced, queries, eventBus, wasm };
}

test('replace only applies to a current search result after query edits and document changes', () => {
  for (const change of ['query', 'case', 'edit', 'mutated', 'history', 'replace-document', 'reopen', 'none']) {
    withFakeDocument(body => {
      const h = openDialog();
      const wrap = () => body.children.at(-1)!;
      const queryInput = () => findInputs(wrap())[0];
      try {
        h.dialog.show();
        queryInput().value = 'alpha';
        queryInput().fire('input');
        h.dialog.findNext();
        if (change === 'query') { queryInput().value = 'beta'; queryInput().fire('input'); }
        if (change === 'case') descendants(wrap()).find(n => n.id === 'find-case-sensitive')!.fire('change');
        if (change === 'edit' || change === 'mutated') h.eventBus.emit('document-mutated');
        if (change === 'history') h.eventBus.emit('history-jumped');
        if (change === 'replace-document') h.eventBus.emit('document-replaced');
        if (change === 'reopen') { h.dialog.hide(); h.dialog.show(); }
        assert.equal(findInputs(wrap()).length, 2);
        const replaceButton = descendants(wrap()).find(n => n.textContent === '바꾸기')!;
        replaceButton.fire('click');
        if (change === 'none') {
          assert.deepEqual(h.replaced, [0], `${change}: expected replace`);
        } else {
          assert.deepEqual(h.replaced, [], `${change}: stale result must not be replaced`);
          assert.equal(h.queries.at(-1), change === 'query' ? 'beta' : 'alpha');
          replaceButton.fire('click');
          assert.deepEqual(h.replaced, [change === 'query' ? 6 : 0], `${change}: re-search then replace`);
        }
      } finally {
        h.dialog.hide();
      }
    });
  }
});

for (const notifySwap of [true, false]) {
  test(`replace rechecks the new document before initialization (swap event: ${notifySwap})`, () => {
    withFakeDocument(body => {
      let text = 'alpha beta';
      const h = openDialog({
        search: query => ({
          found: true, sec: 0, para: 0, charOffset: text.indexOf(query), length: query.length, totalMatchCount: 1,
        }),
      });
      try {
        h.dialog.show();
        const [query, replacement] = findInputs(body);
        query.value = 'alpha';
        replacement.value = 'X';
        h.dialog.findNext();
        const count = body.find(n => n.className === 'find-dialog-match-count')!;
        const replace = body.find(n => n.textContent === '바꾸기')!;
        assert.equal(count.hidden, false);

        text = 'other data alpha';
        h.wasm.documentGeneration++;
        if (notifySwap) {
          h.eventBus.emit('document-swapped');
          assert.equal(count.hidden, true, 'the old count disappears immediately');
        }
        replace.fire('click');
        assert.deepEqual(h.replaced, [], 'the previous offset belongs to another document');
        assert.deepEqual(h.queries, ['alpha', 'alpha']);

        h.eventBus.emit('document-replaced');
        replace.fire('click');
        assert.deepEqual(h.replaced, [], 'initialization resets the temporary search');
        replace.fire('click');
        assert.deepEqual(h.replaced, [text.indexOf('alpha')]);
      } finally {
        h.dialog.hide();
      }
    });
  });
}

test('a match the editor cannot select is not replaced', () => {
  withFakeDocument(body => {
    const h = openDialog({
      reachable: false,
      search: () => ({ found: true, sec: 0, para: 55, charOffset: 9, length: 2, totalMatchCount: 1 }),
    });
    try {
      h.dialog.show();
      const wrap = () => body.children.at(-1)!;
      const fields = findInputs(wrap());
      fields[0].value = 'alpha';
      fields[0].fire('input');
      h.dialog.findNext();
      const status = descendants(wrap()).find(n => n.className === 'find-dialog-status')!;
      assert.notEqual(status.textContent, '');
      const replaceButton = descendants(wrap()).find(n => n.textContent === '바꾸기')!;
      replaceButton.fire('click');
      assert.deepEqual(h.replaced, []);
    } finally {
      h.dialog.hide();
    }
  });
});
