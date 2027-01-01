/**
 * 고정형 (Task 227). 빈 문서 본문에 복사한 글을 이어 붙인 뒤 1쪽·1문단과 캐럿 위치를 확인한다.
 * 주석 갱신 2027-01-01T07:38:15+09:00. 직전 파일 변경 2026-04-01T23:50:22+09:00 (6a68267a33ceaea08d791b47412228e6bea66b13).
 * 동적으로 만든 편집 상태를 검사한다. PDF·절대 픽셀 비교 대상은 없다.
 * 검증 근거: mydocs/pr/assets/open_20261231/clipboard-analysis.md
 */
import {
  runTest, createNewDocument, clickEditArea, typeText,
  screenshot, assert, getPageCount, getParagraphCount, getParaText,
} from './helpers.mjs';

async function isCollapsedAt(page, offset) {
  return page.evaluate(expected => {
    const cursor = window.__inputHandler.cursor;
    const pos = cursor.getPosition();
    return !cursor.hasSelection() && pos.sectionIndex === 0 && pos.paragraphIndex === 0
      && pos.charOffset === expected;
  }, offset);
}

runTest('복사/붙여넣기 테스트 (Task 227)', async ({ page }) => {
  // 1. 빈 문서 생성
  await createNewDocument(page);
  const initPages = await getPageCount(page);
  assert(initPages >= 1, `빈 문서 페이지 수 = ${initPages}`);
  console.log('  [1] 빈 문서 생성 완료');

  // 2. 편집 영역 클릭 + 텍스트 입력
  await clickEditArea(page);
  await typeText(page, 'abcdefg');
  await page.evaluate(() => new Promise(r => setTimeout(r, 500)));
  await screenshot(page, 'cp-01-typed');

  const text1 = await getParaText(page, 0, 0, 100);
  console.log(`  [2] 입력 후 텍스트: "${text1}"`);
  assert(text1 === 'abcdefg', `텍스트 입력 확인: ${text1}`);
  assert(await getPageCount(page) === 1, `입력 후 페이지 수 = 1 (기대: 1)`);

  // 3. 전체 선택 (Ctrl+A)
  await page.keyboard.down('Control');
  await page.keyboard.press('a');
  await page.keyboard.up('Control');
  await page.evaluate(() => new Promise(r => setTimeout(r, 300)));
  const selected = await page.evaluate(() => {
    const range = window.__inputHandler.cursor.getSelectionOrdered();
    return range && range.start.sectionIndex === 0 && range.end.sectionIndex === 0
      && range.start.paragraphIndex === 0 && range.end.paragraphIndex === 0
      && range.start.charOffset === 0 && range.end.charOffset === 7;
  });
  assert(selected, '[3] Ctrl+A로 첫 문단 7자 전체 선택');

  // macOS에서는 CDP 키 입력만으로 브라우저 편집 명령을 보장할 수 없다.
  // 같은 메모리 객체로 Studio의 copy와 paste를 연결하고 OS 클립보드는 건드리지 않는다.
  const data = process.platform === 'darwin' ? await page.evaluateHandle(() => new DataTransfer()) : null;
  if (data) {
    const copied = await data.evaluate(clipboardData => {
      const event = new ClipboardEvent('copy', { clipboardData, bubbles: true, cancelable: true });
      document.activeElement.dispatchEvent(event);
      const html = new DOMParser().parseFromString(clipboardData.getData('text/html'), 'text/html');
      return {
        handled: event.defaultPrevented,
        text: clipboardData.getData('text/plain'),
        htmlText: html.body.textContent.trim(),
      };
    });
    assert(copied.handled, '[4] Studio가 copy 이벤트 처리');
    assert(copied.text === 'abcdefg', 'text/plain에 선택한 본문 보존');
    assert(copied.htmlText === 'abcdefg', 'text/html에 선택한 본문 보존');
  } else {
    await page.keyboard.down('Control');
    await page.keyboard.press('c');
    await page.keyboard.up('Control');
    console.log('  [4] 복사 (Ctrl+C)');
  }
  await page.evaluate(() => new Promise(r => setTimeout(r, 300)));

  // 5. End 키로 선택 해제 + 줄 끝으로 이동
  await page.keyboard.press('End');
  await page.evaluate(() => new Promise(r => setTimeout(r, 300)));
  assert(await isCollapsedAt(page, 7), '[5] End로 선택 해제 후 본문 끝에 캐럿');

  if (data) {
    const pasted = await data.evaluate(clipboardData => {
      const event = new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true });
      document.activeElement.dispatchEvent(event);
      return event.defaultPrevented;
    });
    await data.dispose();
    assert(pasted, '[6] Studio가 paste 이벤트 처리');
  } else {
    await page.keyboard.down('Control');
    await page.keyboard.press('v');
    await page.keyboard.up('Control');
    console.log('  [6] 붙여넣기 (Ctrl+V)');
  }
  await page.evaluate(() => new Promise(r => setTimeout(r, 500)));
  await screenshot(page, 'cp-02-pasted');

  // 7. 검증
  const pageCount = await getPageCount(page);
  assert(pageCount === 1, `붙여넣기 후 페이지 수 = ${pageCount} (기대: 1)`);
  const paraCount = await getParagraphCount(page);
  assert(paraCount === 1, `붙여넣기 후 문단 수 = ${paraCount} (기대: 1)`);
  const text2 = await getParaText(page, 0, 0, 100);
  console.log(`  [9] 붙여넣기 후 텍스트: "${text2}"`);
  assert(text2 === 'abcdefgabcdefg', `텍스트 이어 붙여짐 확인: ${text2}`);
  assert(await isCollapsedAt(page, 14), '붙여넣은 14자 뒤에 캐럿');
  await screenshot(page, 'cp-03-final');
});
