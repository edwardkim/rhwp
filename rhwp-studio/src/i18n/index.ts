/**
 * 언어팩 진입점.
 *
 * 앱 시작 시 `initI18n()` 을 한 번 부르면 로케일이 결정되고 정적 마크업이 갱신된다.
 * 이후 문자열은 `t('key')` 로 얻는다.
 *
 * 기본 로케일은 'ko' 이고 ko 카탈로그는 원문을 담는다. 따라서 번역이 하나도 없어도
 * 화면은 도입 전과 같다.
 */

import koCatalog from './locales/ko.ts';
import enCatalog from './locales/en.ts';
import { getLocale, normalizeLocale, registerCatalog, setLocale, type Locale } from './core.ts';
import { applyI18nToDom } from './dom.ts';
import { collectBrowserSources, resolveLocale, storeLocale, readLocalePreference, LOCALE_QUERY_PARAM, type LocalePreference } from './resolve.ts';

export {
  DEFAULT_LOCALE,
  formatMessage,
  getEffectiveLocale,
  getLocale,
  hasTranslation,
  isSupportedLocale,
  normalizeLocale,
  t,
  type Catalog,
  type Locale,
  type MessageParams,
} from './core.ts';
export { applyI18nToDom, applyI18nToElement, bindLocaleText, localizeText, captureLocaleText } from './dom.ts';
export { LOCALE_QUERY_PARAM, resolveLocale, readLocalePreference, type LocalePreference } from './resolve.ts';

// 번들 카탈로그는 모듈을 읽는 순간 등록한다.
//
// initI18n() 안에서 등록하면, 그 함수를 부르지 않는 경로(단위 테스트가 대화상자
// 모듈만 직접 부르는 경우 등)에서 t() 가 원문 대신 키를 낸다. 원문 폴백은
// 초기화 여부와 무관하게 언제나 살아 있어야 한다.
registerCatalog('ko', koCatalog as Record<string, string>);
registerCatalog('en', enCatalog as Record<string, string>);

// 로케일도 이 시점에 정한다.
//
// 모듈 최상위에서 t() 를 부르는 코드(상수 표 등)는 initI18n() 보다 먼저 평가된다.
// 그때 로케일이 아직 기본값이면 그 표만 영어 화면에서 한국어로 남는다.
// 로케일 결정은 DOM 이 필요 없으므로(질의 문자열·저장값·브라우저 설정) 여기서 해도 된다.
setLocale(resolveLocale(collectBrowserSources()));

/**
 * 정적 마크업을 결정된 로케일로 갱신한다. 두 번 불러도 안전하다.
 *
 * 로케일 자체는 모듈이 읽힐 때 이미 정해졌다. 여기서는 DOM 이 준비된 뒤에
 * 해야 하는 일만 한다.
 * @returns 적용된 로케일
 */
export function initI18n(): Locale {
  // DOM 이 준비된 뒤 초기 언어를 적용한다.
  applyI18nToDom();
  return getLocale();
}

let selectedPreference: LocalePreference | undefined;

/** 현재 링크에서 지정한 언어도 설정 대화상자에 반영한다. */
export function getDisplayLocalePreference(): LocalePreference {
  const sources = collectBrowserSources();
  const query = new URLSearchParams(sources.search ?? '').get(LOCALE_QUERY_PARAM);
  return selectedPreference ?? normalizeLocale(query) ?? readLocalePreference();
}

/** 사용자가 확인하면 현재 편집기의 표시 언어를 갱신한다. */
export function setPreferredLocale(locale: LocalePreference): void {
  selectedPreference = locale;
  storeLocale(locale);
  const previous = getLocale();
  const next = resolveLocale({ ...collectBrowserSources(), search: null, stored: locale });
  // 명시적 사용자 선택이 현재 링크의 언어보다 우선한다. 다른 URL 상태는 보존한다.
  if (typeof window !== 'undefined') {
    const url = new URL(window.location.href);
    if (url.searchParams.has(LOCALE_QUERY_PARAM)) {
      url.searchParams.delete(LOCALE_QUERY_PARAM);
      window.history.replaceState(window.history.state, '', url);
    }
  }
  if (next === previous) return;
  setLocale(next);
  if (typeof document !== 'undefined') {
    applyI18nToDom(document, previous);
    document.dispatchEvent(new Event('rhwp-locale-changed'));
  }
}
