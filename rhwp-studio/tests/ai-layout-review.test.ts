import test from 'node:test';
import assert from 'node:assert/strict';
import { captureLayout, EditLayoutReview, reviewPageImages, type LayoutDocument } from '../src/ai/agent/layout-review.ts';
import { buildClaudeRequest } from '../src/ai/provider/claude.ts';
import { buildGeminiRequest } from '../src/ai/provider/gemini.ts';
import { buildOpenAiRequest } from '../src/ai/provider/openai.ts';
import { EMPTY_USAGE, type AiProvider } from '../src/ai/provider/types.ts';
import type { WriteProposal } from '../src/ai/tools/write-tools.ts';

function proposal(overrides: Partial<WriteProposal> = {}): WriteProposal {
  return {
    tool: 'replace_text',
    location: { section: 0, paragraph: 2 },
    prefix: '',
    removed: 'before',
    inserted: 'after',
    suffix: '',
    apply() {},
    ...overrides,
  };
}

function textRun(text: string, patch: Record<string, unknown> = {}) {
  return { text, x: 20, y: 20, w: 40, h: 12, charStart: 0, fontSize: 12, letterSpacing: 0, secIdx: 0, paraIdx: 2, ...patch };
}

function documentReading(pages: Array<ReturnType<typeof textRun>[]>, anchor = 0): LayoutDocument {
  return {
    pageCount: () => pages.length,
    getCursorRect: () => JSON.stringify({ pageIndex: anchor }),
    getPageInfo: () => JSON.stringify({ width: 100, height: 120 }),
    getPageTextLayout: (page) => JSON.stringify({ runs: pages[page] }),
  };
}

test('일반 편집은 새로 생긴 글자 겹침, 좁은 자간과 용지 넘침만 경고한다', () => {
  const review = new EditLayoutReview();
  const change = proposal();
  const previousOverflow = textRun('Pre-existing', { x: 75, y: 50, paraIdx: 6 });
  const before = captureLayout(documentReading([[textRun('Before'), previousOverflow]]), change, null);
  const newRuns = [
    textRun('Tight', { letterSpacing: -2 }),
    textRun('Overlap', { x: 49, charStart: 5 }),
    textRun('Overflow', { x: 75, paraIdx: 4 }),
    previousOverflow,
  ];
  const after = captureLayout(documentReading([newRuns]), change, null, before);
  assert.deepEqual(review.record(change, before, after), [
    { page: 1, kind: 'tightSpacing' },
    { page: 1, kind: 'textOverlap' },
    { page: 1, kind: 'pageOverflow' },
  ]);
  assert.equal(review.visualPages(), undefined);
  review.record(change, after, before);
  assert.deepEqual(review.report(), { warnings: [] });
  const existing = captureLayout(documentReading([[textRun('Still overflowing', { x: 75, y: 50, paraIdx: 6 })]]), change, null);
  assert.deepEqual(review.record(change, before, existing), []);
});

test('여러 쪽 샘플을 읽어도 실제 바뀐 쪽만 이미지 검토 후보가 된다', () => {
  const change = proposal({ tool: 'replace_all', format: { count: 1 } });
  const pages = Array.from({ length: 7 }, (_, page) => [textRun(`Original ${page}`)]);
  const before = captureLayout(documentReading(pages), change, null);
  const after = captureLayout(documentReading(pages.map((runs, page) => page === 3 ? [textRun('Replaced')] : runs)), change, null);
  const review = new EditLayoutReview();
  review.record(change, before, after);
  assert.equal(review.visualPages(), undefined);

  const broad = new EditLayoutReview();
  const changed = captureLayout(documentReading(pages.map((runs, page) => page % 2 === 0 ? [textRun('Replaced')] : runs)), change, null);
  broad.record(change, before, changed);
  assert.deepEqual(broad.visualPages(), [0, 4, 6]);

  const insert = proposal({ tool: 'insert_paragraphs', inserted: 'one\ntwo\nthree\nfour\nfive' });
  const contentReview = new EditLayoutReview();
  contentReview.record(insert, before, after);
  assert.deepEqual(contentReview.visualPages(), [3]);
});

test('쪽 이미지는 지원하는 제공자에 편집 도구나 대화 이력 없이 한 번만 보낸다', async () => {
  const builtRequests: Record<string, unknown>[] = [];
  const provider: AiProvider = {
    supportsImageInput: (model) => model === 'test-model',
    async streamTurn(request) {
      assert.deepEqual(request.tools, []);
      assert.equal(request.messages.length, 1);
      const [message] = request.messages;
      assert.equal(message.kind, 'page_images');
      if (message.kind !== 'page_images') throw new Error('Expected PNG inputs.');
      assert.deepEqual(message.pngBase64, ['YQ==', 'Yg==']);
      builtRequests.push(buildClaudeRequest(request), buildGeminiRequest(request), buildOpenAiRequest(request));
      return { stop: 'end', text: '{"issues":[{"page":3,"detail":"Text touches a table border."}]}', toolCalls: [], usage: EMPTY_USAGE, raw: [] };
    },
  };
  const signal = new AbortController().signal;
  const unsupported = await reviewPageImages(provider, { model: 'other' }, [0], () => {
    throw new Error('Unsupported models must never capture a page.');
  }, signal, false);
  assert.deepEqual(unsupported.visual, { status: 'unavailable' });
  const result = await reviewPageImages(provider, { model: 'test-model' }, [0, 2], (page) => page === 0 ? 'YQ==' : 'Yg==', signal, false);
  assert.deepEqual(result.visual, { status: 'reviewed', pages: [1, 3], issues: [{ page: 3, detail: 'Text touches a table border.' }] });
  const [claude, gemini, openai] = builtRequests.map((request) => JSON.stringify(request));
  assert.match(claude, /"type":"image","source":\{"type":"base64","media_type":"image\/png","data":"YQ=="/);
  assert.match(gemini, /"inlineData":\{"mimeType":"image\/png","data":"YQ=="/);
  assert.match(openai, /"type":"input_image","image_url":"data:image\/png;base64,YQ=="/);
});

test('샘플에 없는 쪽을 인용한 이미지 검토는 성공으로 표시하지 않는다', async () => {
  const provider: AiProvider = {
    supportsImageInput: () => true,
    async streamTurn() {
      return { stop: 'end', text: '{"issues":[{"page":2,"detail":"Text overflows."}]}', toolCalls: [], usage: EMPTY_USAGE, raw: [] };
    },
  };
  const result = await reviewPageImages(provider, { model: 'test-model' }, [0], () => 'YQ==', new AbortController().signal, false);
  assert.deepEqual(result.visual, { status: 'unavailable' });
});
