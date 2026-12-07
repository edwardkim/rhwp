import test from 'node:test';
import { codeOnly } from './support/source-guard.ts';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { assertShowsText, assertDoesNotShowText } from './support/i18n-text.ts';
const commandSource = readFileSync(
  new URL('../src/command/commands/file.ts', import.meta.url),
  'utf8',
);
const indexHtml = readFileSync(
  new URL('../index.html', import.meta.url),
  'utf8',
);
const printSurfaceSource = readFileSync(
  new URL('../src/command/print-surface.ts', import.meta.url),
  'utf8',
);
const toolbarCss = readFileSync(
  new URL('../src/styles/toolbar.css', import.meta.url),
  'utf8',
);
const pdfDialogSource = readFileSync(
  new URL('../src/ui/pdf-print-dialog.ts', import.meta.url),
  'utf8',
);
const optionsDialogSource = readFileSync(
  new URL('../src/ui/options-dialog.ts', import.meta.url),
  'utf8',
);
const printHtml = readFileSync(
  new URL('../public/print.html', import.meta.url),
  'utf8',
);

test('PDF와 인쇄 미리보기는 페이지 준비 pipeline을 공유하고 surface만 분리한다', () => {
  assert.match(commandSource, /runPdfPrint\(services\)/);
  assert.match(commandSource, /runPrintPreview\(services\)/);
  assert.equal(commandSource.match(/capturePrintSource\(services,/g)?.length, 2);
  assert.match(commandSource, /makePrintPages\(source, decision\.memos\)/);
  assert.match(commandSource, /updateMemos = \(options: PrintMemoOptions\) => makePrintPages\(source, options\)/);
  assert.match(commandSource, /createPrintSurface\(\)/);
  assert.match(commandSource, /createPrintPreviewSurface\(\)/);
  assert.match(commandSource, /surface\.window\.print\(\)/);
  assert.match(printSurfaceSource, /hostWindow\.open\(surfaceUrl, '_blank'\)/);
  assert.doesNotMatch(printSurfaceSource, /about:blank/);
});

test('print pipeline은 명시적인 print profile SVG만 사용한다', () => {
  assert.match(commandSource, /renderPageSvgWithProfile\(i, 'print'\)/);
  assert.doesNotMatch(commandSource, /wasm\.renderPageSvg\(i\)/);
});

test('PDF 저장은 통합 다른 이름으로 저장의 파일 형식으로 진입한다', () => {
  // HWP/HWPX/PDF 형식별 개별 메뉴는 '다른 이름으로 저장'의 파일 형식 목록으로 합쳤다.
  assert.match(indexHtml, /data-cmd="file:save-as"/);
  assert.doesNotMatch(indexHtml, /data-cmd="file:print-to-pdf"/);
  assert.doesNotMatch(indexHtml, /data-cmd="file:save-as-hwpx?"/);
  // 형식 목록에 PDF가 있고, PDF 선택은 기존 인쇄 경유 PDF 경로를 탄다.
  assert.match(commandSource, /choices\.push\('pdf'\)/);
  // PDF 는 문서 암호를 담지 못하므로 보호 문서는 평문 PDF 를 만들기 전에 확인하고,
  // 입력한 파일 이름을 PDF 기본 파일명으로 넘긴다.
  assert.match(
    commandSource,
    /if \(format === 'pdf'\) \{[\s\S]*?requiresPasswordForSave[\s\S]*?showConfirm\([\s\S]*?exportUnprotected[\s\S]*?if \(!confirmed\) return;\s*\}\s*await runPdfPrint\(services, selection\.fileName\);/,
  );
  assert.match(
    toolbarCss,
    /\.icon-pdf\s*\{\s*background-position:\s*calc\(-40px \* 3\) calc\(-40px \* 0\);\s*\}/,
  );
  assert.match(indexHtml, /data-cmd="file:print"/);
});

test('PDF 경로는 안내·진행 모달을 닫은 뒤 native 인쇄창을 호출한다', () => {
  assert.match(pdfDialogSource, /PDF_PRINT_GUIDANCE/);
  assertShowsText(pdfDialogSource, '인쇄 창 열기');
  assertShowsText(pdfDialogSource, '다음부터 이 안내를 표시하지 않기');
  assert.match(pdfDialogSource, /printProgressText\('pdf'/);
  assert.match(commandSource, /getShowPdfPrintGuidance\(\)/);
  assert.match(commandSource, /setShowPdfPrintGuidance\(false\)/);
  assertShowsText(optionsDialogSource, 'PDF로 저장할 때 저장 방법 안내 표시');
  assert.match(commandSource, /dialog\.closeBeforePrint\(\)/);
  assert.match(commandSource, /await waitForHostPaint\(\)/);
  assert.match(commandSource, /document\.title = pdfPrintTitle\(fileName \|\| wasm\.fileName\)/);
  assert.match(commandSource, /document\.title = originalDocumentTitle/);
  assert.doesNotMatch(commandSource, /data\.toastKind|PDF_FEEDBACK_MIN_VISIBLE_MS/);
});

test('인쇄 전용 문서는 same-origin 미리보기 loading surface를 제공한다', () => {
  assert.match(printHtml, /인쇄 미리보기를 준비하고 있습니다/);
  assert.match(commandSource, /appendPrintPreviewBar/);
  assert.match(codeOnly(commandSource), /id = 'print-btn'/);
  assert.match(codeOnly(commandSource), /id = 'close-btn'/);
});

test('print pipeline은 저장 handle·파일명·dirty 상태를 변경하지 않는다', () => {
  const printSection = commandSource.slice(
    commandSource.indexOf('function capturePrintSource'),
    commandSource.indexOf('export const fileCommands'),
  );
  assert.ok(printSection.length > 0, '인쇄 경로가 검사 범위에 포함된다');
  assert.doesNotMatch(printSection, /\.fileName\s*=/);
  assert.doesNotMatch(printSection, /\.currentFileHandle\s*=/);
  assert.doesNotMatch(printSection, /documentState\.(markDirty|markClean)\(/);
});
