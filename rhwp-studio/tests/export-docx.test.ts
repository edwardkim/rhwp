import test from 'node:test';
import assert from 'node:assert/strict';

import { docxFileNameFor, runDocxExport, type DocxExportDeps } from '../src/command/export-docx.ts';
import {
  buildContentLossNotice,
  parseContentLossReport,
  type ContentLossReport,
} from '../src/core/export-content-loss.ts';

const EMPTY_REPORT: ContentLossReport = {
  schemaVersion: 1, outputFormat: 'docx', count: 0, losses: [],
};
const WMF_REPORT: ContentLossReport = {
  schemaVersion: 1,
  outputFormat: 'docx',
  count: 1,
  losses: [{
    code: 'controlOmitted',
    subject: 'control',
    path: '1구역 그림(WMF 형식은 변환할 수 없음)',
    reason: 'unsupportedByOutputFormat',
    resourceId: 3,
  }],
};

interface Harness {
  deps: DocxExportDeps;
  downloads: Array<{ name: string; size: number }>;
  written: Array<{ name: string; size: number }>;
  pickerCalls: Array<Record<string, unknown>>;
}

function harness(options: {
  picker?: 'ok' | 'cancel' | 'fail-write' | 'none';
  report?: ContentLossReport;
  convertError?: Error;
} = {}): Harness {
  const downloads: Harness['downloads'] = [];
  const written: Harness['written'] = [];
  const pickerCalls: Harness['pickerCalls'] = [];
  const picker = options.picker ?? 'ok';
  const windowLike = picker === 'none' ? {} : {
    async showSaveFilePicker(opts: Record<string, unknown>) {
      pickerCalls.push(opts);
      if (picker === 'cancel') throw new DOMException('cancelled', 'AbortError');
      const name = 'picked.docx';
      return {
        name,
        async createWritable() {
          if (picker === 'fail-write') throw new DOMException('disk full', 'QuotaExceededError');
          return {
            async write(blob: Blob) { written.push({ name, size: blob.size }); },
            async close() {},
          };
        },
      };
    },
  };
  const deps: DocxExportDeps = {
    sourceFileName: '보고서.hwpx',
    convert: () => {
      if (options.convertError) throw options.convertError;
      return { bytes: new Uint8Array([0x50, 0x4b, 3, 4]), contentLoss: options.report ?? EMPTY_REPORT };
    },
    windowLike: windowLike as DocxExportDeps['windowLike'],
    download: (blob, name) => { downloads.push({ name, size: blob.size }); },
    isUserCancel: (e) => e instanceof DOMException && (e.name === 'AbortError' || e.name === 'NotAllowedError'),
  };
  return { deps, downloads, written, pickerCalls };
}

test('DOCX 기본 이름은 원본 확장자를 .docx 로 바꾼다', () => {
  assert.equal(docxFileNameFor('보고서.hwpx'), '보고서.docx');
  assert.equal(docxFileNameFor('a.HWP'), 'a.docx');
  assert.equal(docxFileNameFor('a.b.hml'), 'a.b.docx');
  assert.equal(docxFileNameFor('  '), 'document.docx');
});

test('저장 위치를 고르면 그 파일에만 쓰고 손실 보고서를 돌려준다', async () => {
  const h = harness({ report: WMF_REPORT });
  const outcome = await runDocxExport(h.deps);
  assert.equal(outcome.status, 'saved');
  assert.ok(outcome.status === 'saved');
  assert.equal(outcome.method, 'save-picker');
  assert.equal(outcome.fileName, 'picked.docx');
  assert.equal(outcome.contentLoss.losses.length, 1);
  assert.deepEqual(h.written, [{ name: 'picked.docx', size: 4 }]);
  assert.deepEqual(h.downloads, []);
  assert.equal(h.pickerCalls[0].suggestedName, '보고서.docx');
});

test('저장 위치 창을 취소하면 아무것도 쓰지 않는다', async () => {
  const h = harness({ picker: 'cancel' });
  assert.deepEqual(await runDocxExport(h.deps), { status: 'cancelled' });
  assert.deepEqual(h.written, []);
  assert.deepEqual(h.downloads, []);
});

test('고른 위치에 쓰지 못하면 같은 바이트를 다운로드로 저장한다', async () => {
  const h = harness({ picker: 'fail-write' });
  const outcome = await runDocxExport(h.deps);
  assert.ok(outcome.status === 'saved');
  assert.equal(outcome.method, 'download');
  assert.deepEqual(h.downloads, [{ name: '보고서.docx', size: 4 }]);
});

test('저장 위치 창이 없는 브라우저는 다운로드로 저장한다', async () => {
  const h = harness({ picker: 'none' });
  const outcome = await runDocxExport(h.deps);
  assert.ok(outcome.status === 'saved');
  assert.equal(outcome.method, 'download');
  assert.deepEqual(h.pickerCalls, []);
});

test('변환이 실패하면 저장 위치 창을 열지 않는다', async () => {
  const h = harness({ convertError: new Error('boom') });
  const outcome = await runDocxExport(h.deps);
  assert.equal(outcome.status, 'failed');
  assert.deepEqual(h.pickerCalls, []);
  assert.deepEqual(h.downloads, []);
});

test('Rust DOCX 보고서(outputFormat=docx)를 받아들인다', () => {
  const parsed = parseContentLossReport(JSON.parse(JSON.stringify(WMF_REPORT)));
  assert.equal(parsed.outputFormat, 'docx');
  assert.equal(parsed.losses[0].resourceId, 3);
});

test('DOCX 빠진 내용 안내는 종류별 건수로 묶는다', () => {
  const wmf = WMF_REPORT.losses[0];
  const box = { ...wmf, path: '1구역 글상자 테두리·배경(글은 본문 문단으로 옮김)', resourceId: undefined };
  const report: ContentLossReport = {
    ...WMF_REPORT,
    count: 6,
    losses: [wmf, wmf, wmf, wmf, wmf, box],
  };
  const message = buildContentLossNotice(report) ?? '';
  assert.match(message, /^DOCX 파일은 저장되었지만 변환하지 못한 내용이 빠졌습니다\./);
  assert.match(message, /• 1구역 그림\(WMF 형식은 변환할 수 없음\) 5건/);
  assert.match(message, /• 1구역 글상자 테두리·배경\(글은 본문 문단으로 옮김\)$/m);
  assert.doesNotMatch(message, /그 밖의/);
});

test('DOCX 빠진 내용 종류가 많으면 나머지를 종류·건수로 줄인다', () => {
  const base = WMF_REPORT.losses[0];
  const losses = Array.from({ length: 7 }, (_, i) => ({ ...base, path: `1구역 항목${i}` }));
  losses.push({ ...base, path: '1구역 항목6' });
  const message = buildContentLossNotice({ ...WMF_REPORT, count: losses.length, losses }) ?? '';
  assert.match(message, /• 1구역 항목4$/m);
  assert.doesNotMatch(message, /항목5/);
  assert.match(message, /• 그 밖의 2종류 3건/);
});
