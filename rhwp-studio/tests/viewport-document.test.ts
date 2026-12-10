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

test('같은 두 쪽을 이미 표시한 경우에만 조합 확정의 다시 그리기를 생략한다', () => {
  const { owner, rendered } = sample();
  owner.edit({kind: 'composition', phase: 'update', text: '가'});
  owner.step(2);
  const frame = owner.frame(1, true);
  const retained = { revision: frame.revision, layoutRevision: frame.layoutRevision, pageIndexes: [1, 2] };
  owner.edit({kind: 'composition', phase: 'commit', text: '가'});
  const count = rendered.length;
  assert.equal(owner.frame(1, true, retained).paintUnchanged, true);
  assert.equal(rendered.length, count);
  assert.equal(owner.frame(1, true, { ...retained, pageIndexes: [1] }).paintUnchanged, undefined);
  assert.equal(rendered.length, count + 2);
  owner.edit({kind: 'replace', deleteCount: 0, text: '나'});
  owner.step(2);
  assert.equal(owner.frame(1, true, retained).paintUnchanged, undefined);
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
