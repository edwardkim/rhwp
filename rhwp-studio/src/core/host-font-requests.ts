import type { LayerEquationLayoutBox, LayerNode, LayerTextStyle, PageLayerTree } from './types.ts';
import { resolveRendererLocalFont, resolveRendererLocalFontCandidates, localFontFaceKey, type LocalFontRecord } from './local-fonts.ts';
import { enclosedPua, enclosedPuaHasMetrics, enclosedPuaMetrics } from './enclosed-pua.ts';
import { ordinaryTextFontFamilies, parseCssFontFamilyList } from './font-substitution.ts';
import { equationSourceFamily } from './equation-source-font-session.ts';

export function hostFontStyle(style?: LayerTextStyle): { weight: number; slant: 'normal' | 'italic' } {
  return { weight: style?.bold ? 700 : 400, slant: style?.italic ? 'italic' : 'normal' };
}

export function primaryHostFontFamily(family: string): string {
  return family.split(',')[0].trim().replace(/^['"]|['"]$/g, '');
}

/** 문서가 선언한 후보 순서를 유지해 실제 공급 가능한 local/host face를 고른다. */
export function resolveLocalFontChain(family: string, style?: LayerTextStyle): LocalFontRecord | null {
  for (const candidate of parseCssFontFamilyList(family)) {
    const record = resolveRendererLocalFont(candidate, hostFontStyle(style));
    if (record) return record;
  }
  return null;
}

export const LEGACY_EQUATION_FAMILY = 'RHWP Hancom Legacy Equation';

/** 옛 수식의 숫자·대괄호·등호는 HyhwpEQ에서도 같은 Unicode 기호를 쓴다. 원본 전진·기울기는 런에 남겨 둔다.
 * 전용 슬롯과 뺄셈표는 프로그램마다 뜻이 달라 대체하지 않는다. */
export function positionedEquationFamilies(run: Extract<LayerEquationLayoutBox['kind'], { type: 'hancomGlyphs' }>): string {
  const family = run.fontFamily ?? 'HyhwpEQ';
  return family === LEGACY_EQUATION_FAMILY && /^[0-9[\]=]+$/.test(run.glyphs)
    ? `${family}, HyhwpEQ` : family;
}

export interface DocumentCanvasKitFontUsage {
  family: string;
  bold: boolean;
  italic: boolean;
}

/** Retain only unique declarations, not page trees or the current host/local selection. */
export function collectDocumentCanvasKitFontUsage(trees: Iterable<PageLayerTree>): DocumentCanvasKitFontUsage[] {
  const usages = new Map<string, DocumentCanvasKitFontUsage>();
  for (const tree of trees) {
    const stack: LayerNode[] = [tree.root];
    while (stack.length) {
      const node = stack.pop()!;
      if (node.kind === 'group') stack.push(...node.children);
      else if (node.kind === 'clipRect' || node.kind === 'clipPath') stack.push(node.child);
      else for (const op of node.ops) {
        if (op.type === 'equation') {
          for (const family of hancomEquationFamilies(op.layoutBox)) {
            if (primaryHostFontFamily(family) !== LEGACY_EQUATION_FAMILY) continue;
            usages.set(family, { family, bold: false, italic: false });
          }
          continue;
        }
        if (op.type !== 'textRun' && op.type !== 'charOverlap' && op.type !== 'footnoteMarker') continue;
        const style = op.type === 'footnoteMarker' ? (op.style ?? { fontFamily: op.fontFamily }) : op.style;
        const family = style?.fontFamily;
        if (!family) continue;
        const usage = { family, bold: style?.bold === true, italic: style?.italic === true };
        usages.set(JSON.stringify([family, usage.bold, usage.italic]), usage);
      }
    }
  }
  return [...usages.values()];
}

/** Re-resolve current availability after stored local fonts or a host catalog finishes loading. */
export function resolveDocumentCanvasKitFontUsage(
  required: readonly string[], usages: readonly DocumentCanvasKitFontUsage[],
): string[] {
  const byPrimary = new Map<string, Set<string>>();
  const key = (family: string) => primaryHostFontFamily(family).toLocaleLowerCase('en-US');
  for (const usage of usages) {
    const primary = primaryHostFontFamily(usage.family);
    const selected = parseCssFontFamilyList(usage.family).length > 1
      ? resolveLocalFontChain(usage.family, usage)?.family ?? primary
      : primary;
    const primaryKey = key(primary);
    const choices = byPrimary.get(primaryKey) ?? new Set<string>();
    choices.add(selected);
    byPrimary.set(primaryKey, choices);
  }
  return [...new Set(required.flatMap(family => [...(byPrimary.get(key(family)) ?? [family])]))];
}

/** preflight의 원래 이름과 실제 paint의 문서 대체 후보를 연결한다. */
export function resolveDocumentCanvasKitFontFamilies(
  required: readonly string[], trees: Iterable<PageLayerTree>,
): string[] {
  return resolveDocumentCanvasKitFontUsage(required, collectDocumentCanvasKitFontUsage(trees));
}

/** 실제 수식 글리프 런마다 측정에 사용한 face를 준비한다. */
function hancomEquationFamilies(root: LayerEquationLayoutBox | undefined): Set<string> {
  const families = new Set<string>();
  const stack = root ? [root] : [];
  const seen = new Set<LayerEquationLayoutBox>();
  while (stack.length) {
    const box = stack.pop()!;
    if (seen.has(box)) continue;
    seen.add(box);
    const kind = box.kind;
    switch (kind.type) {
      case 'hancomGlyphs': families.add(positionedEquationFamilies(kind)); break;
      case 'fontGlyph': {
        // % 등 낱글자도 글리프 런과 같은 원 face를 사용한다. 공개 윤곽은 글꼴이 필요 없다.
        const family = equationSourceFamily(primaryHostFontFamily(kind.fontFamily));
        if (family && !kind.outlineGeometry) families.add(family);
        break;
      }
      case 'row': stack.push(...kind.children); break;
      case 'fraction': stack.push(kind.numer, kind.denom); break;
      case 'atop': stack.push(kind.top, kind.bottom); break;
      case 'sqrt':
        stack.push(kind.body);
        if (kind.index) stack.push(kind.index);
        break;
      case 'superscript': stack.push(kind.base, kind.sup); break;
      case 'subscript': stack.push(kind.base, kind.sub); break;
      case 'subSup': stack.push(kind.base, kind.sub, kind.sup); break;
      case 'bigOp':
        if (kind.sourceGlyph) stack.push(kind.sourceGlyph);
        if (kind.sub) stack.push(kind.sub);
        if (kind.sup) stack.push(kind.sup);
        break;
      case 'limit':
        if (kind.name) stack.push(kind.name);
        if (kind.sub) stack.push(kind.sub);
        break;
      case 'matrix': stack.push(...kind.cells.flat()); break;
      case 'rel':
        stack.push(kind.arrow, kind.over);
        if (kind.under) stack.push(kind.under);
        break;
      case 'eqAlign':
        for (const row of kind.rows) stack.push(row.left, row.right);
        break;
      case 'paren':
      case 'color':
      case 'decoration':
      case 'fontStyle': stack.push(kind.body); break;
    }
  }
  return families;
}

/** 실제 text/수식 face 소비자를 준비한다. glyph ID나 자원 내용은 다시 쓰지 않는다. */
export function collectHostFontRequests(tree: PageLayerTree): LocalFontRecord[] {
  const selected = new Map<string, LocalFontRecord>();
  const textFamilies = new Set<string>();
  const equationFamilies = new Set<string>();
  let checkedEnclosedFace = false;
  const selectTextFaces = (family: string, style?: LayerTextStyle) => {
    const key = JSON.stringify([family, !!style?.bold, !!style?.italic]);
    if (textFamilies.has(key)) return;
    textFamilies.add(key);
    for (const candidate of ordinaryTextFontFamilies(family)) {
      // 같은 family/style의 한글·영문 분할 프로그램을 임의의 한 face로 확정하지 않는다.
      for (const record of resolveRendererLocalFontCandidates(candidate, hostFontStyle(style))) {
        if (record.hostReference) selected.set(localFontFaceKey(record), record);
      }
    }
  };
  const stack: LayerNode[] = [tree.root];
  while (stack.length) {
    const node = stack.pop()!;
    if (node.kind === 'group') stack.push(...node.children);
    else if ((node.kind === 'clipRect' || node.kind === 'clipPath')) stack.push(node.child);
    else for (const op of node.ops) {
      if (op.type === 'equation') {
        for (const family of hancomEquationFamilies(op.layoutBox)) {
          if (equationFamilies.has(family)) continue;
          equationFamilies.add(family);
          for (const candidate of parseCssFontFamilyList(family)) {
            for (const record of resolveRendererLocalFontCandidates(candidate, { weight: 400, slant: 'normal' })) {
              if (record.hostReference) selected.set(localFontFaceKey(record), record);
            }
          }
        }
        continue;
      }
      if (op.type === 'textDecoration' && op.decoration?.emphasis) {
        const mark = op.decoration.emphasis;
        selectTextFaces(mark.fontFamily, { bold: mark.bold, italic: false });
        continue;
      }
      if (op.type !== 'textRun' && op.type !== 'charOverlap' && op.type !== 'footnoteMarker') continue;
      const styles = [op.type === 'footnoteMarker' ? (op.style ?? { fontFamily: op.fontFamily }) : op.style];
      if (op.type === 'charOverlap' && op.composition && Array.isArray(op.composition.interior)) {
        if (op.composition.border) styles.push(op.composition.border.style);
        styles.push(...op.composition.interior.slice(0, 9).map(glyph => glyph.style));
      }
      for (const style of styles) {
        const family = style?.fontFamily;
        if (!family) continue;
        selectTextFaces(family, style);
      }
      if (op.type === 'textRun') {
        for (const [, family] of op.glyphPaintFamilies ?? []) {
          selectTextFaces(family, op.style);
        }
      }
      if (!checkedEnclosedFace && [...op.text].some(character => {
        const glyph = enclosedPua(character.codePointAt(0) ?? 0);
        return glyph !== null && enclosedPuaHasMetrics(glyph);
      })) {
        checkedEnclosedFace = true;
        const innerFace = resolveRendererLocalFont(enclosedPuaMetrics.innerFace,
          { weight: 400, slant: 'normal' });
        if (innerFace?.hostReference) selected.set(localFontFaceKey(innerFace), innerFace);
      }
    }
  }
  return [...selected.values()];
}
