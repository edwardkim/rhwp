import { t as uiText } from '../i18n/index.ts';
import { navigateLink } from '../core/link-navigation';
import type { LinkDestination } from '../core/link-navigation';
import { showLinkDestinationDialog } from '../ui/link-destination-dialog';
/** 링크의 실제 글자 선택 영역 안에서만 hover/열기/우클릭 대상을 찾는다. */
import { hyperlinkTarget, applyHyperlinkFormat } from '@/core/hyperlink';
import type { HyperlinkInfo, HyperlinkTarget } from '@/core/hyperlink';
import type { DocumentPosition, HitTestResult } from '@/core/types';
import { showToast } from '@/ui/toast';
import { openDesktopWebLink } from '@/desktop/desktop-host';

type LinkHit = { target: HyperlinkTarget; link: HyperlinkInfo; position: DocumentPosition };
type PointerHit = { page: number; px: number; py: number; zoom: number; hit: HitTestResult | null };

function linkDestination(wasm: { classifyHyperlinkDestination(uri: string): LinkDestination | null },
  link: HyperlinkInfo): LinkDestination | null {
  const name = link.bookmark;
  if (name === undefined) return wasm.classifyHyperlinkDestination(link.uri);
  const destination = wasm.classifyHyperlinkDestination(`#${name}`);
  return destination && { ...destination, uri: `#${encodeURIComponent(name)}` };
}

function canProbeHyperlink(self: any): boolean {
  return !!self.wasm?.getHyperlinkContext && !!self.canEditHyperlink?.() && !self.connectorDrawingMode
    && !self.polygonDrawingMode && !self.imagePlacementMode && !self.textboxPlacementMode;
}

// 같은 프레임의 표 경계와 링크 판정만 결과를 공유한다. 클릭은 현재 좌표로 다시 읽는다.
function probePointer(self: any, e: Pick<MouseEvent, 'clientX' | 'clientY'>): PointerHit | null {
  const content = self.container.querySelector('#scroll-content');
  if (!content) return null;
  try {
    const box = content.getBoundingClientRect();
    const x = e.clientX - box.left, y = e.clientY - box.top;
    const page = self.virtualScroll.getPageAtPoint(x, y);
    if (page < 0 || page >= self.wasm.pageCount) return null;
    const zoom = self.viewportManager.getZoom();
    const px = (x - self.virtualScroll.getPageLeftResolved(page, content.clientWidth)) / zoom;
    const py = (y - self.virtualScroll.getPageOffset(page)) / zoom;
    let hit: HitTestResult | null = null;
    try { hit = self.wasm.hitTest(page, px, py); }
    catch { /* 글자 밖에서도 직전 표 경계는 좌표로 검사할 수 있다. */ }
    return { page, px, py, zoom, hit };
  } catch { return null; }
}

function hyperlinkFromHit(self: any, point: PointerHit | null): LinkHit | null {
  if (!point) return null;
  const { page, px, py, hit } = point;
  if (!hit) return null;
  try {
    const target = hyperlinkTarget(hit);
    const context = self.wasm.getHyperlinkContext(target);
    for (const link of context.links as HyperlinkInfo[]) {
      if (!linkDestination(self.wasm, link)) continue;
      // caret hit-test는 글자 오른쪽 절반에서 다음 offset을 반환할 수 있다.
      if (hit.charOffset < link.start || hit.charOffset > link.end) continue;
      const path = target.cellPath;
      const rects = path.length ? self.wasm.getSelectionRectsInCellByPath(target.section, target.para,
        JSON.stringify(path.map(([controlIndex, cellIndex, cellParaIndex]) => ({ controlIndex, cellIndex, cellParaIndex }))),
        path[path.length - 1][2], link.start, path[path.length - 1][2], link.end)
        : self.wasm.getSelectionRects(target.section, target.para, link.start, target.para, link.end);
      if (rects.some((r: any) => r.pageIndex === page && px >= r.x && px <= r.x + r.width && py >= r.y && py <= r.y + r.height)) {
        return { target, link, position: { ...hit, charOffset: link.start } };
      }
    }
  } catch { /* 미지원 문서 컨텍스트는 일반 글자 편집으로 처리한다. */ }
  return null;
}

export function hyperlinkAtPointer(self: any, e: MouseEvent): LinkHit | null {
  return canProbeHyperlink(self) ? hyperlinkFromHit(self, probePointer(self, e)) : null;
}

export function clearHyperlinkHover(self: any): void {
  if (self.hyperlinkHover) {
    self.container.removeAttribute('title');
    if (self.container.style.cursor === 'pointer') self.container.style.cursor = '';
    self.hyperlinkHover = false;
  }
}

/** 링크가 가리키지 않은 위치만 표·그림 hover 판정으로 넘긴다. */
export function hoverHyperlink(self: any, e: Pick<MouseEvent, 'clientX' | 'clientY'>): PointerHit | null {
  const links = canProbeHyperlink(self);
  const point = links || self.tableResizeRenderer ? probePointer(self, e) : null;
  const hit = links && hyperlinkFromHit(self, point);
  if (!hit) {
    clearHyperlinkHover(self);
    return point;
  }
  if (self.container.title !== hit.link.uri) self.container.title = hit.link.uri;
  self.container.style.cursor = 'pointer';
  self.hyperlinkHover = true;
  return null;
}

export function rememberHyperlinkClick(self: any, e: MouseEvent): void {
  self.hyperlinkClick = null;
  if (e.button !== 0 || e.shiftKey || e.altKey) return;
  const hit = hyperlinkAtPointer(self, e);
  if (hit) self.hyperlinkClick = { hit, x: e.clientX, y: e.clientY, generation: self.wasm.documentGeneration };
}

export function followHyperlinkClick(self: any, e: MouseEvent): void {
  const pending = self.hyperlinkClick;
  self.hyperlinkClick = null;
  if (!pending || e.button !== 0 || Math.hypot(e.clientX - pending.x, e.clientY - pending.y) > 3
    || pending.generation !== self.wasm.documentGeneration || self.cursor.hasSelection()) return;
  const current = hyperlinkAtPointer(self, e);
  if (!current || current.link.fieldId !== pending.hit.link.fieldId || current.link.uri !== pending.hit.link.uri
    || JSON.stringify(current.target) !== JSON.stringify(pending.hit.target)) return;
  try {
    const destination = linkDestination(self.wasm, current.link);
    if (!destination) return;
    const generation = self.wasm.documentGeneration;
    const followed = navigateLink(destination, { fileName: self.wasm.fileName, sourceFormat: self.wasm.getSourceFormat() }, {
      anchor: name => {
        const bookmark = self.wasm.getBookmarks().find((item: any) => item.name === name);
        if (!bookmark || !self.moveCursorTo({ sectionIndex: bookmark.sec, paragraphIndex: bookmark.para, charOffset: bookmark.charPos })) {
          showToast({ message: uiText('ui.input.handler.hyperlink.x44f3e3de3') }); return false;
        }
        return true;
      },
      web: uri => {
        const url = new URL(uri);
        if (!['http:', 'https:'].includes(url.protocol) || url.username || url.password) return false;
        if (openDesktopWebLink(window, url.href)) return true;
        const opened = window.open('about:blank', '_blank');
        if (!opened) { showToast({ message: uiText('ui.input.handler.hyperlink.x7ded2c129') }); return false; }
        opened.opener = null; opened.location.replace(url.href); return true;
      },
      mail: uri => { window.location.assign(uri); return true; },
      browserFallback: showLinkDestinationDialog,
    });
    void Promise.resolve(followed).then(handled => {
      if (!handled || self.wasm.documentGeneration !== generation) return;
    // 한컴의 방문 색과 같이 글자 서식으로 반영한다. 저장·PDF·undo에도 같은 색이 남는다.
    // 읽기 전용/양식 편집에서는 executeOperation의 기존 정책이 변경을 차단한다.
    self.executeOperation({
      kind: 'snapshot', operationType: 'visitHyperlink', selectionBefore: null,
      operation: (wasm: any) => {
        const { target, link } = current;
        const path = JSON.stringify(target.cellPath.map(([controlIndex, cellIndex, cellParaIndex]) => ({ controlIndex, cellIndex, cellParaIndex })));
        const props = target.cellPath.length
          ? wasm.getCellCharPropertiesAtByPath(target.section, target.para, path, link.start)
          : wasm.getCharPropertiesAt(target.section, target.para, link.start);
        if (props.textColor?.toLowerCase() === '#800080') return null;
        applyHyperlinkFormat(wasm, target, link.start, link.end, '#800080');
        return self.cursor.getPosition();
      },
    });
    }).catch(error => { showToast({ message: error instanceof Error ? error.message : String(error) }); });
  } catch (error) {
    showToast({ message: error instanceof Error ? error.message : String(error) });
  }
}
