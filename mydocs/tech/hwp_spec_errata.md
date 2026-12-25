---
kind: canonical
status: active
canonical: mydocs/tech/hwp_spec_errata.md
last_verified: 2026-12-12
---

# HWP 5.0 스펙 문서 정오표

프로젝트가 보존한 [한글 문서 파일 형식 5.0 개정 1.3](%ED%95%9C%EA%B8%80%EB%AC%B8%EC%84%9C%ED%8C%8C%EC%9D%BC%ED%98%95%EC%8B%9D_5.0_revision1.3.md)와 실제 바이너리 구현 간 불일치 사항을 기록한다.
각 항목은 역공학 검증을 통해 확인된 것이며, 본 프로젝트의 파서/렌더러는 실제 바이너리 기준으로 구현한다.

> **새 기능 구현 전 반드시 본 문서를 확인할 것.** 스펙을 그대로 따르면 파일 손상이 발생할 수 있다.

---

## 1. BorderFill 직렬화 순서

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 28 (테두리/배경) |
| 스펙 기술 | 순차 배열: `line_type[4]`, `width[4]`, `color[4]` |
| 실제 구현 | 인터리브: `(line_type + width + color) × 4` (좌, 우, 상, 하) |
| 검증 방법 | `eprintln!`으로 border color 덤프 → `#000000` 정확히 나와야 함. 순차 배열로 읽으면 `#010100` 등 오정렬 발생 |
| 수정 파일 | `src/parser/doc_info.rs` |
| 발견일 | 2026-02-05 |

---

## 2. BorderLineType 열거값

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 28 (테두리 선 종류) |
| 스펙 기술 | 0부터 시작하여 0=Solid 암시 |
| 실제 구현 | 0=None(선 없음), 1=Solid, 2=Dash, 3=Dot, 4=DashDot, 5=DashDotDot, 6=LongDash, 7=Circle, 8=Double, 9=ThinThickDouble, 10=ThickThinDouble, 11=ThinThickThinTriple, 12=Wave, ... |
| 검증 방법 | `eprintln!`으로 line_type 값 덤프, 실제 HWP 파일에서 "선 없음" 테두리가 0인지 확인 |
| 수정 파일 | `src/parser/doc_info.rs`, `src/model/style.rs` |
| 발견일 | 2026-02-05 |

---

## 3. LIST_HEADER 속성 비트 위치

| 항목 | 내용 |
|------|------|
| 스펙 위치 | revision 1.3 표 65 (문단 리스트 헤더) |
| 스펙 기술 | INT16 문단 수 + UINT32 속성(6바이트), 속성 bit 0\~2=텍스트 방향, bit 3\~4=줄바꿈, bit 5\~6=세로 정렬 |
| 실제 저장 및 모델 | 현대 한컴 저장본은 문단 수 슬롯 4바이트와 UINT32 속성 4바이트를 사용한다. 기존 모델이 offset 2에서 `list_attr`를 읽으므로 실제 속성의 낮은 16비트가 모델의 상위 16비트에 위치한다. 실제 속성 비트 번호는 스펙과 일치한다. |
| 검증 방법 | `list_attr=0x00200000` (bit 21 설정) → 세로정렬=Center(1). 스펙대로 bit 5\~6을 읽으면 항상 0(Top)이 됨 |
| 추출 공식 | `text_direction = (list_attr >> 16) & 0x07`, `vertical_align = (list_attr >> 21) & 0x03` |
| 수정 파일 | `src/parser/control.rs` |
| 발견일 | 2026-02-06 |

---

## 4. FootnoteShape 레코드 크기

| 항목 | 내용 |
|------|------|
| 스펙 위치 | HWPTAG_FOOTNOTE_SHAPE |
| 스펙 기술 | 26바이트 |
| 실제 구현 | 28바이트. `note_spacing`과 `separator_line_type` 사이에 미문서화된 2바이트 필드 존재 |
| 검증 방법 | 레코드 데이터 길이 확인 및 `separator_color` 값 검증 (2바이트 건너뛰지 않으면 색상값 오정렬) |
| 수정 파일 | `src/parser/body_text.rs` |
| 발견일 | 2026-02-06 |

---

## 5. PARA_HEADER char_count MSB — 문단 리스트 종료 마커

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 60 (문단 헤더) |
| 스펙 기술 | `if (nchars & 0x80000000) { nchars &= 0x7fffffff; }` — MSB 마스킹으로 실제 글자 수를 구한다 (의미 미설명) |
| 실제 의미 | **MSB = 현재 문단 리스트(스코프)의 마지막 문단**. MSB=1이면 해당 문단이 섹션/셀/텍스트박스 등 현재 스코프의 마지막 문단임을 표시 |
| 검증 데이터 | k-water-rfp.hwp Section0(57문단): idx 0~55 MSB=0, idx 56만 MSB=1. 셀 내 26개 문단: p[0..24] MSB=0, p[25]만 MSB=1 |
| 위반 시 결과 | 마지막이 아닌 문단에 MSB=1 → 이후 문단이 사라짐. 마지막 문단에 MSB=0 → "파일 손상" 오류 |
| 수정 파일 | `src/wasm_api.rs`, `src/serializer/body_text.rs` |
| 참조 문서 | `troubleshootings/table_paste_file_corruption.md` FIX-1 |
| 발견일 | 2026-01-20 |

---

## 6. 빈 문단(cc=1)의 PARA_TEXT 레코드 금지

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 60 (문단 헤더), 표 62 (문단 텍스트) |
| 스펙 기술 | PARA_TEXT 존재 조건에 대한 명시적 기술 없음 |
| 실제 규칙 | `char_count=1`(문단 끝 마커만 존재)이고 컨트롤이 없는 문단에서 PARA_TEXT 레코드가 존재하면 한컴은 "파일 손상" 판정 |
| 정상 구조 | cc=1 빈 문단: `PARA_HEADER → PARA_CHAR_SHAPE → PARA_LINE_SEG` (PARA_TEXT 없음) |
| 위반 구조 | cc=1 빈 문단: `PARA_HEADER → PARA_TEXT([0x000D]) → PARA_CHAR_SHAPE → PARA_LINE_SEG` → **파일 손상** |
| 수정 파일 | `src/model/paragraph.rs`, `src/serializer/body_text.rs` |
| 참조 문서 | `troubleshootings/table_paste_file_corruption.md` FIX-3, `troubleshootings/cell_split_save_corruption.md` FIX-2 |
| 발견일 | 2026-01-22 |

---

## 7. control_mask 필드 — 직렬화 시 재계산 필수

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 60 (문단 헤더) |
| 스펙 기술 | "컨트롤 마스크" (상세 미설명) |
| 실제 규칙 | `control_mask`는 문단의 `controls[]` 배열에 실제로 존재하는 컨트롤의 char_code 비트 OR. 편집 후 `controls[]`가 변경되면 `control_mask`도 재계산 필요 |
| 비트 매핑 | `0x04` = SectionDef/ColumnDef(코드2), `0x800` = Table/Shape/Picture(코드11), `0x10000` = Header/Footer(코드16) |
| 위반 시 결과 | `control_mask=0x800`인데 TABLE 레코드 부재 → 한컴 파서 혼란 → "파일 손상" |
| 수정 | 직렬화 시 `compute_control_mask(controls)` 재계산 → 모델값 무시 |
| 수정 파일 | `src/serializer/body_text.rs` |
| 참조 문서 | `troubleshootings/cell_split_save_corruption.md` FIX-1 |
| 발견일 | 2026-02-19 |

---

## 8. 채우기 투명도(alpha) 바이트 — 스펙 미기재

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 30 (채우기 정보) |
| 스펙 기술 | "추가 채우기 속성 길이(DWORD) + 추가 채우기 속성(BYTE[size])" 이후 **기술 없음** |
| 실제 구조 | 추가 속성 이후 fill_type 비트별로 1바이트씩 alpha 값이 존재 |
| 바이트 규칙 | bit0(단색)=1 → 1바이트 alpha, bit2(그라데이션)=1 → 1바이트 alpha, bit1(이미지)=1 → 1바이트 alpha |
| alpha 해석 | 0=미설정(불투명으로 처리), 1~254=반투명(opacity=alpha/255), 255=불투명 |
| 검증 데이터 | Worldcup_FIFA2010_32.hwp 도형: alpha=0xA3(163) → opacity=0.639 |
| HWPX 대응 | `<winBrush alpha="0.64">` 형태의 명시적 float |
| 부작용 | alpha 바이트 미소비 → 후속 필드(shadow info 등) 바이트 정렬 붕괴 |
| 수정 파일 | `src/parser/doc_info.rs`, `src/renderer/layout.rs`, `src/renderer/svg.rs`, `src/renderer/web_canvas.rs` |
| 참조 문서 | `troubleshootings/shape_fill_transparency.md` |
| 발견일 | 2026-02-17 |

---

## 9. 확장 제어문자 크기 — WCHAR 단위 (바이트 아님)

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 6 (제어 문자), 표 62 (문단 텍스트) |
| 스펙 기술 | 확장 제어문자 "크기 = 8" |
| 실제 크기 | 8 **WCHAR** = 8 × 2바이트 = **16바이트** |
| 구조 (16바이트) | `코드(2B) + 컨트롤 타입(4B, ASCII) + 추가 정보(8B) + 코드 반복(2B)` |
| 컨트롤 타입 예시 | `' lbt'` → 'tbl '(표), `' osg'` → 'gso '(그리기), `'deqe'` → 'eqed'(수식) — little-endian 역순 |
| 검증 방법 | hwplib `ForParaText.java`: `return 16;`, `byte[] addition = new byte[12];` |
| 수정 파일 | `hwp_semantic/record_parser.py` |
| 참조 문서 | `troubleshootings/task_56_hwp_control_char_bytes.md` |
| 발견일 | 2026-01-06 |

---

## 10. 셀 제목 행(is_header) 비트 — HWP 5.0 미기재

| 항목 | 내용 |
|------|------|
| 스펙 위치 | revision 1.3 표 65 (문단 리스트 헤더), 셀 속성 |
| 스펙 기술 | **정의 없음** (HWP 5.0 스펙에 누락) |
| HWPML 3.0 스펙 | `Header` 속성으로 문서화: "제목 셀인지 여부, default=false" |
| 실제 비트 위치 | offset 4의 UINT32 속성 bit 18이며, 기존 모델의 `list_header_width_ref`(bytes 6-7)에서는 bit 2에 해당한다. |
| hwplib 매핑 | `ListHeaderPropertyForCell`: bit16=안여백지정, bit17=셀보호, **bit18=제목셀**, bit19=양식모드 |
| 동작 규칙 | `表.repeat_header=true` AND 행0에 `is_header=true` 셀이 있어야 제목행 반복 |
| 우리 코드에서의 추출 | `cell.is_header = (cell.list_header_width_ref & 0x04) != 0;` |
| 수정 파일 | `src/model/table.rs`, `src/parser/control.rs`, `src/renderer/layout.rs` |
| 참조 문서 | `troubleshootings/repeat_header_image_duplication.md` |
| 발견일 | 2026-02-10 |

**추가 조사 (2026-07-03, #1831)**: bytes 6-7 의 **상위 바이트(b7)** 에도 하위 바이트와
동형의 비트 패턴(0x01/0x04/0x05 — 안여백/제목셀 유사)이 코퍼스에 대량 존재한다
(452 통제셋 .hwp 에서 b7≠0 셀 5,639개 vs b6 의 제목셀 비트 103개, 한 셀에 양쪽
공존도 흔함). **인과 플립 실험 결과 한글 2022 는 b7 비트를 렌더링·UI(COM Header/
HasMargin) 모두에서 무시**하며, 재저장 시 원값 그대로 보존 재기록한다
(2448877=`samples/float-stack-defer.hwp` 실험, 패처 `tools/patch_cell_flags.py`).
결론: b7 은 레이아웃 불활성
보존 데이터 — is_header 추출은 현행 b6(bit 2) 기준이 옳고, rhwp 는
`list_header_width_ref` u16 원값 보존으로 라운드트립 요건을 이미 충족한다.

---

## 11. 단 정의(ColumnDef) 너비/간격 — 비례값 인코딩

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 140 (단 정의) |
| 스펙 기술 | 너비 값을 HWPUNIT 절대값으로 암시 |
| 실제 인코딩 | **비례값** — 합계가 32768(=2^15)이 되도록 비례 분배 |
| 변환 공식 | `실제값 = 비례값 / 합계(32768) × body_width` |
| 검증 데이터 | KTX.hwp: w0=13722, g0=590, w1=18456, g1=0 → 합계=32768. col0_width=13722/32768×79652=33363 HU=117.7mm (HWP 대화상자와 일치) |
| 바이트 순서 | 스펙: `[attr][spacing][widths...]`, 실제(hwplib): same_width=false → `[attr][attr2][w0+g0][w1+g1]...` |
| 1단 (#8406) | bit 12(너비 동일)가 꺼져 있으면 1단이어도 너비·간격 쌍 배치 `[attr][attr2][w0][g0]` 다. 한/글 2010 저장본 `samples/issue5057/21484591-gimcheon-sewage-ordinance.hwp` 3구역의 1단 레코드가 bit 12 off·쌍(w=32768, g=0)이고, bit 12 를 끈 채 너비 동일 배치 `[attr][spacing][attr2]` 로 저장한 1단은 한/글이 쌍으로 읽어 단 너비 0 으로 글자마다 줄을 바꾼다(PDF 편집 가져오기 1쪽 저장본이 한/글 2024 Print 5쪽). 한컴의 1단 쌍은 bit 12에 따라 읽고 쓴다. 이전 rhwp가 저장한 bit 12 off·12바이트 1단 본문은 기존 간격·구분선 배치로 읽고, 너비 쌍이 없으면 bit 12를 켜 기존 간격을 같은 너비 배치로 저장한다. 기본 단 정의(0단)는 간격·구분선 배치를 유지한다. |
| HWPML 3.0 차이 | HWPX에서는 Width, Gap이 HWPUNIT 절대값 |
| 수정 파일 | `src/parser/body_text.rs`, `src/model/page.rs`, `src/renderer/page_layout.rs`, `src/serializer/control.rs` |
| 참조 문서 | `troubleshootings/column_def_proportional_widths.md` |
| 발견일 | 2026-02-16 |

---

## 12. 쪽 번호 위치(PageNumberPos) — 교차 참조 오류

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 149 (쪽 번호 위치) → "속성(표 148 참조)" |
| 스펙 오류 | 표 148은 "홀/짝수 조정"(bit 0~1만 정의). **올바른 참조는 표 150** |
| 표 150 내용 | bit 0\~7: 번호 모양(format), bit 8\~11: 표시 위치(position) |
| 실제 영향 | 표 148을 참조하면 bit 0\~3만 사용 → position을 bit 4\~7로 오해 → position=0(없음)으로 잘못 판독 |
| 검증 데이터 | attr=0x00000500: 올바른 format=(0x500&0xFF)=0, position=(0x500>>8)&0x0F=**5**(가운데 아래) |
| 섹션 제목 불일치 | "글자 겹침" 섹션에 쪽 번호 속성(표 150)이 위치 — 표 번호가 2~3개 밀려 있음 |
| 수정 파일 | `src/parser/control.rs` |
| 참조 문서 | `troubleshootings/task_70_page_number_false_completion.md` |
| 발견일 | 2026-02-08 |

---

## 13. CommonObjAttr — prevent_page_break 필드 위치

| 항목 | 내용 |
|------|------|
| 스펙 위치 | revision 1.3 표 69 (개체 공통 속성) |
| 스펙 기술 | instance ID 뒤 INT32 쪽나눔 방지 on(1) / off(0), 이후 개체 설명문 길이 |
| 실제 구현 | 스펙과 같은 위치에 `prevent_page_break` 4바이트를 읽고 쓴다. |
| 위반 시 결과 | 이 필드를 생략하면 이후 모든 필드(개체 설명문 길이 + 데이터)의 오프셋이 4바이트 밀림 → 파일 구조 손상 |
| 수정 파일 | `src/serializer/control.rs`, `src/parser/control.rs`, `src/model/shape.rs` |
| 참조 문서 | `troubleshootings/picture_save_hancom_compatibility.md` §1 |
| 발견일 | 2026-02-15 |

---

## 14. CommonObjAttr attr bit 15~19 — 크기 기준 설정 필수

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 72 (공통 객체 속성) |
| 스펙 기술 | bit 15\~17: 오브젝트 폭 기준 (0=paper, 1=page, 2=column, 3=para, 4=absolute), bit 18\~19: 높이 기준 (0=paper, 1=page, 2=absolute) |
| 실제 해석 | 미설정(=0=paper)이면 한컴은 width/height를 **종이 대비 퍼센트**로 해석. 예: 42520 HU → 425.20% |
| 올바른 설정 | 그림 삽입 시 `(4 << 15) \| (2 << 18)` = width=absolute, height=absolute 명시 필요 |
| 수정 파일 | `src/wasm_api.rs` |
| 참조 문서 | `troubleshootings/picture_save_hancom_compatibility.md` §6 |
| 발견일 | 2026-02-15 |

---

## 15. SHAPE_COMPONENT ctrl_id — 그림은 "$pic"

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 86 (SHAPE_COMPONENT) |
| 스펙 기술 | 컨트롤 ID 필드 존재 (상세 값 미기재) |
| 실제 규칙 | 그리기 객체(GSO) = `"gso "` (0x67736F20), **그림(Picture) = `"$pic"` (0x24706963)** |
| 위반 시 결과 | 그림에 `"gso "`를 사용하면 한컴에서 이미지 미표시 |
| 수정 파일 | `src/serializer/control.rs`, `src/parser/tags.rs` |
| 참조 문서 | `troubleshootings/picture_save_hancom_compatibility.md` §2 |
| 발견일 | 2026-02-15 |

---

## 16. bin_data_id — 레코드 순번 (storage_id 아님)

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 이미지 참조 관련 |
| 스펙 기술 | bin_data_id의 정확한 의미 미기재 |
| 실제 의미 | **doc_info의 BinData 레코드 순번 (1-indexed)**. storage_id(CFB 파일명 번호)와는 별개 |
| 혼동 원인 | 대부분의 HWP 파일에서 storage_id가 1부터 순차 할당되어 순번과 우연히 일치 |
| 올바른 접근 | `bin_data_content[(bin_data_id - 1) as usize]` — 배열 인덱스로 접근 |
| native bridge API | `ImageNode.bin_data_id`는 1-based 참조값이고, `DocumentCore::get_bin_data(index)`의 `index`는 0-based `bin_data_content` 배열 인덱스다. 따라서 render tree의 `bin_data_id`로 조회할 때는 보통 `get_bin_data((bin_data_id - 1) as usize)`를 호출한다. |
| 위반 시 결과 | storage_id가 비순차인 파일(예: Worldcup_FIFA2010_32.hwp)에서 잘못된 이미지 매핑 |
| 수정 파일 | `src/renderer/layout.rs` (6곳), `src/wasm_api.rs` (1곳) |
| 참조 문서 | `troubleshootings/bin_data_id_index_mapping.md` |
| 발견일 | 2026-02-17 |

---

## 17. ShapeComponent 파싱 순서 — 그림자 정보(shadow info)

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 86~87 (SHAPE_COMPONENT) |
| 스펙 기술 | 채우기(fill) 이후의 데이터에 대한 **기술 없음** |
| 실제 순서 | `commonPart → lineInfo → fillInfo → shadowInfo(16B) → instid → skip → transparent` |
| shadow info 구조 | `shadow_type(u32) + shadow_color(u32, COLORREF) + offset_x(i32) + offset_y(i32)` = 16바이트 |
| 오파싱 시 결과 | 그림자 16바이트를 글상자 마진(8바이트)으로 읽으면 이후 필드 전부 오정렬 |
| hwplib 참조 | `ForShapeComponent.java` `shadowInfo()` 메서드 |
| 수정 파일 | `src/parser/control.rs` |
| 참조 문서 | `troubleshootings/shape_fill_transparency.md` §2차 원인 |
| 발견일 | 2026-02-17 |

---

## 18. 필드 CTRL_HEADER — memo_index 필드 미기재

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 154 (필드 컨트롤 CTRL_HEADER) |
| 스펙 기술 | `ctrl_id(4) + properties(4) + extra_properties(1) + command_len(2) + command(가변) + field_id(4)` — field_id 이후 **기술 없음** |
| 실제 구현 | field_id 이후에 **4바이트** 존재 (hwplib에서 `memoIndex`로 명명했으나, 실제로는 DocInfo의 **MemoShape 레코드 참조 인덱스**) |
| 필드 의미 | "메모 달기" 기능이 사용된 필드에서 해당 메모의 MemoShape ID를 가리킴. ClickHere(누름틀) 필드에서는 항상 0. hwplib의 `IDMappings.memoShapeCount`, `MemoShape` 레코드와 연동 |
| 위반 시 결과 | 4바이트 미직렬화 → 한컴에서 CTRL_HEADER 크기 불일치 → 누름틀 안내문이 빈 문자열로 보임 |
| 검증 방법 | hwplib `CtrlHeaderField.java`: `memoIndex = sr.readSInt4()`, `IDMappings.memoShapeCount`, 한컴 저장 파일과 바이트 비교 |
| hwplib 직렬화 | `ForControlField.java` 52~56행: `FIELD_UNKNOWN`이면 `memoIndex` 값 기록, **그 외 모든 필드 타입은 0으로 4바이트 기록**. 즉, hwplib도 이 4바이트를 항상 직렬화함 |
| hwplib 한계 | command 문자열을 있는 그대로 읽고 쓰기만 함. 내부의 `Direction:/HelpState:/Name:` 파싱·수정 기능 없음 → 누름틀 안내문/메모/이름 편집 불가 |
| 수정 파일 | `src/model/control.rs`, `src/parser/control.rs`, `src/serializer/control.rs` |
| 발견일 | 2026-03-15 |

---

## 19. 누름틀 메모 내용(M) 저장 위치 — command 문자열 내 HelpState

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 154 (필드 컨트롤), HWP 3.0 HWPML 스펙 §10.1.5 |
| 스펙 기술 | 누름틀의 메모(도움말) 저장 방식에 대한 **기술 없음** |
| 실제 구현 | command 문자열 내 `HelpState:wstring:N:텍스트` 패턴으로 저장 |
| command 전체 구조 | `Clickhere:set:{len}:Direction:wstring:{n}:{안내문} HelpState:wstring:{n}:{메모} Name:wstring:{n}:{이름} ` |
| 주의사항 | 각 wstring 값 뒤에 **공백 1개를 반드시 유지**해야 함. trim_end() 호출 시 한컴에서 안내문이 빈 문자열로 인식됨 |
| HWP 3.0 참조 | §10.1.5: "문자열 #3에 상황선에 표시할 도움말, 문자열 #2에 입력할 내용의 안내문" |
| 검증 방법 | field-01-memo.hwp: `HelpState:wstring:43:회사명은 회사이름입니다...` |
| 수정 파일 | `src/model/control.rs` (`guide_text()`, `memo_text()`, `build_clickhere_command()`) |
| 발견일 | 2026-03-15 |

---

## 20. 누름틀 필드 이름 — CTRL_DATA에 저장

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 154 (필드 컨트롤), HWP 3.0 HWPML 스펙 §8.8 |
| 스펙 기술 | 필드 이름의 저장/업데이트 메커니즘에 대한 **기술 없음** |
| 실제 구현 | CTRL_DATA 레코드에 ParameterSet(id=0x021B) → ParameterItem(id=0x4000, type=String)으로 저장 |
| command 내 Name: | command 문자열에도 `Name:wstring:N:이름`이 존재하지만, **한컴은 필드 이름 변경 시 command를 재구축하지 않음** — CTRL_DATA의 이름만 갱신 |
| 우선순위 | ① CTRL_DATA name → ② command Name: → ③ command Direction: (폴백) |
| HWP 3.0 참조 | §8.8: 추가 정보 블록에 "누름틀 필드 번호 + 필드 이름"으로 별도 저장 |
| 수정 파일 | `src/model/control.rs` (`field_name()`), `src/parser/control.rs`, `src/wasm_api.rs` |
| 발견일 | 2026-03-15 |

---

## 21. 필드 properties bit 15 — 초기 상태 여부

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 155 (필드 속성) |
| 스펙 기술 | "bit 15: 필드 내용이 수정되었는지 여부" (상세 동작 미설명) |
| 실제 동작 | bit 15 == 0: **초기 상태** (사용자 미입력). 한컴은 메모 추가 등 동작 시 안내문 텍스트를 필드 값으로 삽입하지만 bit 15는 0 유지 → 안내문으로 취급 |
| HWP 3.0 대응 | §10.1.5 바이너리 데이터: "bit 0: 사용자가 내용을 입력하지 않은 초기 상태인지 여부 (1=초기 상태)" |
| 렌더링 규칙 | bit 15 == 0이고 필드 값이 안내문과 동일 → 안내문으로 표시 (빨간 기울임). 클릭 시 텍스트 삭제하여 빈 필드화 |
| 검증 데이터 | field-01-memo.hwp: properties=0x00000001(bit 15=0), 필드 값="여기에 입력"=안내문 → 초기 상태 |
| 수정 파일 | `src/document_core/commands/document.rs` (`clear_initial_field_texts()`), `src/renderer/layout/paragraph_layout.rs` |
| 발견일 | 2026-03-16 |

---

## 22. control_mask — TAB·FIELD_END·LINE_BREAK 비트 누락 주의

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 60 (문단 헤더) |
| 스펙 기술 | "컨트롤 마스크" (어떤 제어문자를 포함해야 하는지 미설명) |
| 실제 규칙 | PARA_TEXT에 존재하는 **모든** 제어문자의 비트를 포함해야 함. controls 배열의 확장 제어문자뿐 아니라 TAB(0x0009), FIELD_END(0x0004), LINE_BREAK(0x000A)도 해당 |
| 비트 매핑 | `bit 3` = FIELD_BEGIN(0x0003), `bit 4` = FIELD_END(0x0004), `bit 9` = TAB(0x0009), `bit 10` = LINE_BREAK(0x000A) |
| 위반 시 결과 | TAB/FIELD_END 비트 누락 → 한컴 2010 비정상 종료 (한컴 2020은 관대) |
| 검증 방법 | 한컴 저장 파일의 PARA_HEADER control_mask와 바이트 비교. 예: 원본 0x00000218, 누락 시 0x00000008 |
| 수정 파일 | `src/serializer/body_text.rs` (`compute_control_mask()`) |
| 참조 | 본 문서 §7과 관련되나, §7은 확장 제어문자만 다룸. 이 항목은 인라인 제어문자까지 포함하는 확장 규칙 |
| 발견일 | 2026-03-15 |

---

## 23. PARA_TEXT 직렬화 — FIELD_BEGIN/FIELD_END 순서

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 62 (문단 텍스트) |
| 스펙 기술 | 확장 제어문자의 배치 순서에 대한 **기술 없음** |
| 실제 규칙 | 필드 컨트롤은 `FIELD_BEGIN(0x0003)` + 필드 내용 + `FIELD_END(0x0004)` 순서로 감싸야 함. 빈 필드(안내문만 표시)의 경우 FIELD_BEGIN 직후 FIELD_END |
| trailing FIELD_END | 필드 범위가 문단 텍스트 끝까지인 경우, FIELD_END는 해당 FIELD_BEGIN 컨트롤 **직후**에 배치 (다른 컨트롤보다 앞) |
| 위반 시 결과 | FIELD_END가 FIELD_BEGIN 앞에 오거나 다른 컨트롤 뒤에 밀리면 한컴에서 필드 범위 인식 실패 |
| 수정 파일 | `src/serializer/body_text.rs` (`trailing_end_after_ctrl` HashMap) |
| 발견일 | 2026-03-15 |

---

## 24. TAB 확장 데이터 — 7 code unit 보존 필수

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 62 (문단 텍스트) |
| 스펙 기술 | TAB(0x0009) 확장 제어문자 "크기 = 8" (내부 구조 미기재) |
| 실제 구조 | TAB 코드(2B) + **7개 추가 code unit(14B)** = 16바이트. 추가 데이터에 탭 너비/종류 등 정보 포함 |
| 라운드트립 규칙 | 파싱 시 7개 code unit을 보존하고, 직렬화 시 그대로 복원해야 함. 0으로 채우면 한컴에서 탭 간격이 틀어짐 |
| 수정 파일 | `src/model/paragraph.rs` (`tab_extended`), `src/parser/body_text.rs`, `src/serializer/body_text.rs` |
| 발견일 | 2026-03-15 |



## 25. 문단 번호의 시작과 이어 가기

| 항목 | 내용 |
|------|------|
| 사양 위치 | HWP 5.0 revision 1.3 표 38(문단 번호), 표 43·44(문단 모양과 수준), 표 143·144(자동 번호와 새 번호 지정) |
| 저장 정보 | 문단 모양이 가리키는 번호 정의 ID와 각 수준의 시작 번호 |
| 한컴 도움말 | `format/numberbullet/numberbullet(new_number).htm` |
| 검증 파일 | `samples/para-head-num.hwp`, `samples/para-head-num-2.hwp`, `samples/issue10073/numbering-5024-start-26.hwp` |
| 발견일 | 2026-03-19 |
| 보완일 | 2026-12-13 (#10073, PR #10241) |

### 저장 메커니즘

문단 번호 목록은 문단 모양의 `numbering_id`로 구별한다. HWPX에서는
`hh:heading/@idRef`가 번호 정의를 가리킨다. 시작 방식 자체를 저장하는 별도 필드는 없다.

| 시작 방식 | 저장·표시 동작 |
|----------|----------------|
| 앞 번호 목록에 이어 | 직전 번호 문단과 같은 ID를 사용해 해당 수준의 번호를 잇는다. |
| 새 번호 목록 시작 | 새 번호 정의를 가리킨다. 지정값은 그 정의의 해당 수준에 기록한다. |
| 이전 번호 목록에 이어 | 중간에 다른 목록이 끼어도 이전 ID로 복귀해 해당 계수기를 이어 간다. |

표 38에서 5.0.2.5 이전 문단 번호 레코드는 7수준 정보 뒤의 `UINT16` 시작 번호에서
끝난다. 한컴 2020 인쇄에서 0·1은 1부터, 26은 26부터 표시됐다. 수준별 시작 번호 배열이
없으면 첫 수준에 이 규칙을 적용하고 나머지 수준은 1부터 센다. 배열이 있으면 각 수준의
저장값을 사용한다. HWPX의 정의 시작값은 `hh:numbering/@start`에, 수준별 시작값은
`hh:paraHead/@start`에 들어간다.

표 144의 새 번호 지정 제어 `nwno`가 참조하는 표 143의 번호 종류는 쪽·각주·미주·그림·표·수식이다.
이 제어의 값을 문단 목록의 시작 번호로 쓰지 않는다.

### 렌더링과 편집

`NumberingState`는 수준별 순번과 명시적으로 재시작한 값을 목록 ID별로 기억한다.
새 ID의 첫 문단에서는 상위 수준을 물려받고 현재 수준과 하위 수준을 초기화한다.
계수기를 한 칸 전진한 뒤 해당 수준의 시작값을 한 번만 적용한다. 상위 수준을 진행하면
하위 수준의 순번과 명시적 시작값을 초기화한다.

본문 명령 `set_numbering_restart_native`는 앞 목록 연결(0)과 이전 목록 복귀(1)에 기존 ID를 쓴다.
새 목록 시작(2)에서는 번호 정의를 복제하고 현재 문단부터 같은 목록이 이어지는 범위의
문단 모양을 바꾼다. `get_para_properties_at_native`는 이전에 나온 ID와 정의의 수준별
시작값을 조회한다.

### 한컴 2020 인쇄 대조 (#10241)

첫 수준이 26부터 시작하는 공개 표본을 바탕으로 두 번째 번호 정의의 시작값과 문단 참조를
바꾼 네 문단짜리 HWPX를 인쇄했다. 첫째 수준은 숫자, 둘째 수준은 가나다 순서다.
수준은 문단 모양의 0 기반 값으로 적었다.

| 문단별 번호 ID | 문단별 수준 | 두 번째 정의의 1·2수준 시작값 | 표시 순서 |
|---|---|---|---|
| 1, 2, 2, 2 | 0, 0, 0, 0 | 1, 1 | 26. 1. 2. 3. |
| 1, 2, 2, 2 | 0, 0, 0, 0 | 9, 1 | 26. 9. 10. 11. |
| 1, 2, 2, 2 | 0, 0, 0, 0 | 26, 1 | 26. 26. 27. 28. |
| 1, 2, 1, 1 | 0, 0, 0, 0 | 9, 1 | 26. 9. 27. 28. |
| 1, 2, 2, 2 | 0, 0, 1, 0 | 9, 1 | 26. 9. 가. 10. |
| 1, 2, 2, 1 | 0, 1, 1, 0 | 26, 9 | 26. 자. 차. 27. |

[PR #10241 검토와 인쇄 대조 기록](../pr/archives/pr_10241_review.md)

### 검증 예시 (para-head-num-2.hwp)

```
id=3 level=1 → counter[1]=1 → "가."   (새 번호 시작: 첫 등장)
id=3 level=1 → counter[1]=2 → "나."   (앞 번호 이어: 같은 id)
id=2 level=1 → counter[1]=1 → "가."   (새 번호 시작: id=2 첫 등장 → 리셋)
id=3 level=1 → counter[1]=3 → "다."   (이전 번호 이어: id=3 히스토리 [2] 복원 → +1)
id=4 level=1 → counter[1]=1 → "1."    (새 번호 시작: id=4 첫 등장 → 리셋, 다른 format)
id=4 level=1 → counter[1]=2 → "2."    (앞 번호 이어: 같은 id)
```


---

## 26. 표 CTRL_HEADER — Shape와 동일한 CommonObjAttr 구조

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 72 (공통 객체 속성), 표 79 (표 컨트롤) |
| 스펙 기술 | CommonObjAttr는 Shape/GSO 개체에 대해서만 기술. **표(tbl) 컨트롤의 CTRL_HEADER ctrl_data 구조는 미기재** |
| 실제 구현 | 표의 CTRL_HEADER ctrl_data는 **Shape/GSO와 동일한 CommonObjAttr 구조** 사용 |
| hwplib 검증 | `ForControlTable.java` line 62: `ForCtrlHeaderGso.read(table.getHeader(), sr)` — Shape와 동일한 reader 호출 |
| CommonObjAttr 구조 | `attr(u32) + vertical_offset(u32) + horizontal_offset(u32) + width(u32) + height(u32) + z_order(i32) + margin(i16×4) + instance_id(u32) + ...` |
| 이전 오류 | ctrl_data[0..4]를 표 전용 attr로, ctrl_data[4..]를 위치 데이터로 임의 해석 → 좌표 오프셋 4바이트 밀림 |
| 영향 범위 | `treat_as_char`, `text_wrap`, `vert_rel_to`, `horz_rel_to`, `vertical_offset`, `horizontal_offset` 등 표의 배치 속성 전체 |
| 수정 파일 | `src/parser/control.rs`, `src/renderer/layout/table_layout.rs`, `src/renderer/pagination/engine.rs`, `src/renderer/layout.rs` |
| 발견일 | 2026-03-19 |

### 표 배치 관련 추가 수정

InFrontOfText(글앞으로, text_wrap=3) / BehindText(글뒤로, text_wrap=2) 표는 **공간을 차지하지 않는 플로팅 개체**이다.

### CommonObjAttr text wrap 비트 실측 정정

`CTRL_HEADER`의 CommonObjAttr `bit 21..23`은 한컴/HWP5 실측과 PR #1015 `samples/test-image.hwp`/`samples/test-image.hwpx` fixture 기준으로 다음처럼 파싱한다.

| bits | rhwp IR | 한컴 UI 진단 라벨 |
|------|----|--------------|
| 0 | `Square` | 어울림 |
| 1 | `TopAndBottom` | 자리차지 |
| 2 | `BehindText` | 글뒤로 |
| 3 | `InFrontOfText` | 글앞으로 |

기존 스펙 표처럼 `1=Tight`, `2=Through`, `3=TopAndBottom`, `4=BehindText`, `5=InFrontOfText`로 읽으면 HWP5 원본의 저장값과 맞지 않는다. `test-image.hwp`는 각 배치 방식을 별도 페이지/문단의 단일 그림으로 저장한 fixture이며, control record 순서와 문단 라벨 순서는 `TopAndBottom(자리차지) → Square(어울림) → InFrontOfText(글앞으로) → BehindText(글뒤로)`이다.

같은 fixture의 `글자처럼 취급` 그림은 `treat_as_char=true`이고, wrap bits/HWPX `textWrap` 값은 `BehindText`로 남아 있다. 이 경우 사용자 UI의 핵심 속성은 wrap 라벨이 아니라 **글자처럼 취급** 플래그이므로, 진단기는 `배치: 글뒤로, 글자처럼=true`처럼 raw wrap과 TAC 플래그를 함께 표시해야 한다. HWPX의 `TIGHT`/`THROUGH`는 별도 XML 값으로 보존될 수 있으나, HWP5 CommonObjAttr 저장/파싱에서는 현재 `Square` 계열로 축약한다.

한컴 도움말의 “본문과의 배치” 설명 기준으로 `어울림`은 개체와 본문이 같은 줄을 나누어 쓰되 서로 자리를 침범하지 않도록 배치하는 의미이며, `자리 차지`와 별도 의미다. 따라서 HWP5 `Square/어울림` 그림은 `LINE_SEG`가 저장한 좁은 줄폭과 첫 wrap 줄의 `vertical_pos`를 함께 따라야 하고, `TopAndBottom/자리차지`로 강제 변환하지 않는다.

- **Pagination**: Shape처럼 `PageItem::Shape`로 수집 (높이 차지 없음)
- **Layout**: shapes pass에서 `layout_table` 호출하여 paper 기준 절대 좌표에 렌더링

| 기준 | Paper 수평 위치 | Paper 수직 위치 |
|------|----------------|----------------|
| ref 원점 | x=0.0 (종이 왼쪽) | y=0.0 (종이 상단) |
| 오프셋 | `common.horizontal_offset` (HWPUNIT) | `common.vertical_offset` (HWPUNIT) |

### 검증 데이터 (table-ipc.hwp)

| 표 | 한컴 속성 | 파싱 결과 |
|----|----------|----------|
| Table[3] | 종이/왼쪽/15mm, 종이/위/49mm, 68×5mm | Paper/4252=15mm, Paper/13890=49mm, 19276×1417 ✓ |
| Table[4] | 종이/왼쪽/15mm, 종이/위/54mm, 266.8×128mm | Paper/4252=15mm, Paper/15307=54mm, 75628×36288 ✓ |

---

## 27. PrvImage 스트림 — PNG 포맷 미기재

| 항목 | 내용 |
|------|------|
| 스펙 위치 | PrvImage 스트림 설명 |
| 스펙 기술 | 미리보기 이미지 (BMP 또는 GIF) |
| 실제 구현 | 최신 한컴 오피스 버전에서는 **PNG 포맷**으로 PrvImage를 저장 |
| 검증 방법 | biz_plan.hwp의 PrvImage 스트림 매직 바이트: `89 50 4E 47` (PNG 시그니처) |
| 검증 데이터 | biz_plan.hwp: PNG 724×1024, 12,097 bytes / shift-return.hwp: GIF 177×250, 1,264 bytes |
| 추정 | 구 버전에서는 GIF(확인됨), 최신 버전에서는 PNG로 변경. BMP 사용 사례는 미확인 |
| 대응 | `detect_image_format()`에서 PNG(`\x89PNG`) → BMP(`BM`) → GIF(`GIF`) 순으로 감지 |
| 수정 파일 | `src/parser/mod.rs`, `src/model/document.rs` |
| 발견일 | 2026-04-09 |

---

## 28. CFB 디렉토리 섹터 — FAT 체인 순회 미기재

| 항목 | 내용 |
|------|------|
| 스펙 위치 | HWP 5.0 파일 구조 — Compound File (OLE2) 설명 |
| 스펙 기술 | "Compound File에 대한 접근 방법은 OLE 관련 자료 또는 MSDN을 참고" (구체적 구현 미기재) |
| 실제 구현 | OLE2 표준에 따르면 디렉토리 엔트리도 데이터 스트림과 동일하게 FAT 체인으로 여러 섹터에 걸칠 수 있음. 한컴이 생성한 HWP 파일에서 실제 발생함 |
| 검증 방법 | shift-return.hwp: PrvImage 디렉토리 엔트리가 [17]번에 위치 (첫 번째 디렉토리 섹터는 512바이트 = 4개 엔트리만 수용) |
| 검증 데이터 | 첫 번째 디렉토리 섹터(sector 0): 엔트리 [0]~[3] / 이후 FAT 체인으로 연결된 섹터들: 엔트리 [4] 이상 |
| 추정 | 파일 크기가 크거나 BinData 등 스트림이 많을수록 디렉토리 엔트리가 증가하여 첫 번째 섹터를 초과할 가능성 높음 |
| 대응 | 헤더 offset 48의 dirStartSector에서 출발하여 FAT 체인(`0xFFFFFFFE` 종료)을 따라 모든 디렉토리 섹터 순회 |
| 수정 파일 | `rhwp-chrome/sw/thumbnail-extractor.js` (`extractPrvImage()` 함수) |
| 발견일 | 2026-04-12 |

---

## 29. SectionDef.flags — hide_master_page 비트 위치

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 142 (구역 정의 속성), HWP5 스펙 §4.2.10.1 |
| 스펙 기술 | 구역정의 속성 비트 필드 |
| 실제 비트 | **bit 2 (0x0004) = "바탕쪽 감춤(첫쪽)"** |
| 잘못된 구현 | 기존 코드는 bit 10 (0x0400) 으로 읽음 → 항상 `hide_master_page=false` |
| 위반 시 결과 | flags bit 2 가 SET 된 문서의 첫쪽에 바탕쪽이 본문 표 header 와 중복 렌더되어 텍스트가 두 번 그려지고, 좌측 바탕쪽 글상자가 우측 단(column) 본문을 가림 |
| 검증 데이터 | 21_언어_기출_편집가능본.hwp(`flags=0xC0080004`), exam_kor.hwp(`0xC0000004`), exam_eng.hwp(`0xC0000004`) — bit 2 SET ✓ / exam_math.hwp(`0x20000000`) — bit 2 unset, 영향 없음 |
| 추출 공식 | `hide_master_page = (sd.flags & 0x0004) != 0;` |
| 잠재 위험 | 다른 hide 비트들 (header/footer/border/fill/page_num) 도 오프셋 어긋남 가능성. 별도 이슈 후보 |
| 수정 파일 | `src/parser/body_text.rs:549` (읽기), `src/document_core/queries/rendering.rs:166` (쓰기) |
| 참조 문서 | `troubleshootings/master_page_hide_first_page.md` (예정) — Task #304/PR #305 |
| 기여자 | [@planet6897](https://github.com/planet6897) (Jaeuk Ryu) — 발견·수정·검증 |
| 발견일 | 2026-04-25 |

---

## 30. TabDef.position — 명시적 정지와 자동 우측 탭을 구분한다

**2026-10-26 정정:** 기존 KTX 사례의 셀 우단 보정을 모든 RIGHT+leader에
일반화한 설명은 편람의 독립 Print 반례로 기각했다. 공식 사양 자체의 오류가 아니라
프로젝트 설명본의 과도한 일반화이며 원문 사양은 수정하지 않는다.

| 항목 | 내용 |
| --- | --- |
| 사양 위치 | HWP5 §4.2.7 표 36·37 |
| 공식 계약 | 탭 위치·종류·채움은 각각의 필드다. 자동 우측 탭 유무도 별도 속성이다. |
| 독립 반례 | 편람 280쪽의 `\t285`·`\t286`은 자동 우측 탭이 꺼져 있고 명시적 정지가 셀 우단 안에 있다. 실제 한컴 Print는 그 정지에 쪽번호를 맞춘다. |
| 잘못된 일반화 | 리더가 있다는 이유로 유효한 명시적 정지를 셀 우단으로 덮어쓰면 쪽번호가 원본보다 오른쪽으로 이동한다. |
| 소비 계약 | 단 안의 명시적 정지는 보존한다. 더 좁은 셀 밖의 정지는 기존 가용 프레임 계약을 따른다. 자동 우측 탭·저장 전진·교차 런의 정렬 단위도 구분한다. |
| 실제 진단 | 같은 source의 Native paint에서 원본 정지를 소비하면 편람 280쪽 미대응이 164→0픽셀이다. 제품 구현의 최종 검증과 구분한다. |
| 원 해결 추적 | Task #279·PR #282, Task #874·PR #1021, 공통 측정 통합 `b9075217cc` |
| 현재 계획 | [같은 런의 오른쪽 탭](../plans/archives/issue_8153_inline_right_tab_20261026.md) |

공식 단위·속성·원본 저장값을 우선하고 같은 원본의 독립 출력으로 적용 범위를 확인한다.
개별 문서에서 필요한 프레임 보정을 사양의 모든 탭에 적용되는 규칙으로 승격하지 않는다.

---

## 31. PAGE_BORDER_FILL 위치 기준 — HWP3 보정과 HWP5/HWPX 계약을 혼합하면 회귀 발생

| 항목 | 내용 |
|------|------|
| 스펙 위치 | 표 136 (쪽 테두리/배경 속성), `HWPTAG_PAGE_BORDER_FILL.attr bit 0` |
| 스펙 기술 | bit 0 `0=본문 기준`, `1=종이 기준` |
| OWPML 대응 | `hp:pageBorderFill@textBorder`: `CONTENT=본문 기준`, `PAPER=종이 기준` |
| 한컴 UI 관찰 | 한컴 에디터 UI에서는 HWP5/HWPX export 파일의 쪽 테두리 기준이 "쪽 기준"으로 표시될 수 있음. 이 UI 용어는 `CommonObjAttr::Page`와 같은 일반 개체 위치 기준이 아니며, `PAGE_BORDER_FILL`의 위치 기준 문맥에서 별도로 해석해야 한다. |
| 회귀 이력 | PR #956(`@jangster77`)은 HWP5/HWPX 다수 샘플 실측을 근거로 page border outline을 paper-based로 강제해 #952 회귀를 수정했다. 이후 Task #987에서 HWP3 sample16의 body 기준 정합을 맞추며 공통 렌더러가 다시 `attr bit0`을 존중하도록 바뀌었고, 이 과정에서 PR #956 계열 정합이 회귀될 위험이 생겼다. |
| 실제 문제 | HWP3 전용 보정과 HWP5/HWPX의 `PAGE_BORDER_FILL` 렌더링 계약을 하나의 `paper_based = (attr & 0x01) != 0` 로 처리하면 어느 한쪽이 깨진다. |
| 구현 원칙 | HWP3 parser가 필요한 호환성 힌트를 만들더라도, HWP5/HWPX page border 렌더링 계약과 섞지 않는다. `PageBorderFill`에 포맷 출처 또는 명시적 기준 enum을 추가해 HWP3 body 기준 보정과 HWP5/HWPX paper-based 렌더링을 분리해야 한다. |
| 주의 사항 | `PAGE_BORDER_FILL`의 "쪽/종이/본문" 용어와 `CommonObjAttr`의 `Paper/Page/Para/Column` 기준은 같은 이름을 쓰더라도 같은 계층의 계약이 아니다. 특히 한컴 UI의 "쪽 기준" 표시를 `CommonObjAttr::Page`로 단순 매핑하면 안 된다. |
| 관련 코드 | `src/renderer/layout.rs::build_page_borders`, `src/renderer/layout.rs::page_number_baseline_y`, `src/parser/hwp3/mod.rs` |
| 관련 문서 | `mydocs/pr/archives/pr_956_review.md`, `mydocs/report/task_m100_987_report.md`, `mydocs/working/task_m100_987_stage2.md` |
| 발견일 | 2026-05-19 |

### 권장 구조

현재 `PageBorderFill`은 `attr` raw 값만 보존하므로, 렌더러가 포맷별 의미 차이를 판단하기 어렵다.
다음과 같이 명시적인 계약 계층을 추가하는 방향이 안전하다.

```text
PageBorderFillBasis:
  - Hwp5HwpxPaperOutline
  - Hwp3BodyOutline
  - RawAttrFallback
```

또는 같은 의미를 담는 별도 hint 필드를 두어도 된다. 핵심은 HWP3 sample16을 위해 도입한 body 기준
보정이 HWP5/HWPX page border의 paper-based 정합을 다시 깨지 않도록 하는 것이다.

---

## EQEDIT (HWPTAG_EQEDIT) — `baseline` 과 `version_info` 사이 UINT2 zero 필드 누락

### 스펙 문제

`mydocs/tech/한글문서파일형식_5.0_revision1.3.md` 의 표 105 (수식 개체 속성) 가
EQEDIT record 의 byte order 를 다음과 같이 정의:

| 자료형 | 길이 | 설명 |
|--------|------|------|
| UINT32 | 4 | 속성 (스크립트 범위) |
| WORD | 2 | 스크립트 길이 |
| WCHAR array | 2×len | 글 수식 스크립트 |
| HWPUNIT | 4 | 수식 글자 크기 |
| COLORREF | 4 | 글자 색상 |
| INT16 | 2 | base line |
| WCHAR array | 2×len | 수식 버전 정보 |
| WCHAR array | 2×len | 수식 폰트 이름 |

→ baseline (INT16) 직후 바로 version_info 의 length 필드 (WORD) 가 오는 구조.

### 실제 데이터

`samples/math-001.hwp` 의 EQEDIT raw payload 분석:

```
0058: 4C 04 00 00       letter_size = 1100
      00 00 00 00       color = 0
      5D 00             baseLine = 93
      00 00             ← 스펙 표 105 누락! (UINT16 zero)
      13 00             version_info length = 19
      [Equation Version 60]
      07 00             font_name length = 7
      [HYhwpEQ]
```

baseline 과 version_info length 사이에 **UINT16 zero (2 byte)** 가 위치.

### hwplib 정합

```java
// hwplib/src/main/java/kr/dogfoot/hwplib/reader/bodytext/paragraph/control/eqed/ForEQEdit.java
eqEdit.setBaseLine(sr.readSInt2());
eqEdit.setUnknown(sr.readUInt2());        // ← 스펙 누락 영역
eqEdit.getVersionInfo().setBytes(sr.readHWPString());
eqEdit.getFontName().setBytes(sr.readHWPString());
```

hwplib 가 spec 누락 영역을 `unknown` UINT2 로 정확 처리. write 측도 동일 (`writeUInt2`).

### 누락 시 증상

UINT2 zero 를 read 하지 않으면 `[00 00]` 이 version_info length 로 오인되어:
- 첫 string = "" (length 0)
- 둘째 string = "Equation Version 60" (그 다음 `[13 00]` 을 length 19 로 읽음)

→ (version_info, font_name) 자리값 **swap**. 한컴이 잘못된 byte align 으로 후속
record (PARA_TEXT 등) 를 읽어 **본문 텍스트 미표시** (수식만 보임).

### 정정 (Task #1061)

- `src/model/control.rs::Equation` 에 `unknown: u16` 필드 추가
- `src/parser/control.rs::parse_equation_control` — baseline 후 `read_u16()` 추가
- `src/serializer/control.rs::serialize_equation_control` — baseline 후 `write_u16(eq.unknown)` 추가

### 관련 commits

Task #1061 (2026-05-22).

### 메모리 룰

- `feedback_diagnosis_layer_attribution` — EQEDIT raw byte 직접 분석으로 본질 정확 식별
- `reference_hwp2hwpx_library` — hwplib 권위 자료가 spec errata 의 결정적 근거

---

## 31. CommonObjAttr bit 13 — 한컴 UI `쪽 영역 안으로 제한`과 HWPX `flowWithText`

### 현상

한컴 개체 속성 대화상자의 `쪽 영역 안으로 제한` 체크박스는 HWP5 스펙 표 70의
CommonObjAttr `bit 13`에 대응한다. HWPX에서는 같은 값이 `<hp:pos flowWithText="1|0">`
속성으로 저장된다.

### 기준 샘플

- `samples/ta-pic-001-r-쪽영역안제한.hwp(x)`: 첫 번째 그림 `flowWithText=true`
- `samples/ta-pic-001-r-쪽영역안제한no.hwp(x)`: 첫 번째 그림 `flowWithText=false`

HWP5 `hwp5-anchor-trace` 결과도 첫 번째 그림 `CTRL_HEADER`에서 각각
`properties=0x002a2210`(bit 13 on), `properties=0x002a0210`(bit 13 off)로 갈린다.

### 정정

- `flowWithText`라는 HWPX 이름은 한컴 UI 의미와 직관적으로 맞지 않는다.
- rhwp 내부 IR은 `CommonObjAttr::flow_with_text`로 저장하되, 사용자-facing JSON/UI에서는
  한컴 UI 명칭에 맞춰 `restrictInPage`로 노출해야 한다.
- 이 값이 켜지면 한컴 UI에서 `서로 겹침 허용`은 비활성/false 취급된다.
- HWPX picture serializer는 `flowWithText`를 고정값으로 쓰지 말고 `CommonObjAttr::flow_with_text`
  값을 그대로 직렬화해야 한다.
- 렌더링 의미는 한컴 도움말의 `쪽 영역 안으로 제한` 설명을 따른다. 세로 위치 기준이
  `문단`인 개체가 편집 가능한 쪽 영역의 위/아래 끝을 벗어나면 개체를 다음 쪽으로 넘겨야
  하며, 표 셀 내부의 자리 차지 그림도 이 값이 켜져 있을 때만 개체의 세로 오프셋과 높이를
  행/셀 높이 흐름에 반영한다.

---

## 32. ParaShape attr1 bit 28/29 — HWPX `hh:border connect/ignoreMargin`

### 현상

한컴 문단 모양 대화상자의 `문단 테두리 연결`은 두 개 이상의 연속 문단을 하나의
문단 테두리로 연결하는 설정이다. HWP5에서는 `HWPTAG_PARA_SHAPE` 속성1의 bit 28에
저장되고, `문단 여백 무시`는 bit 29에 저장된다.

HWPX에서는 같은 값이 `<hh:paraPr>` 아래 `<hh:border>`의 `connect="1|0"` 및
`ignoreMargin="1|0"` 속성으로 저장된다.

### 기준 샘플

- `samples/[2027] 온새미로 1 본교재.hwp(x)` 6쪽 지문 박스 문단
- HWPX 원본 `paraPr`의 `<hh:border connect="1" ignoreMargin="1">`
- HWP5/HWPX 파싱 후 ParaShape `attr1` bit 28/29 on

### 정정

- Studio 문단 모양 속성 JSON은 `borderConnect`, `borderIgnoreMargin`을 노출해야 한다.
- 문단 모양 수정 명령은 위 값을 ParaShape attr1 bit 28/29에 반영해야 한다.
- HWPX serializer는 `connect`/`ignoreMargin`을 고정 `0`으로 쓰지 말고 ParaShape attr1
  bit 28/29에서 출력해야 한다.

---

## 33. HWPX `breakNonLatinWord` — 열거명 설명과 한컴 실동작 반전

### 현상

문단 모양의 한글 줄 나눔 단위는 HWP5 `ParaShape.attr1` bit 7에 저장된다. HWP5 스펙의
계약은 `0=어절`, `1=글자`이며, 이 값은 한컴 실동작과 일치한다.

반면 HWPX/OWPML의 `breakNonLatinWord` 열거명은 직관적으로 `KEEP_WORD=어절`,
`BREAK_WORD=글자`처럼 보이지만, 한컴 202x 계열의 실제 import/export와 rhwp 통제
실측에서는 반대로 매핑된다.

### 기준 샘플

- `samples/issue1949_giant_cell_nested_tables_perf.hwp`
- `samples/issue1949_giant_cell_nested_tables_perf.hwpx`
- PR #2194 / issue #2185 통합 회귀

### 정정

- renderer 내부 계약은 HWP5 bit 7과 동일하게 `0=어절`, `1=글자`로 소비한다.
- HWPX parser/serializer는 한컴 호환성을 기준으로 `KEEP_WORD -> bit7=1`,
  `BREAK_WORD -> bit7=0` 매핑을 유지한다.
- HWPX 열거명만 보고 renderer의 `korean_break_unit` 의미를 뒤집으면 첫 편집 후
  `LINE_SEG.text_start`, 다음 문단 `vpos`, pagination이 한컴 기준과 달라진다.
- 따라서 HWPX 명칭, HWP5 저장 bit, renderer 내부 의미를 한 계층으로 섞지 않는다.

### 검증

- PR #2194 focused test:
  `cargo test --profile release-test --test issue_2185_korean_break_unit -- --nocapture`
- HWP/HWPX 양쪽에서 실제 편집, pagination flush, 원본 형식 저장, 재로드까지 수행한다.
- 기대값: 입력 문단 `LINE_SEG.text_start=[0, 44, 84, 122]`, 다음 문단 `vpos=17160`,
  전체 페이지 수 115쪽 유지.

## 34. CharShape attr bit 18~20 취소선 여부 — 비트만으로 판정 불가 (모양이 실판별자)

### 스펙 기술 (4.2.5 글자 모양, 표 33 속성)

- `bit 18~20`: "취소선 여부" — 0/비0 로 유무를 나타내는 것처럼 기술.
- `bit 26~29`: "취소선 모양 (표 25 참조)" — 테두리선 종류.

### 실제 동작 (PR #2258, yeonic 실증)

한컴은 **취소선이 없는 문자에도 bit 18~20 에 1 을 기본값으로 기록**한다.
따라서 비트만으로는 취소선 유무를 판정할 수 없고, 실판별자는 취소선
모양(bit 26~29)이다:

- 취소선 없음: 모양에 표 25 의 **3D 계열 placeholder** (실측 15 = "3D 단선",
  13 = "두꺼운 3D" 등)가 들어온다.
- 실제 취소선: 모양이 **선 종류 0~12** (실선~물결 2중선 13종 — HWPX
  `SOLID`~`DOUBLEWAVE`에 대응).

HWPX 는 같은 현상을 `strikeout shape="3D"` placeholder 로 드러내며, PR #154
에서 실제 선 이름만 허용해 해소한 것과 같은 구조다.

### 기준 샘플

- `samples/issue1949_giant_cell_nested_tables_perf.hwp` — 취소선 없는
  CharShape 다수가 bits=1 + 모양 15, 실제 취소선 4개는 모양 0(SOLID)·7(DOUBLE_SLIM)
- 같은 문서 `.hwpx` 쌍과 자기정합 (111쪽 "843℃" 뒤 취소 문자)
- 비공개 실무 문서 189건 집계(작성자 제공, 참고): bits!=0 만 쓰면 3개 문서
  300 runs 오탐, 모양 화이트리스트 적용 시 4개 문서 76 runs 정탐

### 정정

- 취소선 판정: `bits != 0 && strike_shape <= 12` (fail-closed — 미지 모양은
  no-strike). `strikethrough_bits > 1` 휴리스틱(구현 이력)은 실제 취소선
  (bits=1)도 버리므로 오답.
- 스펙의 "취소선 여부" 서술은 placeholder 기본값 관행을 누락 — 비트 단독
  해석 금지.

### 검증

- `cargo test --profile release-test --test hwp5_strikeout_shape_parity`
  (HWP5↔HWPX 자기정합, 수정 전 실패)
- `parse_char_shape` 유닛: bits 0/1/3 × 모양 0/1/12/13/15 경계 전수

<a id="character-lines"></a>
### 가운데 선 호환 필드와 중복 취소선 (#10416)

표 33의 밑줄 위치 비트 2~3에서 정의하지 않은 값 2도 한/글 2024의 HWP 저장본에 나타난다.
[시험 문서](../../samples/issue10416/character-lines.hwpx)를
한/글 2024에서 HWP로 변환했다. [글자 모양 원시 레코드 10개](../../tests/fixtures/char_shapes/issue_10416_hancom_records.bin)에서 다음 값을 확인했다.

| 문단 | HWPX 입력 | HWP attr | 인쇄 |
| --- | --- | --- | --- |
| 2 | 파란 가운데 실선 | `0x00000008` | 파란 가운데 실선 |
| 3 | 파란 가운데 실선과 빨간 점선 취소선 | `0x08040008` | 파란 가운데 실선 |
| 4 | 빨간 실선 취소선 | `0x00040008` | 빨간 취소선 한 줄 |
| 10 | 비활성 취소선 `3D` | `0x3c0400f8` | 선 없음 |

위치 2만 보고 선을 활성화하면 10번 문단에 가짜 선이 생긴다. 모양 비트 4~7도 실제 선인지 확인한다.
4번 문단처럼 한/글의 취소선 값 1에 같은 모양과 색이 복제된 경우에는 취소선을 껐을 때 선이 남지 않도록
한 번만 읽는다. 3번 문단은 두 속성이 다르므로 각각 유지한다. 이 결과는 확인한 프로그램의 호환 동작이다.
[한컴 모델과 보존 스키마의 차이](owpml_conformance_observations.md)도 함께 참조한다.

---

## 35. TABLE 쪽 경계 속성 값 2 — 나누지 않음 중복 기재

### 원문과 정정

[공식 HWP5 개정 1.3 PDF](../../pdf/%ED%95%9C%EA%B8%80%EB%AC%B8%EC%84%9C%ED%8C%8C%EC%9D%BC%ED%98%95%EC%8B%9D_5.0_revision1.3-hancom-official.pdf)의
PDF 44쪽 표 76은 TABLE 속성 bit 0~1의 값 0과 2를 모두 `나누지 않음`으로 기재한다.
값 2의 설명을 **나눔**으로 정정한다. 원문 PDF는 변경하지 않고
[프로젝트의 사양 설명본](%ED%95%9C%EA%B8%80%EB%AC%B8%EC%84%9C%ED%8C%8C%EC%9D%BC%ED%98%95%EC%8B%9D_5.0_revision1.3.md)의 표 76을 수정한다.

| 원본 비트 값 | 한컴 UI 의미 | HWPX 속성 | rhwp 내부 이름 |
| --- | --- | --- | --- |
| 0 | 나누지 않음 | `NONE` | `None` |
| 1 | 셀 단위로 나눔: 경계에 걸린 셀 전체를 다음 쪽으로 이동 | `TABLE` | `CellBreak` |
| 2 | 나눔: 경계에 걸린 글줄부터 다음 쪽으로 이동 | `CELL` | `RowBreak` |

내부 `RowBreak`라는 이름만으로 값 2를 행 경계 전용 정책으로 해석하지 않는다.
한컴 공식 [표/셀 속성 도움말](https://help.hancom.com/hoffice/multi/ko_kr/hwp/table/tableattribute/table%28table%29.htm)은
글줄 나눔·셀 전체 이동·나누지 않음을 구분한다.
[공식 HWPML 문서](../../pdf/hwpspec-2024.pdf)의 TABLE 설명(PDF 149쪽, 인쇄 139쪽)은
`Table`을 셀을 나누지 않는 표 나눔, `Cell`을 셀 내부 텍스트도 나누는 방식으로 명시한다.

### 교차 확인한 근거

- 선행 해결: Task #1094, `20e532d170f487c7720f35b2fa0d270c37bab4e7`.
  [완료 보고서 4.2절](../report/archives/task_m100_1094_report.md#42-10페이지-표-나눔)은
  한컴 정답 HWP의 `0x04000005`와 HWPX `TABLE`의 대응을 바이트 단위로 기록한다.
- 참조 구현: hwplib
  [`DivideAtPageBoundary`](https://github.com/neolord0/hwplib/blob/6746c27f17ebf5277493206284aa32044a1839c4/src/main/java/kr/dogfoot/hwplib/object/bodytext/control/table/DivideAtPageBoundary.java)는
  `NoDivide=0`, `DivideByCell=1`, `Divide=2`를 정의한다. 같은 SHA의 `TableProperty`는
  bit 0~1을 읽고 bit 2의 제목 반복과 구분한다. 이 라이브러리를 공식 사양으로 부르지 않는다.
- 현재 원본 바이트 재확인: `samples/2025 행정업무운영 편람(최종).hwp`의
  `BodyText/Section7`, 최상위 문단 405, TABLE 레코드(해제 스트림 offset 299842)의
  시작 10바이트는 `06 00 00 00 09 00 03 00 ff 00`이다. attr `0x00000006`의
  하위 두 비트는 2이며, 같은 문단의 HWPX 표 `id=1612231415`는 `pageBreak="CELL"`,
  9행·3열·`cellSpacing=255`다. rhwp 모델을 거치지 않은 CFB/레코드 읽기로 확인했다.
  HWP SHA-256은 `40d6d05eac4d55bdc4b0c62c42d93af104d5123b447581246f36fd15de7bd46f`,
  HWPX SHA-256은 `c6dd7e847a99f219681afc5a29c80a9665c04df9cda4d820a3350d739664fdf6`이다.
- 독립 출력: 기존 `pdf/2025 행정업무운영 편람(최종)-hwpx-kopub-2024.pdf`
  (SHA-256 `299cb2d994bba8b63f78b681bd74580286e298f25689b4ff4f40c66c54bfa85e`)
  240~241쪽에서 같은 표가 이어지고, ⑤ 공개 지표 다음에 ⑥ 활용 지표·⑦ 가점이 보존된다.
  `나누지 않음`으로 설명할 수 없는 실제 출력이다. 이 사실이 특정 높이 배분식이나 인쇄 장치의
  해상도까지 입증하는 것은 아니다.
- 별도 HWP 원본 `samples/2010-01-06.hwp`와
  `samples/issue2439_zero_offset_coanchored_float_exclusion.hwp`의 Section0에서도
  TABLE 원시 bit 값 2를 확인했다. 대응 편집·저장 계약은 기존
  `issue_7288_table_pagebreak_roundtrip`·`issue_7323_table_page_break_save` 검사가 보호한다.

## 36. SHAPE_COMPONENT_CURVE (표 103) — 점 개수·좌표 배열·후행 필드

- **발견일**: 2026-10-24, 이슈 #8153의 161쪽 곡선 조사.
- **원문**: 보존한 [공식 revision 1.3 PDF](../../pdf/%ED%95%9C%EA%B8%80%EB%AC%B8%EC%84%9C%ED%8C%8C%EC%9D%BC%ED%98%95%EC%8B%9D_5.0_revision1.3-hancom-official.pdf)
  51쪽, 표 103. SHA-256은
  `1d1da9e6fe22563ae2c5285bbbfc6762974fb7f002278084cbc11e5266bdc782`다.
  점 개수를 `INT16`, 좌표를 x 배열 뒤 y 배열로 기술하며 후행 4바이트를 생략한다.
- **확인한 구조**: 5.1.1.0 저장본에서 `INT32 cnt` → `(INT32 x, INT32 y) × cnt` →
  `BYTE × max(cnt-1, 0)` 구간 종류 → 후행 4바이트다. 음수 개수는 유효한 점 배열이 아니다.
  후행 필드의 상세 의미는 확정하지 않으며, 확인한 원본 값은 모두 0이다.
  [사양 설명본 표 103](%ED%95%9C%EA%B8%80%EB%AC%B8%EC%84%9C%ED%8C%8C%EC%9D%BC%ED%98%95%EC%8B%9D_5.0_revision1.3.md#표-103-곡선-개체-속성)을 함께 정정한다.

### 교차 확인한 근거

1. 원본 `samples/2025 행정업무운영 편람(최종).hwp`
   (SHA-256 `40d6d05eac4d55bdc4b0c62c42d93af104d5123b447581246f36fd15de7bd46f`)의
   해제한 `BodyText/Section4`, 0부터 센 레코드 1940·2179는 tag 83이다.
   두 레코드 모두 점 3개·구간 종류 `[1,1]`·34바이트이며 첫 payload는 다음과 같다.

   ```text
   03000000 9206000000000000 0600000056150000 c1080000662b0000 0101 00000000
   ```

   4바이트 개수 뒤의 좌표 쌍은 `(1682,0)`, `(6,5462)`, `(2241,11110)`이다.
   16비트 개수·분리 배열로 읽으면 이 좌표와 구간 신원을 재현할 수 없다.
2. 대응 HWPX 원본의 SHA-256은
   `c6dd7e847a99f219681afc5a29c80a9665c04df9cda4d820a3350d739664fdf6`이다.
   `Contents/section4.xml`의 curve `instid=568445306`은 같은 세 좌표를 잇는
   `hp:seg type="CURVE"` 두 개를 보존한다. 두 번째 curve도 양쪽 형식의 점이 같다.
3. 같은 HWPX를 `engine: 2024`로 별도 HWP 저장한 5.1.1.0 진단 입력
   (SHA-256 `e78be46ad9c15cec5a1bbed72de88ea2715e04347c43d6f963beb448bc019d58`)에서도
   두 curve는 모두 같은 34바이트 구조다. 이 진단 입력으로 원본이나 기준 PDF를 대체하지 않는다.
4. 독립 참조 구현 hwplib의 고정 SHA `6746c27f17ebf5277493206284aa32044a1839c4`에서
   [reader](https://github.com/neolord0/hwplib/blob/6746c27f17ebf5277493206284aa32044a1839c4/src/main/java/kr/dogfoot/hwplib/reader/bodytext/paragraph/control/gso/ForControlCurve.java)는
   `readSInt4` 개수와 좌표 쌍, 구간 종류, `skip(4)`를 사용한다.
   [writer](https://github.com/neolord0/hwplib/blob/6746c27f17ebf5277493206284aa32044a1839c4/src/main/java/kr/dogfoot/hwplib/writer/bodytext/paragraph/control/gso/ForControlCurve.java)도
   같은 필드를 쓰고 4바이트를 0으로 채운다. 이 구현을 한컴 공식 사양으로 부르지 않는다.

이번 정정은 저장 구조에 관한 것이다. 구간 1을 베지어 제어점 세 개씩의 배열로 해석하거나,
HWPX에서 구간 종류를 버리는 동작은 별도의 구현 오류다. 보간식·열린 끝·닫힌 곡선의
동작은 이 표만으로 확정하지 않고 독립 한컴 Print와 정상 대조군으로 검증한다.

<a id="picture-corners-storage"></a>

## 37. SHAPE_COMPONENT_PICTURE (표 107) — 그림 꼭짓점의 저장 순서

- **발견일**: 2026-10-26, 이슈 #8153의 그림 원본 좌표 조사.
- **원문**: [공식 revision 1.3 PDF](../../pdf/%ED%95%9C%EA%B8%80%EB%AC%B8%EC%84%9C%ED%8C%8C%EC%9D%BC%ED%98%95%EC%8B%9D_5.0_revision1.3-hancom-official.pdf)
  52쪽, 표 107. SHA-256은
  `1d1da9e6fe22563ae2c5285bbbfc6762974fb7f002278084cbc11e5266bdc782`다.
  원문은 `INT32 x[4]` 다음 `INT32 y[4]`로 기술한다. 원문 PDF는 변경하지 않는다.
- **확인한 구조**: 5.1.1.0 저장본에서는 `(INT32 x, INT32 y) × 4`다.
  왼쪽 위 → 오른쪽 위 → 오른쪽 아래 → 왼쪽 아래 순서다.
  총 32바이트이며 앞의 테두리 속성과 뒤의 crop 오프셋은 변하지 않는다.
  [사양 설명본 표 107](%ED%95%9C%EA%B8%80%EB%AC%B8%EC%84%9C%ED%8C%8C%EC%9D%BC%ED%98%95%EC%8B%9D_5.0_revision1.3.md#표-107-그림-개체-속성)을 정정한다.

### 교차 확인한 근거

1. 원본 `samples/2025 행정업무운영 편람(최종).hwp`
   (SHA-256 `40d6d05eac4d55bdc4b0c62c42d93af104d5123b447581246f36fd15de7bd46f`)의
   `BodyText/Section3`, 0부터 센 레코드 1135는 tag 85이며 instance ID는
   `885694781`이다. payload의 `[12,44)`에 있는 INT32 8개는
   `[0,0,80280,0,80280,30900,0,30900]`이다. 좌표 쌍으로 읽으면
   `(0,0)`, `(80280,0)`, `(80280,30900)`, `(0,30900)`이다.
2. 대응 HWPX 원본의 SHA-256은
   `c6dd7e847a99f219681afc5a29c80a9665c04df9cda4d820a3350d739664fdf6`이다.
   `Contents/section3.xml`의 같은 instance ID 그림 `imgRect`는 위의 네 점을
   보존한다. 구역과 바탕쪽을 포함한 그림 113개 모두 좌표 쌍 해석과 일치하며,
   x/y 분리 배열 해석과 일치하는 것은 0개다.
3. 독립 참조 구현 hwplib의 고정 SHA `6746c27f17ebf5277493206284aa32044a1839c4`에서
   [reader](https://github.com/neolord0/hwplib/blob/6746c27f17ebf5277493206284aa32044a1839c4/src/main/java/kr/dogfoot/hwplib/reader/bodytext/paragraph/control/gso/ForControlPicture.java)와
   [writer](https://github.com/neolord0/hwplib/blob/6746c27f17ebf5277493206284aa32044a1839c4/src/main/java/kr/dogfoot/hwplib/writer/bodytext/paragraph/control/gso/ForControlPicture.java)는
   `LeftTop`·`RightTop`·`RightBottom`·`LeftBottom`의 x/y를 번갈아 읽고 쓴다.
   이 참조 구현을 한컴 공식 사양으로 부르지 않는다.

기존 `Picture.border_x`/`border_y`는 앞뒤 INT32 4개를 보존하는 레거시 필드이며,
HWPX 파서·직렬화기도 같은 scalar 순서를 소비한다. 이미 보존되는 바이트를 필드명에
맞춰 재배열하지 않는다. 이 정정은 저장 구조에 관한 것으로, 그림의 Print 정수 창·
보간·압축·장치 픽셀 계산을 새로 규정하거나 잔여 시각 차이의 해결을 입증하지 않는다.
분석 원본과 113개 대응표는 ignored
`output/pr-review/issue8153-handbook-raw100-20261022/remaining-raw100-diagnostic/spec-contract-audit/`
아래에 있으며, 제품의 실행문은 변경하지 않았다.

## 38. 표 참조 BorderFill의 자동 분할 경계선 문맥

표24의 bit10을 꺾인 BackSlash 설명만으로 소비하면 표의 자동 분할 경계선 속성을
놓친다. 공식 원문 PDF는 보존한다. 표가 참조하는 BorderFill의 별도 경계선 문맥을
다음과 같이 보완한다. 중심선·셀 대각선의 기존 해석을 모든 문맥에서 바꾸지는 않는다.

- 원본 `samples/issue8610/36849-nars-press-release-20211116.hwp`의 표 참조
  borderFill15는 attr `0x0400`이며 diagonal 선 종류0이다. 일반 셀 borderFill5의
  네 변은 0.4mm 실선이다. renderer를 통하지 않고 압축 DocInfo 레코드를 읽었다.
- 같은 원본의 실제 한컴2020 11.0.0.9136 HWPX 저장은 borderFill15를
  `breakCellSeparateLine="1"`, `centerLine="NONE"`, `diagonal@type="NONE"`으로
  발행한다. 정상 대조군 #5885의 표 참조 borderFill3는 attr0, 별도 경계선0이다.
- [한컴 공식 자동화 설명](https://forum.developer.hancom.com/t/topic/1357)의
  TableBorderFill 예제는 BreakCellSeparateLine을 켜고 DiagonalType·DiagonalWidth·
  DiagonalColor로 자동 분할 경계선을 지정한다. 이 선은 셀에 그리는 대각선이 아니다.
  HWPML BORDERFILL에도 BreakCellSeparateLine이 있으나 기존 설명표는 의미가 비어 있다.
- 기존 독립 한컴 Print에서 NARS1쪽 하단·2쪽 상하·3쪽 상단에는 전폭 수평선이
  없고, 실제 마지막 셀 종료선은 유지된다. 별도 선 종류NONE의 직접 관찰 근거다.
  설정이 꺼진 #5885의 닫힌 경계를 같은 wrap 종류라는 이유로 없애지 않는다.

구현은 원본 속성을 HWP/HWPX 모델과 해소된 스타일에 보존하고, 실제 부분 표의
내부 내용 컷에서 별도 선 종류·굵기·색을 소비한다. NONE도 명시적인 덮어쓰기다.
기본 셀/zone 테두리 수집 뒤에 적용해 옛 선을 재생성하지 않으며, 비분할 표와 실제
최종 종료선은 해당되지 않는다. HWP5 중심선 bit13의 방향 문맥은 구분한다.

[원본 바이트·한컴 저장·독립 PDF 선 증거](../pr/assets/planet6897_20261106/pr8615/break-border/hancom-save-observation.json)와
[보정 계획](../pr/archives/pr_8615_review_impl.md#자동-분할-경계선의-메인터너-보정-계획)을 따른다.
이 정정 자체는 최종 Native/fresh WASM 전쪽 시각 검증 통과를 뜻하지 않는다.

## 39. HWPX 누름틀 평문 command — 첫 `;` 항목이 안내문

| 항목 | 내용 |
|------|------|
| 스펙 위치 | OWPML `hp:fieldBegin` `CLICK_HERE` 의 `hp:parameters`, §19 의 command 구조 |
| 스펙 기술 | 누름틀 command 는 §19 의 `Clickhere:set:{len}:Direction:wstring:{n}:{안내문} …` 꼴만 기술 |
| 실제 저장 | 한컴 HWPX 에 `<hp:stringParam name="Command">본문내용을 입력하세요;</hp:stringParam>` 같은 평문 꼴이 있다. `;` 로 끝나는 항목을 늘어놓고 첫 항목이 안내문이다(`0000.00.00.;0000.00.00.\;charshape=b;` — `\;` 는 항목 안의 `;`) |
| 한컴 동작 | engine 2020 Print 는 미기입(`dirty="0"`) 누름틀의 내용이 첫 항목과 같으면 안내문으로 보고 그리지 않는다. 같은 쪽의 `dirty="1"` 누름틀 값은 그린다 |
| 검증 방법 | `samples/issue8985/36385713-plain-command-guide.hwpx` 2쪽(「본문내용을 입력하세요」), `samples/issue8985/3066825-plain-command-guides.hwpx` 1쪽(「0000」「0000.00.00.」「계급」, 대조군 dirty 「성명」) — `pdf/issue8985/*-2020.pdf` |
| 분포 | 10k 코퍼스 HWPX 3,418건 중 평문 command 의 `dirty="0"`·내용=첫 항목 누름틀은 3건 5필드, `dirty="1"` 평문 command 는 918필드 |
| 수정 파일 | `src/model/control.rs` (`guide_text()`) |
| 발견일 | 2026-11-12 (#8985) |

## 40. 채우기 무늬 종류 (표 29) — 0부터 시작

- **발견일**: 2026-11-12, 이슈 #8978.
- **원문**: [공식 revision 1.3 PDF](../../pdf/%ED%95%9C%EA%B8%80%EB%AC%B8%EC%84%9C%ED%8C%8C%EC%9D%BC%ED%98%95%EC%8B%9D_5.0_revision1.3-hancom-official.pdf)
  28쪽, 표 29. 1 `-----`, 2 `|||||`, 3 `\\\\\`, 4 `/////`, 5 `+++++`, 6 `xxxxx`로 기술한다.
  원문 PDF는 변경하지 않는다.
- **확인한 값**: 같은 순서가 0부터 시작한다. 0 ─, 1 │, 2 ＼, 3 ／, 4 ＋, 5 ×이며 무늬 없음은 -1이다.
  6과 그 밖의 값은 무늬를 그리지 않는다.
  [사양 설명본 표 29](%ED%95%9C%EA%B8%80%EB%AC%B8%EC%84%9C%ED%8C%8C%EC%9D%BC%ED%98%95%EC%8B%9D_5.0_revision1.3.md#표-29-채우기-무늬-종류)를 정정한다.

### 교차 확인한 근거

1. `samples/issue8978/fill-patterns-0-6.hwp`
   (SHA-256 `26062124ea6184245e967b0dbba5a2ee129a076188a0a1d8e6ff65ece5321b2b`)는 7행 표의 오른쪽 칸
   BorderFill에 무늬 종류 0~6을 그대로 저장한 합성 입력이다. 한글 2024(13.0.0.1408)
   Print `pdf/issue8978/fill-patterns-0-6-2024.pdf`
   (SHA-256 `be829f0f4647f895ca9e293bad8c36ad2ea95c14442dfe8cfe4fa86d2bb68ee3`)에서
   0~5는 위 순서로 그려지고 6은 무늬가 없다.
2. 같은 한글이 이 파일을 HWPX로 저장한 `samples/issue8978/fill-patterns-0-6.hancom2024.hwpx`
   (SHA-256 `4733e537608f22f6c9b6a144f97830baae998705bd610d0338807cf668075429`)의 `hatchStyle`은
   0 `HORIZONTAL`, 1 `VERTICAL`, 2 `SLASH`, 3 `BACK_SLASH`, 4 `CROSS`, 5 `CROSS_DIAGONAL`이고
   6은 `hatchStyle`을 쓰지 않는다. 이 HWPX의 Print도 HWP와 같은 모양이다.
   OWPML 스키마 주석은 `BACK_SLASH`를 `\\\\\`, `SLASH`를 `/////`로 적지만 한글은 `SLASH`를 ＼로
   그린다.
3. 한컴이 저장한 `samples/hwpspec.hwp`
   (SHA-256 `64df877f3c4accda0111ecf39d837da889741bb821b220cf61b6c126dc88364d`)의 BorderFill 무늬 2·3을
   쓰는 13쪽(PDF 23쪽) 「RECORD_DATA (RD)」·「RECORD_HEADER」 행은 `pdf/hwpspec-2024.pdf`에서
   각각 ＼·／로 그려진다. `samples/` 아래 HWP의 DocInfo 단색 채우기 6,409건은
   -1이 6,403건, 2가 4건, 3이 2건이며 0은 없다.
4. 한컴독스 웹 한글 Print(#8978 본문)와 한컴 2020 Print의 무늬 0(#8733
   `pdf/issue_8733/observed_prints/imported-raw-zero-hwp-2020.pdf`)도 같은 결과다.

IR `SolidFill.pattern_type`은 HWP 저장값을 그대로 둔다. HWPX 파서·직렬화기는 위 2의
대응을 쓰고, SVG·웹 캔버스·Skia·Studio CanvasKit은 같은 0~5 표로 그린다
(`src/model/style.rs`의 `HatchStyle`).

## 41. 문단 머리 정보 (표 39) — 글자 모양 참조 `0xFFFFFFFF`의 글머리표 표시

- **발견일**: 2026-11-20, planet6897/rhwp-issue-docs#614.
- **분류**: 미기술 보완. 공식 원문은 표 39의 「글자 모양 아이디 참조」만 적고, 참조가 없는
  `0xFFFFFFFF`(HWPX `charPrIDRef="4294967295"`)일 때 마커를 어떤 글자 모양으로 그리는지
  기술하지 않는다. 원문 PDF는 변경하지 않는다.
- **확인한 동작**: 참조 없는 머리는 **문단 끝**(문단 나눔 표시) 글자 모양의 글꼴·크기로
  마커를 그리고, '%' 본문 거리도 그 크기를 기준으로 한다. 문단 첫 글자 모양이 아니다.
  이 중 **글머리표**는 끝 글자 모양이 진하게여도 진하게를 적용하지 않는다.
  문단 번호는 같은 참조 없음에서 끝 모양의 진하게를 유지한다.

### 교차 확인한 근거

모두 원본 DocInfo BULLET/NUMBERING·PARA_CHAR_SHAPE 바이트와 독립 한컴 Print의 글꼴·크기·
렌더 모드(Tr)를 대조했다.

1. `samples/issue614/issue614-bullet-end-char-shape.hwp`(SHA-256 앞 16자리 `f959c73dc62f27da`)
   2쪽 「추후작성예정」: 글머리표 1(`U+F0A1`, 참조 없음, 거리 50%), 첫 글자 모양 1100HU,
   끝 1600HU 진하게. 한컴 2022 Print `pdf/issue614/issue614-bullet-end-char-shape-2022.pdf`
   (`9ee27ab469e4ca95`)는 Wingdings 15.95pt·채움만(Tr 0)으로 그리고, 본문 첫 글자는
   마커 원점 104.82pt + 16pt×(1+50%) = 128.81pt에서 시작한다. 같은 문서 13쪽의 같은
   글머리표(끝 1100HU)는 11.03pt다. 같은 쪽 제목 「머리말」의 진하게는 Tr 2로 그린다.
2. 크기 방향 반례: `1480000-201900042-chemical-labeling-standards`(첫 1200·끝 1000HU)는
   `U+F0A1`·`U+F09F`를 9.96pt로, `70833-electrical-safety-rule-regulatory-analysis` 12쪽
   (첫 1000·끝 1200HU)은 `U+F046`을 12.0pt로, `issue4514/sample1-repro` 7쪽의 `-`
   (첫 1200·끝 900HU)는 9.0pt로 그린다. `task2097/21217935_simsa_jipyo` 7쪽의 `-`는 본문
   맑은 고딕이 아닌 끝 글자 모양의 굴림으로 그린다.
3. 진하게 미적용: `issue8795/1351000-201500141_arrhythmia_research_plan` 35·46쪽(끝 1200HU
   진하게)과 `1341000-201100013-cyber-university-application` 33쪽(첫·끝 진하게)의 Wingdings
   마커는 Tr 0이다. `hwpx/20260909-para-table` 1쪽(한컴 2024)의 `-`는 본문 HCRDotum-Bold와
   달리 HCRDotum이고, `pr-1674` 8쪽의 `-`는 첫 글자 진하게·끝 보통에서 채움만이다.
   본문 Wingdings를 윤곽선 포함(Tr 1·2)으로 그린 한컴 Print도 있다(`k-water-rfp-hwp-2020` 23쪽,
   `inner-table-01-hwp-2020` 1쪽). Wingdings라서 진하게를 못 그리는 것은 아니다.
4. 번호 대조군: `synam-001` 4쪽의 번호 `^1.`(참조 없음, 첫 1100·끝 1000HU, 모두 진하게)는
   MalgunGothicBold 9.96pt다. 크기는 같은 끝 모양 규칙이고 진하게는 유지된다.

문단 끝 크기 상속은 #9177(`dc5f347ae8`)에서 구현했다. 글머리표의 진하게 제외는
`src/renderer/layout/paragraph_layout/list_marker_geometry.rs`의
`unreferenced_bullet_marker_style`이 소유하며 줄 나눔·배치·paint가 같은 결과를 소비한다.
기울임·밑줄 등 다른 꾸밈은 독립 근거가 없어 끝 모양을 그대로 쓴다.

## 42. 개체 요소 속성 (표 83) — 현재 높이의 부호

- **발견일**: 2026-12-12, planet6897/rhwp-issue-docs#1243 → edwardkim/rhwp#10242.
- **분류**: 사양 오류(자료형). 표 83 은 「개체의 현재 높이」를 `UINT32` 로 적지만, 한/글은
  렌더링 행렬(표 84)의 세로 배율이 음수인(세로로 뒤집힌) 개체에 `초기 높이 × 세로 배율` 을
  **부호 있는 32비트 값**으로 그대로 저장한다. 원문 PDF는 변경하지 않는다.
- **확인한 동작**: 표시·조판 높이는 그 값의 **크기**다. 한/글은 글자처럼 취급한 개체를 이 크기로
  줄 기준선에 정렬하고, 저장 줄 높이도 이 크기로 만든다.

### 근거

`samples/issue10242/ulsan_edu_service_charter.hwp`(SHA-256 앞 16자리 `2aa5676c204ec95f`, 한/글 2022 저장)
9쪽 문단 161 의 글자처럼 취급한 둥근 사각형: 프레임(CommonObjAttr) 높이 25318HU, 초기 높이 9159,
렌더링 행렬 `[1.125, 0, 0; 0, -2.995, 27435]`, 현재 높이 바이트 `0xFFFF94D6`(= -27434).
같은 문단의 저장 줄 높이는 27435HU 이고, 한/글 2020 Print
`pdf/issue10242/ulsan_edu_service_charter-hancom2020.pdf` 는 상자를 줄 위끝(본문 위 + vpos 34563HU)부터
365.8px(27434HU) 높이로 그린다. 부호 없는 값으로 읽어 버리면(또는 음수를 무시하면) 프레임 25318HU 로
정렬해 상자가 24px 아래로 내려간다.

구현은 `ShapeComponentAttr::signed_current_height_hu` 가 부호 있는 값을 읽고
`ShapeObject::flow_height_hu` 가 그 크기를 조판·그리기 높이로 쓴다. 현재 폭은 같은 부호 저장을
확인한 실물이 아직 없어 바꾸지 않았다.

---

## 검증 원칙

1. **사양 우선·불일치 교차 검증**: 공식 사양의 단위·속성·규칙을 먼저 따른다. 실제 결과가
   다르면 원본 바이트·참조 구현·독립 한컴 출력을 교차 확인해 구현 오류와 사양 오류를 구분하며,
   휴리스틱이나 현재 rhwp 출력만으로 사양을 바꾸지 않는다.
2. **3단계 교차 검증**: ① HWP 5.0 공식 스펙 → ② hwplib Java 참조 구현 → ③ 실제 HWP 파일 hex dump
3. **디버그 덤프**: `eprintln!`으로 원시 바이트를 출력하여 검증 후 제거한다
4. **색상 검증**: 색상값이 정확히 `#000000`(검정)으로 나오는지 확인한다. 근사값(`#010100` 등)은 바이트 오정렬을 의미한다
5. **다중 파일 교차 검증**: 가능하면 여러 HWP 파일에서 동일 필드를 검증한다
6. **0/null 반환 시 의심**: 파서가 0 또는 None을 반환하면 "원래 값이 0"이라는 결론은 스펙 원문과 대조 후에만 내린다
7. **읽기 관대/쓰기 엄격**: HWP 포맷은 읽기는 관대하지만 쓰기에서 1바이트라도 어긋나면 "파일 손상" 판정. 직렬화 코드는 반드시 한컴 정상 파일과 바이트 단위 비교
8. **확인한 오류의 문서 정정**: 확인된 사양 오류는 원문 위치·정정·버전·입력 SHA와 근거를
   본 문서에 기록하고 사양 설명본·관련 매뉴얼·코드 주석도 함께 수정한다. 공식 원문 PDF는
   보존한다. [공통 절차](../manual/codex/docs_and_git_workflow.md#사양-우선과-실제-결과-불일치-처리)에
   따라 구현을 재검증하며 미기술·추정은 확인된 사양 오류와 구분한다.

---
