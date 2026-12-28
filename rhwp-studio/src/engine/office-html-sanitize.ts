/** jb: 오피스(Word/Excel/PowerPoint)·한글 CF_HTML 에서 코어 HTML 파서가 못 거르는 비내용 조각 제거.
 *
 * 정규식 치환을 늘어놓지 않고 **한 번 훑어서** 지운다. 치환은 `<!--<!-- -->` 처럼 겹친 입력에서
 * 여는 표지를 남기고, `</script >` 처럼 이름 뒤에 공백이 낀 닫는 태그를 놓친다. 스캔은 시작 표지를
 * 만나면 닫는 표지까지, 닫는 표지가 없으면 끝까지 버리므로 잔재가 구조적으로 남지 않는다.
 */

/** 내용이 아닌, 통째로 버릴 요소. `<body>` 안 `<style>` 은 코어가 텍스트로 흘린다. */
const NON_CONTENT_ELEMENTS = ['script', 'style', 'xml'] as const;

const CONDITIONAL_END = '<![endif]>';

/** 태그 이름이 여기서 끝나는가 — `<style>`·`<style ...>`·`<style/>` 는 맞고 `<styles>` 는 아니다. */
function isTagNameBoundary(code: number): boolean {
  return Number.isNaN(code) || code === 0x3e /* > */ || code === 0x2f /* / */ || code <= 0x20;
}

/** 여는 태그 위치에서 그 요소가 끝나는 색인. 닫는 태그가 없으면 문자열 끝(= 뒤를 통째로 버린다). */
function skipNonContentElement(html: string, lower: string, start: number, name: string): number {
  const tagEnd = html.indexOf('>', start);
  if (tagEnd < 0) return html.length; // 잘린 여는 태그
  if (html.charCodeAt(tagEnd - 1) === 0x2f) return tagEnd + 1; // <xml/> 처럼 스스로 닫은 태그
  let from = tagEnd + 1;
  for (;;) {
    const close = lower.indexOf(`</${name}`, from);
    if (close < 0) return html.length;
    // `</script >`·`</script\n>` 도 닫는 태그다 — 이름 뒤 공백을 건너뛴 자리가 `>` 여야 한다.
    let cursor = close + 2 + name.length;
    while (cursor < html.length && html.charCodeAt(cursor) <= 0x20) cursor += 1;
    if (cursor >= html.length) return html.length;
    if (html.charCodeAt(cursor) === 0x3e) return cursor + 1;
    from = close + 2 + name.length;
  }
}

/**
 * 코어 파서는 `<!--[` 로 시작하는 주석(MSO 조건부 주석, 한글의 254KB `<!--[data-hwpjson]{…}-->`)을
 * 못 걸러 뒤 본문 전체가 한 문단으로 뭉개지고 CSS 가 새어 나온다
 * (2026-09-03 실측: 이 주석만 빼면 표 4·문단 343 정상).
 * CF_HTML 의 Start/EndFragment 마커도 주석이라 여기서 함께 사라진다.
 */
export function sanitizeOfficeHtmlForCore(html: string): string {
  const lower = html.toLowerCase();
  let out = '';
  let index = 0;
  while (index < html.length) {
    const lt = html.indexOf('<', index);
    if (lt < 0) {
      out += html.slice(index);
      break;
    }
    out += html.slice(index, lt);

    if (lower.startsWith('<!--', lt)) {
      const end = lower.indexOf('-->', lt + 4);
      index = end < 0 ? html.length : end + 3;
      continue;
    }
    // downlevel-revealed <![if !supportEmptyParas]>…<![endif]>
    if (lower.startsWith('<![if', lt)) {
      const end = lower.indexOf(CONDITIONAL_END, lt);
      index = end < 0 ? html.length : end + CONDITIONAL_END.length;
      continue;
    }
    const dropped = NON_CONTENT_ELEMENTS.find(
      (name) =>
        lower.startsWith(`<${name}`, lt) &&
        isTagNameBoundary(lower.charCodeAt(lt + 1 + name.length)),
    );
    if (dropped) {
      index = skipNonContentElement(html, lower, lt, dropped);
      continue;
    }
    out += '<';
    index = lt + 1;
  }
  return out;
}

/** #7944. 미리보기 PNG보다 우선할 내용은 병합 없는 텍스트 표 한 개로 한정한다. */
export function isSingleTextCellGrid(html: string): boolean {
  if (!/<table\b/i.test(html)) return false;
  // OS의 CF_HTML 원본에는 HTML 앞에 바이트 위치를 기록한 헤더가 올 수 있다.
  const body = html.replace(/^\s*Version:[\d.]+\s+StartHTML:[^<]*(?=<html[\s>])/i, '');
  const template = document.createElement('template');
  template.innerHTML = sanitizeOfficeHtmlForCore(body);
  const fragment = template.content;
  const tables = fragment.querySelectorAll('table');
  if (tables.length !== 1 || fragment.querySelector(
    'img, picture, svg, canvas, object, embed, iframe, video, audio, math, input, br, caption',
  )) return false;

  const table = tables[0];
  const rows = Array.from(table.rows);
  const columns = rows[0]?.cells.length ?? 0;
  if (rows.length * columns < 2 || !table.textContent?.trim()) return false;
  if (rows.some(row => row.cells.length !== columns ||
      Array.from(row.cells).some(cell => cell.rowSpan !== 1 || cell.colSpan !== 1 ||
        cell.querySelectorAll('p').length > 1))) return false;
  table.remove();
  return !fragment.textContent?.trim();
}

/** 테두리 없음의 명시적 지정도 포함한다. collapse와 spacing은 선의 지정이 아니다. */
const BORDER_DECLARATION = /(?:^|[;{])\s*border(?:-(?!collapse\b|spacing\b)[\w-]+)?\s*:/i;

/** 외부 HTML 표의 테두리 미지정 시 선택적으로 한컴 표 기본 실선을 적용한다. */
export function prepareOfficeHtmlForCore(html: string, defaultTableBorder: boolean): string {
  const sanitized = sanitizeOfficeHtmlForCore(html);
  if (!defaultTableBorder || !/<table\b/i.test(sanitized)) return sanitized;

  // 코어가 제거하는 스타일시트에도 명시적 테두리가 있을 수 있다.
  // CSS의 우선순위를 임의로 바꾸지 않도록 이 경우 보정을 생략한다.
  const styleBlocks = html.matchAll(/<style\b[^>]*>([\s\S]*?)<\/style\s*>/gi);
  for (const [, css] of styleBlocks) {
    if (BORDER_DECLARATION.test(css)) return sanitized;
  }

  // 템플릿의 내용은 문서에 붙이지 않으므로 외부 리소스나 스크립트를 실행하지 않는다.
  const template = document.createElement('template');
  template.innerHTML = sanitized;
  let changed = false;
  for (const table of template.content.querySelectorAll('table')) {
    const members = [table, ...table.querySelectorAll('thead,tbody,tfoot,tr,td,th,col,colgroup')]
      .filter(element => element.closest('table') === table);
    if (members.some(element => element.hasAttribute('border') ||
        element.hasAttribute('frame') || element.hasAttribute('rules') ||
        BORDER_DECLARATION.test(element.getAttribute('style') ?? ''))) continue;
    for (const cell of members.filter(element => element.matches('td,th'))) {
      const style = cell.getAttribute('style') ?? '';
      cell.setAttribute('style', `${style};border:0.12mm solid #000000;`);
      changed = true;
    }
  }
  return changed ? template.innerHTML : sanitized;
}
