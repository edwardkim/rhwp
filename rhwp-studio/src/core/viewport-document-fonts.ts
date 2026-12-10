import type { ViewportFont } from './viewport-document-protocol';

interface PageFontSource {
  getViewportPageFontFamilies(pageIndex: number): string;
}

/** Collect only the paint programs needed by the pages about to be returned. */
export class ViewportDocumentFonts {
  private readonly requested = new Set<string>();
  private readonly resolve: (names: string[], signal?: AbortSignal) => Promise<ViewportFont[]>;
  private readonly install: (font: ViewportFont, signal?: AbortSignal) => Promise<void>;

  constructor(resolve: (names: string[], signal?: AbortSignal) => Promise<ViewportFont[]>, install: (font: ViewportFont, signal?: AbortSignal) => Promise<void>) {
    this.resolve = resolve;
    this.install = install;
  }

  async prepare(source: PageFontSource, first: number, end: number, signal?: AbortSignal): Promise<void> {
    signal?.throwIfAborted();
    const needed = new Set<string>();
    for (let page = first; page < end; page++) {
      const plan: { requiredFontFamilies: string[]; requiredFontFamiliesComplete: boolean } =
        JSON.parse(source.getViewportPageFontFamilies(page));
      if (!plan.requiredFontFamiliesComplete) throw new Error('이 쪽에 필요한 전체 글꼴을 확인할 수 없습니다.');
      for (const family of plan.requiredFontFamilies) {
        if (!this.requested.has(family)) needed.add(family);
      }
    }
    if (!needed.size) return;
    const fonts = await this.resolve([...needed], signal);
    for (const font of fonts) {
      signal?.throwIfAborted();
      await this.install(font, signal);
    }
    signal?.throwIfAborted();
    // A provider can deliberately leave an unavailable family to the system fallback.
    for (const family of needed) this.requested.add(family);
  }
}
