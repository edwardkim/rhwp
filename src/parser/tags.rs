//! HWP 5.0 태그 상수 정의
//!
//! HWP 레코드의 태그 ID 값. HWPTAG_BEGIN (0x010) 기준 오프셋으로 정의.

/// 태그 시작 기준값
pub const HWPTAG_BEGIN: u16 = 0x010;

// ============================================================
// DocInfo 태그 (HWPTAG_BEGIN + 0 ~ 49)
// ============================================================

/// 문서 속성 (섹션 수, 시작 번호 등)
pub const HWPTAG_DOCUMENT_PROPERTIES: u16 = HWPTAG_BEGIN;
/// ID 매핑 테이블 (각 타입별 개수)
pub const HWPTAG_ID_MAPPINGS: u16 = HWPTAG_BEGIN + 1;
/// 바이너리 데이터 참조
pub const HWPTAG_BIN_DATA: u16 = HWPTAG_BEGIN + 2;
/// 글꼴 이름
pub const HWPTAG_FACE_NAME: u16 = HWPTAG_BEGIN + 3;
/// 테두리/채우기
pub const HWPTAG_BORDER_FILL: u16 = HWPTAG_BEGIN + 4;
/// 글자 모양
pub const HWPTAG_CHAR_SHAPE: u16 = HWPTAG_BEGIN + 5;
/// 탭 정의
pub const HWPTAG_TAB_DEF: u16 = HWPTAG_BEGIN + 6;
/// 번호 매기기
pub const HWPTAG_NUMBERING: u16 = HWPTAG_BEGIN + 7;
/// 글머리표
pub const HWPTAG_BULLET: u16 = HWPTAG_BEGIN + 8;
/// 문단 모양
pub const HWPTAG_PARA_SHAPE: u16 = HWPTAG_BEGIN + 9;
/// 스타일
pub const HWPTAG_STYLE: u16 = HWPTAG_BEGIN + 10;
/// 문서 데이터
pub const HWPTAG_DOC_DATA: u16 = HWPTAG_BEGIN + 11;
/// 배포용 문서 데이터 (복호화 시드)
pub const HWPTAG_DISTRIBUTE_DOC_DATA: u16 = HWPTAG_BEGIN + 12;
// (HWPTAG_BEGIN + 13 예약)
/// 호환 문서
pub const HWPTAG_COMPATIBLE_DOCUMENT: u16 = HWPTAG_BEGIN + 14;
/// 레이아웃 호환성
pub const HWPTAG_LAYOUT_COMPATIBILITY: u16 = HWPTAG_BEGIN + 15;
/// 변경 추적
pub const HWPTAG_TRACKCHANGE: u16 = HWPTAG_BEGIN + 16;
/// 변경 추적 내용 및 모양 (DocInfo의 순번이 RangeTag의 1-based ID)
pub const HWPTAG_TRACK_CHANGE: u16 = HWPTAG_BEGIN + 80;

// ============================================================
// BodyText 태그 (HWPTAG_BEGIN + 50 ~)
// ============================================================

/// 문단 헤더
pub const HWPTAG_PARA_HEADER: u16 = HWPTAG_BEGIN + 50;
/// 문단 텍스트 (UTF-16LE)
pub const HWPTAG_PARA_TEXT: u16 = HWPTAG_BEGIN + 51;
/// 문단 글자 모양 참조
pub const HWPTAG_PARA_CHAR_SHAPE: u16 = HWPTAG_BEGIN + 52;
/// 문단 줄 세그먼트
pub const HWPTAG_PARA_LINE_SEG: u16 = HWPTAG_BEGIN + 53;
/// 문단 범위 태그
pub const HWPTAG_PARA_RANGE_TAG: u16 = HWPTAG_BEGIN + 54;
/// 컨트롤 헤더
pub const HWPTAG_CTRL_HEADER: u16 = HWPTAG_BEGIN + 55;
/// 리스트 헤더 (셀, 머리말/꼬리말 등의 문단 목록)
pub const HWPTAG_LIST_HEADER: u16 = HWPTAG_BEGIN + 56;
/// 용지 설정
pub const HWPTAG_PAGE_DEF: u16 = HWPTAG_BEGIN + 57;
/// 각주/미주 모양
pub const HWPTAG_FOOTNOTE_SHAPE: u16 = HWPTAG_BEGIN + 58;
/// 쪽 테두리/배경
pub const HWPTAG_PAGE_BORDER_FILL: u16 = HWPTAG_BEGIN + 59;
/// 그리기 개체 속성
pub const HWPTAG_SHAPE_COMPONENT: u16 = HWPTAG_BEGIN + 60;
/// 표 속성
pub const HWPTAG_TABLE: u16 = HWPTAG_BEGIN + 61;
/// 직선
pub const HWPTAG_SHAPE_COMPONENT_LINE: u16 = HWPTAG_BEGIN + 62;
/// 사각형
pub const HWPTAG_SHAPE_COMPONENT_RECTANGLE: u16 = HWPTAG_BEGIN + 63;
/// 타원
pub const HWPTAG_SHAPE_COMPONENT_ELLIPSE: u16 = HWPTAG_BEGIN + 64;
/// 호
pub const HWPTAG_SHAPE_COMPONENT_ARC: u16 = HWPTAG_BEGIN + 65;
/// 다각형
pub const HWPTAG_SHAPE_COMPONENT_POLYGON: u16 = HWPTAG_BEGIN + 66;
/// 곡선
pub const HWPTAG_SHAPE_COMPONENT_CURVE: u16 = HWPTAG_BEGIN + 67;
/// OLE 개체
pub const HWPTAG_SHAPE_COMPONENT_OLE: u16 = HWPTAG_BEGIN + 68;
/// 그림
pub const HWPTAG_SHAPE_COMPONENT_PICTURE: u16 = HWPTAG_BEGIN + 69;
/// 컨테이너 (그리기 묶음)
pub const HWPTAG_SHAPE_COMPONENT_CONTAINER: u16 = HWPTAG_BEGIN + 70;
/// 컨트롤 데이터
pub const HWPTAG_CTRL_DATA: u16 = HWPTAG_BEGIN + 71;
/// 수식
pub const HWPTAG_EQEDIT: u16 = HWPTAG_BEGIN + 72;
// (HWPTAG_BEGIN + 73 예약)
/// 글맵시
pub const HWPTAG_SHAPE_COMPONENT_TEXTART: u16 = HWPTAG_BEGIN + 74;
/// 양식 개체
pub const HWPTAG_FORM_OBJECT: u16 = HWPTAG_BEGIN + 75;
/// 메모 모양
pub const HWPTAG_MEMO_SHAPE: u16 = HWPTAG_BEGIN + 76;
/// 메모 리스트
pub const HWPTAG_MEMO_LIST: u16 = HWPTAG_BEGIN + 77;
/// 금칙 문자
pub const HWPTAG_FORBIDDEN_CHAR: u16 = HWPTAG_BEGIN + 78;
/// 차트 데이터
pub const HWPTAG_CHART_DATA: u16 = HWPTAG_BEGIN + 79;

// ============================================================
// 인라인 컨트롤 코드 (텍스트 내 특수 문자)
// ============================================================

/// 구역/단 정의 컨트롤
pub const CHAR_SECTION_COLUMN_DEF: u16 = 0x0002;
/// 필드 시작
pub const CHAR_FIELD_BEGIN: u16 = 0x0003;
/// 필드 끝
pub const CHAR_FIELD_END: u16 = 0x0004;
/// 인라인 컨트롤 (비텍스트)
pub const CHAR_INLINE_NON_TEXT: u16 = 0x0008;
/// 컨트롤 삽입 위치 (표, 도형, 그림 등)
pub const CHAR_EXTENDED_CTRL: u16 = 0x000B;
/// 문단 끝/나눔
pub const CHAR_LINE_BREAK: u16 = 0x000A;
/// 문단 나눔
pub const CHAR_PARA_BREAK: u16 = 0x000D;
/// 하이픈 (HWP 5.0 표 7: 코드 24)
pub const CHAR_HYPHEN: u16 = 0x0018;
/// 묶음 빈칸 / NO-BREAK SPACE (HWP 5.0 표 7: 코드 30)
pub const CHAR_NBSPACE: u16 = 0x001E;
/// 예약 (스펙 코드 25)
pub const CHAR_FIXED_WIDTH_SPACE: u16 = 0x0019;
/// 고정폭 빈칸 / FIGURE SPACE (HWP 5.0 표 7: 코드 31)
pub const CHAR_FIXED_WIDTH_SPACE_31: u16 = 0x001F;

// ============================================================
// 컨트롤 ID (4바이트 문자열)
// ============================================================

/// 구역 정의
pub const CTRL_SECTION_DEF: u32 = ctrl_id(b"secd");
/// 단 정의
pub const CTRL_COLUMN_DEF: u32 = ctrl_id(b"cold");
/// 표
pub const CTRL_TABLE: u32 = ctrl_id(b"tbl ");
/// 수식
pub const CTRL_EQUATION: u32 = ctrl_id(b"eqed");
/// 그리기 개체
pub const CTRL_GEN_SHAPE: u32 = ctrl_id(b"gso ");
/// 그림 도형 (SHAPE_COMPONENT 내부 ctrl_id)
pub const SHAPE_PICTURE_ID: u32 = ctrl_id(b"$pic");
/// OLE 도형 (SHAPE_COMPONENT 내부 ctrl_id)
pub const SHAPE_OLE_ID: u32 = ctrl_id(b"$ole");
/// 사각형 (SHAPE_COMPONENT 내부 ctrl_id)
pub const SHAPE_RECT_ID: u32 = ctrl_id(b"$rec");
/// 글맵시 (SHAPE_COMPONENT 내부 ctrl_id)
pub const SHAPE_TEXT_ART_ID: u32 = ctrl_id(b"$tat");
/// 직선 (SHAPE_COMPONENT 내부 ctrl_id)
pub const SHAPE_LINE_ID: u32 = ctrl_id(b"$lin");
/// 타원 (SHAPE_COMPONENT 내부 ctrl_id)
pub const SHAPE_ELLIPSE_ID: u32 = ctrl_id(b"$ell");
/// 다각형 (SHAPE_COMPONENT 내부 ctrl_id)
pub const SHAPE_POLYGON_ID: u32 = ctrl_id(b"$pol");
/// 호 (SHAPE_COMPONENT 내부 ctrl_id)
pub const SHAPE_ARC_ID: u32 = ctrl_id(b"$arc");
/// 곡선 (SHAPE_COMPONENT 내부 ctrl_id)
pub const SHAPE_CURVE_ID: u32 = ctrl_id(b"$cur");
/// 한/글이 지원하지 않는 도형의 보존용 컨트롤. 내부 원본 ID와 구별한다.
pub const SHAPE_UNKNOWN_ID: u32 = ctrl_id(b"$unk");
/// 연결선 (SHAPE_COMPONENT 내부 ctrl_id)
pub const SHAPE_CONNECTOR_ID: u32 = ctrl_id(b"$col");
/// 묶음 컨테이너 (SHAPE_COMPONENT 내부 ctrl_id)
pub const SHAPE_CONTAINER_ID: u32 = ctrl_id(b"$con");
/// 머리말
pub const CTRL_HEADER: u32 = ctrl_id(b"head");
/// 꼬리말
pub const CTRL_FOOTER: u32 = ctrl_id(b"foot");
/// 각주
pub const CTRL_FOOTNOTE: u32 = ctrl_id(b"fn  ");
/// 미주
pub const CTRL_ENDNOTE: u32 = ctrl_id(b"en  ");
/// 자동 번호
pub const CTRL_AUTO_NUMBER: u32 = ctrl_id(b"atno");
/// 새 번호
pub const CTRL_NEW_NUMBER: u32 = ctrl_id(b"nwno");
/// 쪽 번호 위치
pub const CTRL_PAGE_NUM_POS: u32 = ctrl_id(b"pgnp");
/// 쪽 번호 시작 쪽 제어 — `<hp:pageNumCtrl pageStartsOn>` 에 대응한다.
pub const CTRL_PAGE_NUM_CTRL: u32 = ctrl_id(b"pgct");
/// 감추기
pub const CTRL_PAGE_HIDE: u32 = ctrl_id(b"pghd");
/// 찾아보기 표식
pub const CTRL_INDEX_MARK: u32 = ctrl_id(b"idxm");
/// 제목 차례 표시 — `<hp:titleMark ignore="1"/>` 쪽.
///
/// 인라인 컨트롤(문자 `0x08`)이라 CTRL_HEADER 레코드를 만들지 않는다. 그래서
/// `controls[]` 에 대응 항목이 없고 `Paragraph::title_marks` 로만 보존된다.
///
/// **fourcc 와 속성의 짝이 직관과 어긋난다** — `Mtit` 가 `ignore="1"`, `Mign` 이
/// `ignore="0"` 이다. 한글 2022 양방향 실측이며(06699 한 문서에 둘 다 있어 같은
/// 파일에서 확인된다) 이름에서 유추한 값이 아니다.
pub const CTRL_TITLE_MARK_IGNORE_ON: u32 = ctrl_id(b"Mtit");
/// 제목 차례 표시 — `<hp:titleMark ignore="0"/>` 쪽. 짝 상수의 주석 참고.
pub const CTRL_TITLE_MARK_IGNORE_OFF: u32 = ctrl_id(b"Mign");
/// 책갈피
pub const CTRL_BOOKMARK: u32 = ctrl_id(b"bokm");
/// 글자 겹침
pub const CTRL_TCPS: u32 = ctrl_id(b"tcps");
/// 양식 개체
pub const CTRL_FORM: u32 = ctrl_id(b"form");
/// 덧말
pub const CTRL_CHAR_OVERLAP: u32 = ctrl_id(b"tdut");
/// 숨은 설명
pub const CTRL_HIDDEN_COMMENT: u32 = ctrl_id(b"tcmt");

// ============================================================
// 필드 컨트롤 ID (% 접두어)
// ============================================================

/// 필드: 누름틀
pub const FIELD_CLICKHERE: u32 = ctrl_id(b"%clk");
/// 필드: 하이퍼링크
pub const FIELD_HYPERLINK: u32 = ctrl_id(b"%hlk");
/// 필드: 책갈피
pub const FIELD_BOOKMARK: u32 = ctrl_id(b"%bmk");
/// 필드: 현재 날짜/시간
pub const FIELD_DATE: u32 = ctrl_id(b"%dte");
/// 필드: 문서 날짜/시간
pub const FIELD_DOCDATE: u32 = ctrl_id(b"%ddt");
/// 필드: 파일 경로
pub const FIELD_PATH: u32 = ctrl_id(b"%pat");
/// 필드: 메일 머지
pub const FIELD_MAILMERGE: u32 = ctrl_id(b"%mmg");
/// 필드: 상호 참조
pub const FIELD_CROSSREF: u32 = ctrl_id(b"%xrf");
/// 필드: 표 계산식
pub const FIELD_FORMULA: u32 = ctrl_id(b"%fmu");
/// 필드: 문서 요약
pub const FIELD_SUMMARY: u32 = ctrl_id(b"%smr");
/// 필드: 사용자 정보
pub const FIELD_USERINFO: u32 = ctrl_id(b"%usr");
/// 필드: 메모
pub const FIELD_MEMO: u32 = ctrl_id(b"%%me");
/// 필드: 개인정보 보안
pub const FIELD_PRIVATE_INFO: u32 = ctrl_id(b"%cpr");
/// 필드: 차례
pub const FIELD_TOC: u32 = ctrl_id(b"%toc");
/// 필드: 알 수 없음
pub const FIELD_UNKNOWN: u32 = ctrl_id(b"%unk");
/// 필드: 교정부호(삭제)
pub const FIELD_PROOFREADING_DELETE: u32 = ctrl_id(b"%%*d");
/// 필드: 교정부호(단순 변경)
pub const FIELD_PROOFREADING_SIMPLECHANGE: u32 = ctrl_id(b"%%*c");

/// [#4896] IR `FieldType` 이 모델링하지 않는 필드 종류의 **정체성 보존표**.
///
/// OWPML `<hp:fieldBegin type>` 값 ↔ HWP5 필드 ctrl_id. 이 표가 없으면 두 포맷을 오갈 때
/// 종류가 `Unknown` 으로 붕괴하고, 직렬화기가 본문 보존을 위해 `CROSSREF` 로 굳혀
/// 원본 필드 정체성이 영구히 사라진다.
///
/// **실측으로만 채운다.** 10k 코퍼스 실측(hwpx 원본 1,853문서):
/// 열거 밖 값은 `PROOFREADING_MARKS_DELETE` 하나뿐이었고(12회/7문서), 같은 문서에서
/// 한글이 세는 컨트롤 `%%*d` 와 개수까지 일치했다.
///
/// [#5171] `PROOFREADING_MARKS_SIMPLECHANGE` 는 코퍼스의 hwpx **원본에는 없지만** 한글 2022 가
/// 같은 문서를 SaveAs 하면 쓴다(03787: `$RevisionSimpleChange?…` 3개 → 그 값). 원본 컨트롤
/// 인구조사도 `%%*c:3` 이고, rhwp 산출의 type 만 이 값으로 바꿔 재측정하면 인구조사가
/// **원본과 완전히 일치**한다(`%%*c:3,%%*d:1,%clk:34,…`). 종전에는 `CROSSREF` 로 굳었다.
pub const OWPML_EXTRA_FIELD_TYPES: &[(&str, u32)] = &[
    ("PROOFREADING_MARKS_DELETE", FIELD_PROOFREADING_DELETE),
    (
        "PROOFREADING_MARKS_SIMPLECHANGE",
        FIELD_PROOFREADING_SIMPLECHANGE,
    ),
];

/// [#4896] HWP5 는 이 종류의 정체성을 **ctrl_id 가 아니라 command 문자열**로 들고 있다.
///
/// 실측(10k 코퍼스): 교정부호(삭제) 필드는 hwp 원본에서 ctrl_id 가 `%unk` 이고 command 가
/// `$RevisionDelete;` 다. 같은 command 를 hwpx 원본도 그대로 싣고(type 은
/// `PROOFREADING_MARKS_DELETE`), 두 포맷 모두에서 한글은 컨트롤을 `%%*d` 로 센다
/// — 03430(6개)·01838(4개) 등에서 개수까지 일치한다.
pub const OWPML_FIELD_TYPE_BY_COMMAND: &[(&str, &str)] = &[
    ("$RevisionDelete", "PROOFREADING_MARKS_DELETE"),
    // [#5171] 같은 계열의 단순 변경. hwp 원본에서 ctrl_id 는 `%unk`, command 는
    // `$RevisionSimpleChange?<본문>;` 이고 한글은 컨트롤을 `%%*c` 로 센다(03787: 3개).
    ("$RevisionSimpleChange", "PROOFREADING_MARKS_SIMPLECHANGE"),
    // [#5866] 메모(숨은 주석). hwp 는 종류를 command 로 들고 있다 —
    // `MEMO/<memoShapeIDRef>/<번호>/<id?>/<id?>/<작성자>/\;;`. CROSSREF 로 굳히면
    // 한글이 필드 범위를 숨기지 않아 메모 대상 텍스트가 본문 문장에 붙는다
    // (07868·08040·02302). 한글 2024 SaveAs 실측: type="MEMO" + 파라미터
    // 7종(전부 command 에서 유도 가능) + 빈 subList.
    ("MEMO/", "MEMO"),
];

/// [#5140] Measured Hancom BMP symbol to supplementary PUA lookup.
///
/// This measured lookup is not a rule for every HWP5 or HWPX body. Modern HWP5
/// (5.0.1.6 and later) and HWPX retain their Unicode text; the HWPX writer applies
/// a separate versioned body policy. The original 08103/A813 non-conversion
/// observation did not establish its version or a universal exclusion. Keep this
/// lookup unchanged for composeText, whose version rule needs separate evidence.
///
/// 10k 코퍼스 실측(HWP5 원본 6,432개): `0xA000..=0xABFF` 단일 유닛을 쓰는 문서 73건 중
/// 아래 값들이 한글 출력에서 평면 15 로 확인됐다. 두 경로에서 모았다 —
///
/// - **본문 텍스트**(`PARA_TEXT` → `hp:t`): 23개 값이 2,857 / 2,863 = 99.8% 를 덮는다.
///   나머지는 컨트롤 인라인 payload 오독(한글 출력 없음)이거나 당시 `0xA813` 보존 관찰이다.
/// - **글자겹침**(`tcps` → `hp:compose/@composeText`): 06190·06638·08403·08396 을 한글
///   SaveAs HWPX 로 떠서 대조했더니 29개 값이 **107/107 전량** 평면 15 로 갔다(BMP 유지 0).
///
/// **새 값은 한글 실측으로만 추가한다.**
pub const HANCOM_SYMBOL_BMP_TO_PLANE15: &[u16] = &[
    0xA0E1, 0xA12B, //
    // 글자겹침 실측 — 06190 · 08403
    // #10507: 교원능력평가 38쪽의 0xA291은 한컴 2020 HWPX 저장에서 U+F0291이다.
    0xA289, 0xA28A, 0xA291, 0xA292, 0xA293, 0xA294, 0xA295, 0xA296, 0xA297, 0xA298, 0xA299, 0xA29A,
    0xA29B, //
    // 본문 실측
    0xA2B1, 0xA2B2, 0xA2B3, 0xA2B4, 0xA2B5, 0xA2B6, 0xA2B7, 0xA2B8, 0xA2B9, //
    // 글자겹침 실측 — 06638 (0xA2C1·0xA2C2 는 코퍼스에 없어 넣지 않았다)
    0xA2BA, 0xA2BB, 0xA2BC, 0xA2BD, 0xA2BE, 0xA2BF, 0xA2C0, 0xA2C3, 0xA2C4, 0xA2C5, 0xA2C6, 0xA2C7,
    0xA2C8, 0xA2C9, 0xA2CA, 0xA2CB, 0xA2CC, //
    // 본문 실측
    // [#5861] `0xA807` — s36 오라클 20,000경로를 전수로 훑어 "원본에 없던 U+A000~U+ABFF
    // 글자가 저장본에 생긴" 경로를 셌더니 코퍼스 전체에서 1경로·1값만 남았다
    // (`03373.h2x` ×4). 같은 문단의 0xA80A·0xA80E·0xA80F·0xA810 은 아래 목록에 있어
    // 정상으로 나가는데 이 값만 빠져 한글이 Syloti Nagri `ꠇ`(U+A807)로 읽었다.
    0xA2FC, 0xA3C5, 0xA807, 0xA80A, 0xA80E, 0xA80F, 0xA810, 0xA81A, 0xA832, 0xA852, 0xA853, 0xA854,
    0xA855,
];

/// 평면 15 보충 PUA 의 시작 — `0xA000 | X` 의 대응 코드포인트는 `PLANE15_BASE | X` 다.
const PLANE15_BASE: u32 = 0x0F_0000;

/// HWP5 사용자 정의 기호(`0xA000 | X`) → HWPX 평면 15 코드포인트. 표에 없으면 `None`.
pub fn hancom_symbol_to_plane15(unit: u16) -> Option<u32> {
    HANCOM_SYMBOL_BMP_TO_PLANE15
        .contains(&unit)
        .then(|| PLANE15_BASE | u32::from(unit & 0x0FFF))
}

/// HWPX 평면 15 코드포인트 → HWP5 사용자 정의 기호(`0xA000 | X`). 표에 없으면 `None`.
pub fn plane15_to_hancom_symbol(cp: u32) -> Option<u16> {
    if cp & 0xFF_F000 != PLANE15_BASE {
        return None;
    }
    let unit = 0xA000u16 | u16::try_from(cp & 0x0FFF).ok()?;
    HANCOM_SYMBOL_BMP_TO_PLANE15.contains(&unit).then_some(unit)
}

// 한글 2024에서 2620875·3203509·103674를 HWP로 저장하면 세 종류 모두
// %unk이고, 다시 HWPX로 저장하면 명령 이름에 따라 원래 종류가 복원된다.
// %unk만으로는 종류를 알 수 없으므로 양방향 ID 표와 분리한다.
const REVISION_COMMANDS: &[(&str, &str, u32)] = &[
    (
        "$RevisionAttach",
        "PROOFREADING_MARKS_ATTACH",
        ctrl_id(b"%%*a"),
    ),
    ("$RevisionSign", "PROOFREADING_MARKS_SIGN", ctrl_id(b"%sig")),
    ("$RevisionLine", "PROOFREADING_MARKS_LINE", ctrl_id(b"%%*L")),
];

/// 한글 2024의 PARA_TEXT 시작 표식은 HWPX fieldid와 같고 CTRL_HEADER는 %unk이다.
pub fn revision_marker(command: &str) -> Option<u32> {
    revision_by_command(command).map(|(_, id)| id)
}

pub fn is_revision_marker(id: u32) -> bool {
    REVISION_COMMANDS.iter().any(|entry| entry.2 == id)
}

fn revision_by_command(command: &str) -> Option<(&'static str, u32)> {
    let (key, _) = command.split_once([';', '?'])?;
    REVISION_COMMANDS
        .iter()
        .find(|(cmd, _, _)| *cmd == key)
        .map(|&(_, name, id)| (name, id))
}

/// 필드 command → OWPML `type` 문자열 (표에 없으면 `None`).
pub fn owpml_field_type_by_command(command: &str) -> Option<&'static str> {
    if let Some((name, _)) = revision_by_command(command) {
        return Some(name);
    }
    OWPML_FIELD_TYPE_BY_COMMAND
        .iter()
        .find(|(prefix, _)| command.starts_with(prefix))
        .map(|(_, name)| *name)
}

/// OWPML `type` 문자열 → HWP5 필드 ctrl_id (표에 없으면 `None`).
pub fn owpml_extra_field_ctrl_id(type_str: &str) -> Option<u32> {
    if REVISION_COMMANDS
        .iter()
        .any(|(_, name, _)| *name == type_str)
    {
        return Some(FIELD_UNKNOWN);
    }
    OWPML_EXTRA_FIELD_TYPES
        .iter()
        .find(|(name, _)| *name == type_str)
        .map(|(_, id)| *id)
}

/// HWP5 필드 ctrl_id → OWPML `type` 문자열 (표에 없으면 `None`).
pub fn owpml_extra_field_type_str(ctrl_id: u32) -> Option<&'static str> {
    OWPML_EXTRA_FIELD_TYPES
        .iter()
        .find(|(_, id)| *id == ctrl_id)
        .map(|(name, _)| *name)
}

/// ctrl_id가 필드 컨트롤인지 확인 (첫 바이트가 '%')
pub const fn is_field_ctrl_id(id: u32) -> bool {
    (id >> 24) == b'%' as u32
}

/// 4바이트 ASCII 문자열을 u32 컨트롤 ID로 변환 (컴파일 타임)
///
/// HWP 파일에서 ctrl_id는 첫 문자가 MSB에 위치하는 big-endian 문자열 인코딩이다.
/// 예: "secd" → 0x73656364 ('s'=MSB, 'd'=LSB)
/// 파일에서는 DWORD(LE)로 저장되므로 바이트 순서: [0x64, 0x63, 0x65, 0x73]
const fn ctrl_id(s: &[u8; 4]) -> u32 {
    ((s[0] as u32) << 24) | ((s[1] as u32) << 16) | ((s[2] as u32) << 8) | (s[3] as u32)
}

/// 태그 ID를 사람이 읽을 수 있는 이름으로 변환
pub fn tag_name(tag_id: u16) -> &'static str {
    match tag_id {
        HWPTAG_DOCUMENT_PROPERTIES => "DOCUMENT_PROPERTIES",
        HWPTAG_ID_MAPPINGS => "ID_MAPPINGS",
        HWPTAG_BIN_DATA => "BIN_DATA",
        HWPTAG_FACE_NAME => "FACE_NAME",
        HWPTAG_BORDER_FILL => "BORDER_FILL",
        HWPTAG_CHAR_SHAPE => "CHAR_SHAPE",
        HWPTAG_TAB_DEF => "TAB_DEF",
        HWPTAG_NUMBERING => "NUMBERING",
        HWPTAG_BULLET => "BULLET",
        HWPTAG_PARA_SHAPE => "PARA_SHAPE",
        HWPTAG_STYLE => "STYLE",
        HWPTAG_DOC_DATA => "DOC_DATA",
        HWPTAG_DISTRIBUTE_DOC_DATA => "DISTRIBUTE_DOC_DATA",
        HWPTAG_COMPATIBLE_DOCUMENT => "COMPATIBLE_DOCUMENT",
        HWPTAG_LAYOUT_COMPATIBILITY => "LAYOUT_COMPATIBILITY",
        HWPTAG_TRACKCHANGE => "TRACKCHANGE",
        HWPTAG_PARA_HEADER => "PARA_HEADER",
        HWPTAG_PARA_TEXT => "PARA_TEXT",
        HWPTAG_PARA_CHAR_SHAPE => "PARA_CHAR_SHAPE",
        HWPTAG_PARA_LINE_SEG => "PARA_LINE_SEG",
        HWPTAG_PARA_RANGE_TAG => "PARA_RANGE_TAG",
        HWPTAG_CTRL_HEADER => "CTRL_HEADER",
        HWPTAG_LIST_HEADER => "LIST_HEADER",
        HWPTAG_PAGE_DEF => "PAGE_DEF",
        HWPTAG_FOOTNOTE_SHAPE => "FOOTNOTE_SHAPE",
        HWPTAG_PAGE_BORDER_FILL => "PAGE_BORDER_FILL",
        HWPTAG_SHAPE_COMPONENT => "SHAPE_COMPONENT",
        HWPTAG_TABLE => "TABLE",
        HWPTAG_SHAPE_COMPONENT_LINE => "SHAPE_LINE",
        HWPTAG_SHAPE_COMPONENT_RECTANGLE => "SHAPE_RECTANGLE",
        HWPTAG_SHAPE_COMPONENT_ELLIPSE => "SHAPE_ELLIPSE",
        HWPTAG_SHAPE_COMPONENT_ARC => "SHAPE_ARC",
        HWPTAG_SHAPE_COMPONENT_POLYGON => "SHAPE_POLYGON",
        HWPTAG_SHAPE_COMPONENT_CURVE => "SHAPE_CURVE",
        HWPTAG_SHAPE_COMPONENT_OLE => "SHAPE_OLE",
        HWPTAG_SHAPE_COMPONENT_PICTURE => "SHAPE_PICTURE",
        HWPTAG_SHAPE_COMPONENT_CONTAINER => "SHAPE_CONTAINER",
        HWPTAG_CTRL_DATA => "CTRL_DATA",
        HWPTAG_EQEDIT => "EQEDIT",
        HWPTAG_SHAPE_COMPONENT_TEXTART => "SHAPE_TEXTART",
        HWPTAG_FORM_OBJECT => "FORM_OBJECT",
        HWPTAG_MEMO_SHAPE => "MEMO_SHAPE",
        HWPTAG_MEMO_LIST => "MEMO_LIST",
        HWPTAG_FORBIDDEN_CHAR => "FORBIDDEN_CHAR",
        HWPTAG_CHART_DATA => "CHART_DATA",
        _ => "UNKNOWN",
    }
}

/// 컨트롤 ID를 사람이 읽을 수 있는 이름으로 변환
pub fn ctrl_name(ctrl_id: u32) -> &'static str {
    match ctrl_id {
        CTRL_SECTION_DEF => "SectionDef",
        CTRL_COLUMN_DEF => "ColumnDef",
        CTRL_TABLE => "Table",
        CTRL_EQUATION => "Equation",
        CTRL_GEN_SHAPE => "GenShape",
        CTRL_HEADER => "Header",
        CTRL_FOOTER => "Footer",
        CTRL_FOOTNOTE => "Footnote",
        CTRL_ENDNOTE => "Endnote",
        CTRL_AUTO_NUMBER => "AutoNumber",
        CTRL_NEW_NUMBER => "NewNumber",
        CTRL_PAGE_NUM_POS => "PageNumPos",
        CTRL_PAGE_NUM_CTRL => "PageNumCtrl",
        CTRL_PAGE_HIDE => "PageHide",
        CTRL_INDEX_MARK => "IndexMark",
        CTRL_TITLE_MARK_IGNORE_ON => "TitleMark(ignore)",
        CTRL_TITLE_MARK_IGNORE_OFF => "TitleMark",
        CTRL_BOOKMARK => "Bookmark",
        CTRL_TCPS => "Tcps",
        CTRL_FORM => "Form",
        CTRL_CHAR_OVERLAP => "CharOverlap",
        CTRL_HIDDEN_COMMENT => "HiddenComment",
        _ => "Unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tag_values() {
        assert_eq!(HWPTAG_BEGIN, 0x010);
        assert_eq!(HWPTAG_DOCUMENT_PROPERTIES, 16);
        assert_eq!(HWPTAG_PARA_HEADER, 66);
        assert_eq!(HWPTAG_PARA_TEXT, 67);
        assert_eq!(HWPTAG_TABLE, 77);
    }

    #[test]
    fn test_ctrl_id() {
        assert_eq!(CTRL_TABLE, u32::from_be_bytes(*b"tbl "));
        assert_eq!(CTRL_SECTION_DEF, u32::from_be_bytes(*b"secd"));
        assert_eq!(CTRL_HEADER, u32::from_be_bytes(*b"head"));
        assert_eq!(CTRL_FOOTER, u32::from_be_bytes(*b"foot"));
    }

    #[test]
    fn test_tag_name() {
        assert_eq!(tag_name(HWPTAG_PARA_HEADER), "PARA_HEADER");
        assert_eq!(tag_name(HWPTAG_CHAR_SHAPE), "CHAR_SHAPE");
        assert_eq!(tag_name(0xFFFF), "UNKNOWN");
    }

    #[test]
    fn test_ctrl_name() {
        assert_eq!(ctrl_name(CTRL_TABLE), "Table");
        assert_eq!(ctrl_name(CTRL_GEN_SHAPE), "GenShape");
        assert_eq!(ctrl_name(0), "Unknown");
    }

    // [#5140] 사용자 정의 기호 ↔ 평면 15 사상 계약은
    // `tests/cases/issue_5140_hancom_symbol_plane15.rs` 에 있다. 검사 대상이 모두 공개
    // 항목이라 제품 소스의 단위시험을 늘리지 않고 통합 테스트로 뒀다.
}
