#!/usr/bin/env python3
"""첫 표 조각의 쪽 끝 여유(약 100 HU) 경계를 보여 주는 합성 HWPX 를 처음부터 만든다.

다른 문서에서 가져오는 바이트는 없다. header.xml 은 이 스크립트가 쓰는 최소 머리(글꼴 함초롬바탕·돋움,
글자 모양 1, 문단 모양 1, 스타일 1, 테두리 2)이고, 본문은 표만 있다.

쪽: A4, 위 4252 / 머리말 1417 / 아래 3685 / 꼬리말 1417 HU → 본문 높이 73417 HU.
표마다 새 쪽에서 시작한다(첫 표 제외, 문단 pageBreak="1"). 표는 2열·6행, 셀 간격 0,
쪽 나눔 「셀 단위로 나눔」(pageBreak="TABLE"), 글자처럼 취급 아님, 위아래 배치, 바깥 아래 여백 300.
행 높이 18933, 2510, R2, 2510, 18933, 2510. R2 를 바꿔 2행(R2)을 받은 뒤 첫 쪽에 남는 높이를 고른다.
셀 글자는 `T<표>R<행>` 이다. 첫 쪽에 `T<k>R2` 가 있으면 2행이 첫 조각에 남은 것이다.

    python3 make_firstfrag.py <출력.hwpx>                 # 아래 CASES 로 만든다
    python3 make_firstfrag.py <출력.hwpx> --r2 52000,52100  # R2 를 직접 준다(보정용)
"""
import sys
import zipfile

# R2 = ZERO_R2 - 여유. ZERO_R2 는 rhwp(여유 없이 행을 받는 devel)에서 2행이 첫 쪽에 딱 맞는 R2 이다.
ZERO_R2 = 51674
SLACKS_HU = [1, 50, 93, 103, 150, -10]
ROWS = lambda r2: [18933, 2510, r2, 2510, 18933, 2510]
COL_W = [24667, 24666]

NS = ('xmlns:ha="http://www.hancom.co.kr/hwpml/2011/app" '
      'xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph" '
      'xmlns:hp10="http://www.hancom.co.kr/hwpml/2016/paragraph" '
      'xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section" '
      'xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core" '
      'xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head" '
      'xmlns:hhs="http://www.hancom.co.kr/hwpml/2011/history" '
      'xmlns:hm="http://www.hancom.co.kr/hwpml/2011/master-page" '
      'xmlns:hpf="http://www.hancom.co.kr/schema/2011/hpf" '
      'xmlns:dc="http://purl.org/dc/elements/1.1/" '
      'xmlns:opf="http://www.idpf.org/2007/opf/" '
      'xmlns:ooxmlchart="http://www.hancom.co.kr/hwpml/2016/ooxmlchart" '
      'xmlns:hwpunitchar="http://www.hancom.co.kr/hwpml/2016/HwpUnitChar" '
      'xmlns:epub="http://www.idpf.org/2007/ops" '
      'xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0"')
XML = '<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>'
LANGS = ['HANGUL', 'LATIN', 'HANJA', 'JAPANESE', 'OTHER', 'SYMBOL', 'USER']
SEVEN = lambda v: ' '.join(f'{k}="{v}"' for k in ['hangul', 'latin', 'hanja', 'japanese', 'other', 'symbol', 'user'])


def border_fill(i, kind):
    sides = ''.join(f'<hh:{s}Border type="{kind}" width="0.12 mm" color="#000000"/>'
                    for s in ['left', 'right', 'top', 'bottom'])
    return (f'<hh:borderFill id="{i}" threeD="0" shadow="0" centerLine="NONE" breakCellSeparateLine="0">'
            '<hh:slash type="NONE" Crooked="0" isCounter="0"/><hh:backSlash type="NONE" Crooked="0" isCounter="0"/>'
            f'{sides}<hh:diagonal type="SOLID" width="0.1 mm" color="#000000"/></hh:borderFill>')


def header():
    font = ''.join(f'<hh:fontface lang="{l}" fontCnt="2">'
                   '<hh:font id="0" face="함초롬돋움" type="TTF" isEmbedded="0"/>'
                   '<hh:font id="1" face="함초롬바탕" type="TTF" isEmbedded="0"/></hh:fontface>' for l in LANGS)
    char = ('<hh:charPr id="0" height="1000" textColor="#000000" shadeColor="none" useFontSpace="0" '
            'useKerning="0" symMark="NONE" borderFillIDRef="1">'
            f'<hh:fontRef {SEVEN(1)}/><hh:ratio {SEVEN(100)}/><hh:spacing {SEVEN(0)}/>'
            f'<hh:relSz {SEVEN(100)}/><hh:offset {SEVEN(0)}/></hh:charPr>')
    para = ('<hh:paraPr id="0" tabPrIDRef="0" condense="0" fontLineHeight="0" snapToGrid="1" '
            'suppressLineNumbers="0" checked="0"><hh:align horizontal="JUSTIFY" vertical="BASELINE"/>'
            '<hh:heading type="NONE" idRef="0" level="0"/>'
            '<hh:breakSetting breakLatinWord="KEEP_WORD" breakNonLatinWord="KEEP_WORD" widowOrphan="0" '
            'keepWithNext="0" keepLines="0" pageBreakBefore="0" lineWrap="BREAK"/>'
            '<hh:autoSpacing eAsianEng="0" eAsianNum="0"/><hh:margin>'
            '<hc:intent value="0" unit="HWPUNIT"/><hc:left value="0" unit="HWPUNIT"/>'
            '<hc:right value="0" unit="HWPUNIT"/><hc:prev value="0" unit="HWPUNIT"/>'
            '<hc:next value="0" unit="HWPUNIT"/></hh:margin>'
            '<hh:lineSpacing type="PERCENT" value="160" unit="HWPUNIT"/>'
            '<hh:border borderFillIDRef="1" offsetLeft="0" offsetRight="0" offsetTop="0" offsetBottom="0" '
            'connect="0" ignoreMargin="0"/></hh:paraPr>')
    return (f'{XML}<hh:head {NS} version="1.2" secCnt="1">'
            '<hh:beginNum page="1" footnote="1" endnote="1" pic="1" tbl="1" equation="1"/><hh:refList>'
            f'<hh:fontfaces itemCnt="7">{font}</hh:fontfaces>'
            f'<hh:borderFills itemCnt="2">{border_fill(1, "NONE")}{border_fill(2, "SOLID")}</hh:borderFills>'
            f'<hh:charProperties itemCnt="1">{char}</hh:charProperties>'
            '<hh:tabProperties itemCnt="1"><hh:tabPr id="0" autoTabLeft="0" autoTabRight="0"/></hh:tabProperties>'
            f'<hh:paraProperties itemCnt="1">{para}</hh:paraProperties>'
            '<hh:styles itemCnt="1"><hh:style id="0" type="PARA" name="바탕글" engName="Normal" paraPrIDRef="0" '
            'charPrIDRef="0" nextStyleIDRef="0" langID="1042" lockForm="0"/></hh:styles>'
            '</hh:refList><hh:compatibleDocument targetProgram="HWP201X"><hh:layoutCompatibility/>'
            '</hh:compatibleDocument><hh:docOption><hh:linkinfo path="" pageInherit="0" footnoteInherit="0"/>'
            '</hh:docOption><hh:trackchageConfig flags="56"/></hh:head>')


SEC_PR = ('<hp:secPr id="" textDirection="HORIZONTAL" spaceColumns="1134" tabStop="8000" tabStopVal="4000" '
          'tabStopUnit="HWPUNIT" outlineShapeIDRef="0" memoShapeIDRef="0" textVerticalWidthHead="0" masterPageCnt="0">'
          '<hp:grid lineGrid="0" charGrid="0" wonggojiFormat="0"/>'
          '<hp:startNum pageStartsOn="BOTH" page="0" pic="0" tbl="0" equation="0"/>'
          '<hp:visibility hideFirstHeader="0" hideFirstFooter="0" hideFirstMasterPage="0" border="SHOW_ALL" '
          'fill="SHOW_ALL" hideFirstPageNum="0" hideFirstEmptyLine="0" showLineNumber="0"/>'
          '<hp:lineNumberShape restartType="0" countBy="0" distance="0" startNumber="0"/>'
          '<hp:pagePr landscape="WIDELY" width="59528" height="84188" gutterType="LEFT_ONLY">'
          '<hp:margin header="1417" footer="1417" gutter="0" left="5102" right="5102" top="4252" bottom="3685"/>'
          '</hp:pagePr></hp:secPr>'
          '<hp:ctrl><hp:colPr id="" type="NEWSPAPER" layout="LEFT" colCount="1" sameSz="1" sameGap="0"/></hp:ctrl>')


def cell(text, r, c, w, h):
    return ('<hp:tc name="" header="0" hasMargin="0" protect="0" editable="0" dirty="0" borderFillIDRef="2">'
            '<hp:subList id="" textDirection="HORIZONTAL" lineWrap="BREAK" vertAlign="TOP" linkListIDRef="0" '
            'linkListNextIDRef="0" textWidth="0" textHeight="0" hasTextRef="0" hasNumRef="0">'
            '<hp:p id="0" paraPrIDRef="0" styleIDRef="0" pageBreak="0" columnBreak="0" merged="0">'
            f'<hp:run charPrIDRef="0"><hp:t>{text}</hp:t></hp:run></hp:p></hp:subList>'
            f'<hp:cellAddr colAddr="{c}" rowAddr="{r}"/><hp:cellSpan colSpan="1" rowSpan="1"/>'
            f'<hp:cellSz width="{w}" height="{h}"/>'
            '<hp:cellMargin left="510" right="510" top="141" bottom="141"/></hp:tc>')


def table_para(k, r2, label, first):
    rows = ROWS(r2)
    trs = ''
    for r, h in enumerate(rows):
        texts = [f'T{k}R{r}', label if r == 0 else f'T{k}R{r}']
        trs += '<hp:tr>' + ''.join(cell(texts[c], r, c, COL_W[c], h) for c in range(2)) + '</hp:tr>'
    tbl = (f'<hp:tbl id="{1000 + k}" zOrder="{k}" numberingType="TABLE" textWrap="TOP_AND_BOTTOM" '
           'textFlow="BOTH_SIDES" lock="0" dropcapstyle="None" pageBreak="TABLE" repeatHeader="0" '
           f'rowCnt="{len(rows)}" colCnt="2" cellSpacing="0" borderFillIDRef="2" noAdjust="0">'
           f'<hp:sz width="{sum(COL_W)}" widthRelTo="ABSOLUTE" height="{sum(rows)}" heightRelTo="ABSOLUTE" protect="0"/>'
           '<hp:pos treatAsChar="0" affectLSpacing="0" flowWithText="1" allowOverlap="0" holdAnchorAndSO="0" '
           'vertRelTo="PARA" horzRelTo="COLUMN" vertAlign="TOP" horzAlign="LEFT" vertOffset="0" horzOffset="0"/>'
           '<hp:outMargin left="0" right="0" top="0" bottom="300"/>'
           '<hp:inMargin left="510" right="510" top="141" bottom="141"/>'
           f'{trs}</hp:tbl>')
    head = f'<hp:run charPrIDRef="0">{SEC_PR}</hp:run>' if first else ''
    return (f'<hp:p id="{k}" paraPrIDRef="0" styleIDRef="0" pageBreak="{0 if first else 1}" columnBreak="0" merged="0">'
            f'{head}<hp:run charPrIDRef="0">{tbl}<hp:t/></hp:run></hp:p>')


def build(out, cases):
    section = f'{XML}<hs:sec {NS}>' + ''.join(
        table_para(k, r2, label, k == 0) for k, (r2, label) in enumerate(cases)) + '</hs:sec>'
    hpf = (f'{XML}<opf:package {NS} version="" unique-identifier="" id=""><opf:metadata><opf:title/>'
           '<opf:language>ko</opf:language></opf:metadata><opf:manifest>'
           '<opf:item id="header" href="Contents/header.xml" media-type="application/xml"/>'
           '<opf:item id="section0" href="Contents/section0.xml" media-type="application/xml"/>'
           '<opf:item id="settings" href="settings.xml" media-type="application/xml"/></opf:manifest>'
           '<opf:spine><opf:itemref idref="header" linear="yes"/><opf:itemref idref="section0" linear="yes"/>'
           '</opf:spine></opf:package>')
    files = {
        'version.xml': f'{XML}<hv:HCFVersion xmlns:hv="http://www.hancom.co.kr/hwpml/2011/version" '
                       'tagetApplication="WORDPROCESSOR" major="5" minor="1" micro="0" buildNumber="1" os="1" '
                       'xmlVersion="1.5" application="Hancom Office Hangul" appVersion="11, 0, 0, 0 WIN32LEWindows_10"/>',
        'META-INF/container.xml': f'{XML}<ocf:container xmlns:ocf="urn:oasis:names:tc:opendocument:xmlns:container" '
                                  'xmlns:hpf="http://www.hancom.co.kr/schema/2011/hpf"><ocf:rootfiles>'
                                  '<ocf:rootfile full-path="Contents/content.hpf" '
                                  'media-type="application/hwpml-package+xml"/></ocf:rootfiles></ocf:container>',
        'META-INF/manifest.xml': f'{XML}<odf:manifest xmlns:odf="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"/>',
        'Contents/content.hpf': hpf,
        'Contents/header.xml': header(),
        'Contents/section0.xml': section,
        'settings.xml': f'{XML}<ha:HWPApplicationSetting xmlns:ha="http://www.hancom.co.kr/hwpml/2011/app" '
                        'xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0">'
                        '<ha:CaretPosition listIDRef="0" paraIDRef="0" pos="0"/></ha:HWPApplicationSetting>',
    }
    fixed = (1980, 1, 1, 0, 0, 0)
    with zipfile.ZipFile(out, 'w') as z:
        z.writestr(zipfile.ZipInfo('mimetype', fixed), 'application/hwp+zip', zipfile.ZIP_STORED)
        for name, text in files.items():
            z.writestr(zipfile.ZipInfo(name, fixed), text.encode('utf-8'), zipfile.ZIP_DEFLATED)


if __name__ == '__main__':
    out = sys.argv[1]
    if len(sys.argv) > 3 and sys.argv[2] == '--r2':
        cases = [(int(v), f'R2={v}') for v in sys.argv[3].split(',')]
    else:
        cases = [(ZERO_R2 - s, f'여유 {s} HU') for s in SLACKS_HU]
    build(out, cases)
    for k, (r2, label) in enumerate(cases):
        print(f'표{k}\tR2={r2}\t{label}')
