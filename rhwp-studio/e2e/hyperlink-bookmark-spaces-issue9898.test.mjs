/** #9898 저장된 책갈피 하이퍼링크의 실제 포인터 이동. */
import { strict as assert } from 'node:assert';
import { runTest, createNewDocument } from './helpers.mjs';

await runTest('#9898 bookmark name navigation', async ({ page }) => {
  // 원문 책갈피 이름의 공백과 퍼센트 문자를 보존해 저장본의 실제 링크를 따라간다.
  const bookmarkName = '  가%20 ';
  for (const format of ['hwp', 'hwpx']) {
    await createNewDocument(page);
    const target = await page.evaluate(async ({ format, bookmarkName }) => {
      const wasm = window.__wasm;
      const { HwpDocument } = wasm.getWasmModuleExports();
      const fixture = HwpDocument.createEmpty();
      try {
        fixture.createBlankDocument();
        fixture.insertText(0, 0, 0, '책갈피 링크');
        fixture.splitParagraph(0, 0, 6);
        fixture.insertText(0, 1, 0, '책갈피 목적지');
        fixture.addBookmark(0, 1, 0, '가%20');
        fixture.addBookmark(0, 1, 3, bookmarkName);
        fixture.insertHyperlinkEx(JSON.stringify({
          target: { section: 0, para: 0, cellPath: [] }, start: 0, end: 6, bookmark: bookmarkName,
        }));
        const bytes = format === 'hwp' ? fixture.exportHwp() : fixture.exportHwpx();
        wasm.loadDocument(bytes, 'bookmark-spaces.' + format);
      } finally {
        fixture.free();
      }
      await window.__canvasView.loadDocument();
      return wasm.getBookmarks().find(bookmark => bookmark.name === bookmarkName);
    }, { format, bookmarkName });
    assert.ok(target);
    const linkPoint = await page.evaluate(() => {
      const ih = window.__inputHandler;
      const rect = window.__wasm.getSelectionRects(0, 0, 1, 0, 3)[0];
      const content = document.querySelector('#scroll-content');
      const box = content.getBoundingClientRect();
      const zoom = ih.viewportManager.getZoom();
      return {
        x: box.left + ih.virtualScroll.getPageLeftResolved(rect.pageIndex, content.clientWidth)
          + (rect.x + rect.width / 2) * zoom,
        y: box.top + ih.virtualScroll.getPageOffset(rect.pageIndex) + (rect.y + rect.height / 2) * zoom,
      };
    });
    await page.mouse.move(linkPoint.x, linkPoint.y);
    assert.equal(await page.$eval('#scroll-container', el => el.title), '?' + bookmarkName);
    await page.mouse.click(linkPoint.x, linkPoint.y);
    await page.waitForFunction(bookmark => {
      const position = window.__inputHandler.cursor.getPosition();
      return position.sectionIndex === bookmark.sec && position.paragraphIndex === bookmark.para
        && position.charOffset === bookmark.charPos;
    }, {}, target);
  }
  console.log('PASS: saved HWP/HWPX links reach the exact bookmark name');
});
