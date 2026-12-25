import test from 'node:test';
import assert from 'node:assert/strict';
import { extractRtfPictures } from '../src/engine/office-clipboard-images.ts';

const png = (fill: string) => `89504e470d0a1a0a${fill.repeat(24)}`;
const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString('hex');
const summary = (rtf: string) => extractRtfPictures(rtf).map(({ mime, bytes }) => [mime, hex(bytes)]);

// Word 는 그림 하나를 속성 그룹(\picprop)이 겹친 \shppict 와, 옛 프로그램용 \nonshppict 로 두 번 적는다.
const wordPicture = (data: string) => String.raw`{\*\shppict{\pict{\*\picprop\shplid1025{\sp{\sn shapeType}{\sv 75}}{\sp{\sn wzName}{\sv \'b1\'d7\'b8\'b2 \{1\}}}
{\sp{\sn dhgt}{\sv 251658240}}}\picscalex100\picw3175\pich2117\picwgoal1800\pichgoal1200\pngblip\bliptag-1686283030{\*\blipuid 9b7d5ceabad8dcc6e217df3fe9cc2ffd}
${data.slice(0, 20)}
${data.slice(20)}}}{\nonshppict{\pict\picscalex100\picw3175\pich2117\wmetafile8\bliptag-1686283030{\*\blipuid 9b7d5ceabad8dcc6e217df3fe9cc2ffd}
${'010009000003'.repeat(6)}}}`;

test('Word 그림은 겹친 속성 그룹을 건너뛰고 PNG 를 꺼낸다', () => {
  assert.deepEqual(summary(String.raw`{\rtf1 ${wordPicture(png('ab'))}\par}`), [['image/png', png('ab')]]);
});

test('Word 그림 여러 개는 HTML 의 img 와 같은 수와 순서로 나온다', () => {
  const rtf = String.raw`{\rtf1 ${wordPicture(png('01'))}\par ${wordPicture(png('02'))}\par}`;
  assert.deepEqual(summary(rtf), [['image/png', png('01')], ['image/png', png('02')]]);
});

test('한글 그림처럼 속성 그룹이 없는 \\pict 는 그대로 읽는다', () => {
  const rtf = String.raw`{\rtf1 {\pict\pngblip\picw10\pich10 ${png('cd')}}{\*\shppict{\pict\jpegblip ${'ffd8ffe0'.repeat(8)}}}{\pict\wmetafile8 ${'01000000'.repeat(8)}}}`;
  assert.deepEqual(summary(rtf), [
    ['image/png', png('cd')], ['image/jpeg', 'ffd8ffe0'.repeat(8)], ['image/emf', '01000000'.repeat(8)],
  ]);
});

test('\\shppict 가 없으면 \\nonshppict 의 그림을 쓴다', () => {
  const rtf = String.raw`{\rtf1 {\nonshppict{\pict\emfblip ${'01000000'.repeat(8)}}}}`;
  assert.deepEqual(summary(rtf), [['image/emf', '01000000'.repeat(8)]]);
});

test('속성 그룹 뒤에 줄바꿈이 없어도 그림 데이터의 앞부분을 잃지 않는다', () => {
  for (const blip of [String.raw`\pngblip`, String.raw`\pngblip\bliptag-168`]) {
    const rtf = String.raw`{\rtf1 {\pict${blip}{\*\blipuid 9b7d5ceabad8dcc6e217df3fe9cc2ffd}${png('ef')}}}`;
    assert.deepEqual(summary(rtf), [['image/png', png('ef')]], blip);
  }
});

test('떠 있는 그림은 \\shpinst 의 것만 세고 뒤 그림의 순서를 지킨다', () => {
  const floating = String.raw`{\shp{\*\shpinst{\sp{\sn pib}{\sv {\pict\pngblip ${png('03')}}}}}{\shprslt{\pict\wmetafile8 ${'010009000003'.repeat(6)}}}}`;
  assert.deepEqual(summary(String.raw`{\rtf1 ${floating}\par ${wordPicture(png('04'))}}`),
    [['image/png', png('03')], ['image/png', png('04')]]);
});

test('글머리표 그림과 본문에 적힌 \\\\pict 글자는 그림으로 세지 않는다', () => {
  const rtf = String.raw`{\rtf1 {\*\listpicture{\pict{\*\picprop}\pngblip ${png('05')}}} C:\\pict {\pict\pngblip ${png('06')}}}`;
  assert.deepEqual(summary(rtf), [['image/png', png('06')]]);
});
