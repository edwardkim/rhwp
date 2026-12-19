from zipfile import ZipFile
from pathlib import Path
from copy import deepcopy
from lxml import etree as E
src=Path('samples/issue8576/cell-square-six-pictures-35x25.hwpx')
for name,affected in [('opening-v4',2),('continuation-v4',26)]:
 with ZipFile(src) as z,ZipFile(Path(__file__).parent/f'{name}.hwpx','w') as out:
  for inf in z.infolist():
   d=z.read(inf)
   if inf.filename=='Contents/section0.xml':
    r=E.fromstring(d);hp='{'+r.nsmap['hp']+'}'
    def line(para):
     a=para.find(hp+'linesegarray')
     if a is None:a=E.SubElement(para,hp+'linesegarray')
     seg=a.find(hp+'lineseg')
     if seg is None:seg=E.SubElement(a,hp+'lineseg',textpos='0',vertpos='0',vertsize='1000',textheight='1000',baseline='850',spacing='600',horzpos='0',horzsize='48190',flags='393216')
     return seg
    pg=r.xpath('//*[local-name()="pagePr"]')[0];m=pg.find(hp+'margin');m.set('left','5669');m.set('right','5669');m.set('top','5669');m.set('bottom','11767');m.set('header','0');m.set('footer','0')
    tbl=r.xpath('//*[local-name()="tbl"]')[0]
    row=tbl.find(hp+'tr'); orig=row.find(hp+'tc');pics=orig.xpath('.//*[local-name()="pic"]')
    assert len(pics)==6
    
    for k in ['top','bottom','left','right']:tbl.find(hp+'outMargin').set(k,'0')
    tbl.find(hp+'pos').set('treatAsChar','0');tbl.find(hp+'pos').set('horzRelTo','COLUMN');tbl.set('rowCnt','30');tbl.set('colCnt','2')
    tbl.find(hp+'sz').set('width','47624');tbl.find(hp+'sz').set('height',str(29*3000+2096))
    tbl.remove(row)
    for ri in range(30):
     tr=E.SubElement(tbl,hp+'tr')
     for ci in range(2):
      cell=deepcopy(orig);tr.append(cell)
      cell.find(hp+'cellAddr').set('rowAddr',str(ri));cell.find(hp+'cellAddr').set('colAddr',str(ci))
      cell.find(hp+'cellSz').set('width','23812');cell.find(hp+'cellSz').set('height',str(2096 if ri==affected else 3000))
      para=cell.find(hp+'subList').find(hp+'p');run=para.find(hp+'run')
      for c in list(run):run.remove(c)
      E.SubElement(run,hp+'t').text='그림 활동' if ri==affected and ci==1 else f'{ri+1}-{ci+1}'
      if ri==affected and ci==1:
       for j,srcpic in enumerate(pics[:3]):
        pic=deepcopy(srcpic);pic.set('id',str(500+j));pic.set('instid',str(18054000+j))
        pic.find(hp+'sz').set('width','2267');pic.find(hp+'sz').set('height','2834')
        pos=pic.find(hp+'pos');pos.set('vertOffset','200');pos.set('horzOffset',str(14000+2800*j))
        for n in pic.xpath('./*[local-name()="curSz"]'):n.set('width','2267');n.set('height','2834')
        run.append(pic)
      seg=line(para)
      seg.set('vertpos','0');seg.set('vertsize','1000');seg.set('textheight','1000');seg.set('baseline','850');seg.set('spacing','600');seg.set('horzsize','23530')
    host=tbl.xpath('ancestor::*[local-name()="p"][1]')[0]
    seg=line(host)
    h=29*3000+2096+566
    seg.set('vertsize','1000');seg.set('textheight','1000');seg.set('baseline','850')
    body=r.findall(hp+'p')
    for old in body:
     if old is not host:r.remove(old)
    end=deepcopy(host);end.set('id','999')
    for run in end.findall(hp+'run'):
     for child in list(run):run.remove(child)
    E.SubElement(end.findall(hp+'run')[-1],hp+'t').text='END'
    seg=line(end);seg.set('vertpos','30000');seg.set('vertsize','1000');seg.set('textheight','1000');seg.set('baseline','850');seg.set('spacing','600')
    end.remove(end.find(hp+'linesegarray'));r.append(end)
    d=E.tostring(r,encoding='UTF-8',xml_declaration=True)
   out.writestr(inf,d)
