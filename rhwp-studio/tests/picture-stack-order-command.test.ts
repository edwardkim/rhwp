import test from 'node:test';
import assert from 'node:assert/strict';
import { dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';
import type { CommandDef } from '../src/command/types.ts';

// 순서 메뉴(맨 앞으로·앞으로·뒤로·맨 뒤로)는 본문의 도형과 그림에 적용한다. 순서 명령은 본문
// 주소만 받으므로 셀·각주·머리말 안의 그림에 보내면 본문의 다른 개체가 움직인다.

const rootDir = dirname(dirname(fileURLToPath(import.meta.url)));

const COMMANDS = [
  ['insert:arrange-front', 'front'],
  ['insert:arrange-forward', 'forward'],
  ['insert:arrange-backward', 'backward'],
  ['insert:arrange-back', 'back'],
] as const;

test('순서 메뉴는 본문의 도형과 그림에만 명령을 보낸다', async () => {
  const vite = await createServer({
    root: rootDir,
    appType: 'custom',
    logLevel: 'silent',
    server: { middlewareMode: true },
  });
  try {
    const { insertCommands } = await vite.ssrLoadModule('/src/command/commands/insert.ts') as {
      insertCommands: CommandDef[];
    };
    const run = (id: string, ref: Record<string, unknown> | null): Record<string, unknown>[] => {
      const sent: Record<string, unknown>[] = [];
      const command = insertCommands.find((c) => c.id === id);
      assert.ok(command, `${id} must exist`);
      command.execute({
        getInputHandler: () => ({
          getSelectedPictureRef: () => ref,
          getPositionOutsideSelectedPicture: () => null,
          getCursorPosition: () => ({ sectionIndex: 0, paragraphIndex: 0, charOffset: 0 }),
          executeOperation: (operation: { command: Record<string, unknown> }) => {
            sent.push(operation.command);
          },
          exitPictureObjectSelectionAndAfterEdit: () => {},
        }),
      } as never);
      return sent;
    };

    const body = { sec: 0, ppi: 2, ci: 1 };
    for (const [id, operation] of COMMANDS) {
      for (const type of ['shape', 'image']) {
        const sent = run(id, { ...body, type });
        assert.equal(sent.length, 1, `${id}/${type}`);
        assert.deepEqual(
          [sent[0].sectionIdx, sent[0].ppi, sent[0].ci, sent[0].operation],
          [0, 2, 1, operation],
          `${id}/${type}`,
        );
      }
      for (const [label, ref] of [
        ['선택 없음', null],
        ['수식', { ...body, type: 'equation' }],
        ['셀 안 그림', { ...body, type: 'image', cellIdx: 0, cellParaIdx: 0 }],
        ['안쪽 표 그림', {
          ...body, type: 'image',
          cellPath: [{ controlIndex: 1, cellIndex: 0, cellParaIndex: 0 }],
        }],
        ['각주 그림', { ...body, type: 'image', noteRef: { kind: 'footnote' } }],
        ['머리말 그림', {
          ...body, type: 'image',
          headerFooter: { kind: 'header', outerParaIdx: 0, outerControlIdx: 0 },
        }],
      ] as const) {
        assert.equal(run(id, ref).length, 0, `${id}/${label}`);
      }
    }
  } finally {
    await vite.close();
  }
});
