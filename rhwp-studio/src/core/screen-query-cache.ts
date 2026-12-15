import type { ControlLayoutItem, HitTestResult } from './types.ts';

interface Source {
  getScreenQueryRevision?: (page: number) => string | undefined;
  hitTest(page: number, x: number, y: number): string;
  getPageControlLayout(page: number): string;
}

interface Reply {
  page: number;
  revision: string;
  json: string;
}

// Keep the two last answers as immutable wire data. Parsing into a new result is
// cheaper than cloning nested hit paths and preserves ownership for existing callers.
export class ScreenQueryCache {
  private source?: Source;
  private hit?: Reply & { x: number; y: number };
  private layout?: Reply;

  clear(): void {
    this.source = this.hit = this.layout = undefined;
  }

  private revision(doc: Source, page: number): string | undefined {
    if (doc !== this.source) {
      this.clear();
      this.source = doc;
    }
    if (!Number.isInteger(page) || page < 0 || page > 0xffff_ffff
        || typeof doc.getScreenQueryRevision !== 'function') return;
    return doc.getScreenQueryRevision(page);
  }

  hitTest(doc: Source, page: number, x: number, y: number): HitTestResult {
    const revision = Number.isFinite(x) && Number.isFinite(y) ? this.revision(doc, page) : undefined;
    if (revision && this.hit?.revision === revision && this.hit.page === page
        && this.hit.x === x && this.hit.y === y) return JSON.parse(this.hit.json);
    const json = doc.hitTest(page, x, y);
    const hit = JSON.parse(json);
    this.hit = revision && json.length <= 4096 ? { revision, page, x, y, json } : undefined;
    return hit;
  }

  controls(doc: Source, page: number): { controls: ControlLayoutItem[] } {
    const revision = this.revision(doc, page);
    if (revision && this.layout?.revision === revision && this.layout.page === page) {
      return JSON.parse(this.layout.json);
    }
    const json = doc.getPageControlLayout(page);
    const layout = JSON.parse(json);
    this.layout = revision && json.length <= 256 * 1024 ? { revision, page, json } : undefined;
    return layout;
  }
}
