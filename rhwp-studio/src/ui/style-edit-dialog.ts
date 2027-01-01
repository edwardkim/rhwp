/**
 * 스타일 편집/추가 서브 대화상자 (StyleEditDialog)
 *
 * 한컴 스타일 추가하기 대화상자 레이아웃:
 *  ┌─────────────────────────────────────────────────┐
 *  │ 스타일 추가하기                             [×] │
 *  ├─────────────────────────────────────────────────┤
 *  │ 스타일 이름(N):      영문 이름(E):              │
 *  │ [새 스타일      ]    [              ]            │
 *  │                                                 │
 *  │ 스타일 종류           다음 문단에 적용할 스타일:  │
 *  │ ○문단(P) ○글자(C)   [새 스타일         ▼]       │
 *  │                                                 │
 *  │ [문단 모양(T)...]  [글자 모양(L)...]             │
 *  │                                                 │
 *  │ 스타일 이름은 다르지만 영문 이름이 같은 경우에는 │
 *  │ 두 스타일을 같은 스타일로 인식합니다.            │
 *  ├─────────────────────────────────────────────────┤
 *  │                          [추가(D)]  [취소]       │
 *  └─────────────────────────────────────────────────┘
 */

import { log } from '../core/log.ts';
import type { WasmBridge } from '@/core/wasm-bridge';
import type { EventBus } from '@/core/event-bus';
import type { CharProperties, ParaProperties } from '@/core/types';
import type { CommandServices } from '@/command/types';
import { ModalDialog } from './dialog';
import { CharShapeDialog } from './char-shape-dialog';
import { ParaShapeDialog } from './para-shape-dialog';

import { t } from '../i18n/index.ts';
// [Task #2866] 스타일 이름/영문 이름은 HWP5 DocInfo STYLE 레코드에서 u16 길이
// 프리픽스로 직렬화된다(`src/serializer/doc_info.rs`의 `serialize_style` →
// `src/serializer/byte_writer.rs`의 `write_hwp_string`, `utf16.len() as u16`).
// UTF-16 코드 유닛 65536개 이상이면 길이 프리픽스가 랩어라운드되어 저장 파일이
// 손상되므로(#2851/#2862와 동일한 원인), 프런트엔드에서 여유를 둔 상한으로
// 미리 차단한다.
export const MAX_STYLE_NAME_LEN = 250;

interface StyleInfo {
  id: number;
  name: string;
  englishName: string;
  type: number;
  nextStyleId: number;
}

interface StyleBaseInfo {
  charProps?: CharProperties;
  paraProps?: ParaProperties;
}

export class StyleEditDialog extends ModalDialog {
  private nameInput!: HTMLInputElement;
  private enNameInput!: HTMLInputElement;
  private typePara?: HTMLInputElement;
  private typeChar?: HTMLInputElement;
  private nextStyleSelect?: HTMLSelectElement;
  private parentStyleSelect?: HTMLSelectElement;
  private nextStyleRow?: HTMLElement;
  private charModsJson = '{}';
  private paraModsJson = '{}';

  /** true=추가 모드, false=편집 모드 */
  private addMode: boolean;
  private styleInfo: StyleInfo;
  private baseInfo: StyleBaseInfo;

  onSave?: () => void;
  onClose?: () => void;

  constructor(
    private wasm: WasmBridge,
    private eventBus: EventBus,
    mode: 'add' | 'edit',
    styleInfo?: StyleInfo,
    baseInfo?: StyleBaseInfo,
    private services?: CommandServices,
  ) {
    super(mode === 'add' ? t('dialog.styleEdit.title') : t('dialog.styleEdit.title.x136817'), 480);
    this.addMode = mode === 'add';
    this.styleInfo = styleInfo ?? { id: -1, name: t('dialog.styleEdit.defaultName'), englishName: '', type: 0, nextStyleId: 0 };
    this.baseInfo = baseInfo ?? {};
  }

  protected createBody(): HTMLElement {
    const body = document.createElement('div');
    body.className = 'se-body';

    // ── Row 1: 이름 + 영문 이름 ──
    const nameRow = document.createElement('div');
    nameRow.className = 'se-name-row';

    const nameGroup = document.createElement('div');
    nameGroup.className = 'se-field-group';
    const nameLabel = document.createElement('label');
    nameLabel.className = 'se-label';
    nameLabel.textContent = t('dialog.styleEdit.nameLabel.text');
    this.nameInput = document.createElement('input');
    this.nameInput.className = 'se-field-input';
    this.nameInput.maxLength = MAX_STYLE_NAME_LEN;
    this.nameInput.value = this.styleInfo.name;
    nameGroup.appendChild(nameLabel);
    nameGroup.appendChild(this.nameInput);

    const enGroup = document.createElement('div');
    enGroup.className = 'se-field-group';
    const enLabel = document.createElement('label');
    enLabel.className = 'se-label';
    enLabel.textContent = t('dialog.styleEdit.enLabel.text');
    this.enNameInput = document.createElement('input');
    this.enNameInput.className = 'se-field-input';
    this.enNameInput.maxLength = MAX_STYLE_NAME_LEN;
    this.enNameInput.value = this.styleInfo.englishName;
    enGroup.appendChild(enLabel);
    enGroup.appendChild(this.enNameInput);

    nameRow.appendChild(nameGroup);
    nameRow.appendChild(enGroup);
    body.appendChild(nameRow);

    // ── Row 2: 종류(추가 모드만) + 다음 스타일 ──
    const typeRow = document.createElement('div');
    typeRow.className = 'se-type-row';

    if (this.addMode) {
      // 스타일 종류 (추가 모드에서만 표시)
      const typeGroup = document.createElement('div');
      typeGroup.className = 'se-field-group';
      const typeLabel = document.createElement('div');
      typeLabel.className = 'se-label';
      typeLabel.textContent = t('dialog.styleEdit.typeLabel.text');
      const radioGroup = document.createElement('div');
      radioGroup.className = 'se-type-radios';

      const lblPara = document.createElement('label');
      this.typePara = document.createElement('input');
      this.typePara.type = 'radio';
      this.typePara.name = 'se-type';
      this.typePara.value = '0';
      this.typePara.checked = true;
      this.typePara.addEventListener('change', () => this.onTypeChange());
      lblPara.appendChild(this.typePara);
      lblPara.appendChild(document.createTextNode(t('dialog.styleEdit.createBody.text')));

      const lblChar = document.createElement('label');
      this.typeChar = document.createElement('input');
      this.typeChar.type = 'radio';
      this.typeChar.name = 'se-type';
      this.typeChar.value = '1';
      this.typeChar.addEventListener('change', () => this.onTypeChange());
      lblChar.appendChild(this.typeChar);
      lblChar.appendChild(document.createTextNode(t('dialog.styleEdit.createBody.text.xfe37f2')));

      radioGroup.appendChild(lblPara);
      radioGroup.appendChild(lblChar);
      typeGroup.appendChild(typeLabel);
      typeGroup.appendChild(radioGroup);
      typeRow.appendChild(typeGroup);
    }

    // 다음 문단에 적용할 스타일 (문단 스타일인 경우만)
    if (this.styleInfo.type === 0) {
      const nextGroup = document.createElement('div');
      nextGroup.className = 'se-field-group se-next-group';
      const nextLabel = document.createElement('label');
      nextLabel.className = 'se-label';
      nextLabel.textContent = t('dialog.styleEdit.nextLabel.text');
      this.nextStyleSelect = document.createElement('select');
      this.nextStyleSelect.className = 'se-field-select';
      this.populateNextStyleSelect();
      nextGroup.appendChild(nextLabel);
      nextGroup.appendChild(this.nextStyleSelect);
      this.nextStyleRow = nextGroup;
      typeRow.appendChild(nextGroup);
    }

    body.appendChild(typeRow);
    if (this.addMode) {
      const label = document.createElement('label');
      label.className = 'se-field-group se-label';
      label.textContent = t('dialog.styleEdit.parentStyle');
      this.parentStyleSelect = document.createElement('select');
      this.parentStyleSelect.className = 'se-field-select';
      label.appendChild(this.parentStyleSelect);
      body.appendChild(label);
      this.populateParentStyles();
    }

    // ── Row 3: 모양 버튼 ──
    const shapeBtns = document.createElement('div');
    shapeBtns.className = 'se-shape-btns';

    const btnPara = document.createElement('button');
    btnPara.type = 'button';
    btnPara.className = 'se-shape-btn';
    btnPara.textContent = t('dialog.styleEdit.btnPara.text');
    btnPara.addEventListener('click', () => this.openParaDialog());

    const btnChar = document.createElement('button');
    btnChar.type = 'button';
    btnChar.className = 'se-shape-btn';
    btnChar.textContent = t('dialog.styleEdit.btnChar.text');
    btnChar.addEventListener('click', () => this.openCharDialog());

    shapeBtns.appendChild(btnPara);
    shapeBtns.appendChild(btnChar);
    body.appendChild(shapeBtns);

    // ── 안내 문구 ──
    const note = document.createElement('div');
    note.className = 'se-note';
    note.textContent = t('dialog.styleEdit.note.text');
    body.appendChild(note);

    return body;
  }

  private populateNextStyleSelect(): void {
    if (!this.nextStyleSelect) return;
    this.nextStyleSelect.replaceChildren();
    try {
      const styles = this.wasm.getStyleList();
      for (const s of styles) {
        if (s.type !== 0) continue; // 문단 스타일만
        const opt = document.createElement('option');
        opt.value = String(s.id);
        opt.textContent = s.name;
        if (s.id === this.styleInfo.nextStyleId) opt.selected = true;
        this.nextStyleSelect.appendChild(opt);
      }
    } catch {
      // 무시
    }
  }

  private populateParentStyles(): void {
    const select = this.parentStyleSelect;
    if (!select) return;
    const type = this.typeChar?.checked ? 1 : 0;
    select.replaceChildren(new Option(t('dialog.styleEdit.copyFormatting'), ''));
    const styles = this.wasm.getStyleList();
    if (styles.length >= 256) return;
    const counts = new Map<string, number>();
    for (const style of styles) counts.set(style.name, (counts.get(style.name) ?? 0) + 1);
    for (const style of styles) {
      if (style.type !== type || counts.get(style.name) !== 1) continue;
      if (!style.name.trim() || style.name.length > MAX_STYLE_NAME_LEN) continue;
      select.add(new Option(style.name, String(style.id)));
    }
  }

  private initialFormatting(): StyleBaseInfo {
    const parent = this.parentStyleSelect?.value;
    return parent ? this.wasm.getStyleDetail(Number(parent)) : this.baseInfo;
  }

  private onTypeChange(): void {
    this.populateParentStyles();
    if (this.nextStyleRow) {
      this.nextStyleRow.style.display = this.typePara?.checked ? '' : 'none';
    }
  }

  private openParaDialog(): void {
    if (this.addMode && this.styleInfo.id < 0) {
      const dialog = new ParaShapeDialog(this.wasm, this.eventBus);
      dialog.onApply = (mods) => {
        this.paraModsJson = JSON.stringify(mods);
      };
      dialog.show(this.initialFormatting().paraProps ?? {});
      return;
    }
    try {
      const detail = this.wasm.getStyleDetail(this.styleInfo.id);
      const dialog = new ParaShapeDialog(this.wasm, this.eventBus);
      dialog.onApply = (mods) => {
        this.paraModsJson = JSON.stringify(mods);
      };
      dialog.show(detail.paraProps);
    } catch (err) {
      log.warn('[StyleEditDialog] 문단 모양 열기 실패:', err);
    }
  }

  private openCharDialog(): void {
    if (this.addMode && this.styleInfo.id < 0) {
      const dialog = new CharShapeDialog(this.wasm, this.eventBus);
      dialog.onApply = (mods) => {
        this.charModsJson = JSON.stringify(mods);
      };
      dialog.show(this.initialFormatting().charProps ?? {});
      return;
    }
    try {
      const detail = this.wasm.getStyleDetail(this.styleInfo.id);
      const dialog = new CharShapeDialog(this.wasm, this.eventBus);
      dialog.onApply = (mods) => {
        this.charModsJson = JSON.stringify(mods);
      };
      dialog.show(detail.charProps);
    } catch (err) {
      log.warn('[StyleEditDialog] 글자 모양 열기 실패:', err);
    }
  }

  protected onConfirm(): boolean {
    const name = this.nameInput.value.trim();
    const englishName = this.enNameInput.value.trim();
    const styleType = this.addMode ? (this.typeChar?.checked ? 1 : 0) : this.styleInfo.type;
    const nextStyleId = this.nextStyleSelect ? (parseInt(this.nextStyleSelect.value) || 0) : this.styleInfo.nextStyleId;

    if (!name) {
      alert(t('dialog.styleEdit.onConfirm.message'));
      return false;
    }
    if (name.length > MAX_STYLE_NAME_LEN || englishName.length > MAX_STYLE_NAME_LEN) {
      alert(t('dialog.styleEdit.onConfirm.message.xe7d6e3', { p1: MAX_STYLE_NAME_LEN }));
      return false;
    }

    // [Task #3387] 스타일 정의와 글자/문단 모양은 **두 번의 뮤테이션**이다. 따로 기록하면
    // undo 가 두 번 필요하고 그 사이에 모양만 빠진 스타일이 남는다 — #2366 계산식과 동형으로
    // 한 스냅샷 안에서 둘을 끝낸다.
    const apply = (wasm: WasmBridge): boolean => {
      if (this.addMode) {
        const parent = this.parentStyleSelect?.value;
        const baseParaShapeId = this.baseInfo.paraProps?.paraShapeId;
        const baseCharShapeId = this.baseInfo.charProps?.charShapeId;
        const newId = wasm.createStyle(JSON.stringify({
          name, englishName, type: styleType, nextStyleId,
          ...(parent ? { parentStyleId: Number(parent) } : { baseParaShapeId, baseCharShapeId }),
        }));
        if (newId < 0) return false;
        if (this.charModsJson !== '{}' || this.paraModsJson !== '{}') {
          if (!wasm.updateStyleShapes(newId, this.charModsJson, this.paraModsJson)) {
            throw new Error('[StyleEditDialog] 생성한 스타일의 모양 적용 실패');
          }
        }
        return true;
      } else {
        if (!wasm.updateStyle(this.styleInfo.id, JSON.stringify({
          name, englishName, nextStyleId,
        }))) {
          // style ID가 이미 사라진 경우에는 실제 뮤테이션이 없으므로 snapshot도 남기지 않는다.
          return false;
        }
        if (this.charModsJson !== '{}' || this.paraModsJson !== '{}') {
          if (!wasm.updateStyleShapes(this.styleInfo.id, this.charModsJson, this.paraModsJson)) {
            throw new Error('[StyleEditDialog] 스타일 모양 적용 실패');
          }
        }
        return true;
      }
    };

    try {
      const ih = this.services?.getInputHandler();
      let saved = false;
      if (ih) {
        ih.executeOperation({
          kind: 'snapshot',
          operationType: this.addMode ? 'createStyle' : 'updateStyle',
          operation: (wasm) => {
            saved = apply(wasm);
            return saved ? ih.getPosition() : null;
          },
        });
      } else {
        saved = apply(this.wasm);
        if (saved) {
          this.eventBus.emit('document-changed');
        }
      }
      if (!saved) return false;
      this.onSave?.();
      return true;
    } catch (err) {
      log.warn('[StyleEditDialog] 저장 실패:', err);
      return false;
    }
  }

  override show(): void {
    super.show();
    // 확인 버튼 텍스트를 모드에 맞게 변경
    const confirmBtn = this.dialog.querySelector('.dialog-btn-primary');
    if (confirmBtn) {
      confirmBtn.textContent = this.addMode ? t('dialog.styleEdit.confirmBtn.text') : t('dialog.styleEdit.confirmBtn.text.x595d2a');
    }
  }

  override hide(): void {
    super.hide();
    this.onClose?.();
  }
}
