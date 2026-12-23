import assert from 'node:assert/strict';
import {runTest,createNewDocument} from '../../../../../rhwp-studio/e2e/helpers.mjs';
runTest('외부 HTML 글자색과 HWP/HWPX 반복 저장', async ({page})=>{
  for(const [label,html,expected] of [
    ['body','<p style="color:#fff;background:#101010">plain</p><p style="color:#d00000">red</p>',[['plain','#000000'],['red','#d00000']]],
    ['table','<table style="color:#fff"><tr><td style="background-color:#000">black cell</td><td>white cell</td></tr></table>',[['black cell','#ffffff'],['white cell','#000000']]],
  ]){
    await createNewDocument(page);
    const result=await page.evaluate(({label,html})=>{
      const wasm=window.__wasm;
      const data=new DataTransfer();data.setData('text/html',html);window.__inputHandler.textarea.dispatchEvent(new ClipboardEvent('paste',{clipboardData:data,bubbles:true,cancelable:true}));
      function read(){
        if(label==='body')return Array.from({length:wasm.getParagraphCount(0)},(_,i)=>[wasm.getTextRange(0,i,0,wasm.getParagraphLength(0,i)),wasm.getCharPropertiesAt(0,i,0).textColor]).filter(x=>x[0]);
        const t=wasm.getControls().find(c=>c.ctrlId.trim()==='tbl');if(!t)throw Error(JSON.stringify(wasm.getControls()));
        return [0,1].map(i=>[wasm.getTextInCell(0,t.para,t.controlIndex,i,0,0,wasm.getCellParagraphLength(0,t.para,t.controlIndex,i,0)),wasm.getCellCharPropertiesAt(0,t.para,t.controlIndex,i,0,0).textColor]);
      }
      const initial=read();const files=[['hwp',wasm.exportHwp()],['hwpx',wasm.exportHwpx()]];const reopened=[];
      for(const [ext,bytes] of files){wasm.loadDocument(bytes,`paste.${ext}`);reopened.push({ext,cycle:1,values:read()});const saved=ext==='hwp'?wasm.exportHwp():wasm.exportHwpx();wasm.loadDocument(saved,`repeat.${ext}`);reopened.push({ext,cycle:2,values:read()});}
      return {initial,reopened};
    },{label,html});
    console.log(JSON.stringify({label,...result}));assert.deepEqual(result.initial,expected);for(const item of result.reopened)assert.deepEqual(item.values,expected);
  }
});
