import fs from 'node:fs';
import path from 'node:path';
import {pathToFileURL} from 'node:url';
if (process.argv.length !== 4) throw new Error('Usage: node fields.mjs <wasm-pkg> <out-dir>');
const pkg=path.resolve(process.argv[2]);
const root=path.resolve(process.argv[3]);
fs.mkdirSync(root,{recursive:true});
const {initSync,HwpDocument}=await import(pathToFileURL(path.join(pkg,'rhwp.js')));
initSync({module:fs.readFileSync(path.join(pkg,'rhwp_bg.wasm'))});
for(const ext of ['hwp','hwpx']) {
 const doc=HwpDocument.createEmpty();doc.createBlankDocument();doc.setFileName(`field-check.${ext}`);
 doc.insertText(0,0,0,'First page');doc.insertPageBreak(0,0,10);doc.insertText(0,1,0,'Second page');
 doc.createHeaderFooter(0,true,0);doc.insertTextInHeaderFooter(0,true,0,0,0,'/ | ');
 console.log(doc.insertFieldInHf(0,true,0,0,0,1));console.log(doc.insertFieldInHf(0,true,0,0,2,2));console.log(doc.insertFieldInHf(0,true,0,0,6,3));
 let bytes=ext==='hwp'?doc.exportHwp():doc.exportHwpx();const before=Array.from({length:doc.pageCount()},(_,i)=>doc.getPageText(i));doc.free();
 const results={ext,before,reopen:[]};
 for(let attempt=1;attempt<=2;attempt++){const reopened=new HwpDocument(bytes);results.reopen.push(Array.from({length:reopened.pageCount()},(_,i)=>reopened.getPageText(i)));if(attempt===1)bytes=ext==='hwp'?reopened.exportHwp():reopened.exportHwpx();reopened.free();}
 fs.writeFileSync(path.join(root,`field-check.${ext}`),bytes);console.log(JSON.stringify(results));fs.writeFileSync(path.join(root,`field-check-${ext}.json`),JSON.stringify(results,null,2));
}
