import type { ViewportFont } from './viewport-document-protocol';

interface PageFontSource {
  getCanvasKitReplayPlanWithProfile(pageIndex: number, mode: string, profile: string): string;
}

/** Collect only the paint programs needed by the pages about to be returned. */
export class ViewportDocumentFonts {
  private readonly requested = new Set<string>();
  private readonly resolve: (names: string[]) => Promise<ViewportFont[]>;
  private readonly install: (font: ViewportFont) => Promise<void>;

  constructor(resolve: (names: string[]) => Promise<ViewportFont[]>, install: (font: ViewportFont) => Promise<void>) {
    this.resolve = resolve;
    this.install = install;
  }

  async prepare(source: PageFontSource, first: number, end: number): Promise<void> {
    const needed = new Set<string>();
    for (let page = first; page < end; page++) {
      const plan: { requiredFontFamilies: string[]; requiredFontFamiliesComplete: boolean } =
        JSON.parse(source.getCanvasKitReplayPlanWithProfile(page, 'default', 'screen'));
      if (!plan.requiredFontFamiliesComplete) throw new Error('이 쪽에 필요한 전체 글꼴을 확인할 수 없습니다.');
      for (const family of plan.requiredFontFamilies) {
        if (!this.requested.has(family)) needed.add(family);
      }
    }
    if (!needed.size) return;
    const fonts = await this.resolve([...needed]);
    for (const font of fonts) await this.install(font);
    // A provider can deliberately leave an unavailable family to the system fallback.
    for (const family of needed) this.requested.add(family);
  }
}
