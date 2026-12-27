// 관계형·고정형. 허용한 미리보기 주소만 이미지에 전달하고 입력 길이 상한을 지킨다.
// 주석 갱신 2026-12-27T15:27:07+09:00. 직전 파일 변경 2026-12-27T03:10:26+09:00 4a0ec805e64889c92cfccce6d0f29654155373cb.
// 2026-12-27에 Node 검사 4건을 통과했다. HTTP(S)와 허용 래스터의 Base64 주소를 보존하고,
// 14 × 1,024 × 1,024자 상한을 넘는 주소나 허용하지 않은 형식은 이미지 생성 전에 거부했다.
// 문자열과 모의 DOM을 검사하므로 문서의 쪽별 실루엣 측정은 적용하지 않는다.
// 실제 이미지 디코딩 결과는 mydocs/pr/assets/dragonnite1221-20261227/webkit.tsv에 있다.
// Node 검사 기록은 mydocs/pr/assets/dragonnite1221-20261227/correction/README.md에 있다.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const source = readFileSync(new URL('./content-script.js', import.meta.url), 'utf8');

function sliceOrThrow(startMarker, endMarker) {
  const start = source.indexOf(startMarker);
  assert.notEqual(start, -1, `missing marker: ${startMarker}`);
  const end = source.indexOf(endMarker, start);
  assert.notEqual(end, -1, `missing end marker after: ${startMarker}`);
  return source.slice(start, end);
}

const validatorSource = sliceOrThrow('const MAX_THUMBNAIL_SOURCE_LENGTH', '// Retained for the page-controlled');
const { normalizeSafeThumbnailSource } = new Function(
  `${validatorSource}\nreturn { normalizeSafeThumbnailSource };`
)();

test('Safari thumbnail sources are validated at the DOM sink', () => {
  assert.match(source, /SAFE_THUMBNAIL_DATA_URI\s*=\s*\/\^data:image\\\//);
  assert.match(source, /png\|jpeg\|gif\|webp\|bmp/);
  assert.match(source, /MAX_THUMBNAIL_SOURCE_LENGTH = 14 \* 1024 \* 1024/);
  assert.match(source, /function normalizeSafeThumbnailSource\(value\)/);
  assert.match(
    source,
    /const safeSrc = normalizeSafeThumbnailSource\(src\);\s*if \(!safeSrc\) return false;\s*const img = document\.createElement\('img'\);\s*img\.src = safeSrc;/
  );
  assert.doesNotMatch(source, /img\.src = src;/);
});

test('normalizeSafeThumbnailSource accepts http(s) URLs and base64 raster data URIs only', () => {
  assert.equal(normalizeSafeThumbnailSource('https://example.com/a.png'), 'https://example.com/a.png');
  assert.equal(normalizeSafeThumbnailSource('http://example.com/a.png'), 'http://example.com/a.png');
  for (const mime of ['png', 'jpeg', 'gif', 'webp', 'bmp']) {
    const uri = `data:image/${mime};base64,AAAA`;
    assert.equal(normalizeSafeThumbnailSource(uri), uri);
  }
  assert.equal(normalizeSafeThumbnailSource('data:image/PNG;base64,AAAA'), 'data:image/PNG;base64,AAAA');

  assert.equal(normalizeSafeThumbnailSource('javascript:alert(1)'), null);
  assert.equal(normalizeSafeThumbnailSource('data:text/html;base64,AAAA'), null);
  assert.equal(normalizeSafeThumbnailSource('data:image/svg+xml;base64,AAAA'), null);
  assert.equal(normalizeSafeThumbnailSource('data:image/png;base64,AAAA<script>'), null);
  assert.equal(normalizeSafeThumbnailSource(''), null);
  assert.equal(normalizeSafeThumbnailSource(null), null);
  assert.equal(normalizeSafeThumbnailSource({ href: 'https://example.com' }), null);
});

test('normalizeSafeThumbnailSource rejects oversized data URIs', () => {
  const prefix = 'data:image/png;base64,';
  const maxLength = 14 * 1024 * 1024;
  const atLimit = prefix + 'A'.repeat(maxLength - prefix.length);
  assert.equal(atLimit.length, maxLength);
  assert.equal(normalizeSafeThumbnailSource(atLimit), atLimit);
  assert.equal(normalizeSafeThumbnailSource(`${atLimit}A`), null);
});

test('insertThumbnail drops rejected sources instead of assigning them to img.src', () => {
  const sinkSource = sliceOrThrow('function insertThumbnail(container, src) {', 'function showHoverCard(anchor)');
  const created = [];
  const appendChild = [];
  const fakeDocument = {
    createElement(tag) {
      const el = { tag, src: '', style: {} };
      created.push(el);
      return el;
    },
  };
  const insertThumbnail = new Function(
    'document',
    'normalizeSafeThumbnailSource',
    `${sinkSource}\nreturn insertThumbnail;`
  )(fakeDocument, normalizeSafeThumbnailSource);

  const container = {
    style: {},
    appendChild(el) { appendChild.push(el); },
  };

  assert.equal(insertThumbnail(container, 'javascript:alert(1)'), false);
  assert.equal(created.length, 0);
  assert.equal(appendChild.length, 0);

  const uri = 'data:image/png;base64,AAAA';
  assert.equal(insertThumbnail(container, uri), true);
  assert.equal(created.length, 1);
  assert.equal(created[0].src, uri);
  assert.equal(created[0].referrerPolicy, 'no-referrer');
  assert.equal(appendChild.length, 1);
  assert.equal(container.style.display, '');
});
