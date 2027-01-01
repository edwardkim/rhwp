import assert from 'node:assert/strict';
import test from 'node:test';
import { ViewportDocumentImages } from '../src/core/viewport-document-images.ts';
import { ViewportDocumentClient } from '../src/core/viewport-document-client.ts';
import { ViewportDocumentOwner, type ViewportWasmDocument } from '../src/core/viewport-document-owner.ts';
import type { ViewportRequest, ViewportResponse } from '../src/core/viewport-document-protocol.ts';

function sample() {
  let text = '앞뒤';
  let full = false;
  let nextFragment = 0;
  const fragments = new Map<number, string>();
  const rendered: number[] = [];
  const doc = {
    getPageInfo: (pageIndex: number) => JSON.stringify({ pageIndex }),
    renderPageSvg(pageIndex: number) {
      rendered.push(pageIndex);
      return text;
    },
    advanceViewportLayout: (page: number) => JSON.stringify({
      readyPages: full ? 20 : page + 1, complete: full, sectionIndex: 0,
      nextParagraph: page, composedParagraphs: page + 1,
    }),
    finishViewportLayout() { full = true; },
    getCursorRect: (_s: number, _p: number, offset: number) =>
      JSON.stringify({ pageIndex: 1, x: 10 * offset }),
    hitTest: () => JSON.stringify({ sectionIndex: 0, paragraphIndex: 3, charOffset: 1 }),
    getPageTextRanges: (page: number, nodeOffset: number) => JSON.stringify({
      page, nodes: nodeOffset ? [] : [{ key: 's0:p3', text, textComplete: true }], complete: true,
      truncated: false, limitations: [], nextNodeOffset: null,
    }),
    getCaretParagraphText: () => text,
    getParagraphLength: () => Array.from(text).length,
    logicalToTextOffset: (_s: number, _p: number, offset: number) => offset,
    replaceText(_s: number, _p: number, offset: number, count: number, replacement: string) {
      const chars = Array.from(text);
      chars.splice(offset, count, ...replacement);
      text = chars.join('');
      return '{"ok":true}';
    },
    captureDeleteRange() {
      fragments.set(++nextFragment, text);
      return nextFragment;
    },
    restoreDeleteFragment(id: number) {
      assert.ok(fragments.has(id));
      text = fragments.get(id)!;
      fragments.delete(id);
      return '{"ok":true}';
    },
    discardDeleteFragment(id: number) { fragments.delete(id); },
    snapshotCapacity: () => 8,
  };
  const owner = new ViewportDocumentOwner(
    doc as unknown as ViewportWasmDocument,
    page => ({ svg: doc.renderPageSvg(page) }),
  );
  owner.step(2);
  const frame = owner.frame(1, true);
  owner.hitTest(1, 10, 20, frame.revision, frame.layoutRevision);
  return { owner, rendered, frame, fragments, doc, text: () => text };
}

test('현재 쪽과 다음 쪽만 게시하고 지난 화면 클릭 뒤의 대기 입력을 거부한다', () => {
  const { owner, rendered, frame, text } = sample();
  assert.deepEqual(rendered, [1, 2]);
  owner.edit({ kind: 'replace', deleteCount: 0, text: '가' });
  assert.throws(() => owner.hitTest(1, 10, 20, frame.revision, frame.layoutRevision), /조판이 변경/);
  assert.throws(() => owner.edit({ kind: 'replace', deleteCount: 0, text: '잘못된 위치' }), /입력 위치/);
  owner.step(2);
  assert.equal(owner.frame(1, true).cursor, undefined);
  assert.equal(text(), '앞가뒤');
});

test('연속 조합과 삭제·실행 취소·다시 실행에서 앞뒤 본문과 커서를 보존한다', () => {
  const { owner, text, fragments } = sample();
  const composition = (phase: 'update' | 'commit' | 'cancel', value: string) =>
    owner.edit({ kind: 'composition', phase, text: value });
  composition('update', 'ㄱ');
  composition('update', '가');
  owner.step(2);
  const preview = owner.frame(1, false);
  assert.equal(preview.compositionStart?.position.charOffset, 1);
  assert.equal(preview.cursor?.position.charOffset, 2);
  composition('commit', '가');
  assert.equal(owner.frame(1, false).compositionStart, undefined);
  composition('update', 'ㄴ');
  composition('commit', '나');
  assert.equal(text(), '앞가나뒤');
  assert.equal(fragments.size, 2);
  composition('update', 'ㅁ');
  composition('cancel', '');
  assert.equal(text(), '앞가나뒤');
  owner.edit({ kind: 'replace', deleteCount: 1, text: '' });
  assert.equal(text(), '앞가나');
  owner.edit({ kind: 'undo' });
  assert.equal(text(), '앞가나뒤');
  owner.edit({ kind: 'undo' });
  assert.equal(text(), '앞가뒤');
  owner.edit({ kind: 'redo' });
  assert.equal(text(), '앞가나뒤');
});

test('전체 편집기에 원본과 함께 전달하는 입력은 취소한 조합과 폐기한 redo를 제외한다', () => {
  const { owner, text } = sample();
  function checkReplay() {
    const other = sample();
    for (const {position, deleteCount, text: value} of owner.appliedEdits()) {
      other.doc.replaceText(position.sectionIndex, position.paragraphIndex, position.charOffset, deleteCount, value);
    }
    assert.equal(other.text(), text());
  }
  owner.edit({kind: 'composition', phase: 'update', text: 'ㄱ'});
  owner.edit({kind: 'composition', phase: 'commit', text: '가'});
  owner.edit({kind: 'replace', deleteCount: 1, text: '끝'});
  owner.edit({kind: 'undo'});
  owner.edit({kind: 'composition', phase: 'update', text: 'ㄴ'});
  checkReplay();
  owner.edit({kind: 'composition', phase: 'cancel', text: ''});
  owner.edit({kind: 'redo'});
  checkReplay();
  owner.edit({kind: 'undo'});
  owner.edit({kind: 'replace', deleteCount: 0, text: ' 새 글자'});
  checkReplay();
});

test('Backspace 실행 취소는 삭제 전 캐럿을 복원하고 방향키는 편집 이력을 남기지 않는다', () => {
  const { owner, text } = sample();
  owner.edit({ kind: 'move', to: 'right' });
  owner.edit({ kind: 'replace', text: '', deleteCount: 1, backward: true });
  assert.equal(text(), '앞');
  owner.edit({ kind: 'undo' });
  assert.equal(text(), '앞뒤');
  owner.step(1);
  assert.equal(owner.frame(1, false).cursor?.position.charOffset, 2);
});

test('글자 논리 위치나 삭제 범위가 본문과 다르면 원문과 이력을 보존한다', () => {
  const { owner, text, fragments, doc } = sample();
  assert.throws(() => owner.edit({ kind: 'replace', deleteCount: 4, text: '새' }), /범위/);
  assert.equal(text(), '앞뒤');
  assert.equal(fragments.size, 0);
  doc.logicalToTextOffset = () => 0;
  assert.throws(() => owner.edit({ kind: 'replace', deleteCount: 0, text: '새' }), /범위/);
  assert.equal(text(), '앞뒤');
  assert.equal(fragments.size, 0);
});

test('최종 쪽수 필드 확정 이후 이전 그림의 클릭을 적용하지 않는다', () => {
  const { owner, frame } = sample();
  assert.equal(owner.finish().readyPages, 20);
  assert.throws(() => owner.hitTest(1, 10, 20, frame.revision, frame.layoutRevision), /조판이 변경/);
});

test('전체 쪽수 확정 전이 후에는 보유 쪽을 재사용하지 않는다 (#11232)', () => {
  const { owner, rendered } = sample();
  owner.step(2);
  const frame = owner.frame(1, true);
  const retained = {
    revision: frame.revision, layoutRevision: frame.layoutRevision,
    pageIndexes: frame.pages.map(page => page.info.pageIndex),
  };
  const count = rendered.length;
  // finish가 complete 전이를 일으켜 layoutRevision이 오른다 — 총 쪽수 필드가
  // 이미 표시한 쪽에서 확정될 수 있으므로 이전 화면을 재사용하면 안 된다.
  owner.finish();
  const after = owner.frame(1, true, retained);
  assert.equal(after.paintUnchanged, undefined);
  assert.ok(after.pages.every(page => 'svg' in page || 'bitmap' in page));
  assert.equal(rendered.length, count + after.pages.length);
});

test('쪽 이동 요청이 보유 화면 ack를 워커 명령에 싣는다 (#11232)', () => {
  const requests: ViewportRequest[] = [];
  const worker = {
    onmessage: undefined as ((event: { data: ViewportResponse }) => void) | undefined,
    postMessage(request: ViewportRequest) { requests.push(request); },
    terminate() {},
  };
  const client = new ViewportDocumentClient(undefined, () => worker as unknown as Worker);
  const retained = { revision: 3, layoutRevision: 5, pageIndexes: [0, 2, 1] };
  void client.view(2, retained).catch(() => {});
  void client.view(4).catch(() => {});
  assert.deepEqual(requests[0].command, { type: 'view', pageIndex: 2, retained });
  assert.deepEqual(requests[1].command, { type: 'view', pageIndex: 4, retained: undefined });
  client.close();
});

test('요청별 응답과 문서 종료를 구분하고 원본 입력 바이트를 유지한다', async () => {
  const requests: ViewportRequest[] = [];
  const worker = {
    onmessage: undefined as ((event: { data: ViewportResponse }) => void) | undefined,
    postMessage(request: ViewportRequest) { requests.push(request); },
    terminate() {},
  };
  const client = new ViewportDocumentClient(undefined, () => worker as unknown as Worker);
  const source = new Uint8Array([0, 1, 2]);
  const opened = client.open(source, '문서.hwp');
  const command = requests[0].command;
  assert.equal(command.type, 'open');
  assert.equal(command.rendering, 'canvas2d');
  command.bytes[0] = 7;
  assert.equal(source[0], 0);

  const { frame } = sample();
  const reply = (id: number) => worker.onmessage!({ data: { id, ok: true, result: frame } });
  reply(requests[0].id);
  assert.deepEqual(await opened, frame);
  const first = client.view(0);
  const second = client.view(1);
  reply(requests[2].id);
  assert.deepEqual(await second, frame);
  client.close();
  await assert.rejects(first, /닫혔습니다/);
  await assert.rejects(client.view(0), /닫혔습니다/);
});

test('표시할 쪽의 글꼴만 요청하고 이후 쪽과 겹치는 글꼴을 재사용한다', async () => {
  const { ViewportDocumentFonts } = await import('../src/core/viewport-document-fonts.ts');
  const visited: number[] = [];
  const requested: string[][] = [];
  const installed: string[] = [];
  const source = {
    getViewportPageFontFamilies(page: number) {
      visited.push(page);
      return JSON.stringify({
        requiredFontFamilies: [['표지'], ['표지', '본문'], ['부록']][page],
        requiredFontFamiliesComplete: true,
      });
    },
  };
  const fonts = new ViewportDocumentFonts(async families => {
    requested.push(families);
    return families.map(family => ({ family, bytes: new ArrayBuffer(1) }));
  }, async font => { installed.push(font.family); });
  await fonts.prepare(source, 0, 1);
  assert.deepEqual(visited, [0]);
  assert.deepEqual(requested, [['표지']]);
  await fonts.prepare(source, 0, 2);
  assert.deepEqual(requested, [['표지'], ['본문']]);
  assert.deepEqual(installed, ['표지', '본문']);
  assert.ok(!visited.includes(2));
});

test('이미 표시한 쪽은 쪽 단위로 다시 그리기를 생략한다 (#11232)', () => {
  const { owner, rendered } = sample();
  owner.edit({kind: 'composition', phase: 'update', text: '가'});
  owner.step(2);
  const frame = owner.frame(1, true);
  const retained = { revision: frame.revision, layoutRevision: frame.layoutRevision, pageIndexes: [1, 2] };
  owner.edit({kind: 'composition', phase: 'commit', text: '가'});
  const count = rendered.length;
  assert.equal(owner.frame(1, true, retained).paintUnchanged, true);
  assert.equal(rendered.length, count);
  // 부분 보유: 들고 있는 1쪽만 생략하고 2쪽만 다시 그린다. 창 전체가 아니므로
  // paintUnchanged는 세우지 않는다.
  const partial = owner.frame(1, true, { ...retained, pageIndexes: [1] });
  assert.equal(partial.paintUnchanged, undefined);
  assert.equal(rendered.length, count + 1);
  assert.deepEqual(partial.pages.map(page => 'svg' in page || 'bitmap' in page ? 'paint' : 'reuse'),
    ['reuse', 'paint']);
  // 순서·창과 무관하게 같은 revision 쌍이면 보유 쪽은 재사용된다.
  assert.equal(owner.frame(1, true, { ...retained, pageIndexes: [2, 1, 0] }).paintUnchanged, true);
  assert.equal(rendered.length, count + 1);
  // 내용이 바뀌면(revision 증가) 보유 쪽을 재사용하지 않는다.
  owner.edit({kind: 'replace', deleteCount: 0, text: '나'});
  owner.step(2);
  const edited = owner.frame(1, true, retained);
  assert.equal(edited.paintUnchanged, undefined);
  assert.equal(rendered.length, count + 3);
  assert.ok(edited.pages.every(page => 'svg' in page || 'bitmap' in page));
});


test('브라우저 이미지 디코딩이 끝날 때까지 첫 화면을 기다리고 프레임 간 같은 자원을 재사용한다', async t => {
  const original = Object.getOwnPropertyDescriptor(globalThis, 'OffscreenCanvas');
  class TestSurface {
    getContext() { return { transferFromImageBitmap() {} }; }
  }
  Object.defineProperty(globalThis, 'OffscreenCanvas', { value: TestSurface, configurable: true });
  t.after(() => {
    if (original) Object.defineProperty(globalThis, 'OffscreenCanvas', original);
    else Reflect.deleteProperty(globalThis, 'OffscreenCanvas');
  });
  const key = '0000000000000001';
  const placement = JSON.stringify({
    width: 2, height: 2, left: 0, top: 0, matrix: [1, 0, 0, 1, 0, 0],
    dst: [0, 0, 2, 2], src: null, smoothing: true, quality: 'low',
  });
  const pixels = new Map<string, OffscreenCanvas>();
  let requestCount = 0;
  let awaiting: (bitmap: ImageBitmap) => void = () => assert.fail('디코딩 요청이 없습니다.');
  const cache = new ViewportDocumentImages((id, canvas) => {
    if (canvas) pixels.set(id, canvas);
    else pixels.delete(id);
  }, async () => {
    requestCount++;
    return new Promise(resolve => { awaiting = resolve; });
  });
  let published = 0;
  const paint = () => {
    if (!pixels.has(key)) throw [[key, 'image/svg+xml', Uint8Array.of(1), placement]];
    return ++published;
  };
  const frame = cache.paint(paint);
  assert.equal(published, 0);
  let closed = 0;
  awaiting({ width: 2, height: 2, close: () => { closed++; } } as ImageBitmap);
  assert.equal(await frame, 1);
  assert.equal(await cache.paint(paint), 2);
  assert.equal(closed, 1);
  assert.equal(requestCount, 1);
  cache.close();
  assert.equal(pixels.size, 0);
  const failure = new ViewportDocumentImages(() => assert.fail('실패한 이미지를 등록했습니다.'), async () => {
    throw new Error('이미지 로드 실패');
  });
  await assert.rejects(failure.paint(paint), /이미지 로드 실패/);
  assert.equal(published, 2);
});

test('취소된 글꼴 공급의 늦은 결과는 다음 요청으로 보내지 않는다', async () => {
  const replies: unknown[] = [];
  const worker = {
    postMessage: (message: unknown) => replies.push(message),
    terminate() {},
    onmessage: null as ((event: { data: ViewportResponse }) => void) | null,
  };
  let release: () => void = () => assert.fail();
  let firstSignal: AbortSignal | undefined;
  const waiting = new Promise<void>(resolve => { release = resolve; });
  const client = new ViewportDocumentClient(undefined, () => worker as unknown as Worker, undefined, {
    fonts: async (families, signal) => {
      if (families[0] === '부록') { firstSignal = signal; await waiting; }
      return [{ family: families[0], bytes: new ArrayBuffer(1) }];
    },
  });
  worker.onmessage!({ data: { fontRequest: 1, families: ['부록'] } });
  worker.onmessage!({ data: { cancelResource: 'font', resourceId: 1 } });
  worker.onmessage!({ data: { fontRequest: 2, families: ['본문'] } });
  release();
  await new Promise(resolve => setTimeout(resolve, 0));
  assert.equal(firstSignal?.aborted, true);
  assert.deepEqual(replies, [{ fontRequest: 2, fonts: [{ family: '본문', bytes: new ArrayBuffer(1), postscriptName: undefined }] }]);
  client.close();
});


test('조판은 한 단위씩 진행하고 한 단위가 예산을 넘기면 뒤 문단을 시작하지 않는다', () => {
  const { owner, doc } = sample();
  const costs = [4, 4, 12];
  const budgets: number[] = [];
  let elapsed = 0;
  Object.assign(doc, {
    advanceViewportLayout(_page: number, budget: number) {
      budgets.push(budget);
      elapsed += costs.shift() ?? 1;
      return JSON.stringify({ ...owner.progress, composedParagraphs: owner.progress.composedParagraphs + 1 });
    },
  });
  owner.advanceSlice(19, () => elapsed);
  assert.deepEqual(budgets, [1, 1]);
  owner.advanceSlice(19, () => elapsed);
  assert.deepEqual(budgets, [1, 1, 1]);
});

test('부분 조판은 거부된 글꼴만 제외하고 정상 face를 등록하며 취소와 기타 오류를 전파한다', async t => {
  const { installViewportFontFace, ViewportDocumentFonts } = await import('../src/core/viewport-document-fonts.ts');
  const controller = new AbortController();
  const added: string[] = [];
  const original = Object.getOwnPropertyDescriptor(globalThis, 'FontFace');
  t.after(() => {
    if (original) Object.defineProperty(globalThis, 'FontFace', original);
    else Reflect.deleteProperty(globalThis, 'FontFace');
  });
  t.mock.method(console, 'warn', () => {});
  Object.defineProperty(globalThis, 'FontFace', { configurable: true, value: class {
    readonly family: string;
    constructor(family: string) { this.family = family; }
    async load() {
      if (this.family === 'invalid') throw new DOMException('Invalid font data in ArrayBuffer.', 'SyntaxError');
      if (this.family === 'aborted') {
        controller.abort(new DOMException('cancelled', 'AbortError'));
        throw new DOMException('Invalid font data in ArrayBuffer.', 'SyntaxError');
      }
      if (this.family === 'unexpected') throw new TypeError('unexpected failure');
      return this;
    }
  } });
  const fontSet = { add: (face: FontFace) => { added.push(face.family); return fontSet; } } as FontFaceSet;
  const bytes = new ArrayBuffer(1);
  const fonts = new ViewportDocumentFonts(async () => ['invalid', 'valid'].map(family => ({ family, bytes })),
    (font, signal) => installViewportFontFace(font, fontSet, signal));
  const source = { getViewportPageFontFamilies: () => JSON.stringify({ requiredFontFamilies: ['invalid', 'valid'], requiredFontFamiliesComplete: true }) };
  await fonts.prepare(source, 0, 1);
  await fonts.prepare(source, 0, 1);
  assert.deepEqual(added, ['valid']);
  await assert.rejects(installViewportFontFace({ family: 'aborted', bytes }, fontSet, controller.signal), { name: 'AbortError' });
  await assert.rejects(installViewportFontFace({ family: 'unexpected', bytes }, fontSet), TypeError);
  assert.deepEqual(added, ['valid']);
});

test('쪽 글과 캐럿 문단은 최신 본문을 전달하고 조판하지 않은 쪽은 읽지 않는다', () => {
  const { owner } = sample();
  owner.edit({ kind: 'replace', deleteCount: 0, text: '😀' });
  owner.step(2);
  const { cursor } = owner.frame(1, true);
  assert.equal(cursor?.text, '앞😀뒤');
  assert.equal(cursor?.position.charOffset, 2);
  assert.equal(owner.pageText(1).nodes[0].text, '앞😀뒤');
  assert.throws(() => owner.pageText(3), /해당 쪽/);
});
