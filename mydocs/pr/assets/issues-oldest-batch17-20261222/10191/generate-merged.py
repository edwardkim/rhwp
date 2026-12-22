from copy import deepcopy
from zipfile import ZipFile, ZIP_DEFLATED
from pathlib import Path
import xml.etree.ElementTree as E
P='http://www.hancom.co.kr/hwpml/2011/paragraph'
q=lambda tag: f'{{{P}}}{tag}'
source=Path('samples/issue1891/80168_regulatory_analysis.hwpx')
out=Path('samples/issue10191/nested-merged-clean.hwpx')
with ZipFile(source) as src:
 sec=E.fromstring(src.read('Contents/section0.xml'))
 table, nested_cell=next((t,c) for t in sec.iter(q('tbl')) if t.get('rowCnt')=='5' and t.get('colCnt')=='2' for c in t.findall('./'+q('tr')+'/'+q('tc')) if any(a.get('rowCnt')=='1' and a.get('colCnt')=='1' for a in c.iter(q('tbl'))))
 plain=table.find('./'+q('tr')+'/'+q('tc'))
 template=deepcopy(table); template.set('id','10000');template.set('rowCnt','190');template.set('colCnt','5');template.set('pageBreak','CELL');template.set('repeatHeader','1');template.find(q('sz')).set('height',str(190*12000));
 for tr in template.findall(q('tr')):template.remove(tr)
 spans={1:27,**{30+18*i:12 for i in range(9)}}
 skip={r for start,span in spans.items() for r in range(start+1,start+span)}
 nested_rows={1+3*i for i in range(55)}
 ids=iter(range(10001,100000))
 def relabel_ids(el):
  for x in el.iter():
   if x.tag in (q('p'),q('tbl')): x.set('id',str(next(ids)))
 def set_text_and_no_ls(el,text):
  for para in el.iter(q('p')):
   for seg in list(para.findall(q('linesegarray'))):para.remove(seg)
  for t in el.iter(q('t')):t.text=text
 for r in range(190):
  row=E.SubElement(template,q('tr'))
  for c in range(5):
   if c==0 and r in skip:continue
   nested=(c==0 and r in spans) or (c==2 and r in sorted(nested_rows)[:45])
   cell=deepcopy(nested_cell if nested else plain); cell.set('name','');cell.set('header','1' if r==0 else '0'); cell.set('borderFillIDRef','2')
   addr=cell.find(q('cellAddr'));addr.set('colAddr',str(c));addr.set('rowAddr',str(r));span=spans.get(r,1) if c==0 else 1;cell.find(q('cellSpan')).set('rowSpan',str(span));
   sz=cell.find(q('cellSz'));sz.set('width','9524' if c<4 else '9528');sz.set('height',str(12000*span));
   set_text_and_no_ls(cell, f'수질 모니터링 {r+1}-{c+1} 측정 항목 반복 검토' * (10 if nested else 2))
   if nested:
    child=next(cell.iter(q('tbl')));child.set('pageBreak','CELL');child.find(q('sz')).set('width','8200');child.find(q('sz')).set('height','35000' if c==0 else '10500');child.find('.//'+q('cellSz')).set('width','8200');child.find('.//'+q('cellSz')).set('height','35000' if c==0 else '10500')
    # 16 of the nested tables have two rows, as in the reported structure.
    if r in sorted(nested_rows)[-16:]:
     child.set('rowCnt','2'); tr=deepcopy(child.find(q('tr')));tr.find('.//'+q('cellAddr')).set('rowAddr','1');child.append(tr);child.find(q('sz')).set('height','21000')
   else:
    # Remove controls from the ordinary cell so only 55 hosts own nested tables.
    for run in cell.iter(q('run')):
     for obj in list(run):
      if obj.tag!=q('t'):run.remove(obj)
   relabel_ids(cell);row.append(cell)
 first=deepcopy(sec.find(q('p')))
 for run in first.findall(q('run')):
  for obj in list(run):
   if obj.tag not in (q('secPr'),q('ctrl')):run.remove(obj)
  for ctrl in list(run.findall(q('ctrl'))):
   if ctrl.find(q('colPr')) is None:run.remove(ctrl)
 for seg in first.findall(q('linesegarray')):first.remove(seg)
 E.SubElement(first,q('run'),{'charPrIDRef':'31'}).append(template)
 for el in list(sec):sec.remove(el)
 sec.append(first)
 # 임의 복제한 칸 제어문자(단 정의·필드)를 제거해 실제 표 흐름만 남긴다.
 for parent in template.iter():
  for ctrl in list(parent.findall(q('ctrl'))):parent.remove(ctrl)
 with ZipFile(out,'w',ZIP_DEFLATED) as dst:
  for info in src.infolist():
   if info.filename=='Contents/section0.xml':dst.writestr(info,E.tostring(sec,encoding='utf-8',xml_declaration=True))
   else:dst.writestr(info,src.read(info.filename))
 print(out)
