import test from 'node:test';
import assert from 'node:assert/strict';

import { getLocale, getDisplayLocalePreference, setPreferredLocale, t } from '../src/i18n/index.ts';

test('표시 언어는 선택 즉시 양방향으로 바뀐다', () => {
  const before = getLocale();
  try {
    setPreferredLocale('en');
    assert.equal(getLocale(), 'en');
    assert.equal(getDisplayLocalePreference(), 'en');
    assert.equal(t('dialog.options.displayLanguage'), 'Display language');
    setPreferredLocale('ko');
    assert.equal(getLocale(), 'ko');
    assert.equal(getDisplayLocalePreference(), 'ko');
    assert.equal(t('dialog.options.displayLanguage'), '표시 언어');
  } finally {
    setPreferredLocale(before);
  }
});

test('문서와 저장소가 없는 환경에서도 자동 언어 선택이 동작한다', () => {
  assert.equal(typeof (globalThis as { document?: unknown }).document, 'undefined');
  const before = getLocale();
  try {
    setPreferredLocale('auto');
    assert.equal(getLocale(), 'ko');
    assert.equal(getDisplayLocalePreference(), 'auto');
  } finally {
    setPreferredLocale(before);
  }
});
