// DiffItem.title stays in its original form for comparison and persisted metadata.
// Translate generated labels only when presenting them, leaving document previews intact.
import { getLocale, t } from '../i18n/index.ts';

const paragraphTitles: Record<string, string> = {
  '문단 추가': 'compare.display.paragraphAdded',
  '문단 삭제': 'compare.display.paragraphRemoved',
  '텍스트 변경': 'compare.display.textChanged',
  '문단 순서 이동': 'compare.display.paragraphReordered',
  '문단 이동 감지': 'compare.display.paragraphMoved',
  '문단 개체 수 변경': 'compare.display.paragraphControlCountChanged',
};

const objects: Record<string, string> = {
  '표': 'compare.display.table',
  '테이블': 'compare.display.table',
  '도형': 'compare.display.shape',
  '이미지': 'compare.display.image',
  '그림': 'compare.display.picture',
  '그래프': 'compare.display.chart',
  '텍스트': 'compare.display.text',
  '메타': 'compare.display.metadata',
};

const changes: Record<string, string> = {
  '추가': 'compare.display.added',
  '삭제': 'compare.display.removed',
  '행/열 변경': 'compare.display.rowsColumnsChanged',
  '크기 변경': 'compare.display.sizeChanged',
  '텍스트 변경': 'compare.display.textChanged',
  '자르기 변경': 'compare.display.cropChanged',
  '효과 변경': 'compare.display.effectChanged',
  '회전/대칭 변경': 'compare.display.rotationFlipChanged',
  '배치 변경': 'compare.display.layoutChanged',
  '속성 변경': 'compare.display.propertiesChanged',
};

export function formatDiffTitle(title: string): string {
  if (getLocale() === 'ko') return title;
  const match = /^(.+?)(?:\s*\((.*)\))?$/.exec(title);
  if (!match) return title;
  const [, head, detail] = match;
  let translated: string;
  if (paragraphTitles[head]) {
    translated = t(paragraphTitles[head]);
  } else {
    const space = head.indexOf(' ');
    const object = objects[head.slice(0, space)];
    const change = changes[head.slice(space + 1)];
    if (!object || !change) return title;
    translated = t('compare.display.objectChange', { object: t(object), change: t(change) });
  }
  if (!detail) return translated;
  const location = /^구역 (\d+), 문단 (\d+)$/.exec(detail);
  if (location) return `${translated} (${t('compare.display.location', { section: location[1], paragraph: location[2] })})`;
  const structure = /^구조변경 동반(?:, (\d+)셀)?$/.exec(detail);
  if (structure) return `${translated} (${t('compare.display.structureChanged')}${structure[1] ? ', ' + t('compare.display.cells', { n: structure[1] }) : ''})`;
  const cells = /^(\d+)셀$/.exec(detail);
  return `${translated} (${cells ? t('compare.display.cells', { n: cells[1] }) : detail})`;
}

export function formatDiffInlineSummary(text: string): string {
  if (getLocale() === 'ko') return text;
  const distance = /^편집거리 (\d+) · (.*)$/s.exec(text);
  if (distance) return t('compare.display.editDistance', { n: distance[1], pattern: distance[2] });
  const skipped = /^문자 diff 요약 생략\((길이|과대): (.*)\)$/.exec(text);
  if (skipped) return t('compare.display.diffSkipped', { reason: t(skipped[1] === '길이' ? 'compare.display.length' : 'compare.display.tooLarge'), size: skipped[2] });
  return text;
}
