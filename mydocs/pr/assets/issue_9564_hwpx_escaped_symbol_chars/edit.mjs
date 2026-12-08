import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const [packageDir, input, output] = process.argv.slice(2);
if (process.argv.length !== 5 || ![packageDir, input, output].every(arg => arg && !path.isAbsolute(arg))) {
  throw new Error('Usage: node edit.mjs <relative-wasm-package> <relative-input> <relative-output>');
}
if (path.resolve(input) === path.resolve(output)) {
  throw new Error('The output must differ from the source document');
}

const wasm = await import(pathToFileURL(path.resolve(packageDir, 'rhwp.js')));
await wasm.default({ module_or_path: fs.readFileSync(path.join(packageDir, 'rhwp_bg.wasm')) });
const document = new wasm.HwpDocument(fs.readFileSync(input));
const format = {numberFormat: 'userChar', prefixChar: '<', suffixChar: '<', userChar: '<'};
const shapeJson = JSON.stringify(format);
document.applyFootnoteShape(0, shapeJson);
document.applyEndnoteShape(0, shapeJson);
const numberingId = document.createBullet(JSON.stringify({char: '<'}));
document.applyParaFormat(0, 0, JSON.stringify({headType: 'Bullet', numberingId, paraLevel: 0}));

function readMarkers(doc) {
  const markers = raw => {
    const data = JSON.parse(raw);
    return Object.fromEntries(Object.keys(format).map(key => [key, data[key]]));
  };
  return {
    footnote: markers(doc.getFootnoteShape(0)),
    endnote: markers(doc.getEndnoteShape(0)),
    bullet: JSON.parse(doc.getBulletList()).find(entry => entry.id === numberingId),
    pages: doc.pageCount(),
  };
}

const edited = readMarkers(document);
for (const note of [edited.footnote, edited.endnote]) {
  if (Object.keys(format).some(key => note[key] !== format[key])) {
    throw new Error('Failed to apply note decoration characters');
  }
}
if (edited.bullet?.char !== '<') throw new Error('Failed to apply bullet character');

fs.mkdirSync(path.dirname(output), {recursive: true});
fs.writeFileSync(output, document.exportHwpx());
document.free();

const reopened = new wasm.HwpDocument(fs.readFileSync(output));
console.log(JSON.stringify({input, output, numberingId, edited, reopened: readMarkers(reopened)}));
reopened.free();
