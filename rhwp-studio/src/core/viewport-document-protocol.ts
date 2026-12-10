import type { DocumentExportArtifact } from './export-content-loss';
import type { CursorRect, HitTestResult, PageInfo } from './types';

export interface ViewportFont { family: string; bytes: ArrayBuffer }

export interface ViewportProgress {
  readyPages: number;
  complete: boolean;
  sectionIndex: number;
  nextParagraph: number;
  composedParagraphs: number;
}

export type ViewportPosition = Pick<HitTestResult, 'sectionIndex' | 'paragraphIndex' | 'charOffset'>;

export interface ViewportCursor {
  position: ViewportPosition;
  caret: CursorRect;
}

export type ViewportPagePaint = { bitmap: ImageBitmap; svg?: never } | { svg: string; bitmap?: never };
export type ViewportRendering = 'canvas2d' | 'svg';
export interface ViewportPaintAck {
  revision: number;
  layoutRevision: number;
  pageIndexes: number[];
}

export interface ViewportFrame {
  revision: number;
  layoutRevision: number;
  progress: ViewportProgress;
  pages: ({ info: PageInfo } & (ViewportPagePaint | { svg?: never; bitmap?: never }))[];
  paintUnchanged?: true;
  cursor?: ViewportCursor;
  compositionStart?: ViewportCursor;
}

export type ViewportEdit =
  | { kind: 'replace'; position?: ViewportPosition; deleteCount: number; text: string }
  | { kind: 'composition'; position?: ViewportPosition; phase: 'update' | 'commit' | 'cancel'; text: string }
  | { kind: 'undo' | 'redo' };

export type ViewportCommand =
  | { type: 'open'; fileName: string; bytes: Uint8Array; rendering: ViewportRendering; scale: number; supplyFonts: boolean }
  | { type: 'view'; pageIndex: number }
  | { type: 'hit'; pageIndex: number; x: number; y: number; published: boolean; revision: number; layoutRevision: number }
  | { type: 'edit'; pageIndex: number; edit: ViewportEdit; retained?: ViewportPaintAck }
  | { type: 'save'; format: 'hwp' | 'hwpx' }
  | { type: 'finish' }
  | { type: 'background'; enabled: boolean };

export type ViewportResult = ViewportFrame | ViewportProgress | ViewportCursor | DocumentExportArtifact | undefined;
export interface ViewportRequest { id: number; command: ViewportCommand }
export type ViewportFontReply =
  | { fontRequest: number; fonts: ViewportFont[] }
  | { fontRequest: number; error: string };
export type ViewportResponse =
  | { fontRequest: number; families: string[] }
  | { id: number; ok: true; result: ViewportResult }
  | { id: number; ok: false; error: string }
  | { progress: ViewportProgress; revision: number; layoutRevision: number }
  | { failure: string };
