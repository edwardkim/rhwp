import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const [pkg, input, output] = process.argv.slice(2);
if (process.argv.length !== 5 || ![pkg, input, output].every(arg => arg && !path.isAbsolute(arg))) {
  throw Error('Usage: node edit.mjs <relative-wasm-package> <relative-input> <relative-output>');
}

const wasm = await import(pathToFileURL(path.resolve(pkg, 'rhwp.js')));
await wasm.default({ module_or_path: fs.readFileSync(path.join(pkg, 'rhwp_bg.wasm')) });
const source = fs.readFileSync(input);
const doc = new wasm.HwpDocument(source);
const spacing = current => JSON.parse(current.getSectionDef(0)).columnSpacing;
const before = spacing(doc);
doc.setSectionDef(0, JSON.stringify({columnSpacing: -125}));
const edited = spacing(doc);
if (edited !== -125) throw Error('Section edit did not set -125 HWPUNIT');
fs.mkdirSync(path.dirname(output), {recursive: true});
const bytes = doc.exportHwpx();
fs.writeFileSync(output, bytes);
doc.free();
const reopened = new wasm.HwpDocument(fs.readFileSync(output));
console.log(JSON.stringify({input, output, before, edited, reopened: spacing(reopened), pages: reopened.pageCount()}));
reopened.free();
