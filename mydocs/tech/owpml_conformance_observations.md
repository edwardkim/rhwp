---
kind: reference
status: active
canonical: mydocs/tech/owpml_conformance_observations.md
last_verified: 2026-12-21
---

# HWP/OWPML 정합 관찰 노트

이 문서는 **관찰 기록**이지 권위 스펙이 아니다. 각 항목은 rhwp 파서 기여(코드 주석·PR·테스트)에서
나온 실측 사례를 모은 것으로, 한컴 비공개 동작에 의존한 결론을 포함한다. 항목이 이 문서와 다른
결과를 관찰했다면, 권위는 [HWP 5.0 스펙 문서 정오표](hwp_spec_errata.md)와
[한컴 공식 OWPML 모델 참조 가이드](hwpx_hancom_reference.md) 순으로 우선한다. 이 문서는 그 둘의
"HWP 바이너리 ↔ OWPML(HWPX)" 교차 항목만 별도로 모아 공개하는 목적이다.

> **모든 항목의 공통 경고**: OWPML 서면 스펙(Core/Header/Body/ParaList XML schema)과 실제 한컴
> 익스포터·에디터 동작은 다르다. 아래는 "스펙이 이렇게 쓰여 있다"가 아니라 "실측 결과 이렇더라"다.

## 1. 글자 모양의 가운데 선과 비활성 취소선

한/글 2024(13.0.0.4225)의 인쇄와 HWP 변환·HWPX 재저장을 대조했다.
이 관찰은 `hh:charPr`의 `hh:underline`과 `hh:strikeout`에 적용한다.

- 위치 `CENTER`와 독립 취소선은 서로 다른 저장 속성이다. 둘 다 켠 경우 가운데 선의 색과 모양만 인쇄한다.
  편집기에서는 두 속성을 유지하므로 가운데 선을 끄면 원래 취소선이 드러난다. 한/글이 HWP를 거쳐
  HWPX로 다시 저장한 문서는 표시되는 가운데 선을 취소선 하나로 정리했다.
- 보존한 Core XML 스키마의 `LineType2`와 한컴 [공개 모델의 LINETYPE2](https://github.com/hancom-io/hwpx-owpml-model/blob/1453388472c703a4b299a0834f425cdac16644b9/OWPML/Class/enumdef.h#L134-L172)는
  열거 범위가 다르다. 공개 모델과 한/글 저장본에서 이중 물결선은 `DOUBLEWAVE`이다.
  이전 rhwp 표기 `DOUBLE_WAVE`도 읽는다. 파선은 `DOT`(HWP 모양 1), 점선은 `DASH`(모양 2)였다.
- 공개 모델은 `3D`도 열거한다. 한/글이 취소선 없는 글자에 기록한 `3D`는 인쇄되지 않았다.
  `NONE`, `3D`, 알 수 없는 값은 취소선을 켜지 않는다. 실제 선 13종의 변환표는
  [line_shape.rs](../../src/serializer/hwpx/char_shape_tables/line_shape.rs)를 참조한다.

[HWP 비트 대조](hwp_spec_errata.md#character-lines) · [#10416 검증 결과](../report/task_m100_10416_report.md)

## 2. OWPML `LineType3` 리터럴 — 스펙 표기와 rhwp 내부 이름이 달라 탭 리더가 유실

- **관찰**: OWPML `LineType3`(Core XML schema.xml 335~349행)의 정식 리터럴은
  `SLIM_THICK`/`THICK_SLIM`/`SLIM_THICK_SLIM`이다. rhwp는 한동안 내부 전용 이름
  `THIN_THICK`/`THICK_THIN`/`TRIM`만 인식해, 한/글이 실제로 저장한 정상 문서의 이중/삼중선 탭
  리더가 `NONE(0)`으로 유실됐다.
- **근거**: `src/parser/hwpx/header.rs:1799-1806`, 회귀 테스트 `:2441-2447`. 수정 PR
  #2868/#3088/#3091(#2857).

## 3. OWPML 문단번호 서식 리터럴 6종 미인식 + `HANGUL_JAMO`/`HANGUL_SYLLABLE` 코드 충돌

- **관찰**: `numFormat` 값 중 `CIRCLED_LATIN_CAPITAL` 등 OWPML Core XML schema.xml
  `NumberType1` 열거의 정식 리터럴을 인식하지 못해 `DIGIT(0)`로 조용히 유실되던 사례,
  그리고 `HANGUL_JAMO`(한글문서파일형식 5.0 표 41 값 10)가 `HANGUL_SYLLABLE`(8)과 같은 코드로
  뭉개지던 사례. 값 매핑은 `mydocs/tech/한글문서파일형식_5.0_revision1.3.md:978-993`과
  OWPML `NumberType1` 열거가 1:1 대응한다는 것이 근거.
- **근거**: `src/parser/hwpx/header.rs:2179-2183`, `:2513-2518`. 수정 PR #2879(#2877).

## 4. `CIRCLED_DIGIT` vs `CIRCLE_DIGIT` — 한컴 실물 파일의 오탈자 호환

- **관찰**: 스펙 표기는 `CIRCLED_DIGIT`(NumberType1)이지만, 한컴이 실제로 내보낸 파일에
  `CIRCLE_DIGIT` 오탈자가 저장된 사례가 있어 rhwp는 둘 다 인식해야 했다(문단 번호·쪽번호 양쪽).
- **근거**: `src/parser/hwpx/section.rs:4494-4495`, `:4905`. 수정 PR #3007/#3015/#3110(#3005/#3011).

## 5. 수식(Equation) 속성 생략 시 OWPML 스키마 기본값 — `version`/`baseLine`/`font`

- **관찰**: `<hp:equation>`의 `version`/`baseLine`/`font` 속성이 생략된 파일에서, zero 계열
  값(빈 문자열·0)으로 복원하면 직렬화기가 이 값을 그대로 방출해 라운드트립마다
  `version=""`/`baseLine="0"`/`font=""`로 문서가 변형된다. OWPML(ParaList 스키마
  EquationType) 기본값 `version="Equation Version 60"`, `baseLine=85`, `font="HYhwpEQ"`로
  복원해야 한다.
- **근거**: `src/parser/hwpx/section.rs:5513-5525`, 회귀 테스트 `:6536-6570`. 수정 PR #3155(#3149).

## 6. `CharShape.relative_sizes` — `<hh:relSz>` 생략 시 OWPML 기본값은 100, 0이 아니다

- **관찰**: `<hh:relSz>` 자식이 없는 `charPr`은 OWPML 기본값 100(장평 100%)으로 남아야 하는데,
  `CharShape::default()`의 파생값 0이 그대로 IR에 실려 라이터가 이를 방출하면 유효범위 밖 상대크기
  0이 저장되고, HWP3→HWP5/HWPX 변환본에서 한컴이 백지로 뜨는 원인이 됐다.
- **근거**: `src/parser/hwpx/header.rs:3209-3235`("Header XML schema.xml:716-728" 인용).
  수정 PR #4160(#4141), 통합 #4171.

## 7. HWPX 체크박스 `value` — `INDETERMINATE`(3상태) 뭉개짐

- **관찰**: `<hp:formObject>` 체크박스의 `value`는 `UNCHECKED`/`CHECKED`/`INDETERMINATE`
  3상태(OWPML `AbstractButtonObjectType`) 열거인데, `INDETERMINATE`를 `UNCHECKED`로 뭉개면
  라운드트립 시 tri-state 체크박스의 중간 상태가 유실된다.
- **근거**: `src/parser/hwpx/section.rs:5700-5706`. 수정 PR #2996.

## 8. 필드 고유 ID — OWPML `id` vs `fieldid`, 후자를 우선하면 필드 구분 불가

- **관찰**: 필드 모델 계약은 "문서 내 고유 ID"를 요구하는데, OWPML `id`는 필드마다 고유하고
  `<hp:fieldEnd beginIDRef>`가 이 `id`를 참조하는 반면, `fieldid`는 같은 종류 필드(예: FORMULA
  다수)에서 공유될 수 있다. `fieldid`를 우선하면 같은 종류 필드가 모두 동일 ID로 반환되어
  누름틀 구분이 불가능해진다.
- **근거**: `src/parser/hwpx/section.rs:4590-4594`, 테스트 `:7858-7861`(이슈 #1512).

## 9. 각주/미주 배치 — OWPML 정식 토큰 `MERGED_COLUMN`/`RIGHT_MOST_COLUMN` 미인식

- **관찰**: `place` 속성의 OWPML 정식 토큰은 컨텍스트마다 다르지만 HWP5 attr bits 8-9 코드
  공간을 공유한다: 각주 `EACH_COLUMN(0)`·`MERGED_COLUMN(1, 통단)`·`RIGHT_MOST_COLUMN(2, 가장
  오른쪽 단)`. 토큰 표에 없어 `_ => continue`로 떨어지면 통단/오른쪽단 각주가 파싱 단계에서
  기본값(각 단마다, 코드 0)으로 소실된다.
- **근거**: `src/parser/hwpx/section.rs:1086-1089`, `:6769-6772`(이슈 #2779).

## 10. HWPX `hatchStyle` 생략 = 무늬없음(`-1`) — HWP 쪽 sentinel과의 비대칭

- **관찰**: HWP 쪽 `pattern_type`은 `-1`이 무늬없음이고 0~5가 무늬다. 한글 2024가 HWP를
  HWPX로 저장하면 0 `HORIZONTAL`, 1 `VERTICAL`, 2 `SLASH`, 3 `BACK_SLASH`, 4 `CROSS`,
  5 `CROSS_DIAGONAL`이며 무늬없음과 6은 `hatchStyle`을 생략한다. HWPX에서 `hatchStyle`이
  생략되면 "무늬없음"으로 저장해야 하므로 호출자는 기본값으로 `-1`을 명시적으로 써야 한다 —
  단순 `unwrap_or(0)` 등은 0번 무늬(가로줄)로 오염된다.
- **이름과 모양**: 스키마 주석은 `BACK_SLASH`를 `\\\\\`, `SLASH`를 `/////`로 적지만 한글은
  `SLASH`(HWP 2)를 ＼, `BACK_SLASH`(HWP 3)를 ／로 그린다. 이름이 아니라 위 대응을 따른다.
- **근거**: `src/model/style.rs`의 `HatchStyle`, [정오표 40](hwp_spec_errata.md#40-채우기-무늬-종류-표-29--0부터-시작) (#8978).

## 11. 용지 방향 — OWPML `landscape` 값이 이름과 반대로 매핑됨

- **관찰**: OWPML `landscape` 속성값 `WIDELY`가 세로(Portrait), `NARROWLY`가 가로(Landscape)다.
  이름만 보면 직관과 반대로 느껴지는 매핑이며, hwplib `ForSecPr`의
  `Portrait→WIDELY`/`Landscape→NARROWLY` 매핑이 권위다.
- **근거**: `src/parser/hwpx/section.rs:315-318`(이슈 #1166).

## 12. `breakNonLatinWord` — OWPML 열거명과 한컴 실동작이 반전

- **관찰**: HWP5 `ParaShape.attr1` bit 7은 스펙대로 `0=어절`/`1=글자`가 한컴 실동작과 일치한다.
  반면 HWPX/OWPML `breakNonLatinWord` 열거명은 직관적으로 `KEEP_WORD=어절`/`BREAK_WORD=글자`처럼
  보이지만, 한컴 202x 계열 실제 import/export와 rhwp 통제 실측에서는 **반대**로 매핑된다
  (`KEEP_WORD→bit7=1`, `BREAK_WORD→bit7=0`).
- **근거**: `mydocs/tech/hwp_spec_errata.md` §33 (PR #2194, 이슈 #2185). 검증:
  `cargo test --profile release-test --test issue_2185_korean_break_unit -- --nocapture`.

## 13. `PAGE_BORDER_FILL` 위치 기준 — OWPML `textBorder`와 HWP5 `attr bit 0`, 그리고 한컴 UI 용어 충돌

- **관찰**: HWP5 표 136 `attr bit 0`(`0=본문`, `1=종이`)과 OWPML
  `hp:pageBorderFill@textBorder`(`CONTENT`/`PAPER`)는 대응하지만, 한컴 UI가 표시하는 "쪽 기준"
  용어는 `CommonObjAttr::Page`(일반 개체 위치 기준의 `Paper/Page/Para/Column`)와 **같은 계층의
  계약이 아니다**. HWP3 전용 보정과 HWP5/HWPX 렌더링 계약을 하나의 `paper_based` 플래그로 섞으면
  둘 중 하나가 회귀한다(PR #956 vs Task #987 이력).
- **근거**: `mydocs/tech/hwp_spec_errata.md` §31.

## 14. HWPX→HWP5 저장 시 한컴이 요구하는 OLE contract 스트림

- **관찰**: 한컴 HWP 5.0이 정상으로 인식하려면 HWPX ZIP과는 다른 OLE
  스트림 컨테이너 계약이 필요하다. HWPX에 `Scripts/headerScripts`·
  `Scripts/sourceScripts`가 있으면 둘을 `Scripts/DefaultJScript`로 변환한다.
  동등 데이터가 없는 `HwpSummaryInformation`·`DocOptions/_LinkDoc`·
  `Scripts/JScriptVersion`과 누락된 script·preview는 `samples/form-01.hwp`(한컴
  정답지)와 `saved/blank2010.hwp`에서 사전 추출한 fallback으로 보충한다.
  이 계약을 누락하면 한컴이 파일을 거부하거나 Form 컨트롤 JS 핸들러가
  동작하지 않는다.
- **근거**: `src/parser/hwpx/contract_streams.rs:1-25`, `:39-42`, `:61-65`, `:91-121`(Task #852).

## 15. 한컴 2020 HWPX 희소 Odd 바탕쪽 — HWP5 저장 시 압축 인코딩

- **관찰**: 기본 바탕쪽 순서는 1번째=양쪽(Both)·2번째=홀수(Odd)·3번째=짝수(Even)다. 그런데
  한컴 2020이 HWPX의 희소 Odd 바탕쪽을 HWP5로 저장할 때는 `LIST_HEADER` 하나와
  `SECTION_DEF` 상위 플래그 `0x80000000`만 써서, 앞 구역의 짝수 쪽을 상속하고 현재 구역의
  홀수 쪽만 바꾸는 압축 인코딩을 쓴다. 첫 목록을 그대로 Both로 해석하면 안 된다.
- **근거**: `src/parser/body_text.rs:665-669`.

## 16. LAST_PAGE 바탕쪽의 overlap bit — `pageDuplicate="0"`이어도 함께 세팅됨

- **관찰**: 한컴 HWPX→HWP5 저장본은 LAST_PAGE 바탕쪽을 확장 바탕쪽으로 저장하면서
  `pageDuplicate="0"`(중복 없음)인 경우에도 overlap bit를 함께 세운다 — OWPML 속성 이름의
  액면 의미(중복 없음)와 실제 저장 비트가 어긋난다.
- **근거**: `src/parser/hwpx/section.rs:226-230`.

## 17. `CharShape.ratios` — `<hh:ratio>` 생략 시 OWPML 기본값은 100, 0은 타입 수준 불법

- **관찰**: `<hh:ratio>` 자식이 없는 `charPr`·`RATIO` 자식이 없는 HML `CHARSHAPE` 는 OWPML
  기본값 100(장평 100%)으로 남아야 하는데, `CharShape::default()`의 파생값 0이 그대로 IR에
  실려 세 라이터(HWP5·HWPX·HML)가 유효범위 [50,200] 밖의 0을 방출했다. `ratio`는
  `xs:positiveInteger`라 0은 범위 이전에 타입 수준에서 불법이다. §6의 `relSz`와 같은 부류지만,
  `ratios`는 렌더러가 소비하는 필드라(장평 0 = 글자 폭 0) 검증 lane이 다르다 — rhwp 자체
  렌더는 폭 경로의 `ratio > 0.0` 폴백이 결함을 가리므로 저장 바이트/XML 검사가 방어선이다.
  실측: HWPX 표본 276건의 한컴산 `ratio` 105,840건은 min=50/max=154로 전부 범위 안이고,
  HWP3 변환 22표본의 위반은 전부 인덱스 0 placeholder(참조 0건) 유래였다.
- **근거**: `src/model/style.rs`(`impl Default` 주석, "Header XML schema.xml:590-611" 인용),
  계약 테스트 `tests/cases/issue_4161_ratio_default_contract.rs`. 수정 이슈 #4161
  (계측: `mydocs/working/task_m100_4161_stage1.md`).

---

## 18. 곡선의 점-대-점 체인과 구간 종류

- **관찰 (2026-10-24, 이슈 #8153)**: 편람 HWP의 5.1.1.0 `SHAPE_COMPONENT_CURVE`는
  세 점과 구간 종류 두 개 `[1,1]`을 기록한다. 같은 HWPX의 `hp:curve`는 같은 좌표를
  잇는 `hp:seg type="CURVE"` 두 개다. 구간 종류는 각 점 쌍의 속성이며 별도의 베지어
  제어점 두 개가 XML에 추가되는 구조가 아니다.
- **근거**: 원본·SHA·원시 레코드와 한컴 별도 저장본은
  [정오표 §36](hwp_spec_errata.md#36-shape_component_curve-표-103--점-개수좌표-배열후행-필드)에 있다.
  해당 절은 HWP 저장 구조 오류를 정정하며 보간식을 공식 규칙으로 추가하지 않는다.
- **구현 경계**: 저장기의 `hp:seg` 체인은 PR #4684가 한컴 열기 크래시를 해결한 계약이다.
  체인 형식을 보존하면서 LINE/CURVE 종류도 보존해야 한다. 타입 1을 베지어 제어점 세 점씩으로
  소비하는 렌더러 때문에 HWPX 타입을 버리는 것으로 대신하지 않는다. 실제 보간과 기존 기대값의
  정리는 원본 두 형식·독립 Print·정상 대조군 검증을 마친 후 판정한다.

## 19. HwpUnitChar case의 명시 단위와 fallback 원본은 별도 계약

- **관찰 (2026-11-21, 이슈 #7765)**: `86712` HWPX의 패키지는 xmlVersion 1.5이고
  header version은 1.2다. 문단모양 24의 case는 `intent=-1233 HWPUNIT`, default는
  `-2467`이다. 한컴 2020·2024에서 각각 HWP로 저장한 실제 DocInfo의 intent는 두 제품
  모두 `-2466`이다. fallback의 홀수 값을 선택하면 CHAR 단위 표지가 켜지므로 다른
  길이가 된다. 같은 표지 계약을 사용하는 문단모양 35·40·43도 두 제품에서 확인했다.
- **사양과의 관계**: 로컬 Core 스키마의 `HWPValue`는 값과 단위를 함께 정의하고,
  unit을 생략하면 HWPUNIT으로 정한다. `HwpUnitChar` namespace 자체가 모든 값을 CHAR나
  비율로 만든다는 뜻은 아니다. 여백의 case 단위를 먼저 보존하며, fallback의 홀수 값을
  정밀도 복원이라는 이유로 재주입하지 않는다. fixed lineSpacing의 정밀도 계약과 구분한다.
- **판본 대조군**: `80168`의 실제 패키지 xmlVersion은 1.2다. 두 한컴 제품의 저장 결과에서
  문단모양 34·35·43의 intent는 각각 case 값 그대로다. header version만으로 패키지의
  단위 판본을 판단하거나, 이번 결과를 근거로 기존 판본 변환을 일괄 제거하지 않는다.
- **캐시 경계**: 옛 자체 변환본은 HWP 원본의 LineSeg를 보존하면서 case 단위 선언을
  잃었을 수 있다. fallback 값만 case 단위에 맞춘 진단 사본은 한컴 2024 Print의 전64쪽이
  원본 Print와 96DPI 래스터 바이트까지 같았다. 현재 스타일을 바로잡는 것과 옛 줄 경계를
  갱신하는 것은 별도 단계다. 원본 fallback으로 모든 저장 줄 경계를 재현한 경우에만
  기존 공통 프레임이 새 줄과 후속 문단 원점을 함께 발행한다. 단위가 다르거나 줄 수가
  줄었다는 이유만으로 저장 캐시를 일괄 폐기하지 않는다.
- **근거**: [작업 기록](../working/archives/task_m100_7754_stage2.md),
  [공식 로컬 Core 스키마](<../manual/OWPML SCHEMA/Core XML schema.xml>),
  `src/parser/hwpx/header.rs`와 `src/renderer/composer/stored_margin_context.rs`.
  이 관찰은 독립 단위·Print 계약의 입증이며, 해당 문서의 최종 전쪽 시각 통과 선언이 아니다.

## 20. 그림 아래에 단색을 둔 BorderFill

[Core XML 스키마](<../manual/OWPML SCHEMA/Core XML schema.xml>)의 `FillBrushType`(646~890행)은
`xs:choice`로 자식 하나를 받는다. 반면 [한컴 공개 모델](https://github.com/hancom-io/hwpx-owpml-model/blob/1453388472c703a4b299a0834f425cdac16644b9/OWPML/Class/Core/FillBrushType.cpp#L47-L119)은
같은 객체 목록에 `winBrush`와 `imgBrush`를 각각 넣고 종류별로 조회한다.

한/글 11.0.0.8227이 저장한 XML 1.4 문서 `samples/hwpx/opengov/36382669_*.hwpx`의
SHA-256은 `0f2ae84c476985c6966a1950b8339d339b5099dc3d3d7bc915e7a99823edc524`다.
`Contents/header.xml`의 63번은 같은 `fillBrush` 안에 흰색 `winBrush`와 `TOTAL` 방식의
`imgBrush`(`image2`)를 순서대로 담는다. 47번에는 `imgBrush`(`image1`)만 있다.
[한컴 인쇄본](../../pdf/issue7702/36382669_instructor_selection_result-2024.pdf) 1쪽에서
두 그림의 배치를 확인했다. 흰 바탕의 유무는 원본 XML로 구분한다.

[HWP 5 표본과 저장 검증](../../pdf/docs1095/1057198.md)에서도 그림과 단색이 함께 있으면
두 요소의 순서를 유지한다. 그림만 있거나 편집으로 채움을 지운 경우에는 바탕색을 추가하지 않는다.
다른 채움 조합과 스키마 전체에 이 관찰을 일반화하지 않는다.

## 이 문서가 하지 않는 것

- 위 항목은 **한컴 특정 버전(202x 계열 위주)의 실측**이지, OWPML/HWPX 표준 자체의 결함 판정이
  아니다. 다른 한컴 버전이나 서드파티 OWPML 구현에서는 다르게 관찰될 수 있다.
- HWP5 바이너리 단독 스펙 오류(OWPML과 무관한 항목)는 이 문서가 아니라
  [HWP 5.0 스펙 문서 정오표](hwp_spec_errata.md)가 원천이다. 겹치는 항목(§31·§33·§34)은 그쪽이
  원본이고 이 문서는 발췌·재수록이다.
- 이 문서는 1차 편집본이다 — 파서 기여가 계속되며 항목이 늘어난다. 새 관찰은 발견한 PR에서
  코드 주석으로 먼저 남기고, 이 문서에는 나중에 배치로 반영한다(개별 PR마다 이 문서를 고치도록
  강제하지 않는다 — 트랙 I 운영 규칙과 동일하게 열린 PR 캡을 늘리지 않는다).
