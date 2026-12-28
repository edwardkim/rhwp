// 관계형. 2026-12-28 21:55 KST. 직전 커밋 de55b3c6b53bdd5e7990f3dd2d709381fd53d6b0 (2026-08-15T23:09:49+09:00).
// 브라우저 요청과 진단의 대응을 검사한다. 시각 일치율을 고정하지 않는다.
import assert from 'node:assert/strict';
import { EventEmitter } from 'node:events';
import { readFile } from 'node:fs/promises';
import test from 'node:test';
import { observeWebfontRequests } from '../e2e/renderer-baseline-contract.mjs';

const helperSource = await readFile(new URL('../e2e/helpers.mjs', import.meta.url), 'utf8');

test('웹폰트 요청 시점의 표본과 HTTP 오류, 전송 실패를 구분해 기록한다', () => {
  const page = new EventEmitter();
  const rows: unknown[] = [];
  let sampleId = 'first';
  observeWebfontRequests(page, () => ({ sampleId }), (entry: unknown) => rows.push(entry));
  const url = 'https://cdn.jsdelivr.net/gh/test/fonts@rev/font.woff';
  const request = (src: string, status?: number) => ({
    url: () => src,
    response: () => status ? {
      status: () => status, fromCache: () => false,
      headers: () => ({ 'x-jsd-version': 'rev', 'x-jsd-version-type': 'commit' }),
    } : null,
    failure: () => status ? null : { errorText: 'net::ERR_FAILED' },
  });
  const denied = request(url + '?private=value', 403);
  page.emit('request', denied);
  sampleId = 'second';
  page.emit('requestfinished', denied);
  for (const item of [request(url), request('https://other.invalid/font.ttf'), request(url + '.js')]) {
    page.emit('request', item);
    page.emit('requestfailed', item);
  }
  assert.deepEqual(rows, [
    { sampleId: 'first', url, status: 403, error: null, fromCache: false,
      contentLength: null, version: 'rev', versionType: 'commit' },
    { sampleId: 'second', url, status: null, error: 'net::ERR_FAILED', fromCache: null,
      contentLength: null, version: null, versionType: null },
  ]);
});

test('renderer baseline은 문서 웹폰트 준비 뒤에 Canvas를 렌더링한다', () => {
  const start = helperSource.indexOf('export async function loadHwpFile');
  const end = helperSource.indexOf('\nexport ', start + 1);
  const loadHelper = helperSource.slice(start, end === -1 ? undefined : end);
  const fontLoader = loadHelper.indexOf("await import('/src/core/font-loader.ts')");
  const loadFonts = loadHelper.indexOf('await loadWebFonts(docInfo.fontsUsed ?? [])');
  const fontsReady = loadHelper.indexOf('await document.fonts.ready');
  const canvasLoad = loadHelper.indexOf('await window.__canvasView?.loadDocument?.()');

  assert.ok(fontLoader >= 0, 'baseline helper must import the production webfont loader');
  assert.ok(loadFonts > fontLoader, 'baseline helper must load document font families');
  assert.ok(fontsReady > loadFonts, 'baseline helper must wait for FontFace completion');
  assert.ok(canvasLoad > fontsReady, 'Canvas rendering must begin after document fonts are ready');
});
