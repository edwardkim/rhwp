import { readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
const pkg = resolve(process.argv[2]);
const { HwpDocument, initSync } = await import(pathToFileURL(join(pkg, 'rhwp.js')).href);
initSync({ module: readFileSync(join(pkg, 'rhwp_bg.wasm')) });
const png = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP4//8/AAX+Av4N70a4AAAAAElFTkSuQmCC', 'base64');
for (const count of [100, 400]) {
  const doc = HwpDocument.createEmpty();
  doc.createBlankDocument();
  doc.beginBatch();
  for (let i = 0; i < count; i++) {
    doc.insertText(0, i, 0, `본문 ${i} Hwp batch editing`);
    doc.splitParagraph(0, i, doc.getParagraphLength(0, i));
  }
  doc.endBatch();
  const table = JSON.parse(doc.createTable(0, count, 0, 2, 2));
  const path = JSON.stringify([{ controlIndex: table.controlIdx, cellIndex: 0, cellParaIndex: 0 }]);
  const picture = JSON.parse(doc.insertPicture(0, 1, 1, '[]', png, 1134, 567, 1, 1, 'png', 'body'));
  const cellPicture = JSON.parse(doc.insertPictureInCell(0, table.paraIdx, 0, path, png, 1134, 567, 1, 1, 'png', 'cell'));
  const actions = {
    setCellProperties: i => doc.setCellProperties(0, table.paraIdx, table.controlIdx, 0, JSON.stringify({height: 1200 + i * 10})),
    setTableProperties: i => doc.setTableProperties(0, table.paraIdx, table.controlIdx, JSON.stringify({paddingLeft: 100 + i * 10})),
    setPictureProperties: i => doc.setPictureProperties(0, picture.paraIdx ?? 1, picture.controlIdx, JSON.stringify({width: 1100 + i * 10})),
    insertPictureInCell: i => doc.insertPictureInCell(0, table.paraIdx, 0, path, png, 1134, 567, 1, 1, 'png', `cell ${i}`),
    setCellPicturePropertiesByPath: i => doc.setCellPicturePropertiesByPath(0, table.paraIdx, path, cellPicture.controlIdx, JSON.stringify({width: 1100 + i * 10})),
    insertFootnote: i => doc.insertFootnote(0, 2+i, 1),
    insertEndnote: i => doc.insertEndnote(0, 10+i, 1),
  };
  const results = {};
  doc.beginBatch();
  for (const [name, execute] of Object.entries(actions)) {
    const elapsed = [];
    for (let i=0; i<5; i++) {
      const start = performance.now();
      const reply = JSON.parse(execute(i));
      if (reply.ok === false) throw new Error(`${name}: ${JSON.stringify(reply)}`);
      elapsed.push(performance.now()-start);
    }
    results[name] = elapsed.sort((a,b)=>a-b)[2];
  }
  doc.endBatch();
  console.log(JSON.stringify({count, pages: doc.pageCount(), results}));
  doc.free();
}
