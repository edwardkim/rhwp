import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { createHash } from 'node:crypto';
const [pkg, output] = process.argv.slice(2).map(path=>resolve(path));
mkdirSync(output, {recursive:true});
const {HwpDocument, initSync} = await import(pathToFileURL(join(pkg, 'rhwp.js')).href);
initSync({module: readFileSync(join(pkg,'rhwp_bg.wasm'))});
const png = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP4//8/AAX+Av4N70a4AAAAAElFTkSuQmCC', 'base64');
const hash=bytes=>createHash('sha256').update(bytes).digest('hex');
const seed = HwpDocument.createEmpty();
seed.createBlankDocument();
for(let i=0;i<24;i++){
  seed.insertText(0,i,0,`본문 ${i} notes and objects`);
  if(i<23) seed.splitParagraph(0,i,seed.getParagraphLength(0,i));
}
seed.splitSection(0,18,0);
seed.insertFootnote(0,15,1); seed.insertFootnote(1,2,1);
seed.insertEndnote(0,16,1); seed.insertEndnote(1,3,1);
const table = JSON.parse(seed.createTable(0,13,0,2,2));
const path = JSON.stringify([{controlIndex:table.controlIdx,cellIndex:0,cellParaIndex:0}]);
const picture = JSON.parse(seed.insertPicture(0,1,1,'[]',png,1134,567,1,1,'png','body',2000,3000));
const cellPicture = JSON.parse(seed.insertPictureInCell(0,table.paraIdx,0,path,png,1134,567,1,1,'png','cell',0,0));
const actions = [
  d=>d.setCellProperties(0,table.paraIdx,table.controlIdx,0,JSON.stringify({height:1450})),
  d=>d.setTableProperties(0,table.paraIdx,table.controlIdx,JSON.stringify({paddingLeft:170})),
  d=>d.setPictureProperties(0,picture.paraIdx??1,picture.controlIdx,JSON.stringify({width:1250})),
  d=>d.insertPictureInCell(0,table.paraIdx,0,path,png,1134,567,1,1,'png','other cell',0,0),
  d=>d.setCellPicturePropertiesByPath(0,table.paraIdx,path,cellPicture.controlIdx,JSON.stringify({width:1200})),
  d=>d.insertFootnote(0,2,1),d=>d.insertEndnote(0,4,1),
  d=>d.insertFootnote(0,3,1),d=>d.insertEndnote(0,5,1),
  d=>d.setTableProperties(0,table.paraIdx,table.controlIdx,JSON.stringify({hasCaption:true})),
  d=>d.setPictureProperties(0,picture.paraIdx??1,picture.controlIdx,JSON.stringify({hasCaption:true})),
];
const bytes=seed.exportHwpx(); seed.free();
const snapshots={};
for(const batch of [false,true]){
  const d=new HwpDocument(bytes); const start=d.pageCount();
  if(batch)d.beginBatch();
  const results=actions.map(f=>JSON.parse(f(d)));
  const during=d.pageCount(); if(batch)d.endBatch();
  const type=batch?'batch':'eager';
  const result={start,during,pages:d.pageCount(),results,layout:[],saved:{}};
  for(let page=0;page<d.pageCount();page++){
    const tree=d.getPageRenderTree(page); const svg=d.renderPageSvg(page);
    writeFileSync(join(output,`${type}-${page+1}.json`),tree); writeFileSync(join(output,`${type}-${page+1}.svg`),svg);
    result.layout.push({tree:hash(tree),svg:hash(svg)});
  }
  for(const format of ['hwp','hwpx']){
    const saved=format==='hwp'?d.exportHwp():d.exportHwpx(); writeFileSync(join(output,`${type}.${format}`),saved);
    const reopen=new HwpDocument(saved); const layout=[];
    for(let p=0;p<reopen.pageCount();p++)layout.push({tree:hash(reopen.getPageRenderTree(p)),svg:hash(reopen.renderPageSvg(p))});
    result.saved[format]={pages:reopen.pageCount(),layout}; reopen.free();
  }
  snapshots[type]=result;d.free();
}
writeFileSync(join(output,'results.json'),JSON.stringify(snapshots,null,2));
console.log(JSON.stringify({pages:[snapshots.eager.pages,snapshots.batch.pages],eventsEqual:JSON.stringify(snapshots.eager.results)===JSON.stringify(snapshots.batch.results),layoutEqual:JSON.stringify(snapshots.eager.layout)===JSON.stringify(snapshots.batch.layout),saveEqual:JSON.stringify(snapshots.eager.saved)===JSON.stringify(snapshots.batch.saved)}));
