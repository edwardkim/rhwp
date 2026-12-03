import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import test from 'node:test';
import { pathToFileURL } from 'node:url';

const pkg = resolve(process.env.RHWP_SHAPE_TEST_PKG ?? resolve(import.meta.dirname, '../../pkg'));
const { HwpDocument, initSync } = await import(pathToFileURL(resolve(pkg, 'rhwp.js')));
initSync({ module: readFileSync(resolve(pkg, 'rhwp_bg.wasm')) });

const saveFormats = ['exportHwp', 'exportHwpx'];
const addresses = [{ paraIdx: 1, controlIdx: 0 }, { paraIdx: 2, controlIdx: 0 }];

function openFixture(format) {
  const doc = HwpDocument.createEmpty();
  doc.createBlankDocument();
  for (const [index, { paraIdx, controlIdx }] of addresses.entries()) {
    doc.insertParagraph(0, paraIdx);
    doc.insertText(0, paraIdx, 0, `문단 ${paraIdx}`);
    const shape = JSON.parse(doc.createShapeControl(JSON.stringify({
      sectionIdx: 0, paraIdx, charOffset: 0, width: 1300, height: 1000,
      shapeType: index === 0 ? 'rectangle' : 'ellipse', treatAsChar: true, textWrap: 'Square',
    })));
    assert.equal(shape.ok, true);
    assert.equal(shape.controlIdx, controlIdx);
  }
  try {
    return new HwpDocument(doc[format]());
  } finally {
    doc.free();
  }
}

function groupRequest() {
  return { sectionIdx: 0, targets: addresses };
}

for (const format of saveFormats) {
  test(`도형 묶기는 잘못된 주소를 변경 전에 거절한다 — ${format}`, () => {
    const doc = openFixture(format);
    try {
      const beforeControls = doc.getControls();
      const beforeBytes = doc.exportHwp();
      const complete = groupRequest();
      const invalid = [
        ['구역 누락', { targets: addresses }],
        ['문단 누락', { ...complete, targets: [addresses[0], { controlIdx: 0 }] }],
        ['컨트롤 누락', { ...complete, targets: [addresses[0], { paraIdx: 2 }] }],
        ['대상 배열 아님', { ...complete, targets: { ...addresses } }],
        ['요청 객체 대신 배열', [0, addresses]],
        ['주소 객체 대신 배열', { ...complete, targets: [addresses[0], [2, 0]] }],
        ...[-1, 2 ** 32, 0.5, '0', null].flatMap(value => [
          [`잘못된 구역 ${value}`, { ...complete, sectionIdx: value }],
          [`잘못된 문단 ${value}`, { ...complete, targets: [addresses[0], { paraIdx: value, controlIdx: 0 }] }],
          [`잘못된 컨트롤 ${value}`, { ...complete, targets: [addresses[0], { paraIdx: 2, controlIdx: value }] }],
        ]),
      ];
      const invalidJson = invalid.map(([label, options]) => [label, JSON.stringify(options)]);
      invalidJson.push(
        ['끝 쉼표', JSON.stringify(complete).slice(0, -1) + ',}'],
        ['중복 구역 필드', `{"sectionIdx":0,"sectionIdx":0,"targets":${JSON.stringify(addresses)}}`],
        ['중복 컨트롤 필드', `{"sectionIdx":0,"targets":[{"paraIdx":1,"controlIdx":0,"controlIdx":0},${JSON.stringify(addresses[1])}]}`],
      );
      for (const [label, optionsJson] of invalidJson) {
        assert.throws(
          () => doc.groupShapes(optionsJson),
          error => String(error).includes('도형 묶기 대상 JSON이 올바르지 않습니다'),
          label,
        );
        assert.equal(doc.getControls(), beforeControls, label);
        assert.deepEqual(doc.exportHwp(), beforeBytes, label);
      }
    } finally {
      doc.free();
    }
  });

  test(`정상 도형 묶기는 두 형식에 저장하고 다시 열 수 있다 — ${format}`, () => {
    const doc = openFixture(format);
    try {
      const beforeText = doc.getTextFileUnicode();
      const group = JSON.parse(doc.groupShapes(JSON.stringify(groupRequest())));
      assert.equal(group.ok, true);
      assert.equal(group.paraIdx, addresses[0].paraIdx);
      assert.equal(group.controlIdx, addresses[0].controlIdx);
      for (const output of saveFormats) {
        const reopened = new HwpDocument(doc[output]());
        try {
          const shapes = JSON.parse(reopened.getControls()).filter(control => control.ctrlId === 'gso');
          assert.equal(shapes.length, 1);
          assert.equal(shapes[0].userDesc, '그리기');
          assert.equal(reopened.getTextFileUnicode(), beforeText);
        } finally {
          reopened.free();
        }
      }
    } finally {
      doc.free();
    }
  });
}
