/**
 * 로케일 결정: URL → 저장된 선택 → 브라우저 언어 → 한국어.
 * 저장된 값이 없으면 브라우저 언어를 따른다. 명시적 URL은 임베드와 링크의 언어를 우선한다.
 */
import { DEFAULT_LOCALE, normalizeLocale, type Locale } from './core.ts';

/**
 * 사용자가 고른 로케일을 담는 localStorage 키. 기존 설정 키와 분리해 둔다.
 * public/locale-init.js 도 같은 키를 읽는다(번들 밖이라 import 못 함) — tests/i18n-locale-init.test.ts 가 묶는다.
 */
export const LOCALE_STORAGE_KEY = 'rhwp-locale';

/** URL 질의 문자열에서 로케일을 읽을 때 쓰는 이름. */
export const LOCALE_QUERY_PARAM = 'lang';

export type LocalePreference = Locale | 'auto';

/** 결정에 필요한 입력. 순수 함수로 시험할 수 있도록 전부 주입받는다. */
export interface LocaleSources {
  /** `location.search` 형태의 질의 문자열. */
  search?: string | null;
  /** 저장된 사용자 선택. */
  stored?: string | null;
  /** `navigator.language` 등 브라우저 선호 언어. */
  navigator?: string | null;
  /** 브라우저 언어를 따를지. 기본 true. */
  preferBrowserLanguage?: boolean;
}

/** 우선순위대로 첫 번째로 인식되는 값을 고른다. 없으면 기본값. */
export function resolveLocale(sources: LocaleSources): Locale {
  const fromQuery = normalizeLocale(readQueryLocale(sources.search));
  if (fromQuery) return fromQuery;

  const fromStored = normalizeLocale(sources.stored);
  if (fromStored) return fromStored;

  if (sources.preferBrowserLanguage !== false) {
    const fromNavigator = normalizeLocale(sources.navigator);
    if (fromNavigator) return fromNavigator;
  }

  return DEFAULT_LOCALE;
}

function readQueryLocale(search: string | null | undefined): string | null {
  if (!search) return null;
  try {
    return new URLSearchParams(search).get(LOCALE_QUERY_PARAM);
  } catch {
    return null;
  }
}

/**
 * 브라우저 환경에서 실제 입력을 모은다. 저장소 접근이 막혀 있어도 실패하지 않는다.
 *
 * 브라우저가 아닌 테스트나 서버 환경에서는 한국어 기본값을 유지한다.
 */
export function collectBrowserSources(): LocaleSources {
  return {
    search: typeof location === 'undefined' ? null : location.search,
    stored: readStoredLocale(),
    navigator: typeof window === 'undefined' || typeof navigator === 'undefined' ? null : navigator.language,
  };
}

export function readStoredLocale(): string | null {
  try {
    return localStorage.getItem(LOCALE_STORAGE_KEY);
  } catch {
    return null;
  }
}

/** 사용자 선택을 저장한다. 사생활 모드 등으로 막혀 있으면 조용히 넘어간다. */
export function readLocalePreference(): LocalePreference {
  return normalizeLocale(readStoredLocale()) ?? 'auto';
}

export function storeLocale(locale: LocalePreference): void {
  try {
    if (locale === 'auto') localStorage.removeItem(LOCALE_STORAGE_KEY);
    else localStorage.setItem(LOCALE_STORAGE_KEY, locale);
  } catch {
    /* 저장할 수 없는 환경에서도 동작은 계속되어야 한다 */
  }
}
