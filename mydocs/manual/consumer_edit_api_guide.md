---
kind: reference
status: active
canonical: mydocs/manual/consumer_edit_api_guide.md
last_verified: 2026-08-29
---

# @rhwp/core 편집 API 가이드 (소비자용)

`@rhwp/core`(WASM) 를 앱에 임베드해 HWP 문서를 **생성·편집**하는 개발자를 위한 안내다.
읽기/렌더링 기본은 패키지 README 를 참고하고, 이 문서는 편집 API 호출과 버전 변경 대응에
초점을 둔다.

고정 양식 채우기·문단/표 행 복제는 [템플릿 자동화 API](template_automation.md)의
`applyTemplateOperation(optionsJson)`을 사용한다. native·CLI·MCP와 같은 코어를 쓰며
dry-run, 소유 경로와 단독 step 제한을 함께 설명한다.

## 1. 초기화와 문서 객체

```ts
import init, { HwpDocument } from '@rhwp/core';
await init({ module_or_path: '/rhwp_bg.wasm' });

// 빈 문서 생성 (구역 1개 + 빈 문단 1개)
const doc = HwpDocument.createEmpty();

// 기존 파일 로드
const doc2 = new HwpDocument(new Uint8Array(buffer));

// 비밀번호 보호 HWP3/HWP5/HWPX 로드
const doc3 = HwpDocument.openWithPassword(
  new Uint8Array(protectedBuffer),
  password,
);
```

> 텍스트 레이아웃 계산에는 `globalThis.measureTextWidth` 등록이 필요하다(README 참고).

암호화 HWP3·HWP5·HWPX는 일반 읽기와 별도 경로이며, 암호 문서는
`openWithPassword`로만 연다. 현재 입력 지원 상태는 다음과 같다.

| 입력 형식 | 현재 상태 | API 동작 |
|-----------|-----------|----------|
| 암호화되지 않은 HWP3 | 지원 | `new HwpDocument(data)` |
| HWP3 비밀번호 암호화, 압축 본문 | 읽기 지원 | `HwpDocument.openWithPassword(data, password)` |
| HWP3 비밀번호 암호화, 비압축 본문 | 미지원 | 지원하지 않는 암호화 방식으로 예외 |
| 암호화되지 않은 HWP5 | 지원 | `new HwpDocument(data)` |
| HWP5 비밀번호 암호화, EncryptVersion 4 | 읽기 지원 | `HwpDocument.openWithPassword(data, password)` |
| HWP5 EncryptVersion 1~3 | 미지원 | 지원하지 않는 암호화 방식으로 예외 |
| 암호화되지 않은 HWPX | 지원 | `new HwpDocument(data)` |
| 암호화 HWPX(ODF `encryption-data`, AES-256-CBC/PBKDF2) | 읽기 지원 | `HwpDocument.openWithPassword(data, password)` |
| 암호화 HWPX(그 외 ODF 암호화 계약) | 미지원 | 지원하지 않는 암호화 방식으로 예외 |
| DRM(Fasoo/SoftCamp 등) | 미지원 | 비밀번호 암호화와 다른 보호 방식 |

> 비밀번호가 틀리거나 암호문이 손상되면 이를 구분할 수 없으므로 같은 JS 예외가
> 발생한다.

## 2. 편집 API 한눈에

대부분 결과를 JSON 문자열로 반환한다(`{"ok":true, ...}` 형태). 좌표 인자는
`sectionIdx`(구역), `paraIdx`(문단), `charOffset`(문단 내 글자 위치)를 기준으로 한다.

| 분류 | 대표 메서드 |
|------|-------------|
| 텍스트 | `insertText`, `deleteText`, `getTextRange` |
| 표 | `createTable`, `mergeTableCells`, `splitTableCellInto`, `insertTableRow/Column` |
| 셀 내부 | `insertTextInCell`, `getTextInCell`, `applyCharFormatInCell` (표 셀 좌표 추가) |
| 그림 | `insertPicture` |
| 필드(누름틀) | `insertClickHereField`, `getFieldList`, `setFieldValueByName` |
| 웹 하이퍼링크 | `getHyperlinkContext`, `insertHyperlinkEx`, `updateHyperlinkEx`, `removeHyperlinkEx` |
| 서식 | `applyCharFormat`, `applyParaFormat`, `setCharShapeId` |
| 저장 | `exportHwp`, `exportHwpx`, `exportHwpWithPassword`, `exportHwpxWithPassword` |

정확한 시그니처·반환은 패키지의 `rhwp.d.ts`(타입 정의)를 본다. IDE 자동완성으로 인자
이름과 타입이 표시된다.

### 문단 앞 쪽 나눔 해제 (#7636)

`clearPageBreakAtParagraphStart(section, para)`는 지정한 본문 문단의 명시적 쪽 나눔
속성을 해제하고 문서를 다시 조판한다. 구역과 문단 인덱스는 0부터 시작한다.

```ts
const changed = doc.clearPageBreakAtParagraphStart(0, 3);
```

명시적 쪽 나눔을 해제했으면 `true`, 이미 해제되어 있으면 `false`를 반환한다.
단·구역·다단 나눔 속성과 문단의 텍스트·서식은 유지한다. 잘못된 주소에는 JavaScript 예외가 발생한다.
자연스럽게 다음 쪽으로 넘어간 문단에는 해제할 명시적 속성이 없으므로 `false`를 반환한다.

### 웹 하이퍼링크 (#6963)

새 문서의 저장 왕복은 Studio와 같은 `createBlankDocument()` 템플릿 경로를 사용한다.
`createEmpty()`만 호출한 최소 IR의 HWP5 저장은 이 링크 기능의 검증 범위에 포함하지 않는다.

```ts
const doc = HwpDocument.createEmpty();
doc.createBlankDocument();
doc.insertText(0, 0, 0, '한컴 링크');
const target = { section: 0, para: 0, cellPath: [] };
const fieldId = doc.insertHyperlinkEx(JSON.stringify({
  target, start: 0, end: 5, uri: 'https://www.hancom.com',
}));
const { text, links } = JSON.parse(doc.getHyperlinkContext(JSON.stringify(target)));
doc.updateHyperlinkEx(JSON.stringify({ target, fieldId, uri: 'https://example.com/#section' }));
doc.removeHyperlinkEx(JSON.stringify({ target, fieldId })); // 표시 글자는 남는다.
```

`start`·`end`는 Unicode scalar 기준 반열린 범위이며 JavaScript의 UTF-16 `string.length`와
다르다. 본문은 빈 `cellPath`, 셀·글상자는 `[controlIndex, cellIndex, cellParaIndex]`의
배열을 바깥부터 나열한다. `para`는 가장 바깥 본문 문단이다. 독립 글상자의 `cellIndex`는 0이며,
묶음 안 글상자는 원본 자식 순서로 깊이 우선 순회한 글상자 번호(0부터)를 쓴다. 글상자가 없는
장식 도형과 중간 묶음은 번호를 소비하지 않는다. 클릭 결과의 `cellPath`를 조회·변경에 그대로
사용하며, 묶음을 해제하거나 제목·본문 글상자를 같은 주소로 합치지 않는다.
본문·중첩 셀·글상자의 단일 문단을 지원하며 캡션·머리말·각주·다단락 필드 등은 지원하지 않는다.
조회 결과 `links`에는 `fieldId`, `start`, `end`, `text`, `uri`가 담긴다.

추가는 field ID, 수정은 변경 여부(boolean), 해제는 void를 반환한다. 주소·범위·경로 오류는
JS 예외다. 새 주소는 HTTP/HTTPS만 허용하며 조회는 기존 scheme을 보존한다.
무선택 삽입은 표시 글자 삽입과 링크 추가를 같은 snapshot으로 묶고 실패 시 복원해야 한다.
Studio는 이를 편집 라우터로 처리한다. 직접 WASM 호출은 Studio의 undo·dirty 기록을 만들지 않는다.

### 경로 기반(`*ByPath`) 표·셀 조회의 `path_json` (#8880)

`*ByPath` 메서드는 본문 문단 `parentParaIdx`에서 시작해 바깥부터 한 단계씩 내려가는 JSON 배열을
받는다.

```text
[{"controlIndex":N,"cellIndex":N,"cellParaIndex":N}, ...]
```

| 필드 | 뜻 |
| --- | --- |
| `controlIndex` | 현재 문단의 컨트롤 번호(표·글상자 등) |
| `cellIndex` | 그 표의 칸 번호(행 우선, 0부터). 글상자는 글상자 번호(독립 글상자는 0) |
| `cellParaIndex` | 그 칸(글상자) 안의 문단 번호 |

- 칸이나 칸 문단을 가리키는 메서드(`getCellInfoByPath`, `getTextInCellByPath`,
  `getCellParagraphCountByPath`, `getCellParagraphLengthByPath` 등)는 모든 단계에 세 필드가 필요하다.
  마지막 단계가 조회할 칸과 칸 문단이다.
- 표 자체를 가리키는 `getTableDimensionsByPath`·`getTableCellBboxesByPath`와 표 구조·속성 편집
  메서드(`insertTableRowByPath`, `insertTableColumnByPath`, `deleteTableRowByPath`,
  `deleteTableColumnByPath`, `mergeTableCellsByPath`, `splitTableCellByPath`,
  `splitTableCellIntoByPath`, `splitTableCellsInRangeByPath`, `setCellPropertiesByPath`,
  `getCellOwnPropertiesByPath`, `setCellZonePropertiesByPath`, `applyCellBorderFillIdsByPath`,
  `getTablePropertiesByPath`, `setTablePropertiesByPath`), 계산식 `evaluateTableFormulaByPath`는 마지막 단계에
  `controlIndex`만 있으면 된다. 마지막 단계의 `cellIndex`·`cellParaIndex`는 생략할 수 있고,
  주어져도 쓰지 않는다. 바깥 칸을 지나는 앞 단계는 세 필드가 모두 필요하다.

```ts
// 본문 문단 3의 컨트롤 1(바깥 표) → 그 표 칸 2의 문단 0에 든 컨트롤 0(안쪽 표)
const path = [
  { controlIndex: 1, cellIndex: 2, cellParaIndex: 0 },
  { controlIndex: 0 },
];
const dims = JSON.parse(doc.getTableDimensionsByPath(0, 3, JSON.stringify(path)));
// 안쪽 표 칸 5의 문단 0 글자
const text = doc.getTextInCellByPath(0, 3, JSON.stringify([
  path[0], { controlIndex: 0, cellIndex: 5, cellParaIndex: 0 },
]), 0, 100);
```

### 칸의 글자 범위와 논리 캐럿 범위 (#7444)

기존 `getCellParagraphLengthByPath`, `getTextInCellByPath`, `deleteRangeInCellByPath`는
글자 축을 사용한다. 화면의 캐럿 위치는 글자처럼 취급하는 그림 등 인라인 개체도 한 칸씩 센다.
캐럿 축의 길이는 `getCellLogicalLengthByPath`로, 칸 문단에 놓인 컨트롤들의 캐럿 위치는
`getControlLogicalPositionsByPath`로 조회한다. 선택 삭제에는
`deleteRangeInCellByPathLogical`을 사용하며, 시작·끝 문단 인덱스 및 오프셋은
최내곽 셀의 논리 범위를 나타낸다.

예를 들어 칸에 `3[그림]0`이 있으면 문자 수는 2이고 논리 길이는 3이다.
같은 문단의 범위 1..2는 그림만, 2..3은 마지막 글자만 선택한다.
`copySelectionInCellByPathLogical`과 같은 논리 축으로 범위를 주고,
복사 성공 후 `getClipboardText`와 `getClipboardHtml`로 같은 선택 조각의
일반 텍스트와 HTML을 읽는다. 직접 호출에서 개체 삭제를 되돌려야 할 경우
호출 전 문서 snapshot을 보존한다.
기존 문자 입력 및 조회 호출자의 동작은 그대로 유지된다.

## 3. 래퍼(Builder) 패턴 권장

앱에서 직접 좌표 인자를 다루기보다, 자주 쓰는 동작을 감싸는 얇은 래퍼를 두면 유지보수가
쉽다.

```ts
class HwpDocumentBuilder {
  private doc = HwpDocument.createEmpty();

  text(sectionIdx: number, paraIdx: number, offset: number, value: string) {
    this.doc.insertText(sectionIdx, paraIdx, offset, value);
    return this;
  }

  picture(opts: {
    sectionIdx: number; paraIdx: number; charOffset?: number;
    width: number; height: number; naturalWidthPx: number; naturalHeightPx: number;
    extension?: string;
  }, imageBytes: Uint8Array) {
    // options object 변형(*Ex) 사용 — 아래 4절 참고
    this.doc.insertPictureEx(JSON.stringify(opts), imageBytes);
    return this;
  }

  build(): Uint8Array {
    return this.doc.exportHwp();
  }
}
```

## 4. options object 변형(`*Ex`) — 인자 많은 API에 권장

인자가 많은 편집 API 는 **`<이름>Ex(optionsJson[, binary])`** 변형을 함께 제공한다.
positional 인자 대신 JSON 객체로 호출하므로, 라이브러리 버전이 올라가며 인자가 추가·변경돼도
호출부 영향이 작다.

```ts
// positional (인자 위치 변경 시 호출부 모두 수정)
doc.insertPicture(0, 0, 0, '', bytes, 4000, 3000, 100, 80, 'png', '', null, null);

// options object (권장)
doc.insertPictureEx(
  JSON.stringify({
    sectionIdx: 0, paraIdx: 0, charOffset: 0,
    width: 4000, height: 3000, naturalWidthPx: 100, naturalHeightPx: 80, extension: 'png',
  }),
  bytes, // 바이너리는 별도 인자
);
```

규칙:

- 키는 camelCase. 선택 키는 생략 시 기본값(positional default)으로 처리.
- 반환·동작은 positional 과 동일.
- 바이너리(이미지 등)는 JSON 이 아니라 별도 인자(`Uint8Array`).
- `*Ex` 가 있는 메서드는 `rhwp.d.ts` 에서 `Ex(options` 로 찾는다.

예시 — 셀 내부 텍스트/서식을 options 로:

```ts
doc.insertTextInCellEx(JSON.stringify({
  sectionIdx: 0, parentParaIdx: 0, controlIdx: 0,
  cellIdx: 0, cellParaIdx: 0, charOffset: 0, text: '셀 내용',
}));

doc.applyCharFormatInCellEx(JSON.stringify({
  secIdx: 0, parentParaIdx: 0, controlIdx: 0, cellIdx: 0, cellParaIdx: 0,
  startOffset: 0, endOffset: 2, props: { bold: true },
}));
```

## 5. 명시 variable-font instance 요청

host가 확정한 variable font를 exact `(charShapeId, languageIndex)` slot에 연결할 때는 font bytes를 먼저
`registerExactFontSource`로 등록하고, 별도 strict JSON command로 instance를 설정한다. 문서 parser·font name·bold·
장평·자간으로 axis를 추측해 자동 호출하면 안 된다.

```ts
doc.registerExactFontSource(charShapeId, 0, fontBytes, 0);

const setResult = JSON.parse(doc.setExactFontInstance(JSON.stringify({
  charShapeId,
  languageIndex: 0,
  mode: 'boundedHorizontalLtrV1',
  axes: [
    { tag: 'wght', value: 650 },
    { tag: 'opsz', value: 400 },
  ],
})));

const clearResult = JSON.parse(doc.clearExactFontInstance(JSON.stringify({
  charShapeId,
  languageIndex: 0,
  mode: 'boundedHorizontalLtrV1',
})));
```

- options JSON은 16 KiB, axis는 16개, `languageIndex`는 0..6으로 제한된다.
- unknown field/mode, 중복·잘못된 axis tag, 비유한 값, font의 `fvar` 범위 밖 값은 요청 snapshot 변경 전에
  예외로 거절된다.
- axis 순서는 canonical tag 순서로 정렬되고 `fvar` default 값은 응답 axis에서 생략된다. 빈 axis 또는 explicit
  default 요청은 유효하며 clear와 같지 않다.
- 같은 canonical request의 재설정과 이미 비어 있는 slot의 clear는 멱등이다. 응답의 `status`와
  `requestGeneration`으로 effective mutation 여부를 확인할 수 있다.
- 반환 JSON에는 상태·slot·canonical axis·source/request generation·request count만 있고 font bytes·문서 text·
  host path는 포함되지 않는다.
- 이 API는 명시 요청 owner다. 호출 성공 자체가 모든 문단·backend에서 variable instance가 시각적으로 게시됐다는
  뜻은 아니며, 지원되지 않는 형상과 backend는 기존 default `TextRun`으로 결정론적으로 fallback한다.

## 6. 0.x 버전 변경 대응

`@rhwp/core` 는 0.x 단계라 편집 API 시그니처가 바뀔 수 있다. 업그레이드 비용을 줄이려면:

- 인자가 많은 API 는 `*Ex` 를 쓴다(중간 삽입형 변경에 강함).
- 편집 호출을 래퍼 한 곳에 모은다(변경 시 수정 지점 최소화).
- 업그레이드 시 CHANGELOG 의 `### API` 항목을 확인한다(인자 추가·index 변경을 기록).
- 타입 검사(`tsc`)로 시그니처 불일치를 빌드 단계에서 잡는다.

## 7. 저장

```ts
const hwpBytes = doc.exportHwp(); // Uint8Array — .hwp 파일로 저장

// HWP5 EncryptVersion 4 비밀번호 문서로 저장
const protectedHwpBytes = doc.exportHwpWithPassword(password);

// ODF AES-256-CBC/PBKDF2 비밀번호 HWPX로 저장
const protectedHwpxBytes = doc.exportHwpxWithPassword(password);
```

`exportHwpWithPassword(password)`는 HWP5 EncryptVersion 4로, `exportHwpxWithPassword(password)`는
ODF `encryption-data`의 AES-256-CBC/PBKDF2 계약으로 저장한다. HWPX 출처를 HWP로 저장할 때는
일반 HWP 저장과 동일하게 HWPX-to-HWP adapter를 먼저 적용한다.

`exportHwp()`와 `exportHwpx()`는 언제나 평문 출력이다. 비밀번호로 연 문서를 보호 상태로
다시 저장하려면 명시적으로 `*WithPassword` 메서드를 호출해야 한다. 호출자는 비밀번호를
로그, 파일명, URL, 브라우저 저장소에 기록하지 않아야 하며, 사용 뒤 참조를 즉시 비운다.

## 관련

- 패키지 README: 초기화·렌더링·폰트 설정.
- 타입 정의 `rhwp.d.ts`: 전체 API 시그니처.
- 설계 배경(메인테이너): `mydocs/manual/wasm_api_options_convention.md`, #1413.
