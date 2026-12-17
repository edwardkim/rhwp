// 관계형 검사. 실제 iOS Safari에서 관측한 폴백 입력 순서를 Studio/WASM에 재생한다.
// 본문·머리말·꼬리말·각주에서 확정 음절만 이력에 남고 원문과 캐럿이 복원돼야 한다.
import { fileURLToPath } from 'node:url';
import { runTest, createNewDocument, assert } from './helpers.mjs';

runTest('#3415 iOS 폴백 입력 이력과 원문 복원', async ({ page }) => {
  for (const mode of ['body', 'header', 'footer', 'footnote']) {
    await createNewDocument(page);
    const state = await page.evaluate(async mode => {
      const handler = window.__inputHandler;
      const wasm = window.__wasm;
      handler.cursor.exitHeaderFooterMode();
      handler.cursor.exitFootnoteMode();
      let prefix = '앞😀';
      let controlIdx = 0;
      if (mode === 'body') {
        wasm.insertText(0, 0, 0, prefix + '뒤');
      } else if (mode === 'footnote') {
        controlIdx = wasm.insertFootnote(0, 0, 0).controlIdx;
        const notePrefix = wasm.getFootnoteInfo(0, 0, controlIdx).texts[0];
        wasm.insertTextInFootnote(0, 0, controlIdx, 0, [...notePrefix].length, prefix + '뒤');
        prefix = notePrefix + prefix;
      } else {
        wasm.createHeaderFooter(0, mode === 'header', 0);
        wasm.insertTextInHeaderFooter(0, mode === 'header', 0, 0, 0, prefix + '뒤');
      }
      const start = [...prefix].length;
      handler._isIOS = true;
      handler.history.clear(wasm);
      if (mode === 'body') handler.cursor.moveTo({ sectionIndex: 0, paragraphIndex: 0, charOffset: start });
      else if (mode === 'footnote') {
        handler.cursor.enterFootnoteMode(0, 0, controlIdx, 0, 0);
        handler.cursor.setFnCursorPosition(0, start);
      } else {
        handler.cursor.enterHeaderFooterMode(mode === 'header', 0, 0, 0);
        handler.cursor.setHfCursorPosition(0, start);
      }
      const read = () => ({
        text: mode === 'body' ? wasm.getTextRange(0, 0, 0, 100)
          : mode === 'footnote' ? wasm.getFootnoteInfo(0, 0, controlIdx).texts[0]
          : JSON.parse(wasm.getHeaderFooterParaInfo(0, mode === 'header', 0, 0)).text,
        offset: mode === 'body' ? handler.cursor.getPosition().charOffset
          : mode === 'footnote' ? handler.cursor.fnCharOffset : handler.cursor.hfCharOffset,
        canUndo: handler.canUndo(),
      });
      const states = [read()];
      for (const value of ['ㅎ', '', '하', '', '한', '한ㄱ', '한', '한그', '한', '한글']) {
        handler.textarea.value = value;
        handler.onInput(new InputEvent('input', { inputType: value ? 'insertText' : 'deleteContentBackward' }));
        // 이력 병합시간 밖에서 다음 음절을 확정한 실제 키보드 입력을 재현한다.
        if (value === '한ㄱ') await new Promise(resolve => setTimeout(resolve, 350));
      }
      states.push(read());
      handler.performUndo(); states.push(read());
      handler.performUndo(); states.push(read());
      handler.performRedo(); states.push(read());
      handler.performRedo(); states.push(read());
      // 이전 입력 그룹과 별개인 다음 입력에서 브라우저의 앞부분 교정을 확인한다.
      await new Promise(resolve => setTimeout(resolve, 350));
      handler.textarea.value = '😀가';
      handler.onInput(new InputEvent('input', { inputType: 'insertText' }));
      await new Promise(resolve => setTimeout(resolve, 350));
      handler.textarea.value = '나';
      handler.onInput(new InputEvent('input', { inputType: 'insertReplacementText' }));
      const correction = [read()];
      handler.performUndo(); correction.push(read());
      handler.performUndo(); correction.push(read());
      handler.performUndo(); correction.push(read());
      const originalHwp = wasm.exportHwp();
      const originalHwpx = wasm.exportHwpx();
      const saved = [];
      for (const [format, original] of [['hwp', originalHwp], ['hwpx', originalHwpx]]) {
        let bytes = original;
        for (let round = 1; round <= 2; round++) {
          wasm.loadDocument(bytes, '3415.' + format);
          saved.push({ format, round, text: read().text });
          bytes = format === 'hwp' ? wasm.exportHwp() : wasm.exportHwpx();
        }
      }
      return { prefix, start, states, saved, correction };
    }, mode);
    const expected = ['', '한글', '한', '', '한', '한글'];
    for (let i = 0; i < expected.length; i++) {
      const actual = state.states[i];
      assert(actual.text === state.prefix + expected[i] + '뒤'
        && actual.offset === state.start + [...expected[i]].length,
      mode + ' 단계 ' + i + ': ' + JSON.stringify(actual));
    }
    assert(state.states[1].canUndo && !state.states[3].canUndo, mode + ' 이력 경계');
    for (let i = 0; i < 4; i++) {
      const extra = ['나', '😀가', '😀', ''][i];
      assert(state.correction[i].text === state.prefix + '한글' + extra + '뒤',
        mode + ' 버퍼 교정 ' + i + ': ' + JSON.stringify(state.correction[i]));
    }
    for (const saved of state.saved) {
      assert(saved.text === state.prefix + '한글뒤', mode + ' ' + saved.format + ' 저장 ' + saved.round + ': ' + JSON.stringify(saved));
    }
  }

  // #9354의 실제 머리말/꼬리말 끝 인라인 표는 요청 캐럿과 텍스트 인덱스가 다르다.
  for (const isHeader of [true, false]) {
    await createNewDocument(page);
    const filename = isHeader ? 'trailing-header.hwpx' : 'trailing-footer.hwpx';
    const file = new URL('../../tests/fixtures/issue9354/' + filename, import.meta.url);
    const input = await page.$('#file-input');
    await input.uploadFile(fileURLToPath(file));
    await page.waitForFunction(filename => {
      const fallback = [...document.querySelectorAll('.modal-overlay button')].find(button =>
        ['대체 글꼴로 보기', 'View with substitute fonts'].includes(button.textContent?.trim()));
      fallback?.click();
      return window.__wasm.fileName === filename && window.__inputHandler.isActive()
        && !document.documentElement.classList.contains('rhwp-busy') && !window.__documentState.isDirty();
    }, { timeout: 30000 }, filename);
    const states = await page.evaluate(async isHeader => {
      const handler = window.__inputHandler;
      handler._isIOS = true;
      handler.cursor.enterHeaderFooterMode(isHeader, 0, 0, 0);
      handler.cursor.setHfCursorPosition(0, 3);
      handler.history.clear(window.__wasm);
      const read = () => ({
        text: JSON.parse(handler.wasm.getHeaderFooterParaInfo(0, isHeader, 0, 0)).text,
        offset: handler.cursor.hfCharOffset,
      });
      const states = [read()];
      for (const value of ['ㅎ', '', '하', '', '한', '한ㄱ', '한', '한그', '한', '한글']) {
        handler.textarea.value = value;
        handler.onInput(new InputEvent('input', { inputType: value ? 'insertText' : 'deleteContentBackward' }));
        if (value === '한ㄱ') await new Promise(resolve => setTimeout(resolve, 350));
      }
      states.push(read());
      handler.performUndo(); states.push(read());
      handler.performUndo(); states.push(read());
      handler.performRedo(); states.push(read());
      handler.performRedo(); states.push(read());
      return states;
    }, isHeader);
    const expected = ['앞뒤', '앞뒤한글', '앞뒤한', '앞뒤', '앞뒤한', '앞뒤한글'];
    const offsets = [3, 4, 3, 3, 3, 4];
    for (let i = 0; i < expected.length; i++) {
      assert(states[i].text === expected[i] && states[i].offset === offsets[i],
        filename + ' 단계 ' + i + ': ' + JSON.stringify(states[i]));
    }
  }
});
