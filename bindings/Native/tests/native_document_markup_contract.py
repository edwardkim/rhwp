#!/usr/bin/env python3
"""Export the live document without mutating its file or edit status."""
import argparse
from io import BytesIO
from pathlib import Path
import sys
from xml.etree import ElementTree as ET
from zipfile import ZipFile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'examples'))
from native_host import NativeCallError
from native_worker import NativeWorker
from native_picture_contract import PNG


def check_docx(data):
    w = '{http://schemas.openxmlformats.org/wordprocessingml/2006/main}'
    rel = '{http://schemas.openxmlformats.org/package/2006/relationships}'
    content = '{http://schemas.openxmlformats.org/package/2006/content-types}'
    office = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships/'
    with ZipFile(BytesIO(data)) as archive:
        assert archive.testzip() is None
        root_rels = ET.fromstring(archive.read('_rels/.rels'))
        main = next(r.attrib['Target'].lstrip('/') for r in root_rels.findall(rel + 'Relationship')
                    if r.attrib['Type'] == office + 'officeDocument')
        types = ET.fromstring(archive.read('[Content_Types].xml'))
        assert any(n.get('PartName') == '/' + main and n.get('ContentType') ==
                   'application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml'
                   for n in types.findall(content + 'Override'))
        doc = ET.fromstring(archive.read(main))
        assert doc.tag == w + 'document' and doc.find('.//' + w + 'altChunk') is None
        text = ''.join(n.text or '' for n in doc.iter(w + 't'))
        assert '한글 <word> & 😀' in text and '표 셀 내용' in text, text
        assert len(doc.findall('.//' + w + 'tc')) == 2
        assert doc.find('.//' + w + 'sectPr') is not None
        assert any(n.get(w + 'val', '').lower() == 'b00046' for n in doc.iter(w + 'color'))
        assert doc.find('.//' + w + 'b') is not None and doc.find('.//' + w + 'drawing') is not None
        image_rels = ET.fromstring(archive.read('word/_rels/document.xml.rels'))
        image = next(r for r in image_rels.findall(rel + 'Relationship') if r.get('Type') == office + 'image')
        dest = image.attrib['Target']
        image_path = dest.lstrip('/') if dest.startswith('/') else 'word/' + dest
        assert archive.read(image_path) == PNG
        embed = '{http://schemas.openxmlformats.org/officeDocument/2006/relationships}embed'
        assert any(n.get(embed) == image.get('Id') for n in doc.iter())


def run(library, proof):
    with NativeWorker(library, {'maxPendingBytes': 1024 * 1024}) as worker:
        def call(op, **fields):
            return worker.wait(worker.submit({'op': op, **fields}))

        def accepted(op, **fields):
            result = call(op, **fields)
            assert result['ok'], result
            return result

        capabilities = worker.host.call('capabilities')
        assert capabilities['documentDocxExport']
        limit = capabilities['maxDocumentMarkupBytes']
        assert limit == 32 * 1024 * 1024
        opened = accepted('new')['info']
        target = {key: opened[key] for key in ('documentId', 'revision')}
        original_target = target.copy()
        position = {'section': 0, 'paragraph': 0, 'scalarOffset': 0, 'cellPath': []}
        selection = {'anchor': position, 'focus': position}
        accepted('beginEdit', target=target, selection=selection)

        def adopt(reply):
            target['revision'] = reply['outcome']['revision']

        sample = '한글 <word> & 😀'
        adopt(accepted('replace', target=target, text=sample))
        end = dict(position, scalarOffset=len(sample))
        accepted('setSelection', target=target, selection={'anchor': position, 'focus': end})
        adopt(accepted('executeCommand', target=target, command={
            'command': 'formatCharacters', 'textColor': '#b00046', 'bold': True,
        }))
        accepted('setSelection', target=target, selection={'anchor': end, 'focus': end})
        adopt(accepted('executeCommand', target=target, command={
            'command': 'createTable', 'rows': 1, 'columns': 2,
        }))
        adopt(accepted('replace', target=target, text='표 셀 내용'))
        inserted = worker.host.host_request(op='workerInsertPicture', worker=worker.worker,
                                            target=target, data=PNG)
        picture = worker.wait(inserted['requestId'])
        assert picture['ok'], picture
        adopt(picture)
        live = accepted('info')['info']
        assert live['isDirty'] and live['canUndo']
        export = {'target': target, 'format': 'wordHtml', 'maxOutputBytes': 1024 * 1024}

        for invalid in (dict(export, format='unknown'), dict(export, maxOutputBytes=limit + 1)):
            try:
                worker.submit({'op': 'exportDocumentMarkup', **invalid})
            except NativeCallError as error:
                assert error.code == 'invalidArgument', error
            else:
                raise AssertionError(f'unexpected accepted command: {invalid}')
        for fmt in ('wordHtml', 'docx'):
            for rejected, code in ((dict(export, target=original_target), 'staleRevision'),
                                   (dict(export, maxOutputBytes=1), 'limitExceeded')):
                reply = call('exportDocumentMarkup', **dict(rejected, format=fmt))
                assert reply['code'] == code and 'buffer' not in reply, reply

        request = worker.submit({'op': 'exportDocumentMarkup', **export})
        try:
            worker.submit({'op': 'exportDocumentMarkup', **export})
        except NativeCallError as error:
            assert error.code == 'byteCapacity', error
        else:
            raise AssertionError('the unread export did not retain its output reservation')
        reply = worker.wait(request)
        assert reply['kind'] == 'documentMarkup' and reply['target'] == target, reply
        assert reply['format'] == 'wordHtml', reply
        word = worker.copy_buffer(reply)
        assert len(word) == reply['byteLength']
        assert word.startswith(b'\xef\xbb\xbf<html') and b'urn:schemas-microsoft-com:office:word' in word
        html = worker.copy_buffer(accepted('exportDocumentMarkup', **dict(export, format='html')))
        assert html.startswith(b'<!doctype html>')
        docx_result = accepted('exportDocumentMarkup', **dict(export, format='docx'))
        assert docx_result['kind'] == 'documentMarkup' and docx_result['target'] == target
        assert docx_result['format'] == 'docx'
        docx = worker.copy_buffer(docx_result)
        assert len(docx) == docx_result['byteLength']
        check_docx(docx)
        for payload in (word, html):
            text = payload.decode('utf-8-sig')
            assert '한글 &lt;word&gt; &amp; 😀' in text, text
            assert text.count('<td ') == 2 and '표 셀 내용' in text, text
            assert payload.rstrip().endswith(b'</body></html>')
        assert accepted('info')['info'] == live
        if proof:
            proof.mkdir(parents=True, exist_ok=True)
            (proof / 'word-export.doc').write_bytes(word)
            (proof / 'html-export.html').write_bytes(html)
            (proof / 'word-export.docx').write_bytes(docx)


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--library', required=True)
    parser.add_argument('--proof', type=Path)
    args = parser.parse_args()
    run(args.library, args.proof)
    print('Native whole-document markup contract passed')
