// [Task #2370 클러스터 D] 소스 가드용 구간 추출 헬퍼.
//
// 정적 소스 가드는 "함수 A 안에 호출 B 가 있는가"를 자주 묻는데, 지금까지는
// `src.slice(idx, idx + 700)` 같은 **고정 창**이나 주석 문자열을 종료 키로 써 왔다.
// 둘 다 무해한 리팩터(주석 편집·함수 순서 변경·본문 증가)에 오탐/누탐한다.
// 여기서는 괄호·중괄호를 실제로 세어 구간을 잡는다 — 문자열/주석 안의 괄호는
// 건너뛰므로 본문이 길어져도, 주석이 바뀌어도 결과가 같다.

/** `from` 에서 시작해 그 뒤 첫 `open` 부터 짝이 맞는 `close` 까지(포함) 잘라낸다. */
export function balancedFrom(src: string, from: string, open: '(' | '{'): string {
  const start = src.indexOf(from);
  if (start === -1) throw new Error(`소스에서 찾지 못함: ${from}`);
  const openIdx = src.indexOf(open, start);
  if (openIdx === -1) throw new Error(`${from} 뒤에 ${open} 가 없음`);
  return src.slice(start, matchingIndex(src, openIdx) + 1);
}

/** 함수 선언의 매개변수 목록 뒤에 있는 실제 본문 블록을 잘라낸다. */
export function functionBodyFrom(src: string, from: string): string {
  const start = src.indexOf(from);
  if (start === -1) throw new Error(`소스에서 찾지 못함: ${from}`);
  const paramsOpen = src.indexOf('(', start);
  if (paramsOpen === -1) throw new Error(`${from} 뒤에 매개변수 목록이 없음`);
  const paramsClose = matchingIndex(src, paramsOpen);
  const bodyOpen = src.indexOf('{', paramsClose + 1);
  if (bodyOpen === -1) throw new Error(`${from} 뒤에 함수 본문이 없음`);
  return src.slice(start, matchingIndex(src, bodyOpen) + 1);
}

/** `openIdx` 의 괄호와 짝이 맞는 닫는 괄호의 인덱스. 문자열·주석 내부는 무시한다. */
export function matchingIndex(src: string, openIdx: number): number {
  const open = src[openIdx];
  const close = open === '(' ? ')' : open === '{' ? '}' : open === '[' ? ']' : '';
  if (!close) throw new Error(`여는 괄호가 아님: ${open}`);

  let depth = 0;
  for (let i = openIdx; i < src.length; i += 1) {
    const skipped = skipNonCode(src, i);
    if (skipped !== i) {
      i = skipped - 1;
      continue;
    }
    const ch = src[i];
    if (ch === open) depth += 1;
    else if (ch === close) {
      depth -= 1;
      if (depth === 0) return i;
    }
  }
  throw new Error(`짝이 맞는 ${close} 를 찾지 못함`);
}

/**
 * `i` 가 문자열/템플릿/주석의 시작이면 그 끝 **다음** 인덱스를, 아니면 `i` 를 반환한다.
 * (정규식 리터럴은 다루지 않는다 — 가드 대상 소스에 괄호를 담은 정규식이 나오면
 *  그때 확장할 것.)
 */
export function skipNonCodePublic(src: string, i: number): number {
  return skipNonCode(src, i);
}

function skipNonCode(src: string, i: number): number {
  const ch = src[i];
  if (ch === '/' && src[i + 1] === '/') {
    const nl = src.indexOf('\n', i);
    return nl === -1 ? src.length : nl;
  }
  if (ch === '/' && src[i + 1] === '*') {
    const end = src.indexOf('*/', i + 2);
    return end === -1 ? src.length : end + 2;
  }
  if (ch === "'" || ch === '"' || ch === '`') {
    for (let j = i + 1; j < src.length; j += 1) {
      if (src[j] === '\\') { j += 1; continue; }
      if (src[j] === ch) return j + 1;
    }
    return src.length;
  }
  return i;
}

/** `callee(` 로 시작하는 모든 호출의 전체 텍스트(인자 포함). */
export function callsOf(src: string, callee: string): string[] {
  const out: string[] = [];
  const needle = `${callee}(`;
  for (let i = src.indexOf(needle); i !== -1; i = src.indexOf(needle, i + 1)) {
    // `foo.bar(` 에서 `bar(` 를 찾은 것처럼 이름 일부만 걸린 경우 제외.
    if (/[A-Za-z0-9_$]/.test(src[i - 1] ?? '')) continue;
    out.push(src.slice(i, matchingIndex(src, i + callee.length) + 1));
  }
  return out;
}

/**
 * `pattern` 의 모든 매치가 `ranges` 중 하나에 포함되는지. 포함되지 않은 매치를 돌려준다.
 *
 * 구간을 찾을 때 두 가지를 지킨다 — 이 헬퍼가 조용히 틀리면 가드가 초록인 채로
 * 회귀를 통과시키므로(이 파일이 고치려는 바로 그 실패 모드) 방어적으로 쓴다.
 *
 * 1. **길이를 자기 문자열에서 센다.** 먼저 `indexOf` 로 걸러 낸 뒤 인덱스만 모으면
 *    걸러진 원소 때문에 뒤 항목의 길이가 어긋난다(짝이 밀림).
 * 2. **같은 텍스트가 여러 번 나오면 각 출현을 모두 구간으로 잡는다.** `indexOf` 는
 *    첫 출현만 주므로, 텍스트가 같은 호출이 둘 있으면 두 번째의 실제 위치가
 *    "구간 밖"으로 오판된다.
 * 찾지 못한 `range` 는 호출부의 전제가 깨진 것이므로 조용히 넘기지 않고 던진다.
 */
export function matchesOutside(src: string, pattern: RegExp, ranges: string[]): string[] {
  const spans: Array<readonly [number, number]> = [];
  for (const r of ranges) {
    let at = src.indexOf(r);
    if (at === -1) throw new Error(`구간을 소스에서 찾지 못함(호출부 전제 위반): ${r.slice(0, 60)}…`);
    while (at !== -1) {
      spans.push([at, at + r.length] as const);
      at = src.indexOf(r, at + 1);
    }
  }
  const outside: string[] = [];
  for (const m of src.matchAll(pattern)) {
    const at = m.index ?? -1;
    if (!spans.some(([a, b]) => at >= a && at < b)) outside.push(m[0]);
  }
  return outside;
}

/**
 * [#6335] 주석만 공백으로 치환한 사본 — 코드·문자열·줄 구조(개행)는 보존한다.
 * 전문(full-source) pin 이 주석 속 선언 인용에 첫-매치되는 오염을 막는 데 쓴다
 * (#6333 리뷰에서 적발된 계급의 전수 일반화). 문자열을 매치하는 pin 이 많아
 * 문자열은 보존이 관건이다. CSS 등 비 TS/JS 소스에는 쓰지 않는다.
 */
export function codeOnly(src: string): string {
  let out = '';
  for (let i = 0; i < src.length; ) {
    const ch = src[i];
    if (ch === '/' && (src[i + 1] === '/' || src[i + 1] === '*')) {
      const end = skipNonCode(src, i);
      for (let j = i; j < end; j += 1) out += src[j] === String.fromCharCode(10) ? src[j] : ' ';
      i = end;
      continue;
    }
    if (ch === "'" || ch === '"' || ch === '`') {
      const end = skipNonCode(src, i);
      out += src.slice(i, end);
      i = end;
      continue;
    }
    out += ch;
    i += 1;
  }
  return out;
}

// ───────────────────────────────────────────────────────────────────────────
// [#11291 N1] 이름 기반·위치 내성 멤버 추출.
//
// 화이트박스 가드가 "파일 경로 + 가시성 서명"을 하드코딩하면, 순수 이동
// 리팩터(클래스 메서드 → sibling 모듈 함수)마다 테스트가 깨진다 — #11291
// 1라운드에서 7파일·25단언이 이 이유로 이동을 막았다. 이 추출기는 engine 의
// input-handler 계열 전 파일에서 멤버를 이름으로 찾고, 한 줄 위임 래퍼
// (`return _mod.name.call(...)`)는 실체가 아니므로 건너뛴다. 본문 텍스트는
// 이동 전후 바이트 동일(순수 이동 원칙)이라 내용 단언은 그대로 성립한다.
// ───────────────────────────────────────────────────────────────────────────

import { readFileSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const ENGINE_DIR = join(dirname(fileURLToPath(import.meta.url)), '../../src/engine');

function engineMemberFiles(): string[] {
  return readdirSync(ENGINE_DIR)
    .filter((f) => f === 'input-handler.ts' || (f.startsWith('input-handler-') && f.endsWith('.ts')))
    .sort();
}

function isDelegateWrapper(text: string, name: string): boolean {
  // 한 줄 위임(return _mod.x.call) 또는 effect 수집형 위임처럼 본문이 3줄 이하이고
  // 모듈 함수로 call 위임하는 형태는 실체가 아니다.
  if (!new RegExp(`_\\w+\\.${name}\\.call\\(`).test(text)) return false;
  const bodyLines = text.split('\n').slice(1, -1).filter((l) => l.trim().length > 0);
  return bodyLines.length <= 3;
}

/**
 * 멤버(클래스 메서드 또는 모듈 함수)의 전체 텍스트를 이름으로 찾는다.
 * 반환: { file(상대), text }. 위임 래퍼는 제외하고, 실체가 여럿이면 던진다
 * (동명 모듈 함수가 여러 파일에 있으면 opts.file 로 지목할 것).
 */
export function engineMemberSource(
  name: string,
  opts: { file?: string; includeDelegates?: boolean } = {},
): { file: string; text: string } {
  const headerPatterns = [
    new RegExp(`^  (?:public |private |protected )?(?:async )?${name}\\(`, 'm'),
    new RegExp(`^export (?:async )?function ${name}\\(`, 'm'),
  ];
  const found: Array<{ file: string; text: string }> = [];
  const files = opts.file ? [opts.file] : engineMemberFiles();
  for (const file of files) {
    const src = readFileSync(join(ENGINE_DIR, file), 'utf8');
    for (const pattern of headerPatterns) {
      let searchFrom = 0;
      for (;;) {
        const m = pattern.exec(src.slice(searchFrom));
        if (!m) break;
        const at = searchFrom + (m.index ?? 0);
        // 멤버 끝은 코드 인지 깊이 걷기로 찾는다: depth 가 0 으로 돌아오는 `}` 중
        // **줄 끝(공백 뒤 개행/EOF)에 있는 것**만 종료로 친다. 이 규칙은
        // ① 객체 리터럴 반환 타입(`): { … } | null {` — 닫는 `}` 뒤에 타입이
        // 이어짐), ② 매개변수 기본값 `= { … }`(뒤에 `,`/`)`), ③ 한 줄 본문
        // (`{ return …; }` — 닫는 `}` 가 줄 끝) 을 모두 올바르게 가른다.
        // (리뷰 검출: 종전 "줄 끝 `{`" 탐색은 한 줄 본문을 지나쳐 다음 멤버의
        //  본문을 조용히 반환할 수 있었다.)
        let end = -1;
        let depth = 0;
        let seenOpen = false;
        for (let i = at; i < src.length; i += 1) {
          const skipped = skipNonCodePublic(src, i);
          if (skipped !== i) { i = skipped - 1; continue; }
          const ch = src[i];
          if (ch === '{') { depth += 1; seenOpen = true; }
          else if (ch === '}') {
            depth -= 1;
            if (seenOpen && depth === 0) {
              let j = i + 1;
              while (src[j] === ' ' || src[j] === '\r') j += 1;
              if (src[j] === '\n' || j >= src.length) { end = i; break; }
            }
          }
        }
        if (end === -1) throw new Error(`멤버 끝을 찾지 못함: ${name} (${file})`);
        const text = src.slice(at, end + 1);
        searchFrom = at + m[0].length;
        if (!opts.includeDelegates && isDelegateWrapper(text, name)) continue;
        found.push({ file, text });
      }
    }
  }
  if (found.length === 0) throw new Error(`engine 멤버를 찾지 못함: ${name}`);
  if (found.length > 1) {
    throw new Error(`engine 멤버가 여럿: ${name} → ${found.map((f) => f.file).join(', ')} (opts.file 로 지목)`);
  }
  return found[0];
}

/** 부재 단언용 — input-handler 계열 전 파일의 연결 소스(파일 경계 주석 포함). */
export function engineMembersCorpus(): string {
  return engineMemberFiles()
    .map((file) => `// ── ${file} ──\n` + readFileSync(join(ENGINE_DIR, file), 'utf8'))
    .join('\n');
}

/**
 * [#11291 N1] 멤버 본문을 **객체 리터럴 메서드** 형태로 정규화해 돌려준다 —
 * eval 조립형 fixture(`const holder = { <method> }`)용. 클래스 메서드든 sibling
 * 모듈 함수(`export function x(this: InputHandler, …)`)든 같은 결과를 준다.
 */
export function engineMemberAsObjectMethod(name: string, opts: { file?: string; includeDelegates?: boolean } = {}): string {
  let text = engineMemberSource(name, opts).text;
  text = text.replace(/^export (async )?function (\w+)\(this: InputHandler\)/,
    (_m, asyncKw, fn) => `${asyncKw ?? ''}${fn}()`);
  text = text.replace(/^export (async )?function (\w+)\(this: InputHandler, /,
    (_m, asyncKw, fn) => `${asyncKw ?? ''}${fn}(`);
  text = text.replace(/^\s*(?:private|public|protected)\s+/, '');
  return text;
}
