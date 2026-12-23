import fs from 'node:fs';
import path from 'node:path';
import {pathToFileURL} from 'node:url';
import assert from 'node:assert/strict';
const pkg=path.resolve(process.argv[2]); const dest=path.resolve(process.argv[3]); const candidate=process.argv[4]==='candidate';
const {initSync,HwpDocument}=await import(pathToFileURL(path.join(pkg,'rhwp.js')).href);
initSync({module:fs.readFileSync(path.join(pkg,'rhwp_bg.wasm'))}); fs.mkdirSync(dest,{recursive:true}); const results=[];
function table(rows,cols) { const doc=HwpDocument.createEmpty();doc.createBlankDocument();const t=JSON.parse(doc.createTable(0,0,0,rows,cols));return {doc,p:t.paraIdx,c:t.controlIdx}; }
function own(d,p,c,i){const raw=JSON.parse(d.getCellOwnProperties(0,p,c,i));return {id:raw.borderFillId,borders:[raw.borderLeft,raw.borderRight,raw.borderTop,raw.borderBottom].map(b=>b.type),fill:raw.fillColor};}
function style(kind,fill){const b={type:kind,width:6,color:'#0000ff'};return JSON.stringify({borderLeft:b,borderRight:b,borderTop:b,borderBottom:b,fillType:'solid',fillColor:fill});}
function save(key,t,check){const {doc,p,c}=t;const before=check(doc,p,c);for(const [format,data] of [['hwp',doc.exportHwp()],['hwpx',doc.exportHwpx()]]){fs.writeFileSync(path.join(dest,`${key}.${format}`),data);const d=new HwpDocument(data);const after=check(d,p,c);if(candidate)assert.deepEqual(after,before,`${key} ${format} reopening`);results.push({key,format,pages:d.pageCount(),before,after});d.free();}doc.free();}
{
 const t=table(1,3);const {doc,p,c}=t;doc.insertTextInCell(0,p,c,2,0,0,'가가');doc.mergeTableCells(0,p,c,0,0,0,2);save('merge-empty-primary',t,(d,p,c)=>{const count=d.getCellParagraphCount(0,p,c,0);if(candidate)assert.equal(count,1);return {count,lengths:Array.from({length:count},(_,i)=>d.getCellParagraphLength(0,p,c,0,i))};});
}
for(const key of ['merge-corner-borders','merge-first-no-border','merge-last-no-border']) {
 const t=table(4,4);const {doc,p,c}=t; const a=key==='merge-first-no-border', b=key==='merge-last-no-border';
 doc.setCellProperties(0,p,c,0,a?'{'+'"borderFillId":0}':style(2,'#ffcccc'));
 doc.setCellProperties(0,p,c,5,b?'{'+'"borderFillId":0}':style(3,'#ccffcc'));
 doc.mergeTableCells(0,p,c,0,0,1,1);
 save(key,t,(d,p,c)=>{const v=own(d,p,c,0);if(candidate)assert.deepEqual(v.borders,[a?0:2,b?0:3,a?0:2,b?0:3],key);return {borders:v.borders,fill:v.fill};});
}
fs.writeFileSync(path.join(dest,'results.json'),JSON.stringify(results,null,2)+'\n');console.log(JSON.stringify(results));
