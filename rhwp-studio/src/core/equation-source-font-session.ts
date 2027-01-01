import { getLocalFontState, hasHostFontProvider, loadLocalFontBytes } from './local-fonts.ts';

/**
 * 원 수식 face의 조판 family 이름. 엔진 글리프 런의 `fontFamily`와 같다.
 * 문서의 글꼴 목록으로 거르지 않는다. 그 목록은 문서 전체를 훑어야 하고, 편집 중에 넣은 수식도
 * 같은 face를 쓴다. 설치되지 않은 face는 프로그램을 읽지 못해 등록되지 않는다.
 */
export const EQUATION_SOURCE_FAMILIES: readonly string[] = [
  'HyhwpEQ',
  'HancomEQN',
  // 구형 수식. 등록하지 않으면 엔진이 이 face의 빼기 기호('-')도 공개 글꼴의 U+2212로 바꾼다.
  'RHWP Hancom Legacy Equation',
];

export function equationSourceFamily(primary: string): string | undefined {
  return EQUATION_SOURCE_FAMILIES.find(name => name.toLowerCase() === primary.toLowerCase());
}

export interface EquationSourceFontDocument {
  registerTextFontGlyphCoverage?(family: string, bytes: Uint8Array, faceIndex: number): unknown;
  clearTextFontFamily?(family: string): unknown;
}

interface Dependencies {
  /** 브라우저가 원 face 이름으로 실제 로컬 글꼴을 그릴 수 있는 상태인가. */
  enabled(): boolean;
  /** 승인된 로컬 글꼴의 실제 프로그램. 없거나 읽지 못하면 null. */
  loadBytes(family: string): Promise<ArrayBuffer | null>;
}

const localFonts: Dependencies = {
  // 호스트 공급자는 페이지별 요청으로 같은 등록을 한다(host-canvas-fonts.ts).
  enabled: () => getLocalFontState().stored && !hasHostFontProvider(),
  loadBytes: loadLocalFontBytes,
};

interface State {
  generation: string;
  /** 이 세션의 등록으로 엔진 상태가 바뀐 family. 해제는 이것만 한다. */
  families: Set<string>;
  /** 이 세대에 이미 조회한 family. 읽지 못했거나 엔진이 바꾸지 않은 것도 편집마다 다시 읽지 않는다. */
  attempted: Set<string>;
}

/**
 * 승인된 로컬 글꼴(Local Font Access)의 원 수식 face를 엔진의 글리프 포함 판정에 등록한다.
 * 엔진은 등록된 실제 프로그램의 cmap에 있는 글리프만 원 face로 그리고, 없으면 공개 수식 글꼴로
 * 대체한다. 등록하지 않으면 원 face가 설치돼 있어도 대체 글리프가 된다.
 */
export class EquationSourceFontSession {
  private readonly registered = new WeakMap<EquationSourceFontDocument, State>();
  private readonly deps: Dependencies;

  constructor(deps: Dependencies = localFonts) {
    this.deps = deps;
  }

  clear(owner: EquationSourceFontDocument | null): void {
    const state = owner ? this.registered.get(owner) : undefined;
    if (!owner || !state) return;
    this.registered.delete(owner);
    for (const family of state.families) owner.clearTextFontFamily?.(family);
  }

  /** 등록 상태가 바뀌었으면 true. 호출자는 그때 다시 그린다. */
  async prepare(owner: EquationSourceFontDocument | null, families: readonly string[], generation: string,
    current: () => boolean): Promise<boolean> {
    if (!owner?.registerTextFontGlyphCoverage) return false;
    let changed = false;
    const previous = this.registered.get(owner);
    if (previous && (previous.generation !== generation || !this.deps.enabled())) {
      changed = previous.families.size > 0;
      this.clear(owner);
    }
    if (!this.deps.enabled()) return changed;
    const state = this.registered.get(owner)
      ?? { generation, families: new Set<string>(), attempted: new Set<string>() };
    this.registered.set(owner, state);
    for (const family of families) {
      if (state.attempted.has(family)) continue;
      const bytes = await this.deps.loadBytes(family);
      // 읽는 사이 문서·글꼴 세대가 바뀌면 낡은 프로그램을 등록하지 않는다.
      if (!current() || this.registered.get(owner) !== state) return changed;
      state.attempted.add(family);
      // 엔진은 빈 프로그램을 예외로 거부한다. 등록 결과는 「바뀜」이며, 바꾸지 않은 등록은 소유하지 않는다.
      if (!bytes?.byteLength || !owner.registerTextFontGlyphCoverage(family, new Uint8Array(bytes), 0)) continue;
      state.families.add(family);
      changed = true;
    }
    return changed;
  }
}
