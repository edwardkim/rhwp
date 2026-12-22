import fs from 'node:fs';
import path from 'node:path';
import {pathToFileURL} from 'node:url';
import assert from 'node:assert/strict';
const pkg=process.argv[2];
const wasm=await import(pathToFileURL(path.resolve(pkg,'rhwp.js')));
wasm.initSync({module:fs.readFileSync(path.resolve(pkg,'rhwp_bg.wasm'))});
function pdf(pages) {
 const objects=['<< /Type /Catalog /Pages 2 0 R >>',''],kids=[];
 for(const [text,w] of pages){
  const n=objects.length+1;
  kids.push(n+' 0 R');
  const content='BT /F1 12 Tf 30 140 Td ('+text.replaceAll('\n',') Tj 0 -16 Td (')+') Tj ET';
  objects.push(`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${w} 200] /Resources << /Font << /F1 ${n+2} 0 R >> >> /Contents ${n+1} 0 R >>`);
  objects.push(`<< /Length ${content.length} >>\nstream\n${content}\nendstream`);
  objects.push('<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>');
 }
 objects[1]=`<< /Type /Pages /Count ${kids.length} /Kids [${kids.join(' ')}] >>`;
 let out='%PDF-1.4\n',offsets=[];
 for(const [i,obj] of objects.entries()){offsets.push(out.length);out+=`${i+1} 0 obj\n${obj}\nendobj\n`;}
 const x=out.length;
 out+=`xref\n0 ${objects.length+1}\n0000000000 65535 f \n`+offsets.map(x=>String(x).padStart(10,'0')+' 00000 n \n').join('')+`trailer\n<< /Size ${objects.length+1} /Root 1 0 R >>\nstartxref\n${x}\n%%EOF\n`;
 return Buffer.from(out);
}
const cases=[
 {name:'running headers',bytes:pdf([['FIRST',200],['SECOND',200]]),options:{layout:'editable'},expected:[[0,0],[1,1]]},
 {name:'mixed paper',bytes:pdf([['SKIP',200],['AAA\nBBB\nCCC',200],['DDD\nEEE\nFFF',200],['',240],['LAST',280]]),options:{layout:'editable',sourcePages:[1,2,3,4]},expected:[[1,0],[2,0],[3,1],[4,2]]}
];
for(const c of cases){
 for(const format of ['hwp','hwpx']){
  let doc=wasm.HwpDocument.importPdf(c.bytes,c.options);
  const metadata=JSON.parse(doc.getPdfImportDiagnostics());
  assert.deepEqual(metadata.pages.map(p=>[p.sourcePage,p.outputSection]),c.expected);
  const before=doc.getTextFileText();
  const pages=doc.pageCount();
  for(let i=0;i<3;i++){
   const data=format==='hwp'?doc.exportHwp():doc.exportHwpx();
   doc.free();doc=new wasm.HwpDocument(data);
   assert.equal(doc.getTextFileText(),before);
   assert.equal(doc.pageCount(),pages);
  }
  console.log(JSON.stringify({case:c.name,format,pages,sections:doc.getSectionCount(),metadata:c.expected,reopenCycles:3}));
  doc.free();
 }
}
