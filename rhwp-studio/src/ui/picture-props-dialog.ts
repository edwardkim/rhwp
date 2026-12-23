/**
 * 개체 속성 대화상자 — 한컴 개체 속성 대화상자 재현
 *
 * 탭 구성 (글상자):
 *  기본 | 여백/캡션 | 선 | 채우기 | 글상자 | 그림자
 *
 * 탭 구성 (그림):
 *  기본 | 여백/캡션 | 선 | 그림 | 그림자
 *
 * 레이아웃: 좌측(탭+컨텐츠) + 우측(버튼) 패턴
 * CSS 접두어: pp-
 */
import type { PictureProperties, ShapeProperties, CellPathLike } from '@/core/types';
import type { WasmBridge } from '@/core/wasm-bridge';
import type { EventBus } from '@/core/event-bus';
import type { CommandServices } from '@/command/types';
import { userSettings } from '@/core/user-settings';
import { enableDialogDrag } from './dialog-drag';
import {
  buildPicturePropsPatch,
  displayedMm,
  resolvePicturePropsApplyTarget,
  type PicturePropsApplyForm,
  type PicturePropsApplyTarget,
  type PicturePropsPatch,
} from './picture-props-apply-model';

import { t as i18nText, getLocale } from '../i18n/index.ts';
/** HWPUNIT ↔ mm 변환 상수 (1 inch = 25.4 mm = 7200 HWPUNIT) */
const HWP_PER_MM = 7200 / 25.4; // ≈ 283.46

function hwpToMm(hwp: number): number {
  return hwp / HWP_PER_MM;
}

/** HWP ColorRef (BGR u32) → HTML hex (#rrggbb) */
function colorRefToHex(c: number): string {
  const b = (c >> 16) & 0xFF;
  const g = (c >> 8) & 0xFF;
  const r = c & 0xFF;
  return '#' + [r, g, b].map(v => v.toString(16).padStart(2, '0')).join('');
}

/** 탭 ID — 로직은 ID 로만 탭을 구분하고, 화면 글자는 PICTURE_TAB_LABELS 에서 가져온다 */
type PictureTabId = 'basic' | 'margin' | 'line' | 'fill' | 'textbox' | 'picture' | 'shadow' | 'reflection' | 'glow' | 'softEdge';

/** 탭 표시 글자 */
const PICTURE_TAB_LABELS: Record<PictureTabId, string> = {
  get basic() { return i18nText('dialog.pictureProps.tab.basic'); },
  get margin() { return i18nText('dialog.pictureProps.tab.margin'); },
  get line() { return i18nText('dialog.pictureProps.tab.line'); },
  get fill() { return i18nText('dialog.pictureProps.tab.fill'); },
  get textbox() { return i18nText('dialog.pictureProps.tab.textbox'); },
  get picture() { return i18nText('dialog.pictureProps.tab.picture'); },
  get shadow() { return i18nText('dialog.pictureProps.tab.shadow'); },
  get reflection() { return i18nText('dialog.pictureProps.tab.reflection'); },
  get glow() { return i18nText('dialog.pictureProps.tab.glow'); },
  get softEdge() { return i18nText('dialog.pictureProps.tab.softEdge'); },
};

/** 탭 구성 — 그림용 */
const PICTURE_TAB_IDS: PictureTabId[] = ['basic', 'margin', 'line', 'picture', 'shadow', 'reflection', 'glow', 'softEdge'];
/** 탭 구성 — 글상자용 */
const SHAPE_TAB_IDS: PictureTabId[] = ['basic', 'margin', 'line', 'fill', 'textbox', 'shadow'];
/** 탭 구성 — OLE용 */
const OLE_TAB_IDS: PictureTabId[] = ['basic', 'margin', 'line'];
/** 탭 구성 — 직선용 (채우기/글상자 불필요) */
const LINE_TAB_IDS: PictureTabId[] = ['basic', 'margin', 'line', 'shadow'];

/**
 * 개체 설명문(description)의 안전한 상한 길이(문자 수).
 *
 * Rust 직렬화기(`src/serializer/control.rs`)는 그림/글상자 등 개체의 CommonObjAttr
 * description 필드를 `write_hwp_string()`(`src/serializer/byte_writer.rs`)로 기록하는데,
 * 이 함수는 UTF-16 코드 유닛 수를 `as u16`으로 캐스팅해 길이 프리픽스를 만든다. 문자열
 * 길이가 65536 이상이면 캐스팅이 랩어라운드되어 길이 프리픽스와 실제 기록된 바이트 수가
 * 어긋난 손상된 레코드가 만들어진다(#2851/#2862/#2866/#2878과 동일 원인). `.rs`를 수정하지
 * 않는 범위에서, 손상 가능한 값이 wasm 호출까지 도달하지 않도록 프런트엔드에서 훨씬 낮은
 * 상한으로 미리 막는다.
 */
export const MAX_OBJECT_DESCRIPTION_LEN = 4000;

export class PicturePropsDialog {
  readonly locale = getLocale();
  private overlay!: HTMLDivElement;
  private dialog!: HTMLDivElement;
  private built = false;

  private wasm: WasmBridge;
  private eventBus: EventBus;
  /** undo 기록 라우팅용 (없으면 wasm 직접 호출 fallback). */
  private services: CommandServices | undefined;

  // 탭
  private tabs: HTMLButtonElement[] = [];
  private panels: HTMLDivElement[] = [];
  private tabGroup!: HTMLDivElement;
  private body!: HTMLDivElement;

  // 현재 편집 대상
  private sec = 0;
  private para = 0;
  private ci = 0;
  private objectType: 'image' | 'shape' | 'line' | 'group' | 'ole' = 'image';
  /** [Task #825] 머리말/꼬리말 그림 marker (Some 일 때 신규 API 사용). */
  private headerFooter: { kind: 'header' | 'footer'; outerParaIdx: number; outerControlIdx: number } | undefined;
  /** [Task #1138] 표 셀 내 객체 marker (Some 일 때 by_path API 사용). */
  private cellPath: CellPathLike | undefined;
  /** [Task #1138] 셀 paragraph 내 picture/shape control 인덱스 (cellPath 동반). */
  private innerControlIdx = 0;
  private props: PictureProperties | null = null;
  private shapeProps: ShapeProperties | null = null;

  // ── 기본 탭 컨트롤 ──
  // 크기
  private widthInput!: HTMLInputElement;
  private heightInput!: HTMLInputElement;
  private sizeFixedCheck!: HTMLInputElement;
  private keepRatioCheck!: HTMLInputElement;
  private sizeLockControls: Array<HTMLInputElement | HTMLSelectElement | HTMLButtonElement> = [];
  private syncingBasicSize = false;
  private originalWidth = 0;
  private originalHeight = 0;

  // 위치
  private treatAsCharCheck!: HTMLInputElement;
  private wrapBtns: HTMLButtonElement[] = [];
  private wrapValues = ['TopAndBottom', 'Square', 'Tight', 'BehindText', 'InFrontOfText'];
  private bodyPosSelect!: HTMLSelectElement;
  private horzRelSelect!: HTMLSelectElement;
  private horzAlignSelect!: HTMLSelectElement;
  private horzOffsetInput!: HTMLInputElement;
  private vertRelSelect!: HTMLSelectElement;
  private vertAlignSelect!: HTMLSelectElement;
  private vertOffsetInput!: HTMLInputElement;
  private posDetailEls: HTMLElement[] = [];
  private pageAreaLimitCheck!: HTMLInputElement;
  private overlapAllowCheck!: HTMLInputElement;
  private samePageCheck!: HTMLInputElement;

  // 개체 회전
  private rotationInput!: HTMLInputElement;
  private horzFlipCheck!: HTMLInputElement;
  private vertFlipCheck!: HTMLInputElement;

  // 기울이기
  private skewHInput!: HTMLInputElement;
  private skewVInput!: HTMLInputElement;

  // 기타
  private protectCheck!: HTMLInputElement;
  private descInput!: HTMLInputElement;

  // ── 여백/캡션 탭 컨트롤 ──
  private outerMarginLeftInput!: HTMLInputElement;
  private outerMarginRightInput!: HTMLInputElement;
  private outerMarginTopInput!: HTMLInputElement;
  private outerMarginBottomInput!: HTMLInputElement;
  private captionBtns: HTMLButtonElement[] = [];
  private captionSizeInput!: HTMLInputElement;
  private captionGapInput!: HTMLInputElement;
  private captionExpandCheck!: HTMLInputElement;
  private captionSingleLineCheck!: HTMLInputElement;

  // ── 선 탭 컨트롤 ──
  private lineColorInput!: HTMLInputElement;
  private lineTypeSelect!: HTMLSelectElement;
  private lineEndSelect!: HTMLSelectElement;
  private lineWidthInput!: HTMLInputElement;
  private arrowStartSelect!: HTMLSelectElement;
  private arrowEndSelect!: HTMLSelectElement;
  private arrowStartSizeSelect!: HTMLSelectElement;
  private arrowEndSizeSelect!: HTMLSelectElement;
  private cornerBtns: HTMLButtonElement[] = [];
  private cornerCustomRadio!: HTMLInputElement;
  private cornerCustomInput!: HTMLInputElement;
  private arcBtns: HTMLButtonElement[] = [];
  private lineTransInput!: HTMLInputElement;
  private lineInnerCheck!: HTMLInputElement;

  // ── 채우기 탭 컨트롤 ──
  private fillNoneRadio!: HTMLInputElement;
  private fillSolidRadio!: HTMLInputElement;
  private fillGradientRadio!: HTMLInputElement;
  private fillImageCheck!: HTMLInputElement;
  private solidFaceColor!: HTMLInputElement;
  private solidPatColor!: HTMLInputElement;
  private solidPatternSelect!: HTMLSelectElement;
  private gradStartColor!: HTMLInputElement;
  private gradEndColor!: HTMLInputElement;
  private gradTypeSelect!: HTMLSelectElement;
  private gradDirBtns: HTMLButtonElement[] = [];
  private gradCenterXInput!: HTMLInputElement;
  private gradCenterYInput!: HTMLInputElement;
  private gradTiltInput!: HTMLInputElement;
  private gradBlurInput!: HTMLInputElement;
  private gradReverseCenterInput!: HTMLInputElement;
  private imageFileInput!: HTMLInputElement;
  private imageEmbedCheck!: HTMLInputElement;
  private imageFillTypeSelect!: HTMLSelectElement;
  private imageBrightnessInput!: HTMLInputElement;
  private imageEffectSelect!: HTMLSelectElement;
  private imageContrastInput!: HTMLInputElement;
  private imageWatermarkCheck!: HTMLInputElement;
  private fillTransInput!: HTMLInputElement;
  // 채우기 영역 참조 (라디오 전환용)
  private solidArea!: HTMLDivElement;
  private gradientArea!: HTMLDivElement;
  private imageArea!: HTMLDivElement;

  // ── 글상자 탭 컨트롤 ──
  private tbMarginLeftInput!: HTMLInputElement;
  private tbMarginRightInput!: HTMLInputElement;
  private tbMarginTopInput!: HTMLInputElement;
  private tbMarginBottomInput!: HTMLInputElement;
  private tbVertAlignBtns: HTMLButtonElement[] = [];
  private tbVertWriteCheck!: HTMLInputElement;
  private tbEngLay!: HTMLButtonElement;
  private tbEngStand!: HTMLButtonElement;
  private tbSingleLineCheck!: HTMLInputElement;
  private tbFieldNameInput!: HTMLInputElement;
  private tbFormModeCheck!: HTMLInputElement;

  // ── 그림 탭 컨트롤 ──
  // [Task #741 후속] 외부 file path 그림 영역 영역 dialog 표시 영역
  private picFileNameInput!: HTMLInputElement;
  private picEmbedCheck!: HTMLInputElement;
  private picScaleXInput!: HTMLInputElement;
  private picScaleYInput!: HTMLInputElement;
  private picKeepRatioCheck!: HTMLInputElement;
  private picCropLeftInput!: HTMLInputElement;
  private picCropTopInput!: HTMLInputElement;
  private picCropRightInput!: HTMLInputElement;
  private picCropBottomInput!: HTMLInputElement;
  private picPadLeftInput!: HTMLInputElement;
  private picPadTopInput!: HTMLInputElement;
  private picPadRightInput!: HTMLInputElement;
  private picPadBottomInput!: HTMLInputElement;
  private picEffectRadios: HTMLInputElement[] = [];
  private picBrightnessInput!: HTMLInputElement;
  private picContrastInput!: HTMLInputElement;
  private picWatermarkCheck!: HTMLInputElement;
  private picTransparencyInput!: HTMLInputElement;

  // ── 그림자 탭 컨트롤 ──
  private shadowTypeBtns: HTMLButtonElement[] = [];
  private shadowColorInput!: HTMLInputElement;
  private shadowHInput!: HTMLInputElement;
  private shadowVInput!: HTMLInputElement;
  private shadowDirBtns: HTMLButtonElement[] = [];
  private shadowTransInput!: HTMLInputElement;

  constructor(wasm: WasmBridge, eventBus: EventBus, services?: CommandServices) {
    this.wasm = wasm;
    this.eventBus = eventBus;
    this.services = services;
  }

  // ════════════════════════════════════════════════════════
  //  공개 API
  // ════════════════════════════════════════════════════════

  open(
    sec: number,
    para: number,
    ci: number,
    type: 'image' | 'shape' | 'line' | 'group' | 'ole' = 'image',
    headerFooter?: { kind: 'header' | 'footer'; outerParaIdx: number; outerControlIdx: number },
    cellPath?: CellPathLike,
    innerControlIdx?: number,
  ): void {
    this.build();
    this.sec = sec;
    this.para = para;
    this.ci = ci;
    this.objectType = type;
    this.headerFooter = headerFooter;
    // [Task #1138] cellPath 가 있으면 표 셀 내부 객체 — by_path API 사용.
    this.cellPath = cellPath;
    this.innerControlIdx = innerControlIdx ?? 0;

    // getter 분기:
    // - shape/line/group/ole: cellPath > 외부 (셀 안 도형은 by_path API)
    // - picture: headerFooter > cellPath > 외부
    //   [Task #1151 v4] 셀 안 inline picture 는 getCellPicturePropertiesByPath
    //   wasm API 호출.
    if (type === 'shape' || type === 'line' || type === 'group' || type === 'ole') {
      if (cellPath) {
        this.shapeProps = this.wasm.getCellShapePropertiesByPath(sec, para, cellPath, this.innerControlIdx);
      } else {
        this.shapeProps = this.wasm.getShapeProperties(sec, para, ci);
      }
      this.props = this.shapeProps as unknown as PictureProperties;
    } else {
      this.shapeProps = null;
      if (headerFooter) {
        // [Task #825] 머리말/꼬리말 그림 — 별도 5-tuple API
        this.props = this.wasm.getHeaderFooterPictureProperties(
          sec, headerFooter.outerParaIdx, headerFooter.outerControlIdx, para, ci,
        );
      } else if (cellPath) {
        // [Task #1151 v4] 셀 안 inline picture — by_path API 호출.
        this.props = this.wasm.getCellPicturePropertiesByPath(sec, para, cellPath, this.innerControlIdx);
      } else {
        this.props = this.wasm.getPictureProperties(sec, para, ci);
      }
    }
    this.originalWidth = this.props.width;
    this.originalHeight = this.props.height;
    this.rebuildTabs();
    this.populateFromProps();
    this.switchTab(0);
    document.body.appendChild(this.overlay);
    setTimeout(() => this.widthInput?.select(), 50);
  }

  hide(): void {
    this.overlay?.remove();
  }

  // ════════════════════════════════════════════════════════
  //  빌드
  // ════════════════════════════════════════════════════════

  private build(): void {
    if (this.built) return;
    this.built = true;

    // 오버레이
    this.overlay = document.createElement('div');
    this.overlay.className = 'modal-overlay';

    // 다이얼로그 컨테이너
    this.dialog = document.createElement('div');
    this.dialog.className = 'dialog-wrap pp-dialog';

    // 타이틀 바
    const titleBar = document.createElement('div');
    titleBar.className = 'dialog-title';
    titleBar.textContent = i18nText('dialog.pictureProps.titleBar.text');
    const closeBtn = document.createElement('button');
    closeBtn.className = 'dialog-close';
    closeBtn.textContent = '\u00D7';
    closeBtn.addEventListener('click', () => this.hide());
    titleBar.appendChild(closeBtn);
    this.dialog.appendChild(titleBar);

    // 메인 레이아웃: 좌측(탭+컨텐츠) + 우측(버튼)
    const mainRow = document.createElement('div');
    mainRow.className = 'cs-main-row';

    // 좌측 영역
    const leftCol = document.createElement('div');
    leftCol.className = 'cs-left-col';

    // 탭 그룹
    this.tabGroup = document.createElement('div');
    this.tabGroup.className = 'dialog-tabs';
    leftCol.appendChild(this.tabGroup);

    // 탭 패널 컨테이너
    this.body = document.createElement('div');
    this.body.className = 'dialog-body';
    leftCol.appendChild(this.body);

    // 우측 버튼 영역
    const rightCol = document.createElement('div');
    rightCol.className = 'cs-right-col';
    const okBtn = document.createElement('button');
    okBtn.className = 'dialog-btn dialog-btn-primary';
    okBtn.textContent = i18nText('dialog.pictureProps.okBtn.text');
    okBtn.addEventListener('click', () => this.handleOk());
    const cancelBtn = document.createElement('button');
    cancelBtn.className = 'dialog-btn';
    cancelBtn.textContent = i18nText('dialog.pictureProps.cancelBtn.text');
    cancelBtn.addEventListener('click', () => this.hide());
    rightCol.appendChild(okBtn);
    rightCol.appendChild(cancelBtn);

    mainRow.appendChild(leftCol);
    mainRow.appendChild(rightCol);
    this.dialog.appendChild(mainRow);
    this.overlay.appendChild(this.dialog);

    // Escape
    this.overlay.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') { e.stopPropagation(); this.hide(); }
    });

    enableDialogDrag(this.dialog, titleBar);
  }

  private switchTab(idx: number): void {
    this.tabs.forEach((t, i) => t.classList.toggle('active', i === idx));
    this.panels.forEach((p, i) => p.classList.toggle('active', i === idx));
  }

  /** 개체 타입에 따라 탭을 재구성한다 */
  private rebuildTabs(): void {
    this.tabGroup.replaceChildren();
    this.body.replaceChildren();
    this.tabs = [];
    this.panels = [];
    this.sizeLockControls = [];

    const tabIds = this.objectType === 'ole' ? OLE_TAB_IDS
      : this.objectType === 'line' ? LINE_TAB_IDS
      : (this.objectType === 'shape' || this.objectType === 'group') ? SHAPE_TAB_IDS
      : PICTURE_TAB_IDS;
    tabIds.forEach((id, i) => {
      const btn = document.createElement('button');
      btn.className = 'dialog-tab';
      btn.dataset.tab = id;
      btn.textContent = PICTURE_TAB_LABELS[id];
      btn.addEventListener('click', () => this.switchTab(i));
      this.tabGroup.appendChild(btn);
      this.tabs.push(btn);
    });

    // 패널 생성
    const builders: Partial<Record<PictureTabId, () => HTMLDivElement>> = {
      basic: () => this.buildBasicPanel(),
      margin: () => this.buildMarginCaptionPanel(),
      line: () => this.buildLinePanel(),
      fill: () => this.buildFillPanel(),
      textbox: () => this.buildTextboxPanel(),
      picture: () => this.buildPicturePanel(),
      shadow: () => this.buildShadowPanel(),
      reflection: () => this.buildReflectionPanel(),
      glow: () => this.buildGlowPanel(),
      softEdge: () => this.buildSoftEdgePanel(),
    };
    tabIds.forEach((id) => {
      const builder = builders[id];
      const panel = builder ? builder() : this.buildStubPanel(PICTURE_TAB_LABELS[id]);
      panel.dataset.tab = id;
      this.panels.push(panel);
      this.body.appendChild(panel);
    });
  }

  // ════════════════════════════════════════════════════════
  //  기본 탭
  // ════════════════════════════════════════════════════════

  private buildBasicPanel(): HTMLDivElement {
    const panel = document.createElement('div');
    panel.className = 'dialog-tab-panel';

    // ── 크기 ──
    const sizeFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label'));
    panel.appendChild(sizeFs);

    // 너비
    const wRow = this.row();
    wRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label')));
    const widthTypeSelect = this.sizeTypeSelect();
    this.sizeLockControls.push(widthTypeSelect);
    wRow.appendChild(widthTypeSelect);
    this.widthInput = this.numberInput(0);
    this.sizeLockControls.push(this.widthInput);
    wRow.appendChild(this.widthInput);
    wRow.appendChild(this.unit('mm'));
    sizeFs.appendChild(wRow);

    // 높이
    const hRow = this.row();
    hRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x92f62d')));
    const heightTypeSelect = this.sizeTypeSelect();
    this.sizeLockControls.push(heightTypeSelect);
    hRow.appendChild(heightTypeSelect);
    this.heightInput = this.numberInput(0);
    this.sizeLockControls.push(this.heightInput);
    hRow.appendChild(this.heightInput);
    hRow.appendChild(this.unit('mm'));
    // 크기 고정
    const sfLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label'));
    this.sizeFixedCheck = sfLabel.querySelector('input') as HTMLInputElement;
    hRow.appendChild(sfLabel);
    const krLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.x2d078e'));
    this.keepRatioCheck = krLabel.querySelector('input') as HTMLInputElement;
    this.keepRatioCheck.checked = userSettings.getPicturePropsKeepRatio();
    this.sizeLockControls.push(this.keepRatioCheck);
    hRow.appendChild(krLabel);
    sizeFs.appendChild(hRow);

    this.sizeFixedCheck.addEventListener('change', () => this.updateSizeProtectControls());

    // 비율 유지 이벤트
    this.keepRatioCheck.addEventListener('change', () => {
      userSettings.setPicturePropsKeepRatio(this.keepRatioCheck.checked);
    });
    this.widthInput.addEventListener('input', () => {
      if (this.keepRatioCheck.checked && !this.syncingBasicSize && this.originalWidth > 0) {
        const ratio = this.originalHeight / this.originalWidth;
        const w = parseFloat(this.widthInput.value) || 0;
        this.syncingBasicSize = true;
        try {
          this.heightInput.value = (w * ratio).toFixed(2);
        } finally {
          this.syncingBasicSize = false;
        }
      }
    });
    this.heightInput.addEventListener('input', () => {
      if (this.keepRatioCheck.checked && !this.syncingBasicSize && this.originalHeight > 0) {
        const ratio = this.originalWidth / this.originalHeight;
        const h = parseFloat(this.heightInput.value) || 0;
        this.syncingBasicSize = true;
        try {
          this.widthInput.value = (h * ratio).toFixed(2);
        } finally {
          this.syncingBasicSize = false;
        }
      }
    });

    // ── 위치 ──
    const posFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x2c24e8'));
    panel.appendChild(posFs);

    // 글자처럼 취급
    const tacRow = this.row();
    const tacLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.x337f9a'));
    this.treatAsCharCheck = tacLabel.querySelector('input') as HTMLInputElement;
    tacRow.appendChild(tacLabel);
    posFs.appendChild(tacRow);
    this.treatAsCharCheck.addEventListener('change', () => this.updatePositionVisibility());

    // 본문과의 배치 (아이콘 버튼 5개) + 본문 위치 드롭다운
    const wrapRow = this.row();
    wrapRow.classList.add('pp-pos-detail');
    wrapRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xb6a301')));
    const wrapIcons = ['⬒', '⬓', '⬔', '⬕', '⬖'];
    const wrapTitles = [i18nText('dialog.pictureProps.buildBasicPanel.label'), i18nText('dialog.pictureProps.buildBasicPanel.label.x82560f'), i18nText('dialog.pictureProps.buildBasicPanel.label.x5d5721'), i18nText('dialog.pictureProps.buildBasicPanel.label.x03fc93'), i18nText('dialog.pictureProps.buildBasicPanel.label.x8f15c1')];
    this.wrapBtns = [];
    wrapTitles.forEach((title, i) => {
      const btn = document.createElement('button');
      btn.className = 'pp-wrap-btn';
      btn.textContent = wrapIcons[i];
      btn.title = title;
      btn.addEventListener('click', () => this.selectWrap(i));
      wrapRow.appendChild(btn);
      this.wrapBtns.push(btn);
    });
    // 본문 위치(P)
    wrapRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xdcba02')));
    this.bodyPosSelect = this.selectEl([
      ['Both', i18nText('dialog.pictureProps.selectEl.label')], ['Left', i18nText('dialog.pictureProps.selectEl.label.x8d60c4')], ['Right', i18nText('dialog.pictureProps.selectEl.label.x19b0fb')],
      ['Larger', i18nText('dialog.pictureProps.selectEl.label.x59769c')], ['Smaller', i18nText('dialog.pictureProps.buildBasicPanel.label.x24be6e')],
    ]);
    this.bodyPosSelect.disabled = true;
    wrapRow.appendChild(this.bodyPosSelect);
    posFs.appendChild(wrapRow);
    this.posDetailEls.push(wrapRow);

    // 가로
    const hPosRow = this.row();
    hPosRow.classList.add('pp-pos-detail');
    hPosRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xb359dd')));
    // [Task #1282] 한컴은 자리차지(TopAndBottom) 그림의 가로 기준 칸에
    // 실제 HorzRelTo 대신 "자리 차지"를 표시한다. 저장값은 textWrap 이므로
    // OK 시에는 HorzRelTo 로 넘기지 않는다.
    this.horzRelSelect = this.selectEl([
      ['TakePlace', i18nText('dialog.pictureProps.selectEl.label.xf9d03e')],
      ['Paper', i18nText('dialog.pictureProps.selectEl.label.xd3445e')], ['Page', i18nText('dialog.pictureProps.selectEl.label.xc8cbf2')], ['Column', i18nText('dialog.pictureProps.selectEl.label.x0a2ddb')], ['Para', i18nText('dialog.pictureProps.buildBasicPanel.label.x7d1c86')],
    ]);
    hPosRow.appendChild(this.horzRelSelect);
    hPosRow.appendChild(this.unit(i18nText('dialog.pictureProps.unit.label')));
    this.horzAlignSelect = this.selectEl([
      ['Left', i18nText('dialog.pictureProps.selectEl.label.x8d60c4')], ['Center', i18nText('dialog.pictureProps.selectEl.label.x55b22e')], ['Right', i18nText('dialog.pictureProps.selectEl.label.x19b0fb')], ['Outside', i18nText('dialog.pictureProps.selectEl.label.x634f07')],
    ]);
    hPosRow.appendChild(this.horzAlignSelect);
    hPosRow.appendChild(this.unit(i18nText('dialog.pictureProps.unit.label.x63402b')));
    this.horzOffsetInput = this.numberInput();
    hPosRow.appendChild(this.horzOffsetInput);
    hPosRow.appendChild(this.unit('mm'));
    posFs.appendChild(hPosRow);
    this.posDetailEls.push(hPosRow);

    // 세로
    const vPosRow = this.row();
    vPosRow.classList.add('pp-pos-detail');
    vPosRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x541874')));
    this.vertRelSelect = this.selectEl([
      ['Paper', i18nText('dialog.pictureProps.selectEl.label.xd3445e')], ['Page', i18nText('dialog.pictureProps.selectEl.label.xc8cbf2')], ['Para', i18nText('dialog.pictureProps.selectEl.label.x7d1c86')],
    ]);
    vPosRow.appendChild(this.vertRelSelect);
    vPosRow.appendChild(this.unit(i18nText('dialog.pictureProps.unit.label')));
    this.vertAlignSelect = this.selectEl([
      ['Top', i18nText('dialog.pictureProps.selectEl.label.x2c954b')], ['Center', i18nText('dialog.pictureProps.selectEl.label.x55b22e')], ['Bottom', i18nText('dialog.pictureProps.selectEl.label.x313c9d')],
    ]);
    vPosRow.appendChild(this.vertAlignSelect);
    vPosRow.appendChild(this.unit(i18nText('dialog.pictureProps.unit.label.x63402b')));
    this.vertOffsetInput = this.numberInput();
    vPosRow.appendChild(this.vertOffsetInput);
    vPosRow.appendChild(this.unit('mm'));
    posFs.appendChild(vPosRow);
    this.posDetailEls.push(vPosRow);

    // 쪽 영역 안으로 제한 / 서로 겹침 허용
    const optRow = this.row();
    optRow.classList.add('pp-pos-detail');
    const palLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.xb3cfb0'));
    this.pageAreaLimitCheck = palLabel.querySelector('input') as HTMLInputElement;
    this.pageAreaLimitCheck.addEventListener('change', () => this.updateOverlapOption());
    optRow.appendChild(palLabel);
    const oaLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.x1fa276'));
    this.overlapAllowCheck = oaLabel.querySelector('input') as HTMLInputElement;
    optRow.appendChild(oaLabel);
    posFs.appendChild(optRow);
    this.posDetailEls.push(optRow);

    // 개체와 조판 부호를 항상 같은 쪽에 놓기
    const spRow = this.row();
    spRow.classList.add('pp-pos-detail');
    const spLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.xa04bbc'));
    this.samePageCheck = spLabel.querySelector('input') as HTMLInputElement;
    this.samePageCheck.disabled = true;
    spRow.appendChild(spLabel);
    posFs.appendChild(spRow);
    this.posDetailEls.push(spRow);

    // ── 개체 회전 ──
    const rotFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.xc60145'));
    panel.appendChild(rotFs);
    const rotRow = this.row();
    rotRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x92fa82')));
    this.rotationInput = this.numberInput(-360, 360, 1);
    this.rotationInput.disabled = true;
    rotRow.appendChild(this.rotationInput);
    rotRow.appendChild(this.unit('°'));
    // 회전 프리뷰 원
    const rotPreview = document.createElement('div');
    rotPreview.className = 'pp-rot-preview';
    const rotLine = document.createElement('div');
    rotLine.className = 'pp-rot-line';
    rotPreview.appendChild(rotLine);
    rotRow.appendChild(rotPreview);
    rotFs.appendChild(rotRow);
    // 대칭 체크박스
    const flipRow = this.row();
    this.horzFlipCheck = document.createElement('input');
    this.horzFlipCheck.type = 'checkbox';
    this.horzFlipCheck.disabled = true;
    const horzLabel = this.label(i18nText('dialog.pictureProps.label.label.x5358b7'));
    horzLabel.style.cursor = 'pointer';
    horzLabel.prepend(this.horzFlipCheck);
    flipRow.appendChild(horzLabel);
    this.vertFlipCheck = document.createElement('input');
    this.vertFlipCheck.type = 'checkbox';
    this.vertFlipCheck.disabled = true;
    const vertLabel = this.label(i18nText('dialog.pictureProps.label.label.x441a72'));
    vertLabel.style.cursor = 'pointer';
    vertLabel.style.marginLeft = '12px';
    vertLabel.prepend(this.vertFlipCheck);
    flipRow.appendChild(vertLabel);
    rotFs.appendChild(flipRow);

    // ── 기울이기 ──
    const skewFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.xa3bed3'));
    panel.appendChild(skewFs);
    const skewRow = this.row();
    skewRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x6334e3')));
    this.skewHInput = this.numberInput(0, 45, 1);
    this.skewHInput.disabled = true;
    skewRow.appendChild(this.skewHInput);
    skewRow.appendChild(this.unit('°'));
    skewRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xd05602')));
    this.skewVInput = this.numberInput(0, 45, 1);
    this.skewVInput.disabled = true;
    skewRow.appendChild(this.skewVInput);
    skewRow.appendChild(this.unit('°'));
    skewFs.appendChild(skewRow);

    // ── 기타 ──
    const etcFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x5babec'));
    panel.appendChild(etcFs);
    const etcRow = this.row();
    etcRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x7cfc6a')));
    const numTypeSelect = this.selectEl([['Picture', i18nText('dialog.pictureProps.selectEl.label.x2634ad')]]);
    numTypeSelect.disabled = true;
    etcRow.appendChild(numTypeSelect);
    // 개체 보호하기
    const protLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.x183a35'));
    this.protectCheck = protLabel.querySelector('input') as HTMLInputElement;
    this.protectCheck.disabled = true;
    etcRow.appendChild(protLabel);
    const descBtn = document.createElement('button');
    descBtn.className = 'dialog-btn pp-desc-btn';
    descBtn.textContent = i18nText('dialog.pictureProps.descBtn.text');
    descBtn.addEventListener('click', () => this.showDescriptionPrompt());
    etcRow.appendChild(descBtn);
    etcFs.appendChild(etcRow);

    // 개체 설명 값 (숨김)
    this.descInput = document.createElement('input');
    this.descInput.type = 'hidden';
    panel.appendChild(this.descInput);

    return panel;
  }

  // ════════════════════════════════════════════════════════
  //  여백/캡션 탭
  // ════════════════════════════════════════════════════════

  private buildMarginCaptionPanel(): HTMLDivElement {
    const panel = document.createElement('div');
    panel.className = 'dialog-tab-panel';

    // ── 바깥 여백 ──
    const marginFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.xfe5981'));
    panel.appendChild(marginFs);

    const row1 = this.row();
    row1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x9b6417')));
    this.outerMarginLeftInput = this.numberInput(0);
    this.outerMarginLeftInput.value = '0.00';
    row1.appendChild(this.outerMarginLeftInput);
    row1.appendChild(this.unit('mm'));
    row1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x56ba66')));
    this.outerMarginTopInput = this.numberInput(0);
    this.outerMarginTopInput.value = '0.00';
    row1.appendChild(this.outerMarginTopInput);
    row1.appendChild(this.unit('mm'));
    // 모두(A) — ▲▼ 화살표만 있는 동기 스피너
    row1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xf7473b')));
    const syncWrap = document.createElement('div');
    syncWrap.className = 'pp-sync-arrows';
    const syncUp = document.createElement('button');
    syncUp.className = 'pp-sync-arrow-btn';
    syncUp.textContent = '▲';
    syncUp.title = i18nText('dialog.pictureProps.syncUp.tooltip');
    syncUp.addEventListener('click', () => {
      [this.outerMarginLeftInput, this.outerMarginRightInput,
       this.outerMarginTopInput, this.outerMarginBottomInput].forEach(inp => {
        inp.value = (parseFloat(inp.value || '0') + 0.5).toFixed(2);
      });
    });
    const syncDown = document.createElement('button');
    syncDown.className = 'pp-sync-arrow-btn';
    syncDown.textContent = '▼';
    syncDown.title = i18nText('dialog.pictureProps.syncDown.tooltip');
    syncDown.addEventListener('click', () => {
      [this.outerMarginLeftInput, this.outerMarginRightInput,
       this.outerMarginTopInput, this.outerMarginBottomInput].forEach(inp => {
        const v = parseFloat(inp.value || '0') - 0.5;
        inp.value = Math.max(0, v).toFixed(2);
      });
    });
    syncWrap.appendChild(syncUp);
    syncWrap.appendChild(syncDown);
    row1.appendChild(syncWrap);
    marginFs.appendChild(row1);

    const row2 = this.row();
    row2.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xeac67d')));
    this.outerMarginRightInput = this.numberInput(0);
    this.outerMarginRightInput.value = '0.00';
    row2.appendChild(this.outerMarginRightInput);
    row2.appendChild(this.unit('mm'));
    row2.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x22b9f2')));
    this.outerMarginBottomInput = this.numberInput(0);
    this.outerMarginBottomInput.value = '0.00';
    row2.appendChild(this.outerMarginBottomInput);
    row2.appendChild(this.unit('mm'));
    marginFs.appendChild(row2);

    // ── 캡션 ──
    const captionFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.xdadfcc'));
    panel.appendChild(captionFs);

    // 가로 배치: 그리드(왼) + 속성(오)
    const capLayout = document.createElement('div');
    capLayout.className = 'pp-caption-layout';

    // 3×3 캡션 위치 그리드
    const grid = document.createElement('div');
    grid.className = 'pp-caption-grid';
    this.captionBtns = [];
    const capTitles = [
      i18nText('dialog.pictureProps.buildMarginCaptionPanel.label'), i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.x2c954b'), i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.x4fa1c1'),
      i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.x8d60c4'), i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.x55b22e'), i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.x19b0fb'),
      i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.xe7a0c1'), i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.x313c9d'), i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.x9c3317'),
    ];
    const capIcons = [
      i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.x31e569'), i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.x7ac64d'), i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.x600108'),
      i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.x9f72f4'), '□', i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.xd4c35a'),
      i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.xea56fb'), i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.x7ac64d'), i18nText('dialog.pictureProps.buildMarginCaptionPanel.label.x3aa84b'),
    ];
    capTitles.forEach((title, i) => {
      const btn = document.createElement('button');
      btn.className = 'pp-wrap-btn pp-caption-btn';
      btn.textContent = capIcons[i];
      btn.title = title;
      btn.disabled = true;
      btn.addEventListener('click', () => {
        this.captionBtns.forEach((b, j) => b.classList.toggle('active', j === i));
      });
      grid.appendChild(btn);
      this.captionBtns.push(btn);
    });
    capLayout.appendChild(grid);

    // 오른쪽 속성 영역
    const capRight = document.createElement('div');
    capRight.className = 'pp-caption-attrs';

    // 크기
    const capRow1 = this.row();
    capRow1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xfcf2eb')));
    this.captionSizeInput = this.numberInput(0);
    this.captionSizeInput.value = '30.00';
    this.captionSizeInput.disabled = true;
    capRow1.appendChild(this.captionSizeInput);
    capRow1.appendChild(this.unit('mm'));
    capRight.appendChild(capRow1);

    // 개체와의 간격
    const capRow2 = this.row();
    capRow2.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x2fb242')));
    this.captionGapInput = this.numberInput(0);
    this.captionGapInput.value = '3.00';
    this.captionGapInput.disabled = true;
    capRow2.appendChild(this.captionGapInput);
    capRow2.appendChild(this.unit('mm'));
    capRight.appendChild(capRow2);

    // 체크박스
    const ceLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.x81ed32'));
    this.captionExpandCheck = ceLabel.querySelector('input') as HTMLInputElement;
    this.captionExpandCheck.disabled = true;
    capRight.appendChild(ceLabel);
    const cslLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.xe856b3'));
    this.captionSingleLineCheck = cslLabel.querySelector('input') as HTMLInputElement;
    this.captionSingleLineCheck.disabled = true;
    capRight.appendChild(cslLabel);

    capLayout.appendChild(capRight);
    captionFs.appendChild(capLayout);

    return panel;
  }

  // ════════════════════════════════════════════════════════
  //  선 탭
  // ════════════════════════════════════════════════════════

  private buildLinePanel(): HTMLDivElement {
    const panel = document.createElement('div');
    panel.className = 'dialog-tab-panel';

    // ── 선 ──
    const lineFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x0c12cd'));
    panel.appendChild(lineFs);

    const row1 = this.row();
    row1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xb7d4ad')));
    this.lineColorInput = this.colorInput('#000000');
    row1.appendChild(this.lineColorInput);
    row1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x169f35')));
    // HWP 선 종류: attr bits 0-5 (0~17)
    this.lineTypeSelect = this.selectEl([
      ['0', i18nText('dialog.pictureProps.selectEl.label.x48f5ab')], ['1', i18nText('dialog.pictureProps.selectEl.label.x4a9e5f')], ['2', i18nText('dialog.pictureProps.selectEl.label.x83e6b8')], ['3', i18nText('dialog.pictureProps.selectEl.label.x982113')],
      ['4', i18nText('dialog.pictureProps.selectEl.label.xcff873')], ['5', i18nText('dialog.pictureProps.buildLinePanel.label')], ['6', i18nText('dialog.pictureProps.buildLinePanel.label.x951654')], ['7', i18nText('dialog.pictureProps.buildLinePanel.label.xf82fe5')],
      ['8', i18nText('dialog.pictureProps.buildLinePanel.label.x7708ea')], ['9', i18nText('dialog.pictureProps.buildLinePanel.label.xcaa098')], ['10', i18nText('dialog.pictureProps.buildLinePanel.label.xfb6f60')], ['11', i18nText('dialog.pictureProps.buildLinePanel.label.xa3d9ea')],
    ]);
    row1.appendChild(this.lineTypeSelect);
    lineFs.appendChild(row1);

    const row2 = this.row();
    row2.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x63c00f')));
    // HWP 끝 모양: attr bits 6-9
    this.lineEndSelect = this.selectEl([
      ['0', i18nText('dialog.pictureProps.selectEl.label.x711fec')], ['1', i18nText('dialog.pictureProps.selectEl.label.x823d91')],
    ]);
    row2.appendChild(this.lineEndSelect);
    row2.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xb55042')));
    this.lineWidthInput = this.numberInput(0, undefined, 0.01);
    this.lineWidthInput.value = '0.12';
    row2.appendChild(this.lineWidthInput);
    row2.appendChild(this.unit('mm'));
    lineFs.appendChild(row2);

    if (this.objectType === 'ole') return panel;

    // ── 화살표 ──
    const arrowFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.xef18fc'));
    panel.appendChild(arrowFs);

    const aRow1 = this.row();
    aRow1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xf0248e')));
    // HWP 화살표 모양: attr bits 10-15 / 16-21
    this.arrowStartSelect = this.selectEl([
      ['0', i18nText('dialog.pictureProps.selectEl.label.x696251')], ['1', i18nText('dialog.pictureProps.selectEl.label.xef18fc')], ['2', i18nText('dialog.pictureProps.selectEl.label.x97e977')],
      ['3', i18nText('dialog.pictureProps.selectEl.label.x401b77')], ['4', i18nText('dialog.pictureProps.selectEl.label.xe916ca')], ['5', i18nText('dialog.pictureProps.buildLinePanel.label.x9bf2e8')], ['6', i18nText('dialog.pictureProps.buildLinePanel.label.x397378')],
    ]);
    aRow1.appendChild(this.arrowStartSelect);
    aRow1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x2fe41a')));
    this.arrowEndSelect = this.selectEl([
      ['0', i18nText('dialog.pictureProps.selectEl.label.x696251')], ['1', i18nText('dialog.pictureProps.selectEl.label.xef18fc')], ['2', i18nText('dialog.pictureProps.selectEl.label.x97e977')],
      ['3', i18nText('dialog.pictureProps.selectEl.label.x401b77')], ['4', i18nText('dialog.pictureProps.selectEl.label.xe916ca')], ['5', i18nText('dialog.pictureProps.buildLinePanel.label.x9bf2e8')], ['6', i18nText('dialog.pictureProps.buildLinePanel.label.x397378')],
    ]);
    aRow1.appendChild(this.arrowEndSelect);
    arrowFs.appendChild(aRow1);

    const aRow2 = this.row();
    aRow2.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xf8ba95')));
    // HWP 화살표 크기: attr bits 22-25 / 26-29 (0~8)
    this.arrowStartSizeSelect = this.selectEl([
      ['0', i18nText('dialog.pictureProps.selectEl.label.x74d594')], ['1', i18nText('dialog.pictureProps.selectEl.label.x04b8c5')], ['2', i18nText('dialog.pictureProps.selectEl.label.xfe0cfd')],
      ['3', i18nText('dialog.pictureProps.selectEl.label.x2c2865')], ['4', i18nText('dialog.pictureProps.buildLinePanel.label.x628309')], ['5', i18nText('dialog.pictureProps.buildLinePanel.label.x28dbf2')],
      ['6', i18nText('dialog.pictureProps.buildLinePanel.label.xec1b3d')], ['7', i18nText('dialog.pictureProps.buildLinePanel.label.xbceff0')], ['8', i18nText('dialog.pictureProps.buildLinePanel.label.x7e01b7')],
    ]);
    aRow2.appendChild(this.arrowStartSizeSelect);
    aRow2.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xaab0ab')));
    this.arrowEndSizeSelect = this.selectEl([
      ['0', i18nText('dialog.pictureProps.selectEl.label.x74d594')], ['1', i18nText('dialog.pictureProps.selectEl.label.x04b8c5')], ['2', i18nText('dialog.pictureProps.selectEl.label.xfe0cfd')],
      ['3', i18nText('dialog.pictureProps.selectEl.label.x2c2865')], ['4', i18nText('dialog.pictureProps.buildLinePanel.label.x628309')], ['5', i18nText('dialog.pictureProps.buildLinePanel.label.x28dbf2')],
      ['6', i18nText('dialog.pictureProps.buildLinePanel.label.xec1b3d')], ['7', i18nText('dialog.pictureProps.buildLinePanel.label.xbceff0')], ['8', i18nText('dialog.pictureProps.buildLinePanel.label.x7e01b7')],
    ]);
    aRow2.appendChild(this.arrowEndSizeSelect);
    arrowFs.appendChild(aRow2);

    // ── 사각형 모서리 곡률 ──
    const cornerFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.xa5cdc7'));
    panel.appendChild(cornerFs);

    const cRow = this.row();
    this.cornerBtns = [];
    const cornerIcons = ['▢', '▢̤', '⬭'];
    const cornerTitles = [i18nText('dialog.pictureProps.buildLinePanel.label.xc8af2e'), i18nText('dialog.pictureProps.buildLinePanel.label.x39e89e'), i18nText('dialog.pictureProps.buildLinePanel.label.x03d971')];
    cornerTitles.forEach((title, i) => {
      const btn = document.createElement('button');
      btn.className = 'pp-wrap-btn pp-corner-btn';
      btn.textContent = cornerIcons[i];
      btn.title = title;
      btn.addEventListener('click', () => {
        this.cornerBtns.forEach((b, j) => b.classList.toggle('active', j === i));
        if (this.cornerCustomRadio) this.cornerCustomRadio.checked = false;
      });
      cRow.appendChild(btn);
      this.cornerBtns.push(btn);
    });
    // 곡률 지정 라디오
    const crLabel = document.createElement('label');
    crLabel.className = 'dialog-checkbox';
    this.cornerCustomRadio = document.createElement('input');
    this.cornerCustomRadio.type = 'radio';
    this.cornerCustomRadio.name = 'corner-mode';
    crLabel.appendChild(this.cornerCustomRadio);
    crLabel.appendChild(document.createTextNode(i18nText('dialog.pictureProps.buildLinePanel.text')));
    cRow.appendChild(crLabel);
    this.cornerCustomInput = this.numberInput(0, 100, 1);
    this.cornerCustomInput.value = '0';
    this.cornerCustomInput.disabled = true;
    cRow.appendChild(this.cornerCustomInput);
    cRow.appendChild(this.unit('%'));
    this.cornerCustomRadio.addEventListener('change', () => {
      this.cornerBtns.forEach(b => b.classList.remove('active'));
      this.cornerCustomInput.disabled = !this.cornerCustomRadio.checked;
    });
    cornerFs.appendChild(cRow);

    // ── 호 테두리 ──
    const arcFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.xa287ab'));
    panel.appendChild(arcFs);

    const arcRow = this.row();
    this.arcBtns = [];
    const arcTitles = [i18nText('dialog.pictureProps.buildLinePanel.label.x1db810'), i18nText('dialog.pictureProps.buildLinePanel.label.x16c54a'), i18nText('dialog.pictureProps.buildLinePanel.label.xae28b4')];
    const arcIcons = ['⌒', '◔', '⌢'];
    arcTitles.forEach((title, i) => {
      const btn = document.createElement('button');
      btn.className = 'pp-wrap-btn';
      btn.textContent = arcIcons[i];
      btn.title = title;
      btn.disabled = true;
      btn.addEventListener('click', () => {
        this.arcBtns.forEach((b, j) => b.classList.toggle('active', j === i));
      });
      arcRow.appendChild(btn);
      this.arcBtns.push(btn);
    });
    arcFs.appendChild(arcRow);

    // ── 투명도 설정 + 기타 ──
    const transRow = this.row();
    transRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xb6f582')));
    this.lineTransInput = this.numberInput(0, 100, 1);
    this.lineTransInput.value = '0';
    this.lineTransInput.disabled = true;
    transRow.appendChild(this.lineTransInput);
    transRow.appendChild(this.unit('%'));

    const liLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.x0ecf2f'));
    this.lineInnerCheck = liLabel.querySelector('input') as HTMLInputElement;
    this.lineInnerCheck.disabled = true;
    transRow.appendChild(liLabel);
    panel.appendChild(transRow);

    return panel;
  }

  // ════════════════════════════════════════════════════════
  //  채우기 탭
  // ════════════════════════════════════════════════════════

  private buildFillPanel(): HTMLDivElement {
    const panel = document.createElement('div');
    panel.className = 'dialog-tab-panel';

    // ── 채우기 ──
    const fillFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x2ce970'));
    panel.appendChild(fillFs);

    const radioName = 'pp-fill-type';

    // 색 채우기 없음
    const noneRow = this.row();
    const noneLabel = document.createElement('label');
    noneLabel.className = 'dialog-checkbox';
    this.fillNoneRadio = document.createElement('input');
    this.fillNoneRadio.type = 'radio';
    this.fillNoneRadio.name = radioName;
    this.fillNoneRadio.checked = true;
    noneLabel.appendChild(this.fillNoneRadio);
    noneLabel.appendChild(document.createTextNode(i18nText('dialog.pictureProps.buildFillPanel.text')));
    noneRow.appendChild(noneLabel);
    fillFs.appendChild(noneRow);

    // ◉ 색(O)
    const solidLabel = document.createElement('label');
    solidLabel.className = 'dialog-checkbox';
    this.fillSolidRadio = document.createElement('input');
    this.fillSolidRadio.type = 'radio';
    this.fillSolidRadio.name = radioName;
    solidLabel.appendChild(this.fillSolidRadio);
    solidLabel.appendChild(document.createTextNode(i18nText('dialog.pictureProps.buildFillPanel.text.x42d477')));

    const solidHdr = this.row();
    solidHdr.appendChild(solidLabel);
    fillFs.appendChild(solidHdr);

    this.solidArea = document.createElement('div');
    this.solidArea.className = 'pp-fill-sub';
    const sRow = this.row();
    sRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x707821')));
    this.solidFaceColor = this.colorInput('#ffffff');
    sRow.appendChild(this.solidFaceColor);
    sRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x8e4aef')));
    this.solidPatColor = this.colorInput('#000000');
    sRow.appendChild(this.solidPatColor);
    sRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xb8c7cc')));
    this.solidPatternSelect = this.selectEl([
      ['none', i18nText('dialog.pictureProps.selectEl.label.x696251')], ['hline', i18nText('dialog.pictureProps.selectEl.label.x0079b9')], ['vline', i18nText('dialog.pictureProps.selectEl.label.x83e6e5')],
      ['dline1', i18nText('dialog.pictureProps.selectEl.label.x6b9a12')], ['dline2', i18nText('dialog.pictureProps.buildFillPanel.label')], ['cross', i18nText('dialog.pictureProps.buildFillPanel.label.x2dbb01')],
    ]);
    sRow.appendChild(this.solidPatternSelect);
    this.solidArea.appendChild(sRow);
    fillFs.appendChild(this.solidArea);

    // ○ 그러데이션(B)
    const gradLabel = document.createElement('label');
    gradLabel.className = 'dialog-checkbox';
    this.fillGradientRadio = document.createElement('input');
    this.fillGradientRadio.type = 'radio';
    this.fillGradientRadio.name = radioName;
    gradLabel.appendChild(this.fillGradientRadio);
    gradLabel.appendChild(document.createTextNode(i18nText('dialog.pictureProps.buildFillPanel.text.xf34cee')));

    const gradHdr = this.row();
    gradHdr.appendChild(gradLabel);
    fillFs.appendChild(gradHdr);

    this.gradientArea = document.createElement('div');
    this.gradientArea.className = 'pp-fill-sub';

    const gRow1 = this.row();
    gRow1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xf61aa4')));
    this.gradStartColor = this.colorInput('#ffffff');
    gRow1.appendChild(this.gradStartColor);
    gRow1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xd7d028')));
    this.gradEndColor = this.colorInput('#000000');
    gRow1.appendChild(this.gradEndColor);
    this.gradientArea.appendChild(gRow1);

    const gRow2 = this.row();
    gRow2.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x335bfa')));
    this.gradTypeSelect = this.selectEl([
      ['linear', i18nText('dialog.pictureProps.selectEl.label.x0e094c')], ['horizontal', i18nText('dialog.pictureProps.selectEl.label.xdd02d7')], ['rdiag', i18nText('dialog.pictureProps.selectEl.label.xbba5a5')],
      ['ldiag', i18nText('dialog.pictureProps.buildFillPanel.label.xd39edd')], ['center', i18nText('dialog.pictureProps.buildFillPanel.label.x35a7db')], ['classic', i18nText('dialog.pictureProps.buildFillPanel.label.x6cae66')],
      ['narcissus', i18nText('dialog.pictureProps.buildFillPanel.label.xc60936')],
    ]);
    gRow2.appendChild(this.gradTypeSelect);
    // 6방향 아이콘
    const dirGrid = document.createElement('div');
    dirGrid.className = 'pp-gradient-dir';
    this.gradDirBtns = [];
    const dirs = ['↗', '→', '↘', '↙', '←', '↖'];
    dirs.forEach((icon, i) => {
      const btn = document.createElement('button');
      btn.className = 'pp-wrap-btn pp-grad-dir-btn';
      btn.textContent = icon;
      btn.addEventListener('click', () => {
        this.gradDirBtns.forEach((b, j) => b.classList.toggle('active', j === i));
      });
      dirGrid.appendChild(btn);
      this.gradDirBtns.push(btn);
    });
    gRow2.appendChild(dirGrid);
    this.gradientArea.appendChild(gRow2);

    const gRow3 = this.row();
    gRow3.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x46b165')));
    this.gradCenterXInput = this.numberInput();
    this.gradCenterXInput.value = '0';
    gRow3.appendChild(this.gradCenterXInput);
    gRow3.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x458ecc')));
    this.gradCenterYInput = this.numberInput();
    this.gradCenterYInput.value = '0';
    gRow3.appendChild(this.gradCenterYInput);
    this.gradientArea.appendChild(gRow3);

    const gRow4 = this.row();
    gRow4.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x39660f')));
    this.gradTiltInput = this.numberInput();
    this.gradTiltInput.value = '0';
    gRow4.appendChild(this.gradTiltInput);
    gRow4.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x6c6f30')));
    this.gradBlurInput = this.numberInput(0, 100);
    this.gradBlurInput.value = '0';
    gRow4.appendChild(this.gradBlurInput);
    gRow4.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xe61763')));
    this.gradReverseCenterInput = this.numberInput();
    this.gradReverseCenterInput.value = '0';
    gRow4.appendChild(this.gradReverseCenterInput);
    this.gradientArea.appendChild(gRow4);

    fillFs.appendChild(this.gradientArea);

    // ☐ 그림(B)
    const imgHdr = this.row();
    const imgLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.x1fc0dd'));
    this.fillImageCheck = imgLabel.querySelector('input') as HTMLInputElement;
    imgHdr.appendChild(imgLabel);
    fillFs.appendChild(imgHdr);

    this.imageArea = document.createElement('div');
    this.imageArea.className = 'pp-fill-sub';

    const iRow1 = this.row();
    iRow1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x897435')));
    this.imageFileInput = document.createElement('input');
    this.imageFileInput.type = 'text';
    this.imageFileInput.className = 'dialog-input';
    this.imageFileInput.style.flex = '1';
    this.imageFileInput.disabled = true;
    iRow1.appendChild(this.imageFileInput);
    const browseBtn = document.createElement('button');
    browseBtn.className = 'dialog-btn';
    browseBtn.textContent = '...';
    browseBtn.disabled = true;
    iRow1.appendChild(browseBtn);
    const embedLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.x6921ac'));
    this.imageEmbedCheck = embedLabel.querySelector('input') as HTMLInputElement;
    this.imageEmbedCheck.disabled = true;
    iRow1.appendChild(embedLabel);
    this.imageArea.appendChild(iRow1);

    const iRow2 = this.row();
    iRow2.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x686996')));
    this.imageFillTypeSelect = this.selectEl([
      ['tile', i18nText('dialog.pictureProps.selectEl.label.xbee543')], ['stretch', i18nText('dialog.pictureProps.selectEl.label.x63b824')], ['center', i18nText('dialog.pictureProps.selectEl.label.x19a537')],
    ]);
    this.imageFillTypeSelect.disabled = true;
    iRow2.appendChild(this.imageFillTypeSelect);
    iRow2.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xe66ce3')));
    this.imageBrightnessInput = this.numberInput(-100, 100);
    this.imageBrightnessInput.value = '0';
    this.imageBrightnessInput.disabled = true;
    iRow2.appendChild(this.imageBrightnessInput);
    iRow2.appendChild(this.unit('%'));
    this.imageArea.appendChild(iRow2);

    const iRow3 = this.row();
    iRow3.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x7f5940')));
    this.imageEffectSelect = this.selectEl([
      ['none', i18nText('dialog.pictureProps.selectEl.label.x393c8f')], ['gray', i18nText('dialog.pictureProps.selectEl.label.xb248c9')], ['bw', i18nText('dialog.pictureProps.selectEl.label.xea58ad')],
    ]);
    this.imageEffectSelect.disabled = true;
    iRow3.appendChild(this.imageEffectSelect);
    iRow3.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x96ee4b')));
    this.imageContrastInput = this.numberInput(-100, 100);
    this.imageContrastInput.value = '0';
    this.imageContrastInput.disabled = true;
    iRow3.appendChild(this.imageContrastInput);
    iRow3.appendChild(this.unit('%'));
    this.imageArea.appendChild(iRow3);

    const iRow4 = this.row();
    const wmLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.x7a8784'));
    this.imageWatermarkCheck = wmLabel.querySelector('input') as HTMLInputElement;
    this.imageWatermarkCheck.disabled = true;
    iRow4.appendChild(wmLabel);
    this.imageArea.appendChild(iRow4);

    fillFs.appendChild(this.imageArea);

    // ── 투명도 설정 ──
    const transFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x7da23a'));
    panel.appendChild(transFs);
    const transRow = this.row();
    transRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xb6f582')));
    this.fillTransInput = this.numberInput(0, 100, 1);
    this.fillTransInput.value = '0';
    this.fillTransInput.disabled = true;
    transRow.appendChild(this.fillTransInput);
    transRow.appendChild(this.unit('%'));
    transFs.appendChild(transRow);

    // 라디오 전환 이벤트
    const updateFillVisibility = () => {
      const isSolid = this.fillSolidRadio.checked;
      const isGrad = this.fillGradientRadio.checked;
      this.solidArea.style.opacity = isSolid ? '1' : '0.4';
      this.gradientArea.style.opacity = isGrad ? '1' : '0.4';
      this.setAreaDisabled(this.solidArea, !isSolid);
      this.setAreaDisabled(this.gradientArea, !isGrad);
      // 투명도: 채우기 없음이면 비활성, 색/그러데이션이면 활성
      this.fillTransInput.disabled = !(isSolid || isGrad);
    };
    this.fillNoneRadio.addEventListener('change', updateFillVisibility);
    this.fillSolidRadio.addEventListener('change', updateFillVisibility);
    this.fillGradientRadio.addEventListener('change', updateFillVisibility);
    // 초기 상태
    setTimeout(updateFillVisibility, 0);

    return panel;
  }

  // ════════════════════════════════════════════════════════
  //  글상자 탭
  // ════════════════════════════════════════════════════════

  private buildTextboxPanel(): HTMLDivElement {
    const panel = document.createElement('div');
    panel.className = 'dialog-tab-panel';

    // ── 글상자 여백 ──
    const marginFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x5cc50d'));
    panel.appendChild(marginFs);

    const lRow = this.row();
    lRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x9b6417')));
    this.tbMarginLeftInput = this.numberInput(0);
    lRow.appendChild(this.tbMarginLeftInput);
    lRow.appendChild(this.unit('mm'));
    lRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x56ba66')));
    this.tbMarginTopInput = this.numberInput(0);
    lRow.appendChild(this.tbMarginTopInput);
    lRow.appendChild(this.unit('mm'));
    // 모두(A) 동기 스피너
    lRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x13a264')));
    const tbSyncAll = this.numberInput(0);
    tbSyncAll.className = 'dialog-input pp-sync-spinner';
    tbSyncAll.addEventListener('input', () => {
      const v = tbSyncAll.value;
      this.tbMarginLeftInput.value = v;
      this.tbMarginRightInput.value = v;
      this.tbMarginTopInput.value = v;
      this.tbMarginBottomInput.value = v;
    });
    lRow.appendChild(tbSyncAll);
    marginFs.appendChild(lRow);

    const rRow = this.row();
    rRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xeac67d')));
    this.tbMarginRightInput = this.numberInput(0);
    rRow.appendChild(this.tbMarginRightInput);
    rRow.appendChild(this.unit('mm'));
    rRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x22b9f2')));
    this.tbMarginBottomInput = this.numberInput(0);
    rRow.appendChild(this.tbMarginBottomInput);
    rRow.appendChild(this.unit('mm'));
    marginFs.appendChild(rRow);

    // ── 속성 ──
    const attrFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.xa49da9'));
    panel.appendChild(attrFs);

    // 세로 정렬 (아이콘 버튼 3개)
    const vaRow = this.row();
    vaRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x329463')));
    this.tbVertAlignBtns = [];
    const vaIcons = ['⬆', '⬌', '⬇'];
    const vaTitles = [i18nText('dialog.pictureProps.buildTextboxPanel.label'), i18nText('dialog.pictureProps.buildTextboxPanel.label.x55b22e'), i18nText('dialog.pictureProps.buildTextboxPanel.label.x313c9d')];
    const vaValues = ['Top', 'Center', 'Bottom'];
    vaTitles.forEach((title, i) => {
      const btn = document.createElement('button');
      btn.className = 'pp-wrap-btn pp-valign-btn';
      btn.textContent = vaIcons[i];
      btn.title = title;
      btn.dataset.value = vaValues[i];
      btn.addEventListener('click', () => {
        this.tbVertAlignBtns.forEach((b, j) => b.classList.toggle('active', j === i));
      });
      vaRow.appendChild(btn);
      this.tbVertAlignBtns.push(btn);
    });

    // 세로쓰기
    const vwLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.x2bb386'));
    this.tbVertWriteCheck = vwLabel.querySelector('input') as HTMLInputElement;
    this.tbVertWriteCheck.disabled = true;
    vaRow.appendChild(vwLabel);
    attrFs.appendChild(vaRow);

    // 영문 눕힘/세움
    const engRow = this.row();
    engRow.appendChild(this.label(''));
    this.tbEngLay = document.createElement('button');
    this.tbEngLay.className = 'pp-wrap-btn pp-eng-btn';
    this.tbEngLay.textContent = i18nText('dialog.pictureProps.tbEngLay.text');
    this.tbEngLay.title = i18nText('dialog.pictureProps.tbEngLay.tooltip');
    this.tbEngLay.disabled = true;
    engRow.appendChild(this.tbEngLay);
    this.tbEngStand = document.createElement('button');
    this.tbEngStand.className = 'pp-wrap-btn pp-eng-btn';
    this.tbEngStand.textContent = i18nText('dialog.pictureProps.tbEngStand.text');
    this.tbEngStand.title = i18nText('dialog.pictureProps.tbEngStand.tooltip');
    this.tbEngStand.disabled = true;
    engRow.appendChild(this.tbEngStand);
    attrFs.appendChild(engRow);

    // 한 줄로 입력
    const slRow = this.row();
    const slLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.x8a626d'));
    this.tbSingleLineCheck = slLabel.querySelector('input') as HTMLInputElement;
    this.tbSingleLineCheck.disabled = true;
    slRow.appendChild(slLabel);
    attrFs.appendChild(slRow);

    // ── 필드 ──
    const fieldFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.xa2947d'));
    panel.appendChild(fieldFs);

    const fnRow = this.row();
    fnRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x6b595c')));
    this.tbFieldNameInput = document.createElement('input');
    this.tbFieldNameInput.type = 'text';
    this.tbFieldNameInput.className = 'dialog-input';
    this.tbFieldNameInput.style.flex = '1';
    this.tbFieldNameInput.disabled = true;
    fnRow.appendChild(this.tbFieldNameInput);
    fieldFs.appendChild(fnRow);

    const fmRow = this.row();
    const fmLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.x9d0715'));
    this.tbFormModeCheck = fmLabel.querySelector('input') as HTMLInputElement;
    this.tbFormModeCheck.disabled = true;
    fmRow.appendChild(fmLabel);
    fieldFs.appendChild(fmRow);

    return panel;
  }

  // ════════════════════════════════════════════════════════
  //  그림자 탭
  // ════════════════════════════════════════════════════════

  private buildShadowPanel(): HTMLDivElement {
    const panel = document.createElement('div');
    panel.className = 'dialog-tab-panel';

    // ── 종류 ──
    const typeFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x2ec5ae'));
    panel.appendChild(typeFs);

    const grid = document.createElement('div');
    grid.className = 'pp-shadow-grid';
    this.shadowTypeBtns = [];
    // 10개 그림자 유형 (2×5): 없음 + 9가지 방향/스타일
    const shadowLabels = [
      i18nText('dialog.pictureProps.buildShadowPanel.label'), i18nText('dialog.pictureProps.buildShadowPanel.label.x04627f'), i18nText('dialog.pictureProps.buildShadowPanel.label.x2c954b'), i18nText('dialog.pictureProps.buildShadowPanel.label.x4fa1c1'), i18nText('dialog.pictureProps.buildShadowPanel.label.x19b0fb'),
      i18nText('dialog.pictureProps.buildShadowPanel.label.x8d60c4'), i18nText('dialog.pictureProps.buildShadowPanel.label.xe7a0c1'), i18nText('dialog.pictureProps.buildShadowPanel.label.x313c9d'), i18nText('dialog.pictureProps.buildShadowPanel.label.x9c3317'), i18nText('dialog.pictureProps.buildShadowPanel.label.xac51a1'),
    ];
    const shadowIcons = [
      '□', '◰', '◱', '◲', '◳',
      '◰', '◱', '◲', '◳', '▣',
    ];
    shadowLabels.forEach((lbl, i) => {
      const btn = document.createElement('button');
      btn.className = 'pp-wrap-btn pp-shadow-type-btn';
      btn.textContent = shadowIcons[i];
      btn.title = lbl;
      btn.addEventListener('click', () => {
        this.shadowTypeBtns.forEach((b, j) => b.classList.toggle('active', j === i));
        const enabled = i > 0;
        this.shadowColorInput.disabled = !enabled;
        this.shadowHInput.disabled = !enabled;
        this.shadowVInput.disabled = !enabled;
        this.shadowDirBtns.forEach(b => b.disabled = !enabled);
        // 타입 선택 시 기본 오프셋 자동 설정
        if (enabled) {
          // 방향별 기본 오프셋 (mm)
          const offsets: [number,number][] = [
            [0,0],       // 0: 없음
            [-1.2,-1.2], // 1: 왼쪽 위
            [0,-1.2],    // 2: 위
            [1.2,-1.2],  // 3: 오른쪽 위
            [1.2,0],     // 4: 오른쪽
            [-1.2,0],    // 5: 왼쪽
            [-1.2,1.2],  // 6: 왼쪽 아래
            [0,1.2],     // 7: 아래
            [1.2,1.2],   // 8: 오른쪽 아래
            [1.2,1.2],   // 9: 양쪽
          ];
          const [dx, dy] = offsets[i] ?? [1.2, 1.2];
          this.shadowHInput.value = dx.toFixed(1);
          this.shadowVInput.value = dy.toFixed(1);
        }
      });
      grid.appendChild(btn);
      this.shadowTypeBtns.push(btn);
    });
    typeFs.appendChild(grid);

    // ── 그림자 ──
    const shadowFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x020ab1'));
    panel.appendChild(shadowFs);

    const cRow = this.row();
    cRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x000f48')));
    this.shadowColorInput = this.colorInput('#b2b2b2');
    this.shadowColorInput.disabled = true; // 초기 비활성 (타입 선택 시 활성)
    cRow.appendChild(this.shadowColorInput);
    shadowFs.appendChild(cRow);

    const hRow = this.row();
    hRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x231da4')));
    this.shadowHInput = this.numberInput();
    this.shadowHInput.value = '0.0';
    this.shadowHInput.disabled = true;
    hRow.appendChild(this.shadowHInput);
    hRow.appendChild(this.unit('mm'));

    // 8방향 버튼 (3×3 - 중앙 제외)
    const dirGrid = document.createElement('div');
    dirGrid.className = 'pp-direction-grid';
    this.shadowDirBtns = [];
    const dirIcons = ['↖', '↑', '↗', '←', '', '→', '↙', '↓', '↘'];
    dirIcons.forEach((icon, i) => {
      if (i === 4) {
        // 중앙 빈칸
        const spacer = document.createElement('div');
        spacer.className = 'pp-dir-spacer';
        spacer.textContent = '✕';
        dirGrid.appendChild(spacer);
        return;
      }
      const btn = document.createElement('button');
      btn.className = 'pp-wrap-btn pp-dir-btn';
      btn.textContent = icon;
      btn.disabled = true; // 초기 비활성
      btn.addEventListener('click', () => {
        this.shadowDirBtns.forEach(b => b.classList.remove('active'));
        btn.classList.add('active');
        // 방향에 따라 offset 자동 설정
        const offsets: [number,number][] = [[-1,-1],[0,-1],[1,-1],[-1,0],[0,0],[1,0],[-1,1],[0,1],[1,1]];
        const dirIdx = [0,1,2,3,/*4skip*/5,6,7,8][this.shadowDirBtns.indexOf(btn)] ?? 8;
        const [dx, dy] = offsets[dirIdx] ?? [1, 1];
        this.shadowHInput.value = (dx * 1.2).toFixed(1);
        this.shadowVInput.value = (dy * 1.2).toFixed(1);
      });
      dirGrid.appendChild(btn);
      this.shadowDirBtns.push(btn);
    });
    hRow.appendChild(dirGrid);
    shadowFs.appendChild(hRow);

    const vRow = this.row();
    vRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x226f81')));
    this.shadowVInput = this.numberInput();
    this.shadowVInput.value = '0.0';
    this.shadowVInput.disabled = true;
    vRow.appendChild(this.shadowVInput);
    vRow.appendChild(this.unit('mm'));
    shadowFs.appendChild(vRow);

    // ── 투명도 설정 ──
    const transFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x7da23a'));
    panel.appendChild(transFs);
    const transRow = this.row();
    transRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xb6f582')));
    this.shadowTransInput = this.numberInput(0, 100, 1);
    this.shadowTransInput.value = '0';
    this.shadowTransInput.disabled = true;
    transRow.appendChild(this.shadowTransInput);
    transRow.appendChild(this.unit('%'));
    transFs.appendChild(transRow);

    return panel;
  }

  // ════════════════════════════════════════════════════════
  //  그림 탭
  // ════════════════════════════════════════════════════════

  private buildPicturePanel(): HTMLDivElement {
    const panel = document.createElement('div');
    panel.className = 'dialog-tab-panel';

    // ── 파일 이름 ──
    const fileFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x7557b5'));
    panel.appendChild(fileFs);
    const fileRow = this.row();
    // [Task #741 후속] 외부 file path 그림 영역 dialog 표시 영역. populateFromProps 영역
    // 영역 props.externalPath 영역 보유 시 file path + embed=false 영역 갱신.
    this.picFileNameInput = document.createElement('input');
    this.picFileNameInput.type = 'text';
    this.picFileNameInput.className = 'dialog-input';
    this.picFileNameInput.style.width = '280px';
    this.picFileNameInput.readOnly = true;
    this.picFileNameInput.value = i18nText('dialog.pictureProps.picFileNameInput.value');
    fileRow.appendChild(this.picFileNameInput);
    const embedLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.x7bd407'));
    this.picEmbedCheck = embedLabel.querySelector('input') as HTMLInputElement;
    this.picEmbedCheck.checked = true;
    this.picEmbedCheck.disabled = true;
    fileRow.appendChild(embedLabel);
    fileFs.appendChild(fileRow);

    // ── 확대/축소 비율 ──
    const scaleFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x44ecdb'));
    panel.appendChild(scaleFs);

    const sxRow = this.row();
    sxRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x1b155a')));
    this.picScaleXInput = this.numberInput(1, 1000, 0.01);
    this.picScaleXInput.style.width = '70px';
    sxRow.appendChild(this.picScaleXInput);
    sxRow.appendChild(this.unit('%'));
    // 아이콘 버튼들
    const scalePresets = [
      { label: '🔍', title: i18nText('dialog.pictureProps.buildPicturePanel.tooltip'), pct: 100 },
      { label: '½', title: i18nText('dialog.pictureProps.buildPicturePanel.tooltip.xe5286f'), pct: 50 },
      { label: '⅔', title: i18nText('dialog.pictureProps.buildPicturePanel.tooltip.x46454f'), pct: 67 },
      { label: '³⁄₂', title: i18nText('dialog.pictureProps.buildPicturePanel.tooltip.x583730'), pct: 150 },
      { label: '×2', title: i18nText('dialog.pictureProps.buildPicturePanel.tooltip.xc23701'), pct: 200 },
    ];
    for (const p of scalePresets) {
      const btn = document.createElement('button');
      btn.className = 'pp-wrap-btn';
      btn.textContent = p.label;
      btn.title = p.title;
      btn.addEventListener('click', () => {
        this.picScaleXInput.value = String(p.pct);
        if (this.picKeepRatioCheck.checked) {
          this.picScaleYInput.value = String(p.pct);
        }
      });
      this.sizeLockControls.push(btn);
      sxRow.appendChild(btn);
    }
    scaleFs.appendChild(sxRow);

    const syRow = this.row();
    syRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xe59031')));
    this.picScaleYInput = this.numberInput(1, 1000, 0.01);
    this.picScaleYInput.style.width = '70px';
    this.sizeLockControls.push(this.picScaleXInput, this.picScaleYInput);
    syRow.appendChild(this.picScaleYInput);
    syRow.appendChild(this.unit('%'));
    scaleFs.appendChild(syRow);

    const ratioRow = this.row();
    const ratioLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.x4201be'));
    this.picKeepRatioCheck = ratioLabel.querySelector('input') as HTMLInputElement;
    this.sizeLockControls.push(this.picKeepRatioCheck);
    ratioRow.appendChild(ratioLabel);
    const resetBtn = document.createElement('button');
    resetBtn.className = 'dialog-btn';
    resetBtn.textContent = i18nText('dialog.pictureProps.resetBtn.text');
    resetBtn.style.marginLeft = '12px';
    resetBtn.addEventListener('click', () => {
      this.picScaleXInput.value = '100';
      this.picScaleYInput.value = '100';
      this.picCropLeftInput.value = '0.00';
      this.picCropTopInput.value = '0.00';
      this.picCropRightInput.value = '0.00';
      this.picCropBottomInput.value = '0.00';
      // 효과 초기화
      if (this.picEffectRadios[0]) this.picEffectRadios[0].checked = true;
      this.picBrightnessInput.value = '0';
      this.picContrastInput.value = '0';
      this.picTransparencyInput.value = '0';
    });
    this.sizeLockControls.push(resetBtn);
    ratioRow.appendChild(resetBtn);
    scaleFs.appendChild(ratioRow);

    // 비율 유지 이벤트
    this.picScaleXInput.addEventListener('input', () => {
      if (this.picKeepRatioCheck.checked) {
        this.picScaleYInput.value = this.picScaleXInput.value;
      }
    });
    this.picScaleYInput.addEventListener('input', () => {
      if (this.picKeepRatioCheck.checked) {
        this.picScaleXInput.value = this.picScaleYInput.value;
      }
    });

    // ── 그림 자르기 ──
    const cropFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x708ab5'));
    panel.appendChild(cropFs);
    const cropRow1 = this.row();
    cropRow1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x8d60c4')));
    this.picCropLeftInput = this.numberInput(0);
    this.picCropLeftInput.value = '0.00';
    cropRow1.appendChild(this.picCropLeftInput);
    cropRow1.appendChild(this.unit('mm'));
    cropRow1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xa0991a')));
    this.picCropTopInput = this.numberInput(0);
    this.picCropTopInput.value = '0.00';
    cropRow1.appendChild(this.picCropTopInput);
    cropRow1.appendChild(this.unit('mm'));
    // 모두 스피너
    cropRow1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xf7473b')));
    const cropSync = this.numberInput(0);
    cropSync.className = 'dialog-input pp-sync-spinner';
    cropSync.addEventListener('input', () => {
      const v = cropSync.value;
      this.picCropLeftInput.value = v;
      this.picCropTopInput.value = v;
      this.picCropRightInput.value = v;
      this.picCropBottomInput.value = v;
    });
    cropRow1.appendChild(cropSync);
    cropFs.appendChild(cropRow1);

    const cropRow2 = this.row();
    cropRow2.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x19b0fb')));
    this.picCropRightInput = this.numberInput(0);
    this.picCropRightInput.value = '0.00';
    cropRow2.appendChild(this.picCropRightInput);
    cropRow2.appendChild(this.unit('mm'));
    cropRow2.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x5f4a61')));
    this.picCropBottomInput = this.numberInput(0);
    this.picCropBottomInput.value = '0.00';
    cropRow2.appendChild(this.picCropBottomInput);
    cropRow2.appendChild(this.unit('mm'));
    cropFs.appendChild(cropRow2);

    // ── 그림 여백 ──
    const padFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x62cf3e'));
    panel.appendChild(padFs);
    const padRow1 = this.row();
    padRow1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x8d60c4')));
    this.picPadLeftInput = this.numberInput(0);
    this.picPadLeftInput.value = '0.00';
    padRow1.appendChild(this.picPadLeftInput);
    padRow1.appendChild(this.unit('mm'));
    padRow1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xa0991a')));
    this.picPadTopInput = this.numberInput(0);
    this.picPadTopInput.value = '0.00';
    padRow1.appendChild(this.picPadTopInput);
    padRow1.appendChild(this.unit('mm'));
    padRow1.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xf7473b')));
    const padSync = this.numberInput(0);
    padSync.className = 'dialog-input pp-sync-spinner';
    padSync.addEventListener('input', () => {
      const v = padSync.value;
      this.picPadLeftInput.value = v;
      this.picPadTopInput.value = v;
      this.picPadRightInput.value = v;
      this.picPadBottomInput.value = v;
    });
    padRow1.appendChild(padSync);
    padFs.appendChild(padRow1);

    const padRow2 = this.row();
    padRow2.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x19b0fb')));
    this.picPadRightInput = this.numberInput(0);
    this.picPadRightInput.value = '0.00';
    padRow2.appendChild(this.picPadRightInput);
    padRow2.appendChild(this.unit('mm'));
    padRow2.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x5f4a61')));
    this.picPadBottomInput = this.numberInput(0);
    this.picPadBottomInput.value = '0.00';
    padRow2.appendChild(this.picPadBottomInput);
    padRow2.appendChild(this.unit('mm'));
    padFs.appendChild(padRow2);

    // ── 그림 효과 ──
    const effectFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x76a5c0'));
    panel.appendChild(effectFs);

    const effectMain = this.row();
    effectMain.style.alignItems = 'flex-start';

    // 좌측: 라디오 4개 (세로 배치)
    const radioCol = document.createElement('div');
    radioCol.className = 'pp-effect-radios';
    const effectNames = [
      { value: 'RealPic', label: i18nText('dialog.pictureProps.buildPicturePanel.label') },
      { value: 'GrayScale', label: i18nText('dialog.pictureProps.buildPicturePanel.label.xb248c9') },
      { value: 'BlackWhite', label: i18nText('dialog.pictureProps.buildPicturePanel.label.xea58ad') },
      { value: 'Original', label: i18nText('dialog.pictureProps.buildPicturePanel.label.xe06ca1') },
    ];
    this.picEffectRadios = [];
    effectNames.forEach((e) => {
      const lbl = document.createElement('label');
      lbl.className = 'dialog-radio';
      const radio = document.createElement('input');
      radio.type = 'radio';
      radio.name = 'pp-pic-effect';
      radio.value = e.value;
      lbl.appendChild(radio);
      lbl.appendChild(document.createTextNode(` ${e.label}`));
      radioCol.appendChild(lbl);
      this.picEffectRadios.push(radio);
    });
    effectMain.appendChild(radioCol);

    // 우측: 밝기/대비/워터마크/반전
    const attrCol = document.createElement('div');
    attrCol.className = 'pp-effect-attrs';
    const brRow = this.row();
    brRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x4b520d')));
    this.picBrightnessInput = this.numberInput(-100, 100, 1);
    this.picBrightnessInput.value = '0';
    this.picBrightnessInput.style.width = '60px';
    brRow.appendChild(this.picBrightnessInput);
    brRow.appendChild(this.unit('%'));
    attrCol.appendChild(brRow);
    const ctRow = this.row();
    ctRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x6053f2')));
    this.picContrastInput = this.numberInput(-100, 100, 1);
    this.picContrastInput.value = '0';
    this.picContrastInput.style.width = '60px';
    ctRow.appendChild(this.picContrastInput);
    ctRow.appendChild(this.unit('%'));
    attrCol.appendChild(ctRow);
    const wmLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.x27b496'));
    this.picWatermarkCheck = wmLabel.querySelector('input') as HTMLInputElement;
    this.picWatermarkCheck.addEventListener('change', () => {
      if (this.picWatermarkCheck.checked) {
        this.picBrightnessInput.value = '70';
        this.picContrastInput.value = '-50';
      }
    });
    attrCol.appendChild(wmLabel);
    const invertLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.xc28daf'));
    const invertCheck = invertLabel.querySelector('input') as HTMLInputElement;
    invertCheck.disabled = true;
    attrCol.appendChild(invertLabel);
    effectMain.appendChild(attrCol);
    effectFs.appendChild(effectMain);

    // ── 투명도 설정 ──
    const transFs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x7da23a'));
    panel.appendChild(transFs);
    const transRow = this.row();
    transRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xfe7e37')));
    this.picTransparencyInput = this.numberInput(0, 100, 1);
    this.picTransparencyInput.value = '0';
    transRow.appendChild(this.picTransparencyInput);
    transRow.appendChild(this.unit('%'));
    transFs.appendChild(transRow);

    return panel;
  }

  // ════════════════════════════════════════════════════════
  //  반사 탭
  // ════════════════════════════════════════════════════════

  private buildReflectionPanel(): HTMLDivElement {
    const panel = document.createElement('div');
    panel.className = 'dialog-tab-panel';

    const fs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x3469fd'));
    panel.appendChild(fs);

    const noneLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.xadd318'));
    const noneCheck = noneLabel.querySelector('input') as HTMLInputElement;
    noneCheck.checked = true;
    fs.appendChild(noneLabel);

    // 3×5 프리셋 그리드 (비활성)
    const grid = document.createElement('div');
    grid.className = 'pp-preset-grid pp-reflect-grid';
    for (let i = 0; i < 15; i++) {
      const btn = document.createElement('button');
      btn.className = 'pp-preset-btn';
      btn.textContent = '🖼';
      btn.disabled = true;
      grid.appendChild(btn);
    }
    fs.appendChild(grid);

    // 속성
    const sizeRow = this.row();
    sizeRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x76905b')));
    const sizeSlider = document.createElement('input');
    sizeSlider.type = 'range';
    sizeSlider.className = 'pp-slider';
    sizeSlider.disabled = true;
    sizeRow.appendChild(sizeSlider);
    const sizeInput = this.numberInput(0, 100, 1);
    sizeInput.disabled = true;
    sizeRow.appendChild(sizeInput);
    fs.appendChild(sizeRow);

    const distRow = this.row();
    distRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xebd232')));
    const distSlider = document.createElement('input');
    distSlider.type = 'range';
    distSlider.className = 'pp-slider';
    distSlider.disabled = true;
    distRow.appendChild(distSlider);
    const distInput = this.numberInput(0, 100, 1);
    distInput.disabled = true;
    distRow.appendChild(distInput);
    distRow.appendChild(this.unit('pt'));
    fs.appendChild(distRow);

    return panel;
  }

  // ════════════════════════════════════════════════════════
  //  네온 탭
  // ════════════════════════════════════════════════════════

  private buildGlowPanel(): HTMLDivElement {
    const panel = document.createElement('div');
    panel.className = 'dialog-tab-panel';

    const fs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x0b0fe4'));
    panel.appendChild(fs);

    const noneLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.xe882e2'));
    const noneCheck = noneLabel.querySelector('input') as HTMLInputElement;
    noneCheck.checked = true;
    fs.appendChild(noneLabel);

    // 3×6 프리셋 그리드
    const grid = document.createElement('div');
    grid.className = 'pp-preset-grid pp-glow-grid';
    for (let i = 0; i < 18; i++) {
      const btn = document.createElement('button');
      btn.className = 'pp-preset-btn';
      btn.textContent = '🖼';
      btn.disabled = true;
      grid.appendChild(btn);
    }
    fs.appendChild(grid);

    // 속성
    const colorRow = this.row();
    colorRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xa002ac')));
    const colorInput = this.colorInput('#ffff00');
    colorInput.disabled = true;
    colorRow.appendChild(colorInput);
    fs.appendChild(colorRow);

    const transRow = this.row();
    transRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.xfe7e37')));
    const transSlider = document.createElement('input');
    transSlider.type = 'range';
    transSlider.className = 'pp-slider';
    transSlider.disabled = true;
    transRow.appendChild(transSlider);
    const transInput = this.numberInput(0, 100, 1);
    transInput.disabled = true;
    transRow.appendChild(transInput);
    fs.appendChild(transRow);

    const sizeRow = this.row();
    sizeRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x76905b')));
    const sizeSlider = document.createElement('input');
    sizeSlider.type = 'range';
    sizeSlider.className = 'pp-slider';
    sizeSlider.disabled = true;
    sizeRow.appendChild(sizeSlider);
    const sizeInput = this.numberInput(0, 100, 1);
    sizeInput.disabled = true;
    sizeRow.appendChild(sizeInput);
    sizeRow.appendChild(this.unit('pt'));
    fs.appendChild(sizeRow);

    return panel;
  }

  // ════════════════════════════════════════════════════════
  //  열은 테두리 탭
  // ════════════════════════════════════════════════════════

  private buildSoftEdgePanel(): HTMLDivElement {
    const panel = document.createElement('div');
    panel.className = 'dialog-tab-panel';

    const fs = this.fieldset(i18nText('dialog.pictureProps.fieldset.label.x45a5e7'));
    panel.appendChild(fs);

    const noneLabel = this.checkboxLabel(i18nText('dialog.pictureProps.checkboxLabel.label.xeb2b3d'));
    fs.appendChild(noneLabel);

    // 6개 프리셋 버튼
    const grid = document.createElement('div');
    grid.className = 'pp-preset-grid pp-softedge-grid';
    for (let i = 0; i < 6; i++) {
      const btn = document.createElement('button');
      btn.className = 'pp-preset-btn';
      btn.textContent = '🖼';
      btn.disabled = true;
      grid.appendChild(btn);
    }
    fs.appendChild(grid);

    // 크기 슬라이더
    const sizeRow = this.row();
    sizeRow.appendChild(this.label(i18nText('dialog.pictureProps.label.label.x76905b')));
    const sizeSlider = document.createElement('input');
    sizeSlider.type = 'range';
    sizeSlider.className = 'pp-slider';
    sizeSlider.min = '0';
    sizeSlider.max = '50';
    sizeSlider.value = '3';
    sizeSlider.disabled = true;
    sizeRow.appendChild(sizeSlider);
    const sizeInput = this.numberInput(0, 50, 0.1);
    sizeInput.value = '3.0';
    sizeInput.disabled = true;
    sizeRow.appendChild(sizeInput);
    sizeRow.appendChild(this.unit('pt'));
    fs.appendChild(sizeRow);

    return panel;
  }

  /** 미구현 탭 스텁 패널 */
  private buildStubPanel(name: string): HTMLDivElement {
    const panel = document.createElement('div');
    panel.className = 'dialog-tab-panel';
    const msg = document.createElement('div');
    msg.className = 'pp-stub-msg';
    msg.textContent = i18nText('dialog.pictureProps.msg.text', { p1: name });
    panel.appendChild(msg);
    return panel;
  }

  // ════════════════════════════════════════════════════════
  //  설정/취소
  // ════════════════════════════════════════════════════════

  private captureApplyForm(): PicturePropsApplyForm {
    return {
      common: {
        sizeProtect: this.sizeFixedCheck.checked,
        width: this.widthInput.value,
        height: this.heightInput.value,
        treatAsChar: this.treatAsCharCheck.checked,
        textWrap: this.getSelectedWrap(),
        horzRelTo: this.horzRelSelect.value,
        horzAlign: this.horzAlignSelect.value,
        horzOffset: this.horzOffsetInput.value,
        vertRelTo: this.vertRelSelect.value,
        vertAlign: this.vertAlignSelect.value,
        vertOffset: this.vertOffsetInput.value,
        restrictInPage: this.pageAreaLimitCheck.checked,
        allowOverlap: this.overlapAllowCheck.checked,
        description: this.descInput.value,
      },
      transform: {
        rotation: this.rotationInput
          ? { value: this.rotationInput.value, disabled: this.rotationInput.disabled }
          : undefined,
        horzFlip: this.horzFlipCheck
          ? { value: this.horzFlipCheck.checked, disabled: this.horzFlipCheck.disabled }
          : undefined,
        vertFlip: this.vertFlipCheck
          ? { value: this.vertFlipCheck.checked, disabled: this.vertFlipCheck.disabled }
          : undefined,
      },
      outerMargin: {
        left: this.outerMarginLeftInput?.value,
        top: this.outerMarginTopInput?.value,
        right: this.outerMarginRightInput?.value,
        bottom: this.outerMarginBottomInput?.value,
      },
      caption: {
        present: this.captionBtns.length > 0,
        activeIndex: this.captionBtns.findIndex(b => b.classList.contains('active')),
        size: this.captionSizeInput?.value ?? '',
        gap: this.captionGapInput?.value ?? '',
        includeMargin: this.captionExpandCheck?.checked ?? false,
      },
      line: {
        color: this.lineColorInput?.value,
        width: this.lineWidthInput?.value,
        type: this.lineTypeSelect?.value,
        end: this.lineEndSelect?.value,
        arrowStart: this.arrowStartSelect?.value,
        arrowEnd: this.arrowEndSelect?.value,
        arrowStartSize: this.arrowStartSizeSelect?.value,
        arrowEndSize: this.arrowEndSizeSelect?.value,
      },
      shapeTextBox: {
        marginLeft: this.tbMarginLeftInput?.value,
        marginTop: this.tbMarginTopInput?.value,
        marginRight: this.tbMarginRightInput?.value,
        marginBottom: this.tbMarginBottomInput?.value,
        verticalAlign: this.tbVertAlignBtns.find(b => b.classList.contains('active'))?.dataset.value,
      },
      shapeCorner: {
        customChecked: this.cornerCustomRadio?.checked ?? false,
        customValue: this.cornerCustomInput?.value,
        activeIndex: this.cornerBtns.findIndex(b => b.classList.contains('active')),
      },
      shapeFill: {
        solidChecked: this.fillSolidRadio?.checked,
        gradientChecked: this.fillGradientRadio?.checked,
        solidColors: this.solidFaceColor
          ? { face: this.solidFaceColor.value, pattern: this.solidPatColor?.value ?? '' }
          : undefined,
        patternType: this.solidPatternSelect?.value,
        gradientType: this.gradTypeSelect?.value,
        gradientAngle: this.gradTiltInput?.value,
        gradientCenterX: this.gradCenterXInput?.value,
        gradientCenterY: this.gradCenterYInput?.value,
        gradientBlur: this.gradBlurInput?.value,
        transparency: this.fillTransInput?.value,
      },
      shapeShadow: {
        present: this.shadowTypeBtns.length > 0,
        activeIndex: this.shadowTypeBtns.findIndex(b => b.classList.contains('active')),
        color: this.shadowColorInput?.value ?? '',
        offsetX: this.shadowHInput?.value ?? '',
        offsetY: this.shadowVInput?.value ?? '',
      },
      image: {
        scale: this.picScaleXInput
          ? { x: this.picScaleXInput.value, y: this.picScaleYInput?.value ?? '' }
          : undefined,
        crop: this.picCropLeftInput
          ? {
              left: this.picCropLeftInput.value,
              top: this.picCropTopInput?.value ?? '',
              right: this.picCropRightInput?.value ?? '',
              bottom: this.picCropBottomInput?.value ?? '',
            }
          : undefined,
        padding: this.picPadLeftInput
          ? {
              left: this.picPadLeftInput.value,
              top: this.picPadTopInput?.value ?? '',
              right: this.picPadRightInput?.value ?? '',
              bottom: this.picPadBottomInput?.value ?? '',
            }
          : undefined,
        effectControlsPresent: this.picEffectRadios.length > 0,
        selectedEffect: this.picEffectRadios.find(r => r.checked)?.value,
        brightness: this.picBrightnessInput?.value,
        contrast: this.picContrastInput?.value,
        transparency: this.picTransparencyInput?.value,
      },
    };
  }

  private applyPropertyPatchToWasm(
    target: PicturePropsApplyTarget,
    patch: PicturePropsPatch,
  ): void {
    switch (target.kind) {
      case 'cell-shape':
        this.wasm.setCellShapePropertiesByPath(
          target.sec, target.para, target.cellPath, target.innerControlIdx, patch,
        );
        return;
      case 'body-shape':
        this.wasm.setShapeProperties(target.sec, target.para, target.ci, patch);
        return;
      case 'header-footer-picture':
        // 캡션 신규 생성은 native API에서 미지원이며 기존 속성 변경만 허용한다.
        this.wasm.setHeaderFooterPictureProperties(
          target.sec, target.outerParaIdx, target.outerControlIdx,
          target.para, target.ci, patch,
        );
        return;
      case 'cell-picture':
        this.wasm.setCellPicturePropertiesByPath(
          target.sec, target.para, target.cellPath, target.innerControlIdx, patch,
        );
        return;
      case 'body-picture':
        this.wasm.setPictureProperties(target.sec, target.para, target.ci, patch);
    }
  }

  private applyPropertyPatch(patch: PicturePropsPatch): void {
    const target = resolvePicturePropsApplyTarget(this.objectType, {
      sec: this.sec,
      para: this.para,
      ci: this.ci,
      headerFooter: this.headerFooter,
      cellPath: this.cellPath,
      innerControlIdx: this.innerControlIdx,
    });
    const applyProps = () => this.applyPropertyPatchToWasm(target, patch);

    // 개체 속성 변경도 undo 대상이다. services 미주입 환경에서만 직접 적용한다.
    const ih = this.services?.getInputHandler();
    if (ih) {
      ih.executeOperation({
        kind: 'snapshot',
        operationType: 'objectProps',
        operation: () => {
          applyProps();
          return ih.getCursorPosition();
        },
      });
    } else {
      applyProps();
      this.eventBus.emit('document-changed');
    }
  }

  private handleOk(): void {
    if (!this.props) { this.hide(); return; }
    if (this.descInput.value.length > MAX_OBJECT_DESCRIPTION_LEN) {
      this.showDescriptionPrompt();
      return;
    }
    const patch = buildPicturePropsPatch(
      this.objectType,
      this.props,
      this.shapeProps,
      this.captureApplyForm(),
    );
    if (Object.keys(patch).length > 0) this.applyPropertyPatch(patch);
    this.hide();
  }

  // ════════════════════════════════════════════════════════
  //  데이터 ↔ UI
  // ════════════════════════════════════════════════════════

  private populateFromProps(): void {
    if (!this.props) return;
    // [Task #741 후속 — 한컴 viewer 정합] 외부 file path 그림 영역 dialog 표시 영역.
    // props.externalPath 영역 영역 그대로 표시 (resolved path 영역, 한컴 viewer 영역 영역
    // 원본 절대 경로 영역 영역 access 부재 시 HWP file 영역 영역 같은 dir 영역 image 영역
    // 영역 영역 path 영역 영역 갱신 — populate_external_images_from_dir / inject_external_image
    // 영역 영역 변경 영역 ~~basename~~ → resolved local path 영역 영역).
    if (this.picFileNameInput && this.picEmbedCheck) {
      if (this.props.externalPath) {
        this.picFileNameInput.value = this.props.externalPath;
        this.picEmbedCheck.checked = false;
      } else {
        this.picFileNameInput.value = i18nText('dialog.pictureProps.picFileNameInput.value');
        this.picEmbedCheck.checked = true;
      }
    }
    // [Task #6758] 크기 칸의 서식 소유자는 apply-model 이다 — 판정이 이 표시값과 견준다.
    this.widthInput.value = displayedMm(this.props.width);
    this.heightInput.value = displayedMm(this.props.height);
    this.sizeFixedCheck.checked = this.props.sizeProtect ?? false;
    this.treatAsCharCheck.checked = this.props.treatAsChar;
    this.selectWrap(this.wrapValues.indexOf(this.props.textWrap));
    this.horzRelSelect.value = this.props.textWrap === 'TopAndBottom'
      ? 'TakePlace'
      : this.props.horzRelTo;
    this.horzAlignSelect.value = this.props.horzAlign;
    this.horzOffsetInput.value = displayedMm(this.props.horzOffset);
    this.vertRelSelect.value = this.props.vertRelTo;
    this.vertAlignSelect.value = this.props.vertAlign;
    this.vertOffsetInput.value = displayedMm(this.props.vertOffset);
    this.pageAreaLimitCheck.checked = this.props.restrictInPage ?? true;
    this.overlapAllowCheck.checked = this.props.allowOverlap ?? false;
    this.descInput.value = this.props.description;
    this.skewHInput.value = '0';
    this.skewVInput.value = '0';
    this.updatePositionVisibility();
    this.updateOverlapOption();

    // Shape/Line 전용 필드
    if ((this.objectType === 'shape' || this.objectType === 'line' || this.objectType === 'group' || this.objectType === 'ole') && this.shapeProps) {
      const sp = this.shapeProps;
      const isOle = this.objectType === 'ole';

      // 기본 탭 — 회전/대칭
      if (this.rotationInput) {
        this.rotationInput.value = String(sp.rotationAngle ?? 0);
        this.rotationInput.disabled = isOle;
      }
      if (this.horzFlipCheck) {
        this.horzFlipCheck.checked = !!sp.horzFlip;
        this.horzFlipCheck.disabled = isOle;
      }
      if (this.vertFlipCheck) {
        this.vertFlipCheck.checked = !!sp.vertFlip;
        this.vertFlipCheck.disabled = isOle;
      }

      if (isOle) {
        if (this.outerMarginLeftInput) this.outerMarginLeftInput.value = hwpToMm(this.props.outerMarginLeft ?? 0).toFixed(2);
        if (this.outerMarginRightInput) this.outerMarginRightInput.value = hwpToMm(this.props.outerMarginRight ?? 0).toFixed(2);
        if (this.outerMarginTopInput) this.outerMarginTopInput.value = hwpToMm(this.props.outerMarginTop ?? 0).toFixed(2);
        if (this.outerMarginBottomInput) this.outerMarginBottomInput.value = hwpToMm(this.props.outerMarginBottom ?? 0).toFixed(2);
        if (this.captionBtns.length > 0) {
          this.captionBtns.forEach(b => b.disabled = false);
          this.captionSizeInput.disabled = false;
          this.captionGapInput.disabled = false;
          this.captionExpandCheck.disabled = false;

          if (this.props.hasCaption) {
            const gridIdx = this.captionGridIndex(this.props.captionDirection, this.props.captionVertAlign);
            this.captionBtns.forEach((b, j) => b.classList.toggle('active', j === gridIdx));
            this.captionSizeInput.value = hwpToMm(this.props.captionWidth ?? 0).toFixed(2);
            this.captionGapInput.value = hwpToMm(this.props.captionSpacing ?? 0).toFixed(2);
            this.captionExpandCheck.checked = !!this.props.captionIncludeMargin;
          } else {
            this.captionBtns.forEach(b => b.classList.remove('active'));
            this.captionSizeInput.value = '30.00';
            this.captionGapInput.value = '3.00';
            this.captionExpandCheck.checked = false;
          }
        }
      } else {
        // 글상자 탭 — 여백
        if (this.tbMarginLeftInput) this.tbMarginLeftInput.value = hwpToMm(sp.tbMarginLeft ?? 510).toFixed(2);
        if (this.tbMarginRightInput) this.tbMarginRightInput.value = hwpToMm(sp.tbMarginRight ?? 510).toFixed(2);
        if (this.tbMarginTopInput) this.tbMarginTopInput.value = hwpToMm(sp.tbMarginTop ?? 141).toFixed(2);
        if (this.tbMarginBottomInput) this.tbMarginBottomInput.value = hwpToMm(sp.tbMarginBottom ?? 141).toFixed(2);

        // 글상자 탭 — 세로 정렬 아이콘 버튼
        const va = sp.tbVerticalAlign ?? 'Top';
        this.tbVertAlignBtns.forEach(b => b.classList.toggle('active', b.dataset.value === va));
      }

      // 선 탭 — borderColor/borderWidth
      if (this.lineColorInput && sp.borderColor !== undefined) {
        this.lineColorInput.value = colorRefToHex(sp.borderColor);
      }
      if (this.lineWidthInput && sp.borderWidth !== undefined) {
        this.lineWidthInput.value = hwpToMm(sp.borderWidth).toFixed(2);
      }

      // 선 탭 — 선 종류/끝모양/화살표
      if (this.lineTypeSelect && sp.lineType !== undefined) this.lineTypeSelect.value = String(sp.lineType);
      if (this.lineEndSelect && sp.lineEndShape !== undefined) this.lineEndSelect.value = String(sp.lineEndShape);
      if (!isOle && this.arrowStartSelect && sp.arrowStart !== undefined) this.arrowStartSelect.value = String(sp.arrowStart);
      if (!isOle && this.arrowEndSelect && sp.arrowEnd !== undefined) this.arrowEndSelect.value = String(sp.arrowEnd);
      if (!isOle && this.arrowStartSizeSelect && sp.arrowStartSize !== undefined) this.arrowStartSizeSelect.value = String(sp.arrowStartSize);
      if (!isOle && this.arrowEndSizeSelect && sp.arrowEndSize !== undefined) this.arrowEndSizeSelect.value = String(sp.arrowEndSize);

      // 선 탭 — 모서리 곡률
      if (!isOle && this.cornerBtns.length > 0 && sp.roundRate !== undefined) {
        const rr = sp.roundRate;
        if (rr === 0) {
          this.cornerBtns.forEach((b, i) => b.classList.toggle('active', i === 0));
        } else if (rr >= 50) {
          this.cornerBtns.forEach((b, i) => b.classList.toggle('active', i === 2));
        } else if (rr > 0 && rr < 50) {
          // 곡률 지정 모드
          if (this.cornerCustomRadio) this.cornerCustomRadio.checked = true;
          if (this.cornerCustomInput) {
            this.cornerCustomInput.value = String(rr);
            this.cornerCustomInput.disabled = false;
          }
          this.cornerBtns.forEach(b => b.classList.remove('active'));
        }
      }

      if (!isOle) {
        // 채우기 탭 — fillType
        const ft = sp.fillType ?? 'none';
        if (this.fillNoneRadio) this.fillNoneRadio.checked = (ft === 'none');
        if (this.fillSolidRadio) this.fillSolidRadio.checked = (ft === 'solid');
        if (this.fillGradientRadio) this.fillGradientRadio.checked = (ft === 'gradient');

        // 채우기 — 단색
        if (this.solidFaceColor && sp.fillBgColor !== undefined) {
          this.solidFaceColor.value = colorRefToHex(sp.fillBgColor);
        }
        if (this.solidPatColor && sp.fillPatColor !== undefined) {
          this.solidPatColor.value = colorRefToHex(sp.fillPatColor);
        }
        if (this.solidPatternSelect && sp.fillPatType !== undefined) {
          // fillPatType은 정수 — select 값으로 매핑은 추후 세분화
        }

        // 채우기 — 그러데이션
        if (this.gradTypeSelect && sp.gradientType !== undefined) {
          // gradientType 정수 → select 인덱스 매핑은 추후 세분화
        }
        if (this.gradCenterXInput && sp.gradientCenterX !== undefined) this.gradCenterXInput.value = String(sp.gradientCenterX);
        if (this.gradCenterYInput && sp.gradientCenterY !== undefined) this.gradCenterYInput.value = String(sp.gradientCenterY);
        if (this.gradBlurInput && sp.gradientBlur !== undefined) this.gradBlurInput.value = String(sp.gradientBlur);
        if (this.gradTiltInput && sp.gradientAngle !== undefined) this.gradTiltInput.value = String(sp.gradientAngle);

        // 채우기 — 투명도 (한컴 호환: alpha=0 → 불투명, alpha=255 → 완전 투명)
        if (this.fillTransInput && sp.fillAlpha !== undefined) {
          const pct = Math.round(sp.fillAlpha * 100 / 255);
          this.fillTransInput.value = String(pct);
          this.fillTransInput.disabled = false;
        }

        // 그림자 탭 초기화
        if (this.shadowTypeBtns.length > 0) {
          const st = (sp as any).shadowType ?? 0;
          this.shadowTypeBtns.forEach((b, i) => b.classList.toggle('active', i === st));
          const enabled = st > 0;
          this.shadowColorInput.disabled = !enabled;
          this.shadowHInput.disabled = !enabled;
          this.shadowVInput.disabled = !enabled;
          this.shadowDirBtns.forEach(b => b.disabled = !enabled);
          if ((sp as any).shadowColor !== undefined) {
            this.shadowColorInput.value = colorRefToHex((sp as any).shadowColor);
          }
          if ((sp as any).shadowOffsetX !== undefined) {
            this.shadowHInput.value = hwpToMm((sp as any).shadowOffsetX).toFixed(1);
          }
          if ((sp as any).shadowOffsetY !== undefined) {
            this.shadowVInput.value = hwpToMm((sp as any).shadowOffsetY).toFixed(1);
          }
        }

        // 채우기 영역 활성화 상태 업데이트
        if (this.solidArea) {
          const isSolid = ft === 'solid';
          const isGrad = ft === 'gradient';
          this.solidArea.style.opacity = isSolid ? '1' : '0.4';
          this.gradientArea.style.opacity = isGrad ? '1' : '0.4';
          this.setAreaDisabled(this.solidArea, !isSolid);
          this.setAreaDisabled(this.gradientArea, !isGrad);
        }
      }
    } else {
      // 그림 개체일 때
      const pp = this.props!;

      // 기본 탭 — 회전/대칭 활성화
      if (this.rotationInput) {
        this.rotationInput.value = String(pp.rotationAngle ?? 0);
        this.rotationInput.disabled = false;
      }
      if (this.horzFlipCheck) {
        this.horzFlipCheck.checked = !!pp.horzFlip;
        this.horzFlipCheck.disabled = false;
      }
      if (this.vertFlipCheck) {
        this.vertFlipCheck.checked = !!pp.vertFlip;
        this.vertFlipCheck.disabled = false;
      }

      // 여백/캡션 탭 — 바깥 여백
      if (this.outerMarginLeftInput) this.outerMarginLeftInput.value = hwpToMm(pp.outerMarginLeft ?? 0).toFixed(2);
      if (this.outerMarginRightInput) this.outerMarginRightInput.value = hwpToMm(pp.outerMarginRight ?? 0).toFixed(2);
      if (this.outerMarginTopInput) this.outerMarginTopInput.value = hwpToMm(pp.outerMarginTop ?? 0).toFixed(2);
      if (this.outerMarginBottomInput) this.outerMarginBottomInput.value = hwpToMm(pp.outerMarginBottom ?? 0).toFixed(2);

      // 여백/캡션 탭 — 캡션 바인딩
      if (this.captionBtns.length > 0) {
        // 캡션 버튼 활성화
        this.captionBtns.forEach(b => b.disabled = false);
        this.captionSizeInput.disabled = false;
        this.captionGapInput.disabled = false;
        this.captionExpandCheck.disabled = false;

        if (pp.hasCaption) {
          // 방향 + 세로 정렬 → 3×3 그리드 인덱스 매핑
          const gridIdx = this.captionGridIndex(pp.captionDirection, pp.captionVertAlign);
          this.captionBtns.forEach((b, j) => b.classList.toggle('active', j === gridIdx));
          this.captionSizeInput.value = hwpToMm(pp.captionWidth ?? 0).toFixed(2);
          this.captionGapInput.value = hwpToMm(pp.captionSpacing ?? 0).toFixed(2);
          this.captionExpandCheck.checked = !!pp.captionIncludeMargin;
        } else {
          this.captionBtns.forEach(b => b.classList.remove('active'));
          this.captionSizeInput.value = '30.00';
          this.captionGapInput.value = '3.00';
          this.captionExpandCheck.checked = false;
        }
      }

      // 선 탭 — 테두리 바인딩
      if (this.lineColorInput && pp.borderColor !== undefined) {
        this.lineColorInput.value = colorRefToHex(pp.borderColor);
      }
      if (this.lineWidthInput && pp.borderWidth !== undefined) {
        this.lineWidthInput.value = hwpToMm(pp.borderWidth).toFixed(2);
      }

      // 그림 탭 — 확대/축소 비율
      if (this.picScaleXInput && pp.originalWidth > 0) {
        this.picScaleXInput.value = ((pp.width / pp.originalWidth) * 100).toFixed(2);
        this.picScaleYInput.value = ((pp.height / pp.originalHeight) * 100).toFixed(2);
      }
      // 그림 탭 — 자르기
      if (this.picCropLeftInput) {
        this.picCropLeftInput.value = hwpToMm(pp.cropLeft ?? 0).toFixed(2);
        this.picCropTopInput.value = hwpToMm(pp.cropTop ?? 0).toFixed(2);
        this.picCropRightInput.value = hwpToMm(pp.cropRight ?? 0).toFixed(2);
        this.picCropBottomInput.value = hwpToMm(pp.cropBottom ?? 0).toFixed(2);
      }
      // 그림 탭 — 안쪽 여백 (그림 여백)
      if (this.picPadLeftInput) {
        this.picPadLeftInput.value = hwpToMm(pp.paddingLeft ?? 0).toFixed(2);
        this.picPadTopInput.value = hwpToMm(pp.paddingTop ?? 0).toFixed(2);
        this.picPadRightInput.value = hwpToMm(pp.paddingRight ?? 0).toFixed(2);
        this.picPadBottomInput.value = hwpToMm(pp.paddingBottom ?? 0).toFixed(2);
      }
      // 그림 탭 — 효과
      if (this.picEffectRadios.length > 0) {
        const effectVal = pp.effect ?? 'RealPic';
        this.picEffectRadios.forEach(r => {
          r.checked = r.value === effectVal || (r.value === 'Original' && effectVal === 'RealPic' && (pp.brightness !== 0 || pp.contrast !== 0));
        });
        if (!this.picEffectRadios.some(r => r.checked)) {
          this.picEffectRadios[0].checked = true;
        }
      }
      if (this.picBrightnessInput) this.picBrightnessInput.value = String(pp.brightness ?? 0);
      if (this.picContrastInput) this.picContrastInput.value = String(pp.contrast ?? 0);
      if (this.picWatermarkCheck) {
        this.picWatermarkCheck.checked = (pp.brightness === 70 && pp.contrast === -50);
      }
      if (this.picTransparencyInput) {
        this.picTransparencyInput.value = String(pp.transparency ?? 0);
        this.picTransparencyInput.disabled = false;
      }
    }
    this.updateSizeProtectControls();
  }

  private updateSizeProtectControls(): void {
    if (!this.sizeFixedCheck) return;
    const locked = this.sizeFixedCheck.checked;
    const transformLocked = locked || this.objectType === 'ole';
    this.sizeLockControls.forEach((control) => {
      control.disabled = locked;
    });
    // OLE 개체는 한컴과 같이 변형 항목을 편집 대상으로 노출하지 않는다.
    if (this.rotationInput) this.rotationInput.disabled = transformLocked;
    if (this.horzFlipCheck) this.horzFlipCheck.disabled = transformLocked;
    if (this.vertFlipCheck) this.vertFlipCheck.disabled = transformLocked;
    if (this.skewHInput) this.skewHInput.disabled = true;
    if (this.skewVInput) this.skewVInput.disabled = true;
  }

  private updatePositionVisibility(): void {
    const hidden = this.treatAsCharCheck.checked;
    this.posDetailEls.forEach(el => {
      el.style.display = hidden ? 'none' : '';
    });
    this.updateOverlapOption();
  }

  private updateOverlapOption(): void {
    if (!this.overlapAllowCheck || !this.pageAreaLimitCheck) return;
    const restricted = this.pageAreaLimitCheck.checked;
    this.overlapAllowCheck.disabled = restricted || this.treatAsCharCheck.checked;
    if (restricted) {
      this.overlapAllowCheck.checked = false;
    }
  }

  private selectWrap(idx: number): void {
    this.wrapBtns.forEach((b, i) => b.classList.toggle('active', i === idx));
    if (!this.horzRelSelect) return;
    if (this.wrapValues[idx] === 'TopAndBottom') {
      this.horzRelSelect.value = 'TakePlace';
    } else if (this.horzRelSelect.value === 'TakePlace') {
      this.horzRelSelect.value = this.props?.horzRelTo ?? 'Column';
    }
  }

  private getSelectedWrap(): string {
    const idx = this.wrapBtns.findIndex(b => b.classList.contains('active'));
    if (idx >= 0) return this.wrapValues[idx];
    // 활성 버튼 없음 = 현재 배치가 UI 버튼에 매핑되지 않는 값('Through' 등,
    // populateFromProps 의 indexOf = -1). 여기서 'Square' 로 대체하면 사용자가
    // 아무것도 바꾸지 않고 확인만 눌러도 diff 가 생겨 배치가 조용히 변경·
    // 저장되므로, 개체의 원래 배치 값을 그대로 보존한다.
    return this.props?.textWrap ?? 'Square';
  }

  /** 캡션 direction + vertAlign → 3×3 그리드 인덱스 */
  private captionGridIndex(dir: string, vAlign: string): number {
    // 0:왼위 1:위 2:오위 3:왼 4:중앙 5:오 6:왼아 7:아래 8:오아
    const col = dir === 'Left' ? 0 : dir === 'Right' ? 2 : 1;
    const row = (dir === 'Left' || dir === 'Right')
      ? (vAlign === 'Top' ? 0 : vAlign === 'Bottom' ? 2 : 1)
      : (dir === 'Top' ? 0 : 2);
    return row * 3 + col;
  }

  /**
   * 개체 설명문 서브 대화상자 표시
   */
  private showDescriptionPrompt(): void {
    const overlay = document.createElement('div');
    overlay.className = 'modal-overlay';

    const dlg = document.createElement('div');
    dlg.className = 'dialog-wrap pp-desc-dialog';

    // 타이틀
    const titleBar = document.createElement('div');
    titleBar.className = 'dialog-title';
    titleBar.textContent = i18nText('dialog.pictureProps.titleBar.text.x334230');
    const closeBtn = document.createElement('button');
    closeBtn.className = 'dialog-close';
    closeBtn.textContent = '\u00D7';
    closeBtn.addEventListener('click', () => overlay.remove());
    titleBar.appendChild(closeBtn);
    dlg.appendChild(titleBar);

    // 메인: 좌측(textarea) + 우측(버튼)
    const mainRow = document.createElement('div');
    mainRow.className = 'cs-main-row';

    const leftCol = document.createElement('div');
    leftCol.className = 'cs-left-col';
    const textarea = document.createElement('textarea');
    textarea.className = 'pp-desc-textarea';
    textarea.maxLength = MAX_OBJECT_DESCRIPTION_LEN;
    textarea.value = this.descInput.value;
    leftCol.appendChild(textarea);

    const errorLabel = document.createElement('div');
    errorLabel.className = 'pp-desc-error';
    errorLabel.style.color = '#c00';
    errorLabel.style.fontSize = '11px';
    errorLabel.style.display = 'none';
    errorLabel.textContent = i18nText('dialog.pictureProps.errorLabel.text', { p1: MAX_OBJECT_DESCRIPTION_LEN });
    leftCol.appendChild(errorLabel);

    const rightCol = document.createElement('div');
    rightCol.className = 'cs-right-col';
    const okBtn = document.createElement('button');
    okBtn.className = 'dialog-btn dialog-btn-primary';
    okBtn.textContent = i18nText('dialog.pictureProps.okBtn.text.x46efc8');
    okBtn.addEventListener('click', () => {
      if (textarea.value.length > MAX_OBJECT_DESCRIPTION_LEN) {
        errorLabel.style.display = '';
        return;
      }
      this.descInput.value = textarea.value;
      overlay.remove();
    });
    const cancelBtn = document.createElement('button');
    cancelBtn.className = 'dialog-btn';
    cancelBtn.textContent = i18nText('dialog.pictureProps.cancelBtn.text');
    cancelBtn.addEventListener('click', () => overlay.remove());
    rightCol.appendChild(okBtn);
    rightCol.appendChild(cancelBtn);

    mainRow.appendChild(leftCol);
    mainRow.appendChild(rightCol);
    dlg.appendChild(mainRow);
    overlay.appendChild(dlg);
    enableDialogDrag(dlg, titleBar);

    // Escape
    overlay.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') { e.stopPropagation(); overlay.remove(); }
    });

    document.body.appendChild(overlay);
    setTimeout(() => textarea.focus(), 50);
  }

  // ════════════════════════════════════════════════════════
  //  유틸리티
  // ════════════════════════════════════════════════════════

  /** 영역 내 모든 input/select/button을 disabled 처리 */
  private setAreaDisabled(area: HTMLElement, disabled: boolean): void {
    area.querySelectorAll('input, select, button').forEach(el => {
      (el as HTMLInputElement).disabled = disabled;
    });
  }

  // ════════════════════════════════════════════════════════
  //  DOM 헬퍼
  // ════════════════════════════════════════════════════════

  private fieldset(title: string): HTMLFieldSetElement {
    const fs = document.createElement('fieldset');
    fs.className = 'cs-fieldset';
    const legend = document.createElement('legend');
    legend.textContent = title;
    fs.appendChild(legend);
    return fs;
  }

  private row(): HTMLDivElement {
    const r = document.createElement('div');
    r.className = 'dialog-row';
    return r;
  }

  private label(text: string): HTMLSpanElement {
    const l = document.createElement('span');
    l.className = 'dialog-label';
    l.textContent = text;
    return l;
  }

  private unit(text: string): HTMLSpanElement {
    const u = document.createElement('span');
    u.className = 'dialog-unit';
    u.textContent = text;
    return u;
  }

  private numberInput(min?: number, max?: number, step?: number): HTMLInputElement {
    const inp = document.createElement('input');
    inp.type = 'number';
    inp.className = 'dialog-input';
    if (min !== undefined) inp.min = String(min);
    if (max !== undefined) inp.max = String(max);
    if (step !== undefined) inp.step = String(step);
    return inp;
  }

  private colorInput(defaultVal: string): HTMLInputElement {
    const inp = document.createElement('input');
    inp.type = 'color';
    inp.className = 'cs-color-btn';
    inp.value = defaultVal;
    return inp;
  }

  private selectEl(options: [string, string][]): HTMLSelectElement {
    const sel = document.createElement('select');
    sel.className = 'dialog-select';
    for (const [val, lbl] of options) {
      const opt = document.createElement('option');
      opt.value = val;
      opt.textContent = lbl;
      sel.appendChild(opt);
    }
    return sel;
  }

  private sizeTypeSelect(): HTMLSelectElement {
    return this.selectEl([['fixed', i18nText('dialog.pictureProps.selectEl.label.xa82cae')]]);
  }

  private checkboxLabel(text: string): HTMLLabelElement {
    const lb = document.createElement('label');
    lb.className = 'dialog-checkbox';
    const cb = document.createElement('input');
    cb.type = 'checkbox';
    lb.appendChild(cb);
    lb.appendChild(document.createTextNode(` ${text}`));
    return lb;
  }
}
