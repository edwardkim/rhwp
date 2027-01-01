import type { ViewportImagePlacement } from './viewport-document-images';
import type { ViewportHelperCount } from './viewport-font-preparation';
import type { DocumentExportArtifact } from './export-content-loss';
import type { PageText } from './page-text';
import type { CursorRect, HitTestResult, PageInfo } from './types';

export interface ViewportFont { family: string; bytes: ArrayBuffer; postscriptName?: string }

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
  /** 캐럿이 있는 문단의 글. `position.charOffset`과 같은 축이다. */
  text: string;
}

export type ViewportPagePaint = { bitmap: ImageBitmap; svg?: never } | { svg: string; bitmap?: never };
export type ViewportRendering = 'canvas2d' | 'svg';
export interface ViewportPaintAck {
  revision: number;
  layoutRevision: number;
  pageIndexes: number[];
}

export interface ViewportFrame {
  sourceFormat?: 'hwp' | 'hwpx';
  revision: number;
  layoutRevision: number;
  progress: ViewportProgress;
  pages: ({ info: PageInfo } & (ViewportPagePaint | { svg?: never; bitmap?: never }))[];
  paintUnchanged?: true;
  editErrors?: { index: number; message: string }[];
  cursor?: ViewportCursor;
  compositionStart?: ViewportCursor;
}

export type ViewportEdit =
  | { kind: 'replace'; position?: ViewportPosition; deleteCount: number; text: string; backward?: boolean }
  | { kind: 'move'; to: 'left' | 'right' }
  | { kind: 'composition'; position?: ViewportPosition; phase: 'update' | 'commit' | 'cancel'; text: string }
  | { kind: 'undo' | 'redo' };

export interface ViewportReplacement {
  position: ViewportPosition;
  deleteCount: number;
  text: string;
}

export type ViewportCommand =
  | { type: 'open'; fileName: string; bytes: Uint8Array; rendering: ViewportRendering; scale: number; supplyFonts: boolean; helperCount?: ViewportHelperCount }
  | { type: 'view'; pageIndex: number; retained?: ViewportPaintAck }
  | { type: 'text'; pageIndex: number }
  | { type: 'hit'; pageIndex: number; x: number; y: number; published: boolean; revision: number; layoutRevision: number }
  | { type: 'edit'; pageIndex: number; edits: ViewportEdit[]; includeNext?: boolean; retained?: ViewportPaintAck }
  | { type: 'save'; format: 'hwp' | 'hwpx' }
  | { type: 'appliedEdits' }
  | { type: 'finish' }
  | { type: 'background'; enabled: boolean };

export type ViewportResult = ViewportFrame | ViewportProgress | ViewportCursor | PageText | DocumentExportArtifact | ViewportReplacement[] | undefined;
export interface ViewportRequest { id: number; command: ViewportCommand }
export type ViewportFontReply =
  | { fontRequest: number; fonts: ViewportFont[] }
  | { fontRequest: number; error: string };
export type ViewportImageReply =
  | { imageRequest: number; bitmap: ImageBitmap }
  | { imageRequest: number; error: string };
export type ViewportResponse =
  | { cancelResource: 'font' | 'image'; resourceId: number }
  | { imageRequest: number; mime: string; bytes: Uint8Array<ArrayBuffer>; placement: ViewportImagePlacement }
  | { fontRequest: number; families: string[] }
  | { id: number; ok: true; result: ViewportResult }
  | { id: number; ok: false; error: string; aborted?: true }
  | { progress: ViewportProgress; revision: number; layoutRevision: number }
  | { failure: string };
