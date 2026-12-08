import fs from 'node:fs';
import path from 'node:path';
import {pathToFileURL} from 'node:url';
const [pkg, out] = process.argv.slice(2);
const api = await import(pathToFileURL(path.resolve(pkg, 'rhwp.js')));
await api.default({module_or_path: fs.readFileSync(path.join(pkg, 'rhwp_bg.wasm'))});
const source = fs.readFileSync('samples/pic2.hwp');
const keys = ['cropLeft','cropTop','cropRight','cropBottom'];
const crop = doc => {
  const p = JSON.parse(doc.getPictureProperties(0,0,2));
  return Object.fromEntries(keys.map(k => [k, p[k]]));
};
fs.mkdirSync(out, {recursive:true});
const results = [];
for (const name of ['left','four','reapply']) {
  const doc = new api.HwpDocument(source);
  const before = crop(doc);
  const edit = name === 'reapply' ? before : name === 'four' ?
    Object.fromEntries(keys.map((k,i) => [k, [10,2,30,40][i]])) : {cropLeft:10};
  const response = JSON.parse(doc.setPictureProperties(0,0,2,JSON.stringify(edit)));
  if (!response.ok) throw Error(JSON.stringify(response));
  const file = path.join(out, name + '.hwp');
  fs.writeFileSync(file, doc.exportHwp());
  doc.free();
  const reopened = new api.HwpDocument(fs.readFileSync(file));
  results.push({name,file,before,edit,response,reopened:crop(reopened),pages:reopened.pageCount()});
  reopened.free();
}
fs.writeFileSync(path.join(out, 'edits.json'), JSON.stringify(results,null,2));
console.log(JSON.stringify(results));
