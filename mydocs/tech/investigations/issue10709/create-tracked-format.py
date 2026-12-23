from pathlib import Path
from zipfile import ZipFile
from xml.etree import ElementTree as ET
from io import BytesIO
import copy

source = Path('tests/fixtures/issue5169_tracked_visibility/issue5169_viewtext_changetracking.hwpx')
out = Path(__file__).with_name('tracked-format-v3.hwpx')
member = 'Contents/section0.xml'
with ZipFile(source) as z:
    original = z.read(member)
    for _, (prefix, uri) in ET.iterparse(BytesIO(original), events=('start-ns',)):
        if prefix != 'xml':
            ET.register_namespace(prefix, uri)
    section = ET.fromstring(original)
    ns = section[0].tag.split('}')[0] + '}'
    first = copy.deepcopy(section[0])
    for child in list(first):
        if child.tag != ns + 'run':
            first.remove(child)
            continue
        for component in list(child):
            if component.tag == ns + 'secPr':
                continue
            if component.tag == ns + 'ctrl' and any(c.tag == ns + 'colPr' for c in component):
                continue
            child.remove(component)
        if not len(child):
            first.remove(child)
    first.set('paraPrIDRef', '19')
    first.set('styleIDRef', '0')
    ET.SubElement(ET.SubElement(first, ns+'run', {'charPrIDRef':'2'}), ns+'t').text = 'Tracking format control'
    for element in list(section):
        section.remove(element)
    section.append(first)
    def paragraph(shape, char, text, ident=None, visible_prefix='', merged=False, page_break=False, style=0):
        p = ET.SubElement(section, ns+'p', {'id':'0','paraPrIDRef':str(shape),'styleIDRef':str(style),'pageBreak':str(int(page_break)),'columnBreak':'0','merged':str(int(merged))})
        r = ET.SubElement(p, ns+'run', {'charPrIDRef':str(char)})
        t = ET.SubElement(r, ns+'t')
        if ident is not None:
            t.text = visible_prefix or None
            begin = ET.SubElement(t, ns+'deleteBegin', {'Id':str(ident),'TcId':'1'})
            begin.tail = text
            ET.SubElement(t, ns+'deleteEnd', {'Id':str(ident),'TcId':'1','paraend':'1'})
        else:
            t.text = text
    paragraph(22, 7, 'Hidden right format', ident=100)
    paragraph(4, 2, 'Visible center format', merged=True)
    paragraph(19, 2, 'Hidden suffix', ident=101, visible_prefix='Visible left ')
    paragraph(22, 7, 'and right suffix.', merged=True)
    paragraph(4, 7, 'Hidden center format', ident=102, page_break=True)
    paragraph(19, 7, 'Hidden left format', ident=103, merged=True)
    paragraph(22, 2, 'Visible right format', merged=True)
    paragraph(19, 2, 'Deleted tail', ident=104, visible_prefix='Visible left with empty end')
    paragraph(22, 2, '', merged=True)
    paragraph(22, 7, 'Deleted tail', ident=105, visible_prefix='Visible right with center end ')
    paragraph(4, 2, 'visible center segment', merged=True)
    paragraph(19, 2, 'Hidden left', ident=106)
    paragraph(4, 2, 'Hidden center suffix', ident=107, visible_prefix='Visible center middle ', merged=True)
    paragraph(22, 2, 'visible right final', merged=True)
    paragraph(19,2,'Final visible line')
    with ZipFile(out, 'w') as dest:
        for entry in z.infolist():
            data = ET.tostring(section, encoding='utf-8', xml_declaration=True) if entry.filename==member else z.read(entry.filename)
            dest.writestr(entry,data)
