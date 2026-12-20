import type { PageLayerTree } from './types.ts';

interface ScreenSource {
  getScreenLayerTreeRevision?: (page: number, omitFonts: boolean) => string | undefined;
  getSourceFontBytes?: unknown;
  getSourceImageBytes?: unknown;
  getCanvasScreenLayerTreeByKey?: unknown;
  getPageLayerTreeWithProfile?: unknown;
}

interface Entry {
  revision: string;
  canvas: boolean;
  omitFonts: boolean;
  tree: PageLayerTree;
}

/** For read-only screen consumers. The core issues identities only for JSON up to 2 MiB. */
export class ScreenLayerCache {
  private document: object | null = null;
  private readonly pages = new Map<number, Entry>();

  clear(): void {
    this.document = null;
    this.pages.clear();
  }

  read(document: object, page: number, canvas: boolean, load: () => PageLayerTree): PageLayerTree {
    if (this.document !== document) {
      this.clear();
      this.document = document;
    }
    const source = document as ScreenSource;
    if (typeof source.getScreenLayerTreeRevision !== 'function'
        || typeof source.getSourceImageBytes !== 'function'
        || typeof (canvas ? source.getCanvasScreenLayerTreeByKey : source.getPageLayerTreeWithProfile) !== 'function') {
      this.pages.delete(page);
      return load();
    }
    const omitFonts = typeof source.getSourceFontBytes === 'function';
    const cached = this.pages.get(page);
    this.pages.delete(page);
    if (cached && cached.canvas === canvas && cached.omitFonts === omitFonts
        && source.getScreenLayerTreeRevision(page, omitFonts) === cached.revision) {
      this.pages.set(page, cached);
      return cached.tree;
    }

    const tree = load();
    // A miss may have inserted (or evicted) the exact variant during the synchronous read.
    const revision = source.getScreenLayerTreeRevision(page, omitFonts);
    if (typeof revision === 'string' && revision.length > 0) {
      const oldest = this.pages.keys().next();
      if (this.pages.size >= 4 && !oldest.done) this.pages.delete(oldest.value);
      this.pages.set(page, { revision, canvas, omitFonts, tree });
    }
    return tree;
  }
}
