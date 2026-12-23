import { readFileSync, writeFileSync } from 'node:fs';
import { HwpDocument, initSync } from '../../../../../pkg/rhwp.js';

initSync({ module: readFileSync('pkg/rhwp_bg.wasm') });
const reports = [];
for (const method of ['createTable', 'createTableEx']) {
  const doc = HwpDocument.createEmpty();
  doc.createBlankDocument();
  const result = method === 'createTable'
    ? doc.createTable(0, 0, 0, 3, 1)
    : doc.createTableEx(JSON.stringify({ sectionIdx: 0, paraIdx: 0, charOffset: 0, rowCount: 3, colCount: 1, treatAsChar: false }));
  const { paraIdx, controlIdx } = JSON.parse(result);
  doc.insertTextInCell(0, paraIdx, controlIdx, 0, 0, 0, '첫 행');
  doc.insertTextInCell(0, paraIdx, controlIdx, 2, 0, 0, '마지막 행');
  for (let row = 0; row < 60; row++) {
    doc.splitParagraphInCell(0, paraIdx, controlIdx, 1, row, 0);
    doc.insertTextInCell(0, paraIdx, controlIdx, 1, row, 0, `본문 ${row + 1}`);
  }
  const properties = JSON.parse(doc.getTableProperties(0, paraIdx, controlIdx));
  const pages = doc.pageCount();
  const states = [];
  for (const format of ['hwp', 'hwpx']) {
    const bytes = format === 'hwp' ? doc.exportHwp() : doc.exportHwpx();
    writeFileSync(new URL(`./${method}.${format}`, import.meta.url), bytes);
    const reopened = new HwpDocument(bytes);
    states.push({ format, pages: reopened.pageCount(), properties: JSON.parse(reopened.getTableProperties(0, paraIdx, controlIdx)) });
    reopened.free();
  }
  reports.push({ method, pages, properties, states });
  doc.free();
}
console.log(JSON.stringify(reports, null, 2));
if (reports.some(r => r.pages !== 2 || r.states.some(s => s.pages !== 2))) {
  throw new Error('New body table did not continue on two pages in all save states');
}
