//! 표/셀 CRUD + 속성 조회·수정 관련 native 메서드

use super::super::helpers::{
    border_line_type_to_u8_val, color_ref_to_css, fill_json_values, json_bool, json_u32,
    navigate_path_to_table,
};
use crate::document_core::{DocumentCore, TableTransposeClipboard};
use crate::error::HwpError;
use crate::model::control::Control;
use crate::model::event::DocumentEvent;
use crate::model::path::{path_from_flat, PathSegment};
use crate::model::shape::common_obj_offsets;
use crate::model::table::MIN_RESIZED_CELL_SIZE;

/// [#6388] 표 CTRL_HEADER raw 캐시의 한 필드를 제자리에 덧쓴다 — **raw 를 늘리지 않는다.**
///
/// 표는 `raw_ctrl_data` 가 정본이라(`serializer/control.rs::serialize_table`) raw 가 비어
/// 있으면 저장기가 `common` 합성 경로로 간다 — HWPX 파스본·신설 표를 위해 #1916 이 세운
/// 계약이다. 종전에는 `while len < 필요길이 { push(0) }` 으로 raw 를 늘렸는데, 그러면
/// **빈 raw 가 "있는" raw 로 바뀌어** 합성 경로가 끊기고 12바이트짜리 CTRL_HEADER 가
/// 방출됐다. offset 12 이후의 width(12..16)·height(16..20)·여백(24..32)·instance_id(32..36)
/// 가 그 순간 사라진다(실측: HWPX 파스본 표를 옮겨 저장하면 45152x58826 → 0x0).
///
/// 길이가 모자라면 조용히 건너뛴다. 그래도 값을 잃지 않는다 — 호출자가 `common` 을 함께
/// 갱신하고 그쪽이 합성 원천이기 때문이다. `Table::update_ctrl_dimensions` 가 이미 쓰는
/// 가드와 같은 규칙이다.
fn patch_raw_ctrl_field(raw: &mut [u8], range: std::ops::Range<usize>, bytes: &[u8]) {
    if raw.len() >= range.end {
        raw[range].copy_from_slice(bytes);
    }
}

/// 개체 번호까지만 있는 표 CTRL_HEADER raw 에 「쪽나눔 방지」 자리를 낸다.
///
/// 새 표(`createTable`·`createTableEx`·HTML 붙여넣기)의 raw 는 개체 번호 뒤에 빈 설명문 길이 2바이트만 둔
/// 38바이트다. 이 짧은 배치는 「쪽나눔 방지」를 꺼짐으로 읽는 유효한 저장본이지만,
/// [`patch_raw_ctrl_field`] 가 건너뛰므로 값을 켤 수 없었다. 켤 때만 표준 배치(쪽나눔 방지 4바이트 +
/// 설명문 길이 2바이트)로 바꿔, 이 속성을 쓰지 않는 새 표의 저장 바이트는 그대로 둔다.
/// 빈 raw(HWPX 파스본)는 `common` 합성 경로가 소유하므로 건드리지 않는다.
fn extend_raw_ctrl_for_prevent_page_break(raw: &mut Vec<u8>) {
    let short = common_obj_offsets::MIN_LEN..common_obj_offsets::MIN_LEN_WITH_PREVENT_PAGE_BREAK;
    if short.contains(&raw.len()) && raw[common_obj_offsets::MIN_LEN..].iter().all(|&b| b == 0) {
        const EMPTY_DESCRIPTION_LEN: usize = 2;
        raw.resize(
            common_obj_offsets::MIN_LEN_WITH_PREVENT_PAGE_BREAK + EMPTY_DESCRIPTION_LEN,
            0,
        );
    }
}

/// [#7189] 셀 하나의 크기 조절 요청.
///
/// 평면 API 와 경로 API 가 같은 본문을 공유하므로 함수 안이 아니라 모듈 수준에 둔다.
struct CellResizeUpdate {
    cell_idx: usize,
    width_delta: i32,
    height_delta: i32,
}

/// 칸 경계 옮기기 계획 (`plan_cell_edge_move`) — 평면·경로판이 함께 쓴다.
pub(super) struct CellEdgePlan {
    axis: crate::model::table::CellSizeAxis,
    touched: crate::model::table::CellEdgeNeighbours,
    /// 실제로 옮길 양(HWPUNIT). 바닥에 닿으면 요청보다 작다.
    delta: i64,
    /// 높이일 때 그린 행 경계 좌표(HWPUNIT, 길이 = 행 수 + 1).
    rows: Vec<i64>,
}

/// 칸 경계를 옮기지 않았을 때(마지막 열·행, 바닥) 응답.
pub(super) const EDGE_UNCHANGED: &str = "{\"ok\":true,\"changed\":false}";

/// 셀 크기 같게 맞추기 응답. `cellMap[옛 셀 번호]`는 다시 정렬한 뒤의 셀 번호다.
fn equalize_answer(changed: bool, row_count: u16, col_count: u16, moved_to: &[usize]) -> String {
    let moved_to: Vec<String> = moved_to.iter().map(usize::to_string).collect();
    super::super::helpers::json_ok_with(&format!(
        "\"changed\":{},\"rowCount\":{},\"colCount\":{},\"cellMap\":[{}]",
        changed,
        row_count,
        col_count,
        moved_to.join(",")
    ))
}

/// 셀 크기 같게 맞추기에서 표를 그대로 둔 응답 — 기존 호출자가 읽는 크기와 제자리 `cellMap`을 함께 준다.
pub(super) fn equalize_unchanged(table: &crate::model::table::Table) -> String {
    let same: Vec<usize> = (0..table.cells.len()).collect();
    equalize_answer(false, table.row_count, table.col_count, &same)
}

/// 행·열별 독립 셀 경계는 HWP/HWPX 에 편집 의도를 저장할 수 없다.
const LOCAL_RESIZE_UNSUPPORTED: &str =
    "행\u{b7}열별 독립 셀 경계는 HWP/HWPX에 편집 의도를 저장할 수 없어 지원하지 않습니다";

/// `split_table_native`의 표 자르기 부분: `table`을 `at_row` 행 앞까지로 줄이고 뒤 표를
/// 돌려준다. 뒤 표는 `back_id` 신원을 받는다. 검증에 실패하면 `table`은 그대로다.
/// 경로판(`split_table_by_path_native`)과 같은 규칙을 쓰려고 나눠 둔다.
pub(super) fn split_table_rows(
    table: &mut crate::model::table::Table,
    at_row: u16,
    back_id: u32,
) -> Result<crate::model::table::Table, HwpError> {
    if at_row == 0 {
        return Err(HwpError::RenderError(
            "첫 번째 줄에서는 표 나누기를 할 수 없습니다".to_string(),
        ));
    }
    if at_row >= table.row_count {
        return Err(HwpError::RenderError(format!(
            "행 인덱스 {} 범위 초과 (총 {}행)",
            at_row, table.row_count
        )));
    }
    // 손상된 row/span은 이후 row 이동·그리드 재구축에서 overflow나 wrap을
    // 만들 수 있으므로, 어떤 문서 변형보다 먼저 거절한다. 세로 병합 셀이
    // 분할 행을 가로지르면 양쪽 어디에도 온전히 속할 수 없다 — 한컴도 이
    // 경우 나누기를 막는다.
    for cell in &table.cells {
        let row_end = u32::from(cell.row) + u32::from(cell.row_span);
        if cell.row_span == 0 || row_end > u32::from(table.row_count) {
            return Err(HwpError::RenderError(format!(
                "손상된 표 셀 행 범위: row={}, row_span={}, 총 {}행",
                cell.row, cell.row_span, table.row_count
            )));
        }
        if cell.row < at_row && row_end > u32::from(at_row) {
            return Err(HwpError::RenderError(
                "세로로 합쳐진 셀이 걸쳐 있어 이 위치에서 나눌 수 없습니다".to_string(),
            ));
        }
    }

    // 뒤 표: 속성 상속을 위해 통째로 복제한 뒤 행을 갈라낸다.
    let original_table_width = table.common.width;
    let mut back = table.clone();
    back.cells.retain(|c| c.row >= at_row);
    for cell in &mut back.cells {
        cell.row -= at_row;
    }
    back.row_count -= at_row;
    // row_sizes(행별 셀 수)는 산술 분할 대신 셀에서 재계산한다 — 파싱이
    // 불완전해 row_sizes 가 row_count 와 어긋난 문서에서도 직렬화가 깨지지
    // 않게 한다.
    back.rebuild_row_sizes();
    // 캡션은 앞 표에 남긴다.
    back.caption = None;
    // zone(셀 영역 서식)은 행 범위로 갈라 보존한다. 분할선을 가로지르는
    // zone 은 양쪽으로 잘라 담는다 (서식 무음 소실 방지).
    back.zones = table
        .zones
        .iter()
        .filter(|z| z.end_row >= at_row)
        .map(|z| {
            let mut z = z.clone();
            z.start_row = z.start_row.saturating_sub(at_row);
            z.end_row -= at_row;
            z
        })
        .collect();
    // 앞 표와 이동한 셀/내부 컨트롤의 신원은 유지한다.
    back.common.instance_id = back_id;
    if back.raw_ctrl_data.len() >= common_obj_offsets::INSTANCE_ID.end {
        back.raw_ctrl_data[common_obj_offsets::INSTANCE_ID].copy_from_slice(&back_id.to_le_bytes());
    }
    back.rebuild_grid();
    back.update_ctrl_dimensions();
    back.common.width = original_table_width;
    if back.raw_ctrl_data.len() >= common_obj_offsets::WIDTH.end {
        back.raw_ctrl_data[common_obj_offsets::WIDTH]
            .copy_from_slice(&original_table_width.to_le_bytes());
    }

    // 앞 표: at_row 이후를 잘라낸다.
    table.cells.retain(|c| c.row < at_row);
    table.row_count = at_row;
    table.rebuild_row_sizes();
    table.zones.retain(|z| z.start_row < at_row);
    for z in &mut table.zones {
        if z.end_row >= at_row {
            z.end_row = at_row - 1;
        }
    }
    table.rebuild_grid();
    table.update_ctrl_dimensions();
    table.common.width = original_table_width;
    if table.raw_ctrl_data.len() >= common_obj_offsets::WIDTH.end {
        table.raw_ctrl_data[common_obj_offsets::WIDTH]
            .copy_from_slice(&original_table_width.to_le_bytes());
    }
    Ok(back)
}

/// 표 나누기의 사이 빈 문단과 뒤 표 host 문단(create_table_native 의 문단 골격과 동일 계약).
/// 두 문단 모두 앞 표 host 문단의 문단 모양·첫 글자 모양을 받는다.
pub(super) fn table_split_paragraphs(
    host_para_shape_id: u16,
    host_char_shape_id: u32,
    back_table: crate::model::table::Table,
) -> (
    crate::model::paragraph::Paragraph,
    crate::model::paragraph::Paragraph,
) {
    use crate::model::paragraph::{CharShapeRef, LineSeg, Paragraph};

    let make_raw_header_extra = || {
        let mut extra = vec![0u8; 10];
        extra[0..2].copy_from_slice(&1u16.to_le_bytes());
        extra[4..6].copy_from_slice(&1u16.to_le_bytes());
        extra
    };
    let make_skeleton_para = || Paragraph {
        text: String::new(),
        char_count: 1,
        control_mask: 0,
        char_shapes: vec![CharShapeRef {
            start_pos: 0,
            char_shape_id: host_char_shape_id,
        }],
        line_segs: vec![LineSeg {
            text_start: 0,
            line_height: 1000,
            text_height: 1000,
            baseline_distance: 850,
            line_spacing: 600,
            segment_width: 0,
            tag: LineSeg::TAG_SINGLE_SEGMENT_LINE,
            ..Default::default()
        }],
        para_shape_id: host_para_shape_id,
        style_id: 0,
        has_para_text: false,
        raw_header_extra: make_raw_header_extra(),
        ..Default::default()
    };
    let between_para = make_skeleton_para();
    let back_para = Paragraph {
        char_count: 9, // 확장 제어문자(8) + 문단끝(1)
        control_mask: 0x0000_0800,
        controls: vec![Control::Table(Box::new(back_table))],
        ctrl_data_records: vec![None],
        has_para_text: true,
        ..make_skeleton_para()
    };
    (between_para, back_para)
}

/// `merge_table_with_next_native`의 다음 표 찾기: `paragraphs[host_idx]`의 `control_idx` 표
/// 뒤에서 붙일 표를 찾는다. 사이에는 빈 문단만 허용하고, 앞 표 문단의 표 뒤 내용·뒤 표
/// 문단의 다른 내용·뒤 표 캡션은 거절한다. 경로판은 같은 칸(글상자)의 문단 목록에서 찾는다.
/// 돌려줌: (뒤 표 문단, 뒤 표 컨트롤, 뒤 표 행 수, 뒤 표가 참조하는 최대 행).
pub(super) fn next_table_to_attach(
    paragraphs: &[crate::model::paragraph::Paragraph],
    host_idx: usize,
    control_idx: usize,
) -> Result<(usize, usize, u16, u16), HwpError> {
    // 앞 표 문단에서 표 뒤에 놓인 글자와 컨트롤도 두 표 사이 내용이다(#9933).
    let host = &paragraphs[host_idx];
    if let Some(&at) = host.control_text_positions().get(control_idx) {
        let text_after: String = host.text.chars().skip(at).collect();
        if !text_after.trim().is_empty() || host.controls.len() > control_idx + 1 {
            return Err(HwpError::RenderError(
                "표 사이에 다른 내용이 있어 붙일 수 없습니다".to_string(),
            ));
        }
    }
    let mut found: Option<(usize, usize, u16, u16)> = None;
    for (idx, para) in paragraphs.iter().enumerate().skip(host_idx + 1) {
        let table_ctrl = para
            .controls
            .iter()
            .position(|c| matches!(c, Control::Table(_)));
        if let Some(ci) = table_ctrl {
            // host 문단에 표 외 내용이 있으면 한컴과 동일하게 거부.
            if !para.text.trim().is_empty() || para.controls.len() != 1 {
                return Err(HwpError::RenderError(
                    "표 사이에 다른 내용이 있어 붙일 수 없습니다".to_string(),
                ));
            }
            let Control::Table(back) = &para.controls[ci] else {
                unreachable!("표 컨트롤 위치 확인됨")
            };
            // 뒤 표 캡션은 무음 소실 대신 명시 거부 — 사용자가 캡션을
            // 지우고 다시 시도할 수 있게 한다.
            if back.caption.is_some() {
                return Err(HwpError::RenderError(
                    "뒤 표에 캡션이 있어 붙일 수 없습니다. 캡션을 지운 뒤 다시 시도하세요"
                        .to_string(),
                ));
            }
            // row_count 뿐 아니라 셀·zone·행별 폭이 실제로 참조하는 최대
            // 행도 함께 잰다 — 손상 문서는 row_count 범위 밖 행을 가질 수
            // 있고, 그대로 오프셋을 더하면 u16 오버플로가 난다.
            let max_row = back
                .cells
                .iter()
                .map(|c| c.row)
                .chain(back.zones.iter().map(|z| z.start_row.max(z.end_row)))
                .max()
                .unwrap_or(0)
                .max(back.row_count.saturating_sub(1));
            found = Some((idx, ci, back.row_count, max_row));
            break;
        }
        if !para.text.trim().is_empty() || !para.controls.is_empty() {
            return Err(HwpError::RenderError(
                "표 사이에 다른 내용이 있어 붙일 수 없습니다".to_string(),
            ));
        }
    }
    found.ok_or_else(|| HwpError::RenderError("붙일 다음 표가 없습니다".to_string()))
}

/// 표 붙이기 뒤 행 수가 u16 범위를 넘으면 거절한다(문서 변형 전 검증).
pub(super) fn check_attached_row_count(
    front_rows: u16,
    back_rows: u16,
    back_max_row: u16,
) -> Result<(), HwpError> {
    if front_rows as u32 + back_rows as u32 > u16::MAX as u32
        || front_rows as u32 + back_max_row as u32 > u16::MAX as u32
    {
        return Err(HwpError::RenderError(
            "붙인 표의 행 수가 최대치(65535)를 넘습니다".to_string(),
        ));
    }
    Ok(())
}

/// `merge_table_with_next_native`의 행 이어붙이기: 뒤 표 행의 칸 배치를 유지하며 `table`
/// 아래에 잇고, 표 외곽 폭은 결합된 열 격자로 다시 계산한다.
pub(super) fn append_table_rows(
    table: &mut crate::model::table::Table,
    back_table: crate::model::table::Table,
) {
    let front_rows = table.row_count;
    let mut back_cells = back_table.cells;
    for cell in &mut back_cells {
        cell.row += front_rows;
    }
    table.cells.extend(back_cells);
    table.row_count += back_table.row_count;
    // row_sizes(행별 셀 수)는 이어붙인 셀에서 재계산한다 — 어느 쪽이든
    // row_sizes 가 어긋나 있던 문서에서도 결과가 자기 일관된다.
    table.rebuild_row_sizes();
    table.col_count = table.col_count.max(back_table.col_count);
    // zone 서식 보존: 뒤 표 zone 은 행 오프셋을 더해 이어 붙인다.
    let mut back_zones = back_table.zones;
    for z in &mut back_zones {
        z.start_row += front_rows;
        z.end_row += front_rows;
    }
    table.zones.extend(back_zones);
    table.rebuild_grid();
    table.update_ctrl_dimensions();
}

/// 셀을 나눌 때 새 셀이 쓸 테두리 정의를 모은다. 나누기가 실패하면 문서에 더하지 않는다.
pub(super) struct SplitBorderFills {
    fills: Vec<crate::model::style::BorderFill>,
    stored_len: usize,
}

impl SplitBorderFills {
    fn new(fills: &[crate::model::style::BorderFill]) -> Self {
        Self {
            fills: fills.to_vec(),
            stored_len: fills.len(),
        }
    }

    /// `id`에서 `side`의 맞은편 선을 `side`의 선으로 바꾼 정의의 번호. 같은 정의가 있으면 다시 쓴다.
    pub(super) fn for_new_cell(
        &mut self,
        id: u16,
        side: crate::model::table::SplitBorderSide,
    ) -> u16 {
        use super::super::helpers::border_fills_equal;
        use crate::model::table::SplitBorderSide::{Bottom, Left, Right, Top};
        let Some(source) = usize::from(id)
            .checked_sub(1)
            .and_then(|i| self.fills.get(i))
        else {
            return id;
        };
        // 테두리 배열 차례는 왼쪽·오른쪽·위·아래다.
        let (from, to) = match side {
            Left => (0, 1),
            Right => (1, 0),
            Top => (2, 3),
            Bottom => (3, 2),
        };
        let mut fill = source.clone();
        fill.borders[to] = fill.borders[from];
        // 원본 레코드가 남으면 저장할 때 바꾼 선이 사라진다.
        fill.raw_data = None;
        if border_fills_equal(source, &fill) {
            return id;
        }
        if let Some(index) = self.fills.iter().position(|f| border_fills_equal(f, &fill)) {
            return u16::try_from(index + 1).unwrap_or(id);
        }
        let Ok(new_id) = u16::try_from(self.fills.len() + 1) else {
            return id;
        };
        self.fills.push(fill);
        new_id
    }

    fn into_added(mut self) -> Vec<crate::model::style::BorderFill> {
        self.fills.split_off(self.stored_len)
    }
}

impl DocumentCore {
    pub(crate) fn get_table_mut(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<&mut crate::model::table::Table, HwpError> {
        let path = path_from_flat(parent_para_idx, control_idx);
        self.get_table_by_path(section_idx, &path)
    }

    /// DocumentPath를 사용하여 임의 깊이의 표에 대한 가변 참조를 얻는다.
    pub(crate) fn get_table_by_path(
        &mut self,
        section_idx: usize,
        path: &[PathSegment],
    ) -> Result<&mut crate::model::table::Table, HwpError> {
        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과",
                section_idx
            )));
        }
        let section = &mut self.document.sections[section_idx];
        navigate_path_to_table(&mut section.paragraphs, path)
    }

    /// 표에 행을 삽입한다 (네이티브).
    pub fn insert_table_row_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        row_idx: u16,
        below: bool,
    ) -> Result<String, HwpError> {
        // [#9803] 한컴은 줄을 넣은 뒤 표 높이(sz)를 행 내용이 달라진 만큼만 바꾼다(새 줄 높이만큼).
        // 모델 편집이 적는 높이는 행 높이 비례 추정이라 행이 고르지 않으면 어긋나므로, 표 안의 표
        // 경로판과 같은 측정(`with_path_heights`)으로 적는다.
        let (row_count, col_count) = self.with_path_heights(
            section_idx,
            parent_para_idx,
            &[(control_idx, 0, 0)],
            |doc| {
                doc.mutate_table_structure(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    super::border_paint_structure::StructureEdit::InsertRow(row_idx, below),
                )
            },
        )?;

        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::TableRowInserted {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"rowCount\":{},\"colCount\":{}",
            row_count, col_count
        )))
    }

    /// 표에 열을 삽입한다 (네이티브).
    pub fn insert_table_column_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        col_idx: u16,
        right: bool,
    ) -> Result<String, HwpError> {
        let (row_count, col_count) = self.mutate_table_structure(
            section_idx,
            parent_para_idx,
            control_idx,
            super::border_paint_structure::StructureEdit::InsertColumn(col_idx, right),
        )?;

        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::TableColumnInserted {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"rowCount\":{},\"colCount\":{}",
            row_count, col_count
        )))
    }

    /// 표에서 행을 삭제한다 (네이티브).
    pub fn delete_table_row_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        row_idx: u16,
    ) -> Result<String, HwpError> {
        use crate::renderer::composer::{
            paragraph_flow_end, recalculate_section_vpos_with_start, stored_owned_tac_line,
            SectionReflowStart,
        };

        // 표가 홀로 소유하던 저장 줄에는 삭제 전 외곽 높이가 남는다. 편집 전에
        // 소유권과 저장 끝을 확보해 두어 표를 줄인 뒤 같은 쪽의 뒤 문단만 이어 붙인다.
        let stored_start = self.document.sections.get(section_idx).and_then(|section| {
            let parent = section.paragraphs.get(parent_para_idx)?;
            let (index, line) = stored_owned_tac_line(parent, control_idx)?;
            (index == 0
                && parent.line_segs.len() == 1
                // 수식·양식 등과 공유하는 줄은 표 높이만으로 갱신할 수 없다.
                && !parent.controls.iter().enumerate().any(|(index, control)| {
                    index != control_idx && control.is_logical_inline()
                })
                && !parent.cell_format_vpos_dirty
                && line.line_height > 0
                && line.text_height == line.line_height
                && (0..=line.line_height).contains(&line.baseline_distance))
            .then(|| SectionReflowStart {
                stored_end: paragraph_flow_end(parent),
                retained_origin: Some(line.vertical_pos),
                edited: true,
                successor_lead: None,
                previous_shape: None,
            })
        });
        // [#9803] 줄 넣기와 같게, 지운 줄의 내용 높이만큼만 표 높이를 줄인다.
        let (row_count, col_count) = self.with_path_heights(
            section_idx,
            parent_para_idx,
            &[(control_idx, 0, 0)],
            |doc| {
                doc.mutate_table_structure(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    super::border_paint_structure::StructureEdit::DeleteRow(row_idx),
                )
            },
        )?;

        let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
        if let Some(start) = stored_start {
            let paragraphs = &mut self.document.sections[section_idx].paragraphs;
            let parent = &mut paragraphs[parent_para_idx];
            if let Control::Table(table) = &parent.controls[control_idx] {
                let outer_height = i64::from(table.common.height)
                    + i64::from(table.outer_margin_top)
                    + i64::from(table.outer_margin_bottom);
                let line = &mut parent.line_segs[0];
                if let Ok(height) = i32::try_from(outer_height) {
                    if height > 0 && height != line.line_height {
                        let previous = i64::from(line.line_height);
                        line.baseline_distance =
                            ((i64::from(line.baseline_distance) * i64::from(height) + previous / 2)
                                / previous) as i32;
                        line.line_height = height;
                        line.text_height = height;
                        recalculate_section_vpos_with_start(
                            paragraphs,
                            parent_para_idx,
                            None,
                            start,
                            &self.styles,
                            self.dpi,
                            doc_hwp3_layout,
                        );
                    }
                }
            }
        }
        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::TableRowDeleted {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"rowCount\":{},\"colCount\":{}",
            row_count, col_count
        )))
    }

    /// 표에서 열을 삭제한다 (네이티브).
    pub fn delete_table_column_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        col_idx: u16,
    ) -> Result<String, HwpError> {
        let (row_count, col_count) = self.mutate_table_structure(
            section_idx,
            parent_para_idx,
            control_idx,
            super::border_paint_structure::StructureEdit::DeleteColumn(col_idx),
        )?;

        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::TableColumnDeleted {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"rowCount\":{},\"colCount\":{}",
            row_count, col_count
        )))
    }

    /// 표를 지정 행에서 두 개로 나눈다 (한컴 [표-표 나누기], table(dividing).htm).
    ///
    /// `at_row` 행부터 새 표가 시작된다. 첫 행(0)에서는 한컴과 동일하게 거부한다.
    /// 뒤 표는 앞 표의 속성(테두리·폭·바깥 여백 등)을 상속하고, 캡션은 앞 표에
    /// 남긴다. 두 표 사이에는 한컴처럼 빈 문단 하나를 둔다.
    pub fn split_table_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        at_row: u16,
    ) -> Result<String, HwpError> {
        let inherit_text_reflow =
            self.table_text_reflowed_path_exists(section_idx, parent_para_idx, control_idx);
        let host_para_shape_id;
        let host_char_shape_id;
        {
            let para = self
                .document
                .sections
                .get(section_idx)
                .and_then(|s| s.paragraphs.get(parent_para_idx))
                .ok_or_else(|| HwpError::RenderError("문단 인덱스 범위 초과".to_string()))?;
            host_para_shape_id = para.para_shape_id;
            host_char_shape_id = para
                .char_shapes
                .first()
                .map(|cs| cs.char_shape_id)
                .unwrap_or(0);
        }

        // 분할은 자식의 복제가 아니라 이동이다. 새로 생기는 뒤 표만 문서 전체의
        // 미사용 ID를 받는다. 할당 실패 시 원본 표를 변경하지 않는다.
        let back_id = super::clone_identity::next_instance_id(&self.document)?;
        let back_table = split_table_rows(
            self.get_table_mut(section_idx, parent_para_idx, control_idx)?,
            at_row,
            back_id,
        )?;
        let (between_para, back_para) =
            table_split_paragraphs(host_para_shape_id, host_char_shape_id, back_table);

        let successor_lead = self.successor_object_lead(section_idx, parent_para_idx + 1);
        let paragraphs = &mut self.document.sections[section_idx].paragraphs;
        paragraphs.insert(parent_para_idx + 1, between_para);
        paragraphs.insert(parent_para_idx + 2, back_para);
        if inherit_text_reflow {
            self.mark_table_text_reflowed_after_edit(section_idx, parent_para_idx + 2, 0)?;
        }

        // [Task #2299] 신규 문단(사이 빈 문단·뒤 표 host)의 placeholder vpos 를
        // 흐름에 연결한다 — 방치하면 vertical_pos=0 이 저장 단/쪽 리셋으로
        // 오인·고착된다. 앞 표 host 는 높이가 줄었으므로 함께 reflow 한다.
        // (create_table_native 의 동일 계약 블록 참조)
        let fresh_end =
            (parent_para_idx + 3).min(self.document.sections[section_idx].paragraphs.len());
        for i in parent_para_idx..fresh_end {
            self.reflow_paragraph(section_idx, i);
        }
        let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
        crate::renderer::composer::recalculate_section_vpos_with_start(
            &mut self.document.sections[section_idx].paragraphs,
            parent_para_idx,
            Some(parent_para_idx + 1..fresh_end),
            crate::renderer::composer::SectionReflowStart::keeping_lead(None, successor_lead),
            &self.styles,
            self.dpi,
            doc_hwp3_layout,
        );

        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::TableSplit {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"frontRows\":{},\"backParaIdx\":{}",
            at_row,
            parent_para_idx + 2
        )))
    }

    /// 현재 표에 다음 표를 이어 붙인다 (한컴 [표-표 붙이기], table(attach).htm).
    ///
    /// 표 사이에 빈 문단만 있어야 하며, 내용(텍스트·컨트롤)이 있으면 거부한다.
    /// 뒤 표 행의 칸 배치를 유지하며, 표 외곽 폭은 결합된 열 격자로 계산한다.
    /// 뒤 표의 host 문단과 사이 빈 문단들은 제거된다.
    pub fn merge_table_with_next_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<String, HwpError> {
        use crate::model::control::Control;

        // 1) 다음 표 위치 탐색 — 사이에는 빈 문단만 허용.
        let (back_para_idx, back_ctrl_idx, back_rows, back_max_row) = {
            let section = self
                .document
                .sections
                .get(section_idx)
                .ok_or_else(|| HwpError::RenderError("구역 인덱스 범위 초과".to_string()))?;
            if parent_para_idx >= section.paragraphs.len() {
                return Err(HwpError::RenderError("문단 인덱스 범위 초과".to_string()));
            }
            next_table_to_attach(&section.paragraphs, parent_para_idx, control_idx)?
        };
        let merged_text_reflow =
            self.table_text_reflowed_path_exists(section_idx, parent_para_idx, control_idx)
                || self.table_text_reflowed_path_exists(section_idx, back_para_idx, back_ctrl_idx);

        // 2) 남은 검증을 문서 변형 전에 끝낸다 — 여기서 실패하면 문서는 그대로다.
        //    (뒤 표를 먼저 remove 하면 실패 경로에서 뒤 표가 소실된다.)
        let front_rows = self
            .get_table_mut(section_idx, parent_para_idx, control_idx)?
            .row_count;
        check_attached_row_count(front_rows, back_rows, back_max_row)?;

        // 3) 뒤 표 분리 회수.
        let (back_table, back_reflow_key) = {
            let para = &mut self.document.sections[section_idx].paragraphs[back_para_idx];
            match para.controls.remove(back_ctrl_idx) {
                Control::Table(t) => {
                    let key = super::super::TableTextReflowKey::from_table(t.as_ref());
                    (*t, key)
                }
                _ => unreachable!("표 컨트롤 위치 확인됨"),
            }
        };
        self.render_normalization
            .text_reflowed_tables
            .remove(&back_reflow_key);

        // 4) 앞 표에 행 이어붙이기. (이 조회는 2)에서 이미 성공한 재차용이라
        //    실패하지 않는다 — borrow 를 좁히기 위한 재조회일 뿐이다.)
        append_table_rows(
            self.get_table_mut(section_idx, parent_para_idx, control_idx)?,
            back_table,
        );

        // 5) 사이 빈 문단들과 뒤 표 host 문단 제거.
        self.document.sections[section_idx]
            .paragraphs
            .drain(parent_para_idx + 1..=back_para_idx);
        if merged_text_reflow {
            self.mark_table_text_reflowed_after_edit(section_idx, parent_para_idx, control_idx)?;
        }

        // [Task #2299] host 표 높이가 늘고 뒤 문단들이 당겨졌으므로 저장 vpos 를
        // 재계산한다 — 방치하면 stale vpos 가 그대로 직렬화된다.
        // (delete_table_control_native 의 동일 계약 블록 참조)
        let stored_end_for_reset = crate::renderer::composer::paragraph_flow_end(
            &self.document.sections[section_idx].paragraphs[parent_para_idx],
        );
        self.reflow_paragraph(section_idx, parent_para_idx);
        let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
        crate::renderer::composer::recalculate_section_vpos(
            &mut self.document.sections[section_idx].paragraphs,
            parent_para_idx,
            None,
            stored_end_for_reset,
            &self.styles,
            self.dpi,
            doc_hwp3_layout,
        );

        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::TablesMerged {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"rowCount\":{}",
            front_rows + back_rows
        )))
    }

    /// 표 셀을 병합한다 (네이티브).
    pub fn merge_table_cells_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        start_row: u16,
        start_col: u16,
        end_row: u16,
        end_col: u16,
    ) -> Result<String, HwpError> {
        let cell_count = self.with_path_heights(
            section_idx,
            parent_para_idx,
            &[(control_idx, 0, 0)],
            |doc| {
                doc.merge_table_cells_edit(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    (start_row, start_col, end_row, end_col),
                )
            },
        )?;

        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::CellsMerged {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"cellCount\":{}",
            cell_count
        )))
    }

    /// 합친 셀의 테두리/배경 ID. 왼쪽·위 선, 배경, 대각선은 첫 셀에서, 오른쪽·아래 선은
    /// 마지막 셀에서 온다(한글 2022 실측). 첫 셀의 ID를 그대로 쓰면 되면 `None`.
    fn merged_cell_border_fill_id(&mut self, first_id: u16, last_id: u16) -> Option<u16> {
        use super::super::helpers::border_fills_equal;
        if first_id == last_id {
            return None;
        }
        let fills = &self.document.doc_info.border_fills;
        // ID 0 is the public no-border/no-fill value and has no DocInfo record.
        let empty = crate::model::style::BorderFill {
            borders: [crate::model::style::BorderLine {
                line_type: crate::model::style::BorderLineType::None,
                ..Default::default()
            }; 4],
            ..Default::default()
        };
        let lookup = |id: u16| match id {
            0 => Some(&empty),
            _ => fills.get(usize::from(id) - 1),
        };
        let first = lookup(first_id)?;
        let last = lookup(last_id)?;
        let mut merged = first.clone();
        merged.borders[1] = last.borders[1];
        merged.borders[3] = last.borders[3];
        // 원본 레코드가 남으면 저장할 때 바꾼 선이 사라진다.
        merged.raw_data = None;
        if border_fills_equal(first, &merged) {
            return None;
        }
        if let Some(index) = fills.iter().position(|f| border_fills_equal(f, &merged)) {
            return u16::try_from(index + 1).ok();
        }
        let id = u16::try_from(fills.len() + 1).ok()?;
        self.document.doc_info.border_fills.push(merged);
        self.document.doc_info.raw_stream_dirty = true;
        Some(id)
    }

    /// 셀을 나누며 새로 만든 테두리 정의를 문서에 더한다.
    fn commit_split_border_fills(&mut self, borders: SplitBorderFills) {
        let added = borders.into_added();
        if added.is_empty() {
            return;
        }
        self.document.doc_info.border_fills.extend(added);
        self.document.doc_info.raw_stream_dirty = true;
        self.rebuild_resolved_styles();
    }

    /// `merge_table_cells_native`의 모델 편집 부분. 호출자가 구역 재조판·쪽 나누기·이벤트를 맡는다.
    pub(super) fn merge_table_cells_edit(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        (start_row, start_col, end_row, end_col): (u16, u16, u16, u16),
    ) -> Result<usize, HwpError> {
        self.ensure_table_cell_topology_supported(section_idx, parent_para_idx, control_idx)?;
        let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
        let corner_border_ids = table
            .cell_at(start_row, start_col)
            .zip(table.cell_at(end_row, end_col))
            .map(|(first, last)| (first.border_fill_id, last.border_fill_id));
        table
            .merge_cells(start_row, start_col, end_row, end_col)
            .map_err(|e| HwpError::RenderError(e))?;
        // 여러 행과 열을 모두 합친 표는 한컴 2×2 사례처럼 내부 격자를 없앤다(#9803).
        // 한 방향의 병합 격자는 명시적 크기 없는 기존 splitTableCell 역연산에 쓰인다(#7536).
        // 공개 Table::merge_cells/split_cell 모델 API의 기존 격자 계약도 유지한다.
        if table.cells.len() == 1
            && table.row_count > 1
            && table.col_count > 1
            && start_row == 0
            && start_col == 0
            && end_row + 1 == table.row_count
            && end_col + 1 == table.col_count
        {
            table.row_count = 1;
            table.col_count = 1;
            table.cells[0].row_span = 1;
            table.cells[0].col_span = 1;
            table
                .zones
                .retain(|zone| zone.start_row == 0 && zone.start_col == 0);
            for zone in &mut table.zones {
                zone.end_row = 0;
                zone.end_col = 0;
            }
            table.rebuild_row_sizes();
            table.rebuild_grid();
        }
        let cell_count = table.cells.len();
        if let Some((first_id, last_id)) = corner_border_ids {
            if let Some(merged_id) = self.merged_cell_border_fill_id(first_id, last_id) {
                let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
                if let Some(cell) = table.cell_at_mut(start_row, start_col) {
                    cell.border_fill_id = merged_id;
                }
                self.rebuild_resolved_styles();
            }
        }

        // 주 셀 폭이 흡수된 셀들만큼 넓어졌으므로 문단들을 새 폭으로 재배치(line_segs
        // 재계산)한다. set_table_column_widths_native/resize_table_cells_native와 동일 규약
        // — 폭을 바꾸는 명령은 모두 recompose_section 전에 reflow_cell_paragraph 를 부른다.
        // 병합 후 주 셀은 sort_by_key(row, col) 재정렬을 거치므로 인덱스가 아니라
        // (row, col)로 다시 찾는다.
        let reflow_cell: Option<(usize, usize)> = {
            let para = &self.document.sections[section_idx].paragraphs[parent_para_idx];
            if let Some(Control::Table(t)) = para.controls.get(control_idx) {
                t.cells
                    .iter()
                    .position(|c| c.row == start_row && c.col == start_col)
                    .map(|idx| (idx, t.cells[idx].paragraphs.len()))
            } else {
                None
            }
        };
        if let Some((cell_idx, para_count)) = reflow_cell {
            for cell_para_idx in 0..para_count {
                self.reflow_cell_paragraph(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                    cell_para_idx,
                );
            }
            // The paragraphs came from separate cell coordinate frames. Width
            // reflow alone preserves their old vpos and can overlap them; consume
            // the same occupied-line ladder used after a cell split.
            self.rebuild_table_cell_vpos_ladder_native(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
            );
        }
        Ok(cell_count)
    }

    pub fn split_table_cell_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        row: u16,
        col: u16,
    ) -> Result<String, HwpError> {
        let cell_count = self.split_table_cells_edit(
            section_idx,
            parent_para_idx,
            control_idx,
            true,
            |t, _| t.split_cell(row, col),
        )?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_table_cell_split(section_idx, parent_para_idx, control_idx, cell_count)
    }

    /// 셀을 N줄 × M칸으로 분할한다 (네이티브).
    pub fn split_table_cell_into_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        row: u16,
        col: u16,
        n_rows: u16,
        m_cols: u16,
        equal_row_height: bool,
        merge_first: bool,
    ) -> Result<String, HwpError> {
        let cell_count = if n_rows > 1 {
            self.with_path_heights(
                section_idx,
                parent_para_idx,
                &[(control_idx, 0, 0)],
                |doc| {
                    doc.split_table_cell_into_edit(
                        section_idx,
                        parent_para_idx,
                        control_idx,
                        row,
                        col,
                        n_rows,
                        m_cols,
                        equal_row_height,
                        merge_first,
                    )
                },
            )?
        } else {
            self.split_table_cell_into_edit(
                section_idx,
                parent_para_idx,
                control_idx,
                row,
                col,
                n_rows,
                m_cols,
                equal_row_height,
                merge_first,
            )?
        };
        self.document.sections[section_idx].raw_stream = None;
        self.finish_table_cell_split(section_idx, parent_para_idx, control_idx, cell_count)
    }

    /// 한 행의 실제 높이가 다른 칸 내용으로 커져 있을 때, 칸의 선언 높이만
    /// 나누면 새로 생긴 행의 경계가 무너진다. #9803에서는 첫 새 줄이 자기
    /// 내용 높이, 나머지 마지막 줄이 기존 행의 남은 높이를 갖는다.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn split_table_cell_into_edit(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        row: u16,
        col: u16,
        n_rows: u16,
        m_cols: u16,
        equal_row_height: bool,
        merge_first: bool,
    ) -> Result<usize, HwpError> {
        let path = [(control_idx, 0, 0)];
        let table = self.resolve_table_by_path(section_idx, parent_para_idx, &path)?;
        let split_heights = if n_rows > 1 && m_cols == 1 && table.cell_spacing == 0 {
            table
                .cells
                .iter()
                .find(|cell| cell.row == row && cell.col == col && cell.row_span == 1)
                .and_then(|cell| {
                    let bounds = self.drawn_row_bounds(table, None);
                    let extent =
                        *bounds.get(usize::from(row) + 1)? - *bounds.get(usize::from(row))?;
                    let mut probe = Self::cell_floor_probe(table);
                    let floor = self.cell_content_floor(&mut probe, cell);
                    if floor <= 0 || extent < floor {
                        return None;
                    }
                    let first = if equal_row_height {
                        if extent <= i64::from(cell.height)
                            || floor.checked_mul(i64::from(n_rows))? > extent
                        {
                            return None;
                        }
                        extent / i64::from(n_rows)
                    } else {
                        floor
                    };
                    let mut heights = if equal_row_height {
                        vec![u32::try_from(first).ok()?; usize::from(n_rows)]
                    } else {
                        let mut heights = vec![0; usize::from(n_rows)];
                        heights[0] = u32::try_from(first).ok()?;
                        heights
                    };
                    let allocated = heights[..heights.len() - 1]
                        .iter()
                        .map(|&value| i64::from(value))
                        .sum::<i64>();
                    *heights.last_mut()? = u32::try_from(extent - allocated).ok()?;
                    Some(heights)
                })
        } else {
            None
        };
        self.split_table_cells_edit(
            section_idx,
            parent_para_idx,
            control_idx,
            n_rows != 1 || m_cols != 1,
            |table, borders| {
                table.split_cell_into_with_borders(
                    row,
                    col,
                    n_rows,
                    m_cols,
                    equal_row_height,
                    merge_first,
                    &mut |id, side| borders.for_new_cell(id, side),
                )?;
                if let Some(heights) = split_heights {
                    for cell in &mut table.cells {
                        if cell.col == col && cell.row >= row && cell.row_span == 1 {
                            if let Some(height) = heights.get(usize::from(cell.row - row)) {
                                cell.height = *height;
                            }
                        }
                    }
                }
                Ok(())
            },
        )
    }

    /// 셀 분할 호출의 모델 편집 부분. 호출자가 구역 재조판·쪽 나누기·이벤트를 맡는다.
    pub(super) fn split_table_cells_edit(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        check_topology: bool,
        split: impl FnOnce(&mut crate::model::table::Table, &mut SplitBorderFills) -> Result<(), String>,
    ) -> Result<usize, HwpError> {
        if check_topology {
            self.ensure_table_cell_topology_supported(section_idx, parent_para_idx, control_idx)?;
        }
        let mut borders = SplitBorderFills::new(&self.document.doc_info.border_fills);
        let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
        split(table, &mut borders).map_err(HwpError::RenderError)?;
        let cell_count = table.cells.len();
        self.commit_split_border_fills(borders);

        self.reflow_stale_cells_after_split(section_idx, parent_para_idx, control_idx);
        Ok(cell_count)
    }

    fn finish_table_cell_split(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_count: usize,
    ) -> Result<String, HwpError> {
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::CellSplit {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
        });
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"cellCount\":{}",
            cell_count
        )))
    }

    /// [#4138] 셀 나누기 뒤 stale 저장 line_segs 재계산 + vpos 사다리 재구축.
    ///
    /// `Table::split_cell*` 는 셀 폭·배치만 바꾸고 저장 line_segs 는 그대로 두므로,
    /// 렌더러(LayoutEngine::layout_paragraph)가 옛 폭 기준 줄을 그대로 그려 새(더
    /// 좁은) 셀 클립 경계에서 glyph 가 잘린다. 대상 판별: 저장 seg 폭이 해석된 문단 frame 폭을
    /// 넘으면 stale 로 확정한다 — seg 폭은 패딩을 빼며 frame 폭을 넘지 않으므로
    /// 초과는 옛 폭의 증거다 (`resize_table_cells_native` 의 reflow 계약을 분할에도
    /// 적용; 분할이 만든 새 셀은 원본 line_segs 를 클론하므로 같은 판별에 걸린다).
    ///
    /// per-para reflow 는 각 문단의 vpos 원점을 보존한 채 내부 줄만 다시 싸므로,
    /// 줄 수가 늘어난 문단 뒤에서 사다리가 역행하고(실측: para[5] 끝 22920 뒤
    /// para[6] 시작 17160) 컷 기계가 이를 RowBreak hard break 로 오판해 페이지를
    /// 과소 적재한다. 재래핑한 셀은 사다리를 처음부터 단조 재구축한다.
    fn reflow_stale_cells_after_split(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) {
        let (stale_cells, metrics) = {
            let para = &self.document.sections[section_idx].paragraphs[parent_para_idx];
            let Some(Control::Table(table)) = para.controls.get(control_idx) else {
                return;
            };
            let metrics = Self::table_cell_reflow_metrics(table);
            let stale_cells: Vec<(usize, usize)> = table
                .cells
                .iter()
                .enumerate()
                .filter(|(cell_idx, cell)| {
                    let Some(frame) = metrics.get(*cell_idx) else {
                        return false;
                    };
                    cell.paragraphs
                        .iter()
                        .flat_map(|p| p.line_segs.iter())
                        .any(|ls| i64::from(ls.segment_width) > i64::from(frame.width))
                })
                .map(|(ci, cell)| (ci, cell.paragraphs.len()))
                .collect();
            (stale_cells, metrics)
        };
        self.reflow_table_cell_paragraphs_after_split(
            section_idx,
            parent_para_idx,
            control_idx,
            &stale_cells,
            &metrics,
        );
        for &(cell_idx, _) in &stale_cells {
            self.rebuild_table_cell_vpos_ladder_native(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
            );
        }
    }

    /// 범위 내 셀들을 각각 N줄 × M칸으로 분할한다 (네이티브).
    pub fn split_table_cells_in_range_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        start_row: u16,
        start_col: u16,
        end_row: u16,
        end_col: u16,
        n_rows: u16,
        m_cols: u16,
        equal_row_height: bool,
    ) -> Result<String, HwpError> {
        let cell_count = self.split_table_cells_edit(
            section_idx,
            parent_para_idx,
            control_idx,
            n_rows != 1 || m_cols != 1,
            |t, borders| {
                t.split_cells_in_range_with_borders(
                    start_row,
                    start_col,
                    end_row,
                    end_col,
                    n_rows,
                    m_cols,
                    equal_row_height,
                    &mut |id, side| borders.for_new_cell(id, side),
                )
            },
        )?;
        self.document.sections[section_idx].raw_stream = None;
        self.finish_table_cell_split(section_idx, parent_para_idx, control_idx, cell_count)
    }

    /// 선택된 셀 범위를 행/열 바꿈 복사용 내부 버퍼에 저장한다.
    pub fn copy_table_cells_transposed_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        start_row: u16,
        start_col: u16,
        end_row: u16,
        end_col: u16,
    ) -> Result<String, HwpError> {
        let data = {
            let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
            table
                .copy_transpose_range(start_row, start_col, end_row, end_col)
                .map_err(HwpError::RenderError)?
        };
        let source_rows = data.source_rows;
        let source_cols = data.source_cols;
        self.table_transpose_clipboard = Some(TableTransposeClipboard { data });

        Ok(super::super::helpers::json_ok_with(&format!(
            "\"sourceRows\":{},\"sourceCols\":{},\"targetRows\":{},\"targetCols\":{}",
            source_rows, source_cols, source_cols, source_rows
        )))
    }

    /// 행/열 바꿈 복사 버퍼를 대상 시작 셀부터 정적 붙여넣기한다.
    pub fn paste_table_cells_transposed_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        start_row: u16,
        start_col: u16,
    ) -> Result<String, HwpError> {
        let data = self
            .table_transpose_clipboard
            .as_ref()
            .ok_or_else(|| HwpError::RenderError("행/열 바꿈 복사 데이터가 없습니다".to_string()))?
            .data
            .clone();

        let source_rows = data.source_rows;
        let source_cols = data.source_cols;
        let changed_cells = {
            let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
            table
                .paste_transposed_cells(start_row, start_col, &data)
                .map_err(HwpError::RenderError)?
        };

        self.document.sections[section_idx].raw_stream = None;
        self.reflow_table_cell_paragraphs(
            section_idx,
            parent_para_idx,
            control_idx,
            &changed_cells,
        );
        self.mark_section_dirty(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::TableCellsTransposed {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
        });

        Ok(super::super::helpers::json_ok_with(&format!(
            "\"sourceRows\":{},\"sourceCols\":{},\"targetRows\":{},\"targetCols\":{}",
            source_rows, source_cols, source_cols, source_rows
        )))
    }

    /// 선택된 전체 표의 행/열을 제자리에서 바꾼다.
    pub fn transpose_table_cells_in_place_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<String, HwpError> {
        let (source_rows, source_cols, changed_cells) = {
            let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
            let source_rows = table.row_count;
            let source_cols = table.col_count;
            let changed_cells = table
                .transpose_unmerged_table_in_place()
                .map_err(HwpError::RenderError)?;
            (source_rows, source_cols, changed_cells)
        };

        self.document.sections[section_idx].raw_stream = None;
        self.reflow_table_cell_paragraphs(
            section_idx,
            parent_para_idx,
            control_idx,
            &changed_cells,
        );
        self.mark_section_dirty(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::TableCellsTransposed {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
        });

        Ok(super::super::helpers::json_ok_with(&format!(
            "\"sourceRows\":{},\"sourceCols\":{},\"targetRows\":{},\"targetCols\":{}",
            source_rows, source_cols, source_cols, source_rows
        )))
    }

    /// 행/열 바꿈 복사 버퍼를 커서 위치에 새 표로 생성해 붙여넣는다.
    pub fn paste_table_cells_transposed_as_new_table_native(
        &mut self,
        section_idx: usize,
        para_idx: usize,
        char_offset: usize,
    ) -> Result<String, HwpError> {
        let data = self
            .table_transpose_clipboard
            .as_ref()
            .ok_or_else(|| HwpError::RenderError("행/열 바꿈 복사 데이터가 없습니다".to_string()))?
            .data
            .clone();

        let source_rows = data.source_rows;
        let source_cols = data.source_cols;
        let target_rows = source_cols;
        let target_cols = source_rows;
        if target_rows == 0 || target_cols == 0 {
            return Err(HwpError::RenderError(
                "행/열 바꿈 복사 데이터가 비어 있습니다".to_string(),
            ));
        }

        let create_json =
            self.create_table_native(section_idx, para_idx, char_offset, target_rows, target_cols)?;
        let table_para_idx = json_u32(&create_json, "paraIdx")
            .ok_or_else(|| HwpError::RenderError("표 생성 결과 paraIdx 누락".to_string()))?
            as usize;
        let table_control_idx = json_u32(&create_json, "controlIdx")
            .ok_or_else(|| HwpError::RenderError("표 생성 결과 controlIdx 누락".to_string()))?
            as usize;

        self.paste_table_cells_transposed_native(
            section_idx,
            table_para_idx,
            table_control_idx,
            0,
            0,
        )?;

        Ok(super::super::helpers::json_ok_with(&format!(
            "\"paraIdx\":{},\"controlIdx\":{},\"sourceRows\":{},\"sourceCols\":{},\"targetRows\":{},\"targetCols\":{}",
            table_para_idx, table_control_idx, source_rows, source_cols, target_rows, target_cols
        )))
    }

    /// 행/열 바꿈 복사 버퍼 보유 여부.
    pub fn has_table_transpose_clipboard_native(&self) -> bool {
        self.table_transpose_clipboard.is_some()
    }

    /// 행/열 바꿈 복사 버퍼를 둘째 자리와 맞바꾼다. 다른 주체의 복사·붙이기를 앞뒤로 감싸면
    /// 사용자의 버퍼는 그대로 남고, 그 주체의 복사는 둘째 자리에 남아 다음에 다시 맞바꿔 쓴다.
    pub fn swap_table_transpose_clipboard_native(&mut self) {
        std::mem::swap(
            &mut self.table_transpose_clipboard,
            &mut self.aside_table_transpose_clipboard,
        );
    }

    pub(crate) fn get_table_dimensions_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<String, HwpError> {
        let para = self
            .document
            .sections
            .get(section_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx)))?
            .paragraphs
            .get(parent_para_idx)
            .ok_or_else(|| {
                HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", parent_para_idx))
            })?;

        let table = match para.controls.get(control_idx) {
            Some(Control::Table(t)) => t,
            _ => {
                return Err(HwpError::RenderError(
                    "지정된 컨트롤이 표가 아닙니다".to_string(),
                ))
            }
        };

        Ok(format!(
            "{{\"rowCount\":{},\"colCount\":{},\"cellCount\":{}}}",
            table.row_count,
            table.col_count,
            table.cells.len()
        ))
    }

    /// 표 셀의 행/열/병합 정보를 반환한다 (네이티브).
    pub(crate) fn get_cell_info_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
    ) -> Result<String, HwpError> {
        let para = self
            .document
            .sections
            .get(section_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx)))?
            .paragraphs
            .get(parent_para_idx)
            .ok_or_else(|| {
                HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", parent_para_idx))
            })?;

        let table = match para.controls.get(control_idx) {
            Some(Control::Table(t)) => t,
            _ => {
                return Err(HwpError::RenderError(
                    "지정된 컨트롤이 표가 아닙니다".to_string(),
                ))
            }
        };

        let cell = table.cells.get(cell_idx).ok_or_else(|| {
            HwpError::RenderError(format!(
                "셀 인덱스 {} 범위 초과 (총 {}개)",
                cell_idx,
                table.cells.len()
            ))
        })?;

        Ok(format!(
            "{{\"row\":{},\"col\":{},\"rowSpan\":{},\"colSpan\":{}}}",
            cell.row, cell.col, cell.row_span, cell.col_span
        ))
    }

    /// 셀 속성을 조회한다 (네이티브).
    /// border_fill_id로 BorderFill을 조회하여 JSON 부분 문자열을 생성한다.
    /// 반환 형식: "borderFillId":N,"borderLeft":{...},...,"fillType":"...","fillColor":"..."
    pub(crate) fn build_border_fill_json_by_id(&self, bf_id: u16) -> String {
        if bf_id == 0 {
            return concat!(
                "\"borderFillId\":0,",
                "\"borderLeft\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                "\"borderRight\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                "\"borderTop\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                "\"borderBottom\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                "\"fillType\":\"none\",\"fillColor\":\"#ffffff\",\"patternColor\":\"#000000\",\"patternType\":-1,",
                "\"diagonalLine\":0,\"diagonalSlash\":0,\"diagonalBackSlash\":0,",
                "\"diagonalWidth\":0,\"diagonalColor\":\"#000000\",\"centerLine\":\"NONE\""
            ).to_string();
        }
        let bf = self
            .document
            .doc_info
            .border_fills
            .get((bf_id - 1) as usize);
        match bf {
            Some(bf) => {
                use crate::model::style::CenterLine;
                let dir_names = ["Left", "Right", "Top", "Bottom"];
                let borders_json: Vec<String> = bf.borders.iter().enumerate().map(|(i, b)| {
                    format!(
                        "\"border{}\":{{\"type\":{},\"width\":{},\"color\":\"{}\"}}",
                        dir_names[i],
                        border_line_type_to_u8_val(b.line_type),
                        b.width,
                        color_ref_to_css(b.color),
                    )
                }).collect();
                let (fill_type_str, fill_color, pat_color, pat_type) = fill_json_values(&bf.fill);
                let mut diagonal_slash = (bf.attr >> 2) & 0x07;
                let mut diagonal_backslash = (bf.attr >> 5) & 0x07;
                let mut center_line = if bf.center_line != CenterLine::None {
                    bf.center_line
                } else {
                    CenterLine::from_hwp_attr(bf.attr)
                };
                if center_line != CenterLine::None {
                    diagonal_slash = 0;
                    diagonal_backslash = 0;
                } else if diagonal_slash != 0 || diagonal_backslash != 0 {
                    center_line = CenterLine::None;
                }
                format!(
                    "\"borderFillId\":{},{},\"fillType\":\"{}\",\"fillColor\":\"{}\",\"patternColor\":\"{}\",\"patternType\":{},\"diagonalLine\":{},\"diagonalSlash\":{},\"diagonalBackSlash\":{},\"diagonalWidth\":{},\"diagonalColor\":\"{}\",\"centerLine\":\"{}\"",
                    bf_id,
                    borders_json.join(","),
                    fill_type_str, fill_color, pat_color, pat_type,
                    bf.diagonal.diagonal_type,
                    diagonal_slash,
                    diagonal_backslash,
                    bf.diagonal.width,
                    color_ref_to_css(bf.diagonal.color),
                    center_line.as_hwpx(),
                )
            }
            None => {
                concat!(
                    "\"borderFillId\":0,",
                    "\"borderLeft\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                    "\"borderRight\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                    "\"borderTop\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                    "\"borderBottom\":{\"type\":0,\"width\":0,\"color\":\"#000000\"},",
                    "\"fillType\":\"none\",\"fillColor\":\"#ffffff\",\"patternColor\":\"#000000\",\"patternType\":-1,",
                    "\"diagonalLine\":0,\"diagonalSlash\":0,\"diagonalBackSlash\":0,",
                    "\"diagonalWidth\":0,\"diagonalColor\":\"#000000\",\"centerLine\":\"NONE\""
                ).to_string()
            }
        }
    }

    /// UI 조회에서는 셀 고유 값보다 cellzone overlay가 실제 표시 상태에 가깝다.
    fn cell_effective_border_fill_id(
        table: &crate::model::table::Table,
        cell_idx: usize,
    ) -> Option<u16> {
        let cell = table.cells.get(cell_idx)?;
        let row = cell.row;
        let col = cell.col;
        let zone_border_fill_id = table
            .zones
            .iter()
            .rev()
            .find(|zone| {
                zone.border_fill_id > 0
                    && zone.start_row <= row
                    && row <= zone.end_row
                    && zone.start_col <= col
                    && col <= zone.end_col
            })
            .map(|zone| zone.border_fill_id);

        Some(zone_border_fill_id.unwrap_or(cell.border_fill_id))
    }

    pub(crate) fn get_cell_properties_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
    ) -> Result<String, HwpError> {
        self.get_cell_properties_with_border_mode(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            true,
        )
    }

    pub(crate) fn get_cell_own_properties_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
    ) -> Result<String, HwpError> {
        self.get_cell_properties_with_border_mode(
            section_idx,
            parent_para_idx,
            control_idx,
            cell_idx,
            false,
        )
    }

    fn get_cell_properties_with_border_mode(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        use_effective_border_fill: bool,
    ) -> Result<String, HwpError> {
        let para = self
            .document
            .sections
            .get(section_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx)))?
            .paragraphs
            .get(parent_para_idx)
            .ok_or_else(|| {
                HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", parent_para_idx))
            })?;

        let table = match para.controls.get(control_idx) {
            Some(Control::Table(t)) => t,
            _ => {
                return Err(HwpError::RenderError(
                    "지정된 컨트롤이 표가 아닙니다".to_string(),
                ))
            }
        };

        self.cell_properties_json(table, cell_idx, use_effective_border_fill)
    }

    /// 크기 변경과 같은 cellPath의 표에서 셀 속성을 읽는다.
    pub fn get_cell_properties_by_cell_path_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        cell_idx: usize,
    ) -> Result<String, HwpError> {
        let table = self.resolve_table_by_path(section_idx, parent_para_idx, path)?;
        self.cell_properties_json(table, cell_idx, true)
    }

    pub(crate) fn cell_properties_json(
        &self,
        table: &crate::model::table::Table,
        cell_idx: usize,
        use_effective_border_fill: bool,
    ) -> Result<String, HwpError> {
        let cell = table
            .cells
            .get(cell_idx)
            .ok_or_else(|| HwpError::RenderError(format!("셀 인덱스 {} 범위 초과", cell_idx)))?;

        let va = match cell.vertical_align {
            crate::model::table::VerticalAlign::Top => 0,
            crate::model::table::VerticalAlign::Center => 1,
            crate::model::table::VerticalAlign::Bottom => 2,
        };

        let border_fill_id = if use_effective_border_fill {
            Self::cell_effective_border_fill_id(table, cell_idx).unwrap_or(cell.border_fill_id)
        } else {
            cell.border_fill_id
        };
        let bf_json = self.build_border_fill_json_by_id(border_fill_id);

        Ok(format!(
            "{{\"width\":{},\"height\":{},\"paddingLeft\":{},\"paddingRight\":{},\"paddingTop\":{},\"paddingBottom\":{},\"applyInnerMargin\":{},\"verticalAlign\":{},\"textDirection\":{},\"lineWrap\":{},\"isHeader\":{},\"cellProtect\":{},\"fieldName\":{},\"editableInForm\":{},{}}}",
            cell.width, cell.height,
            cell.padding.left, cell.padding.right, cell.padding.top, cell.padding.bottom,
            cell.apply_inner_margin,
            va, cell.text_direction, cell.line_wrap, cell.is_header, cell.cell_protect(),
            json_escape(cell.field_name.as_deref().unwrap_or("")),
            cell.editable_in_form(),
            bf_json,
        ))
    }

    /// 셀 속성을 수정한다 (네이티브).
    pub fn set_cell_properties_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        json: &str,
    ) -> Result<String, HwpError> {
        self.set_cell_properties_at_path_native(
            section_idx,
            parent_para_idx,
            &[(control_idx, cell_idx, 0)],
            cell_idx,
            json,
            true,
        )
    }

    pub(crate) fn set_cell_properties_at_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        cell_idx: usize,
        json: &str,
        capture_inverse: bool,
    ) -> Result<String, HwpError> {
        let response = self.set_cell_properties_edit(
            section_idx,
            parent_para_idx,
            path,
            cell_idx,
            json,
            capture_inverse,
        )?;
        self.document.sections[section_idx].raw_stream = None;
        if self.batch_mode {
            self.mark_section_dirty(section_idx);
        } else {
            self.recompose_section(section_idx);
            self.paginate_if_needed();
        }
        Ok(response)
    }

    /// 표 모델을 편집한다. 호출자가 구역 갱신과 재조판을 맡는다.
    pub(super) fn set_cell_properties_edit(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        cell_idx: usize,
        json: &str,
        capture_inverse: bool,
    ) -> Result<String, HwpError> {
        let (&(control_idx, _, _), container) = path
            .split_last()
            .ok_or_else(|| HwpError::RenderError("셀 경로가 비어 있습니다".into()))?;
        let parsed: serde_json::Value =
            serde_json::from_str(json).unwrap_or(serde_json::Value::Null);
        let obj = parsed.as_object();
        let line_wrap = obj
            .and_then(|m| m.get("lineWrap"))
            .map(|value| {
                value
                    .as_u64()
                    .filter(|&v| v <= 2)
                    .map(|v| v as u8)
                    .ok_or_else(|| {
                        HwpError::RenderError("lineWrap은 0, 1, 2 중 하나여야 합니다".into())
                    })
            })
            .transpose()?;
        let top_u32 = |key: &str| -> Option<u32> {
            obj.and_then(|m| m.get(key))
                .and_then(|v| v.as_u64())
                .and_then(|v| u32::try_from(v).ok())
        };
        // 담지 못하는 값은 잘라 담지 않고 원래 값을 지킨다(`helpers::json_i16` 등과 같다).
        let top_u8 = |key: &str| -> Option<u8> { top_u32(key).and_then(|v| u8::try_from(v).ok()) };
        let top_i16 = |key: &str| -> Option<i16> {
            obj.and_then(|m| m.get(key))
                .and_then(|v| v.as_i64())
                .and_then(|v| i16::try_from(v).ok())
        };
        let top_bool =
            |key: &str| -> Option<bool> { obj.and_then(|m| m.get(key)).and_then(|v| v.as_bool()) };
        let top_str = |key: &str| -> Option<String> {
            obj.and_then(|m| m.get(key))
                .and_then(|v| v.as_str())
                .map(ToOwned::to_owned)
        };

        let has_border_fill_change = super::border_paint_edit::KEYS
            .iter()
            .any(|key| obj.is_some_and(|m| m.contains_key(*key)))
            || json.contains("\"fillType\"")
            || json.contains("\"diagonalLine\"")
            || json.contains("\"diagonalSlash\"")
            || json.contains("\"diagonalBackSlash\"")
            || json.contains("\"diagonalWidth\"")
            || json.contains("\"diagonalColor\"")
            || json.contains("\"centerLine\"");
        let cell_border_fill_json = if has_border_fill_change {
            let normalized = self.normalize_cell_border_fill_json_for_edit(
                section_idx,
                parent_para_idx,
                path,
                cell_idx,
                json,
            );
            let mut value: serde_json::Value =
                serde_json::from_str(&normalized).unwrap_or_default();
            if value.get("borderFillId").is_none() {
                let id = self
                    .resolve_table_mut_by_cell_path(section_idx, parent_para_idx, path)?
                    .cells
                    .get(cell_idx)
                    .ok_or_else(|| HwpError::RenderError("셀 인덱스 범위 초과".into()))?
                    .border_fill_id;
                value["borderFillId"] = id.into();
            }
            Some(value.to_string())
        } else {
            None
        };

        // A dialog sends all four displayed sides even on a background-only edit.
        // Explicit UI clicks carry a mask; sparse API patches express intent by key.
        let mut changed_sides = [false; 4];
        let mut paint_sides = [false; 4];
        if let Some(value) = cell_border_fill_json.as_deref() {
            let value: serde_json::Value = serde_json::from_str(value).unwrap_or_default();
            let table = self.resolve_table_mut_by_cell_path(section_idx, parent_para_idx, path)?;
            let id = table
                .cells
                .get(cell_idx)
                .ok_or_else(|| HwpError::RenderError("셀 인덱스 범위 초과".into()))?
                .border_fill_id;
            let bf = self
                .document
                .doc_info
                .border_fills
                .get(usize::from(id).saturating_sub(1));
            let keys = super::border_paint_edit::KEYS;
            let complete = keys.iter().all(|k| value.get(*k).is_some());
            if let Some(mask) = obj.and_then(|o| o.get("borderPaintSides")) {
                if mask
                    .as_array()
                    .is_none_or(|a| a.len() != 4 || a.iter().any(|v| !v.is_boolean()))
                {
                    return Err(HwpError::RenderError(
                        "borderPaintSides는 네 방향 boolean 배열이어야 합니다".into(),
                    ));
                }
            }
            for (i, key) in keys.iter().enumerate() {
                if let Some(b) = value.get(*key) {
                    let old = bf.map(|v| v.borders[i]).unwrap_or_default();
                    changed_sides[i] = b.get("type").and_then(|v| v.as_u64())
                        != Some(u64::from(border_line_type_to_u8_val(old.line_type)))
                        || b.get("width").and_then(|v| v.as_u64()) != Some(u64::from(old.width))
                        || b.get("color")
                            .and_then(|v| v.as_str())
                            .is_none_or(|v| !v.eq_ignore_ascii_case(&color_ref_to_css(old.color)));
                    let explicit = obj
                        .and_then(|o| o.get("borderPaintSides"))
                        .and_then(|v| v.get(i))
                        .and_then(|v| v.as_bool());
                    paint_sides[i] = changed_sides[i] || explicit.unwrap_or(!complete);
                    changed_sides[i] |= paint_sides[i];
                }
            }
        }
        let paint_plan = {
            self.resolve_table_mut_by_cell_path(section_idx, parent_para_idx, path)?;
            let parent = if container.is_empty() {
                &self.document.sections[section_idx].paragraphs[parent_para_idx]
            } else {
                self.resolve_paragraph_by_path(section_idx, parent_para_idx, container)?
            };
            let Control::Table(table) = &parent.controls[control_idx] else {
                unreachable!()
            };
            super::border_paint_edit::plan(
                table,
                cell_idx,
                paint_sides,
                parent,
                control_idx,
                &mut crate::model::border_paint::Resources::new(&self.document.bin_data_content),
            )?
        };
        if capture_inverse
            && !paint_plan.is_empty()
            && (self.border_paint_store.len() >= 4096 || self.next_border_paint_id == u32::MAX)
        {
            return Err(HwpError::RenderError(
                "테두리 조각 undo 보관 한도 초과".into(),
            ));
        }
        if !paint_plan.is_empty()
            && [
                "width",
                "height",
                "paddingLeft",
                "paddingRight",
                "paddingTop",
                "paddingBottom",
                "applyInnerMargin",
            ]
            .iter()
            .any(|k| obj.is_some_and(|o| o.contains_key(*k)))
        {
            return Err(HwpError::RenderError(
                "테두리 조각 교체와 셀 크기·안여백 변경은 별도로 적용해야 합니다".into(),
            ));
        }

        // [#5959] 역연산 기록 기준선 — 스타일 테이블 길이·dirty 플래그는 이 호출이
        // 손대기 전 값이다. 응답으로 돌려 TS 커맨드가 undo 때 원상 복구에 쓴다.
        let border_fill_len_before = self.document.doc_info.border_fills.len();
        let doc_info_dirty_before = self.document.doc_info.raw_stream_dirty;
        let mut bf_changes: Vec<(usize, u16, u16)> = Vec::new();
        // [#5959] override zone 전이 기록 — sync 가 1×1 cellzone 을 만들거나 지우면
        // 셀 id 복원만으로는 부족하다(undo 뒤 대각선 유령·소실).
        let mut zone_changes: Vec<(u16, u16, u16, u16, Option<u16>, Option<u16>)> = Vec::new();
        // 대상 셀의 적용 직전 id — 아래 borrow 블록이 정상 완료되면 채워진다.
        let mut target_bf_before = 0u16;

        let drawn_rows = top_u32("height")
            .filter(|_| container.is_empty())
            .map(|_| self.measured_top_level_row_heights(section_idx, parent_para_idx, control_idx))
            .unwrap_or_default();

        let (needs_reflow, wrap_changed, stored_flow, inline_height_changed) = {
            let mut needs_reflow = false;
            let mut width_changed = false;
            let table = self.resolve_table_mut_by_cell_path(section_idx, parent_para_idx, path)?;
            let original_height = table.common.height;
            let height_surplus = top_u32("height")
                .map(|_| table.row_height_surplus(&drawn_rows))
                .unwrap_or_default();
            let direct_border_fill_id = if has_border_fill_change {
                None
            } else {
                top_u32("borderFillId")
                    .and_then(|v| u16::try_from(v).ok())
                    .and_then(|bf_id| {
                        table.cells.get(cell_idx).and_then(|cell| {
                            if Self::cell_is_covered_by_zone_border_fill(table, cell, bf_id) {
                                None
                            } else {
                                Some(bf_id)
                            }
                        })
                    })
            };
            let cell = table.cells.get_mut(cell_idx).ok_or_else(|| {
                HwpError::RenderError(format!("셀 인덱스 {} 범위 초과", cell_idx))
            })?;
            target_bf_before = cell.border_fill_id;
            let vertical_padding = cell.effective_vertical_padding_hu(&table.padding);

            if let Some(v) = top_u32("width") {
                needs_reflow |= cell.width != v;
                width_changed = cell.width != v;
                cell.width = v;
            }
            let height_changed = top_u32("height").is_some_and(|v| {
                let changed = cell.height != v;
                cell.height = v;
                changed
            });
            if let Some(v) = top_i16("paddingLeft") {
                needs_reflow |= cell.padding.left != v;
                cell.padding.left = v;
            }
            if let Some(v) = top_i16("paddingRight") {
                needs_reflow |= cell.padding.right != v;
                cell.padding.right = v;
            }
            if let Some(v) = top_i16("paddingTop") {
                cell.padding.top = v;
            }
            if let Some(v) = top_i16("paddingBottom") {
                cell.padding.bottom = v;
            }
            if let Some(v) = top_bool("applyInnerMargin") {
                needs_reflow |= cell.apply_inner_margin != v;
                cell.set_apply_inner_margin(v);
            }
            // 셀 고유 여백이 꺼져 있으면 저장값 변경만으로 원본 줄을 무효화하지 않는다.
            needs_reflow |= cell.effective_vertical_padding_hu(&table.padding) != vertical_padding;
            if let Some(v) = top_u8("verticalAlign") {
                cell.vertical_align = match v {
                    1 => crate::model::table::VerticalAlign::Center,
                    2 => crate::model::table::VerticalAlign::Bottom,
                    _ => crate::model::table::VerticalAlign::Top,
                };
            }
            let text_direction_changed = top_u8("textDirection").is_some_and(|v| {
                let changed = cell.text_direction != v;
                cell.text_direction = v;
                changed
            });
            if let Some(v) = top_bool("isHeader") {
                cell.set_header(v);
            }
            if let Some(v) = top_bool("cellProtect") {
                cell.set_cell_protect(v);
            }
            if let Some(v) = top_bool("editableInForm") {
                cell.set_editable_in_form(v);
            }
            if let Some(v) = top_str("fieldName") {
                cell.field_name = if v.is_empty() { None } else { Some(v) };
            }
            if let Some(v) = direct_border_fill_id {
                if v != target_bf_before {
                    bf_changes.push((cell_idx, target_bf_before, v));
                }
                cell.border_fill_id = v;
            }
            let new_wrap = line_wrap.filter(|value| *value != cell.line_wrap);
            let wrap_changed = new_wrap.is_some();
            if let Some(value) = new_wrap {
                cell.line_wrap = value;
                // 셀의 줄바꿈 방식은 각 문단의 줄 분할과 글자 배치를 함께 바꾼다.
                for paragraph in &mut cell.paragraphs {
                    paragraph.invalidate_layout_inputs();
                }
            }
            if width_changed {
                table.update_ctrl_dimensions();
                table.sync_ctrl_height(original_height);
            }
            if height_changed {
                table.sync_ctrl_height_from_rows(&drawn_rows, height_surplus);
            }
            if text_direction_changed || wrap_changed {
                table.invalidate_layout_page_break();
            }
            (
                needs_reflow || wrap_changed,
                wrap_changed,
                super::text_editing::stored_cell_flow(&table.cells[cell_idx].paragraphs),
                height_changed
                    && table.common.treat_as_char
                    && table.common.height != original_height,
            )
        };

        if inline_height_changed {
            self.invalidate_resized_table_host(section_idx, parent_para_idx, container)?;
        }
        if needs_reflow || wrap_changed {
            let mut cell_path = path.to_vec();
            let depth = cell_path.len() - 1;
            for cell_para_idx in 0..stored_flow.len() {
                cell_path[depth] = (control_idx, cell_idx, cell_para_idx);
                self.reflow_cell_paragraph_by_path(
                    section_idx,
                    parent_para_idx,
                    &cell_path,
                    cell_para_idx,
                );
            }
            cell_path[depth] = (control_idx, cell_idx, 0);
            if wrap_changed {
                self.recalculate_cell_paragraph_vpos_by_path(
                    section_idx,
                    parent_para_idx,
                    &cell_path,
                    0,
                    None,
                );
            } else {
                let styles = self.resolve_render_styles();
                let dpi = self.dpi;
                let is_hwp3_variant = self.document.layout_profile().hwp3_layout();
                if let Ok(paragraphs) =
                    self.get_cell_paragraphs_mut_by_path(section_idx, parent_para_idx, &cell_path)
                {
                    super::text_editing::relink_reflowed_cell(
                        paragraphs,
                        &stored_flow,
                        &styles,
                        dpi,
                        is_hwp3_variant,
                    );
                }
            }
        }

        if has_border_fill_change {
            let border_fill_json = cell_border_fill_json.as_deref().unwrap_or(json);
            let new_bf_id = self.create_border_fill_from_json(border_fill_json);
            let new_bf_has_cell_diagonal = self
                .document
                .doc_info
                .border_fills
                .get((new_bf_id as usize).saturating_sub(1))
                .is_some_and(Self::border_fill_has_cell_diagonal);
            let cell_diagonal_bf_ids: Vec<u16> = self
                .document
                .doc_info
                .border_fills
                .iter()
                .enumerate()
                .filter_map(|(idx, bf)| {
                    Self::border_fill_has_cell_diagonal(bf).then_some((idx + 1) as u16)
                })
                .collect();

            // 새 BorderFill의 테두리 데이터 복사 (이웃 셀 갱신용)
            let new_borders = {
                let bf_idx = (new_bf_id as usize).saturating_sub(1);
                self.document
                    .doc_info
                    .border_fills
                    .get(bf_idx)
                    .map(|bf| bf.borders)
                    .unwrap_or_default()
            };

            // 대상 셀 정보 추출 + border_fill_id 변경
            let (target_row, target_col, target_col_span, target_row_span) = {
                let table =
                    self.resolve_table_mut_by_cell_path(section_idx, parent_para_idx, path)?;
                let (row, col, col_span, row_span) = {
                    let cell = table.cells.get_mut(cell_idx).ok_or_else(|| {
                        HwpError::RenderError(format!("셀 인덱스 {} 범위 초과", cell_idx))
                    })?;
                    cell.border_fill_id = new_bf_id;
                    (cell.row, cell.col, cell.col_span, cell.row_span)
                };
                let origin_override_id = |table: &crate::model::table::Table| -> Option<u16> {
                    table
                        .zones
                        .iter()
                        .find(|zone| {
                            zone.start_row == row
                                && zone.start_col == col
                                && zone.end_row == row
                                && zone.end_col == col
                        })
                        .map(|zone| zone.border_fill_id)
                };
                let override_before = origin_override_id(table);
                Self::sync_cellzone_origin_cell_diagonal_override(
                    table,
                    row,
                    col,
                    new_bf_id,
                    new_bf_has_cell_diagonal,
                    &cell_diagonal_bf_ids,
                );
                let override_after = origin_override_id(table);
                if override_before != override_after {
                    // [#5959] undo 가 이 전이를 되돌려야 한다 — before 가 None 이면
                    // 신설(제거로 복구), after 가 None 이면 제거(id 로 복구)다.
                    zone_changes.push((row, col, row, col, override_before, override_after));
                }
                (
                    row as usize,
                    col as usize,
                    col_span as usize,
                    row_span as usize,
                )
            };

            // 이웃 셀의 공유 엣지 테두리를 갱신
            // borders 배열: [좌(0), 우(1), 상(2), 하(3)]
            let neighbors = if !changed_sides.iter().any(|changed| *changed) {
                Vec::new()
            } else if container.is_empty() && changed_sides == [true; 4] {
                self.update_neighbor_borders(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    cell_idx,
                    target_row,
                    target_col,
                    target_col_span,
                    target_row_span,
                    &new_borders,
                )
            } else {
                self.update_neighbor_borders_for_sides(
                    section_idx,
                    parent_para_idx,
                    path,
                    cell_idx,
                    target_row,
                    target_col,
                    target_col_span,
                    target_row_span,
                    &new_borders,
                    &changed_sides,
                )
            };
            bf_changes.extend(neighbors);
            if new_bf_id != target_bf_before {
                bf_changes.push((cell_idx, target_bf_before, new_bf_id));
            }
        }

        let border_paint_undo_id = if paint_plan.is_empty() {
            None
        } else if capture_inverse {
            self.commit_border_paint_plan((section_idx, parent_para_idx, control_idx), paint_plan)
        } else {
            // The native editor already owns an undo snapshot of the complete nested table.
            let parent = if container.is_empty() {
                &mut self.document.sections[section_idx].paragraphs[parent_para_idx]
            } else {
                self.get_cell_paragraph_mut_by_path(section_idx, parent_para_idx, container)?
            };
            super::border_paint_edit::apply_to_parent(parent, control_idx, &paint_plan);
            None
        };

        // [#5959] self-describing 변경 기록 — TS 커맨드가 undo 때 이대로 되돌린다
        // (z-order moves[] 선례). changes 는 borderFillId 전환만 담는다.
        let response = serde_json::json!({
            "ok": true,
            "changes": bf_changes
                .iter()
                .map(|(cell_idx, before, after)| serde_json::json!({
                    "cellIdx": cell_idx,
                    "beforeId": before,
                    "afterId": after,
                }))
                .collect::<Vec<_>>(),
            "zones": zone_changes
                .iter()
                .map(|(sr, sc, er, ec, before, after)| serde_json::json!({
                    "startRow": sr,
                    "startCol": sc,
                    "endRow": er,
                    "endCol": ec,
                    "beforeId": before,
                    "afterId": after,
                }))
                .collect::<Vec<_>>(),
            "borderFillLenBefore": border_fill_len_before,
            "docInfoDirtyBefore": doc_info_dirty_before,
            "borderPaintUndoId": border_paint_undo_id,
        });
        Ok(response.to_string())
    }

    fn border_fill_has_cell_diagonal(bf: &crate::model::style::BorderFill) -> bool {
        let center_line = if bf.center_line != crate::model::style::CenterLine::None {
            bf.center_line
        } else {
            crate::model::style::CenterLine::from_hwp_attr(bf.attr)
        };
        if center_line != crate::model::style::CenterLine::None {
            return false;
        }

        let slash = (bf.attr >> 2) & 0x07;
        let backslash = (bf.attr >> 5) & 0x07;
        bf.diagonal.diagonal_type != 0 && (slash != 0 || backslash != 0)
    }

    fn sync_cellzone_origin_cell_diagonal_override(
        table: &mut crate::model::table::Table,
        row: u16,
        col: u16,
        new_bf_id: u16,
        new_bf_has_cell_diagonal: bool,
        cell_diagonal_bf_ids: &[u16],
    ) {
        let has_large_origin_diagonal_zone = table.zones.iter().any(|zone| {
            zone.start_row == row
                && zone.start_col == col
                && (zone.end_row > row || zone.end_col > col)
                && cell_diagonal_bf_ids.contains(&zone.border_fill_id)
        });
        if !has_large_origin_diagonal_zone {
            return;
        }

        if new_bf_has_cell_diagonal {
            if let Some(zone) = table.zones.iter_mut().find(|zone| {
                zone.start_row == row
                    && zone.start_col == col
                    && zone.end_row == row
                    && zone.end_col == col
            }) {
                zone.border_fill_id = new_bf_id;
            } else {
                table.zones.push(crate::model::table::TableZone {
                    start_col: col,
                    start_row: row,
                    end_col: col,
                    end_row: row,
                    border_fill_id: new_bf_id,
                });
            }
        } else {
            table.zones.retain(|zone| {
                !(zone.start_row == row
                    && zone.start_col == col
                    && zone.end_row == row
                    && zone.end_col == col
                    && cell_diagonal_bf_ids.contains(&zone.border_fill_id))
            });
        }
    }

    fn normalize_cell_border_fill_json_for_edit(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        cell_idx: usize,
        json: &str,
    ) -> String {
        let Ok(mut value) = serde_json::from_str::<serde_json::Value>(json) else {
            return json.to_string();
        };
        let Some(obj) = value.as_object_mut() else {
            return json.to_string();
        };
        let incoming_bf_id = obj
            .get("borderFillId")
            .and_then(|v| v.as_u64())
            .and_then(|v| u16::try_from(v).ok())
            .unwrap_or(0);
        if incoming_bf_id == 0 {
            return json.to_string();
        }

        let Ok(table) = self.resolve_table_by_path(section_idx, parent_para_idx, path) else {
            return json.to_string();
        };
        let Some(cell) = table.cells.get(cell_idx) else {
            return json.to_string();
        };
        if cell.border_fill_id == incoming_bf_id
            || !Self::cell_is_covered_by_zone_border_fill(table, cell, incoming_bf_id)
        {
            return json.to_string();
        }

        let incoming_idx = (incoming_bf_id as usize).saturating_sub(1);
        let own_idx = (cell.border_fill_id as usize).saturating_sub(1);
        let zone_bf = self.document.doc_info.border_fills.get(incoming_idx);
        let own_bf = self.document.doc_info.border_fills.get(own_idx);
        let incoming_borders_are_zone = zone_bf
            .map(|bf| Self::json_borders_match_border_fill(obj, bf))
            .unwrap_or(false);

        obj.insert(
            "borderFillId".to_string(),
            serde_json::Value::Number(serde_json::Number::from(cell.border_fill_id)),
        );
        if incoming_borders_are_zone {
            if let Some(bf) = own_bf {
                Self::write_border_json_from_border_fill(obj, bf);
            }
        }

        serde_json::to_string(&value).unwrap_or_else(|_| json.to_string())
    }

    fn cell_is_covered_by_zone_border_fill(
        table: &crate::model::table::Table,
        cell: &crate::model::table::Cell,
        border_fill_id: u16,
    ) -> bool {
        let cell_start_row = cell.row;
        let cell_end_row = cell.row.saturating_add(cell.row_span).saturating_sub(1);
        let cell_start_col = cell.col;
        let cell_end_col = cell.col.saturating_add(cell.col_span).saturating_sub(1);
        table.zones.iter().any(|zone| {
            zone.border_fill_id == border_fill_id
                && cell_start_row <= zone.end_row
                && cell_end_row >= zone.start_row
                && cell_start_col <= zone.end_col
                && cell_end_col >= zone.start_col
        })
    }

    fn json_borders_match_border_fill(
        obj: &serde_json::Map<String, serde_json::Value>,
        bf: &crate::model::style::BorderFill,
    ) -> bool {
        const KEYS: [&str; 4] = ["borderLeft", "borderRight", "borderTop", "borderBottom"];
        KEYS.iter().enumerate().all(|(idx, key)| {
            let Some(border) = obj.get(*key).and_then(|v| v.as_object()) else {
                return false;
            };
            let line = bf.borders[idx];
            let type_matches = border.get("type").and_then(|v| v.as_i64()).map(|v| v as u8)
                == Some(border_line_type_to_u8_val(line.line_type));
            let width_matches = border
                .get("width")
                .and_then(|v| v.as_i64())
                .map(|v| v as u8)
                == Some(line.width);
            let color_matches = border
                .get("color")
                .and_then(|v| v.as_str())
                .map(|v| v.eq_ignore_ascii_case(&color_ref_to_css(line.color)))
                .unwrap_or(false);
            type_matches && width_matches && color_matches
        })
    }

    fn write_border_json_from_border_fill(
        obj: &mut serde_json::Map<String, serde_json::Value>,
        bf: &crate::model::style::BorderFill,
    ) {
        const KEYS: [&str; 4] = ["borderLeft", "borderRight", "borderTop", "borderBottom"];
        for (idx, key) in KEYS.iter().enumerate() {
            let line = bf.borders[idx];
            obj.insert(
                (*key).to_string(),
                serde_json::json!({
                    "type": border_line_type_to_u8_val(line.line_type),
                    "width": line.width,
                    "color": color_ref_to_css(line.color),
                }),
            );
        }
    }

    /// 선택 영역을 하나의 셀처럼 취급하는 cellzone 테두리/배경 속성을 적용한다.
    #[allow(clippy::too_many_arguments)]
    pub fn set_cell_zone_properties_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        start_row: u16,
        start_col: u16,
        end_row: u16,
        end_col: u16,
        json: &str,
    ) -> Result<String, HwpError> {
        self.set_cell_zone_properties_at_path_native(
            section_idx,
            parent_para_idx,
            &[(control_idx, 0, 0)],
            start_row,
            start_col,
            end_row,
            end_col,
            json,
        )
    }

    pub(crate) fn set_cell_zone_properties_at_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        start_row: u16,
        start_col: u16,
        end_row: u16,
        end_col: u16,
        json: &str,
    ) -> Result<String, HwpError> {
        let response = self.set_cell_zone_properties_edit(
            section_idx,
            parent_para_idx,
            path,
            (start_row, start_col, end_row, end_col),
            json,
        )?;
        self.document.sections[section_idx].raw_stream = None;
        if self.batch_mode {
            self.mark_section_dirty(section_idx);
        } else {
            self.recompose_section(section_idx);
            self.paginate_if_needed();
        }
        Ok(response)
    }

    /// 표 모델을 편집한다. 호출자가 구역 갱신과 재조판을 맡는다.
    pub(super) fn set_cell_zone_properties_edit(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        (start_row, start_col, end_row, end_col): (u16, u16, u16, u16),
        json: &str,
    ) -> Result<String, HwpError> {
        // [#5959] 역연산 기록 기준선 — 생성 전 스타일 테이블 길이·dirty 플래그와
        // 매칭 zone 의 이전 id(None 이면 신설)를 응답으로 돌려 undo 가 쓴다.
        let border_fill_len_before = self.document.doc_info.border_fills.len();
        let doc_info_dirty_before = self.document.doc_info.raw_stream_dirty;
        let (zone_before_id, sr, er, sc, ec) = {
            let t = self.resolve_table_mut_by_cell_path(section_idx, parent_para_idx, path)?;
            if t.row_count == 0 || t.col_count == 0 {
                return Err(HwpError::RenderError(
                    "빈 표에는 cellzone을 적용할 수 없습니다".to_string(),
                ));
            }
            let max_row = t.row_count.saturating_sub(1);
            let max_col = t.col_count.saturating_sub(1);
            let sr = start_row.min(end_row).min(max_row);
            let er = start_row.max(end_row).min(max_row);
            let sc = start_col.min(end_col).min(max_col);
            let ec = start_col.max(end_col).min(max_col);
            let before = t
                .zones
                .iter()
                .find(|zone| {
                    zone.start_row == sr
                        && zone.end_row == er
                        && zone.start_col == sc
                        && zone.end_col == ec
                })
                .map(|zone| zone.border_fill_id);
            (before, sr, er, sc, ec)
        };

        let cellzone_json = Self::strip_center_line_for_cellzone_json(json);
        let new_bf_id = self.create_border_fill_from_json(&cellzone_json);
        let table = self.resolve_table_mut_by_cell_path(section_idx, parent_para_idx, path)?;

        if let Some(zone) = table.zones.iter_mut().find(|zone| {
            zone.start_row == sr && zone.end_row == er && zone.start_col == sc && zone.end_col == ec
        }) {
            zone.border_fill_id = new_bf_id;
        } else {
            table.zones.push(crate::model::table::TableZone {
                start_col: sc,
                start_row: sr,
                end_col: ec,
                end_row: er,
                border_fill_id: new_bf_id,
            });
        }

        let response = serde_json::json!({
            "ok": true,
            "startRow": sr,
            "startCol": sc,
            "endRow": er,
            "endCol": ec,
            "borderFillId": new_bf_id,
            "zoneBeforeId": zone_before_id,
            "borderFillLenBefore": border_fill_len_before,
            "docInfoDirtyBefore": doc_info_dirty_before,
        });
        Ok(response.to_string())
    }

    /// [#5959] 셀/zone border_fill_id 직접 대입 (undo·redo 전용).
    ///
    /// 스타일 테이블(`doc_info.border_fills`)은 절대 건드리지 않는다 — 참조하는
    /// id 만 바꾼다. execute 의 변경 기록(changes/zone 기록)을 그대로 되돌리는
    /// 것이 계약이다. 전수 검증 후 적용한다(부분 적용 금지 — z-order 오염 pairs
    /// 거절 선례).
    pub fn apply_cell_border_fill_ids_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        json: &str,
    ) -> Result<String, HwpError> {
        self.apply_cell_border_fill_ids_edit(section_idx, parent_para_idx, control_idx, json)?;
        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        Ok("{\"ok\":true}".to_string())
    }

    /// `apply_cell_border_fill_ids_native`의 모델 편집 부분. 호출자가 구역 재조판·쪽 나누기를 맡는다.
    pub(super) fn apply_cell_border_fill_ids_edit(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        json: &str,
    ) -> Result<(), HwpError> {
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct CellIdPair {
            cell_idx: usize,
            id: u16,
        }
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct ZoneIdEntry {
            start_row: u16,
            start_col: u16,
            end_row: u16,
            end_col: u16,
            /// None 이면 이 범위의 zone 을 제거한다(적용 때 신설됐던 경우).
            id: Option<u16>,
        }
        #[derive(serde::Deserialize)]
        struct Payload {
            #[serde(default)]
            cells: Vec<CellIdPair>,
            #[serde(default)]
            zones: Vec<ZoneIdEntry>,
            #[serde(default, rename = "borderPaintUndoIds")]
            border_paint_undo_ids: Vec<u32>,
        }

        let payload: Payload = serde_json::from_str(json)
            .map_err(|e| HwpError::RenderError(format!("border fill ids 파싱 실패: {}", e)))?;

        let max_bf = self.document.doc_info.border_fills.len() as u16;
        let paint_restores = self.border_paint_restores(
            (section_idx, parent_para_idx, control_idx),
            &payload.border_paint_undo_ids,
        )?;

        // 1단계 전수 검증 — 하나라도 어긋나면 아무것도 적용하지 않는다.
        {
            let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
            for pair in &payload.cells {
                if pair.cell_idx >= table.cells.len() {
                    return Err(HwpError::RenderError(format!(
                        "셀 인덱스 {} 범위 초과",
                        pair.cell_idx
                    )));
                }
                if pair.id == 0 || pair.id > max_bf {
                    return Err(HwpError::RenderError(format!(
                        "borderFillId {} 범위 초과 (최대 {})",
                        pair.id, max_bf
                    )));
                }
            }
            for zone in &payload.zones {
                // 적용 단계와 같은 min/max 정규화로 존재를 판정한다 — 뒤집힌 좌표가
                // 들어와도 apply 와 검증이 같은 rect 를 보게 유지한다.
                let (zsr, zsc, zer, zec) = (
                    zone.start_row.min(zone.end_row),
                    zone.start_col.min(zone.end_col),
                    zone.start_row.max(zone.end_row),
                    zone.start_col.max(zone.end_col),
                );
                let exists = table.zones.iter().any(|z| {
                    z.start_row == zsr && z.end_row == zer && z.start_col == zsc && z.end_col == zec
                });
                if let Some(id) = zone.id {
                    if id == 0 || id > max_bf {
                        return Err(HwpError::RenderError(format!(
                            "zone borderFillId {} 범위 초과 (최대 {})",
                            id, max_bf
                        )));
                    }
                } else if !exists {
                    return Err(HwpError::RenderError(
                        "제거할 zone 이 없다 — 변경 기록이 현재 문서와 어긋났다".to_string(),
                    ));
                }
            }
        }

        // 2단계 적용
        {
            let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
            for pair in &payload.cells {
                table.cells[pair.cell_idx].border_fill_id = pair.id;
            }
            for zone in &payload.zones {
                let sr = zone.start_row.min(zone.end_row);
                let er = zone.start_row.max(zone.end_row);
                let sc = zone.start_col.min(zone.end_col);
                let ec = zone.start_col.max(zone.end_col);
                let pos = table.zones.iter().position(|z| {
                    z.start_row == sr && z.end_row == er && z.start_col == sc && z.end_col == ec
                });
                match (pos, zone.id) {
                    (Some(pos), Some(id)) => table.zones[pos].border_fill_id = id,
                    (Some(pos), None) => {
                        table.zones.remove(pos);
                    }
                    (None, Some(id)) => table.zones.push(crate::model::table::TableZone {
                        start_col: sc,
                        start_row: sr,
                        end_col: ec,
                        end_row: er,
                        border_fill_id: id,
                    }),
                    (None, None) => {}
                }
            }
            for ((cell, paragraph), value) in &paint_restores {
                if let Some(cell) = cell {
                    table.cells[*cell].paragraphs[*paragraph] = value.clone();
                }
            }
        }
        if let Some(value) = paint_restores.get(&(None, 0)) {
            let p = &mut self.document.sections[section_idx].paragraphs[parent_para_idx];
            *p = super::border_paint_edit::restore_parent(value.clone(), p);
        }
        for id in payload.border_paint_undo_ids {
            self.discard_border_paint_undo_native(id);
        }
        self.rebuild_resolved_styles();
        Ok(())
    }

    /// [#5959] 이번 apply 가 push 한 BorderFill 꼬리 항목 절단.
    ///
    /// 정상 경로(TS 선형 히스토리 + 저널 계약)에서는 `from_len` 위의 항목이 곧
    /// 이 커맨드의 push 분이다. 그러나 계약 밖 경로(hwpctl 직접 뮤테이션 등)가
    /// apply 와 undo 사이에 꼬리를 더 push 할 수 있으므로, **문서 어디에서도
    /// 참조하지 않는 꼬리만** 자른다 — 참조 중인 꼬리를 만나면 거기서 멈추고
    /// 나머지는 고아로 남긴다. 고아는 저장 바이트 게이트가 잡는다.
    pub fn remove_border_fill_tails_native(&mut self, json: &str) -> Result<String, HwpError> {
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Payload {
            from_len: usize,
            /// apply 직전의 raw_stream_dirty 값 — 완전 절단에 성공했을 때만 원복한다.
            dirty_was: bool,
        }
        let payload: Payload = serde_json::from_str(json)
            .map_err(|e| HwpError::RenderError(format!("discard tails 파싱 실패: {}", e)))?;

        let mut referenced = std::collections::HashSet::new();
        self.collect_border_fill_refs(&mut referenced);

        let mut discarded = 0usize;
        while self.document.doc_info.border_fills.len() > payload.from_len {
            let tail_id = self.document.doc_info.border_fills.len() as u16;
            if referenced.contains(&tail_id) {
                break;
            }
            self.document.doc_info.border_fills.pop();
            discarded += 1;
        }
        let fully_discarded = self.document.doc_info.border_fills.len() == payload.from_len;
        if fully_discarded {
            self.document.doc_info.raw_stream_dirty = payload.dirty_was;
        }
        let response = serde_json::json!({
            "ok": true,
            "discarded": discarded,
            "fullyDiscarded": fully_discarded,
        });
        Ok(response.to_string())
    }

    /// [#5959] 문서 전역에서 border_fills 참조를 수집한다(보수적 상위집합).
    ///
    /// 셀·zone(중첩 표 재귀 포함), 글자/문단 스타일 정의, 구역 쪽 테두리까지 훑는다.
    /// 스타일 정의는 전부 포함하는 쪽이 안전하다 — 정의가 우리 항목을 참조할 수
    /// 없다면 스캔이 넓어도 절단이 보수적으로 줄어들 뿐이다.
    fn collect_border_fill_refs(&self, refs: &mut std::collections::HashSet<u16>) {
        for cs in &self.document.doc_info.char_shapes {
            refs.insert(cs.border_fill_id);
        }
        for ps in &self.document.doc_info.para_shapes {
            refs.insert(ps.border_fill_id);
        }
        for section in &self.document.sections {
            for pbf in &section.section_def.extra_page_border_fills {
                refs.insert(pbf.border_fill_id);
            }
            for para in &section.paragraphs {
                Self::collect_control_border_fill_refs(&para.controls, refs);
            }
        }
    }

    fn collect_control_border_fill_refs(
        controls: &[Control],
        refs: &mut std::collections::HashSet<u16>,
    ) {
        for control in controls {
            let Control::Table(table) = control else {
                continue;
            };
            for cell in &table.cells {
                refs.insert(cell.border_fill_id);
                for para in &cell.paragraphs {
                    Self::collect_control_border_fill_refs(&para.controls, refs);
                }
            }
            for zone in &table.zones {
                refs.insert(zone.border_fill_id);
            }
        }
    }

    fn strip_center_line_for_cellzone_json(json: &str) -> String {
        let Ok(mut value) = serde_json::from_str::<serde_json::Value>(json) else {
            return json.to_string();
        };
        let Some(obj) = value.as_object_mut() else {
            return json.to_string();
        };
        obj.insert(
            "centerLine".to_string(),
            serde_json::Value::String("NONE".to_string()),
        );
        serde_json::to_string(&value).unwrap_or_else(|_| json.to_string())
    }

    /// 셀 테두리 변경 시 이웃 셀의 공유 엣지 테두리를 동기화한다.
    ///
    /// HWP 표에서 인접한 두 셀은 같은 엣지를 공유한다.
    /// 한쪽 셀의 테두리만 변경하면 merge_border 우선순위에 의해
    /// 변경이 반영되지 않을 수 있으므로, 이웃 셀의 대응 테두리도 함께 갱신한다.
    ///
    /// borders 배열: [좌(0), 우(1), 상(2), 하(3)]
    fn update_neighbor_borders(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        skip_cell_idx: usize,
        target_row: usize,
        target_col: usize,
        target_col_span: usize,
        target_row_span: usize,
        new_borders: &[crate::model::style::BorderLine; 4],
    ) -> Vec<(usize, u16, u16)> {
        self.update_neighbor_borders_for_sides(
            section_idx,
            parent_para_idx,
            &[(control_idx, 0, 0)],
            skip_cell_idx,
            target_row,
            target_col,
            target_col_span,
            target_row_span,
            new_borders,
            &[true; 4],
        )
    }

    fn update_neighbor_borders_for_sides(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        skip_cell_idx: usize,
        target_row: usize,
        target_col: usize,
        target_col_span: usize,
        target_row_span: usize,
        new_borders: &[crate::model::style::BorderLine; 4],
        sides: &[bool; 4],
    ) -> Vec<(usize, u16, u16)> {
        use crate::model::style::BorderLine;

        // [#5959] 되돌림 기록 — (셀 인덱스, 이전 id, 새 id). id 이동이 없던 이웃은
        // 기록하지 않는다(복제 후 dedupe 가 원래 id 로 수렴한 경우).
        let mut neighbor_changes: Vec<(usize, u16, u16)> = Vec::new();

        // 1단계: 이웃 셀 탐색 — (셀 인덱스, old_bf_id, 갱신할 방향, 새 테두리)
        let mut updates: Vec<(usize, u16, usize, BorderLine)> = Vec::new();
        {
            let table =
                match self.resolve_table_mut_by_cell_path(section_idx, parent_para_idx, path) {
                    Ok(t) => t,
                    Err(_) => return neighbor_changes,
                };
            for (ci, cell) in table.cells.iter().enumerate() {
                if ci == skip_cell_idx {
                    continue;
                }
                let cr = cell.row as usize;
                let cc = cell.col as usize;
                let cs = cell.col_span as usize;
                let rs = cell.row_span as usize;
                let bf = cell.border_fill_id;

                // 대상 셀의 좌측 엣지 공유 → 이웃 우측
                if sides[0]
                    && cc + cs == target_col
                    && cr < target_row + target_row_span
                    && cr + rs > target_row
                {
                    updates.push((ci, bf, 1, new_borders[0]));
                }
                // 대상 셀의 우측 엣지 공유 → 이웃 좌측
                if sides[1]
                    && cc == target_col + target_col_span
                    && cr < target_row + target_row_span
                    && cr + rs > target_row
                {
                    updates.push((ci, bf, 0, new_borders[1]));
                }
                // 대상 셀의 상측 엣지 공유 → 이웃 하측
                if sides[2]
                    && cr + rs == target_row
                    && cc < target_col + target_col_span
                    && cc + cs > target_col
                {
                    updates.push((ci, bf, 3, new_borders[2]));
                }
                // 대상 셀의 하측 엣지 공유 → 이웃 상측
                if sides[3]
                    && cr == target_row + target_row_span
                    && cc < target_col + target_col_span
                    && cc + cs > target_col
                {
                    updates.push((ci, bf, 2, new_borders[3]));
                }
            }
        } // table borrow 해제

        // 2단계: 각 이웃 셀의 BorderFill 복제 + 해당 방향만 교체
        for (ci, old_bf_id, dir, new_border) in updates {
            if old_bf_id == 0 {
                continue;
            }
            let bf_idx = (old_bf_id as usize) - 1;
            if bf_idx >= self.document.doc_info.border_fills.len() {
                continue;
            }
            let mut new_bf = self.document.doc_info.border_fills[bf_idx].clone();
            new_bf.borders[dir] = new_border;
            // 파싱된 문서의 BorderFill 은 원본 BORDER_FILL 레코드 바이트를 raw_data 로
            // 들고 있고(parser/doc_info.rs), 직렬화기는 raw_data 가 있으면 필드 대신 그
            // 바이트를 그대로 쓴다(serializer/doc_info.rs). 비우지 않으면 위에서 바꾼
            // borders[dir] 이 저장 시 사라져 이웃 셀의 공유 변이 옛 테두리로 되돌아간다.
            // border_fills_equal(helpers.rs)이 raw_data 를 비교에서 제외하므로 아래
            // 중복 검색도 이를 걸러내지 못한다. 같은 커맨드의 형제
            // create_border_fill_from_json(html_table_import.rs)은 이미 raw_data 를 비운다.
            new_bf.raw_data = None;

            // 동일한 BorderFill 검색/추가
            let bf_id = {
                use super::super::helpers::border_fills_equal;
                let found = self
                    .document
                    .doc_info
                    .border_fills
                    .iter()
                    .enumerate()
                    .find(|(_, existing)| border_fills_equal(existing, &new_bf))
                    .map(|(i, _)| (i + 1) as u16);
                match found {
                    Some(id) => id,
                    None => {
                        self.document.doc_info.border_fills.push(new_bf);
                        // [#2555] DocInfo 패스스루 무효화. 이 함수는 섹션 스트림만
                        // 지우는데 섹션과 DocInfo 는 별개 계층이라, 이게 없으면
                        // serialize_doc_info 가 원본 스트림을 그대로 반환해
                        // (serializer/doc_info.rs:23-33) 새 BORDER_FILL 이 저장되지 않고
                        // 본문의 border_fill_id 만 범위를 벗어난다. 형제 호출부
                        // (object_ops/table.rs:451, html_table_import.rs:769)는 모두 무효화한다.
                        self.document.doc_info.raw_stream_dirty = true;
                        self.document.doc_info.border_fills.len() as u16
                    }
                }
            };

            let table =
                match self.resolve_table_mut_by_cell_path(section_idx, parent_para_idx, path) {
                    Ok(t) => t,
                    Err(_) => return neighbor_changes,
                };
            if bf_id != old_bf_id {
                neighbor_changes.push((ci, old_bf_id, bf_id));
            }
            table.cells[ci].border_fill_id = bf_id;
        }

        // 스타일 재계산
        self.rebuild_resolved_styles();
        neighbor_changes
    }

    /// 좌표가 가리키는 최상위 표의 내용 맞춤 행에만 현재 측정 높이를 공급한다.
    fn measured_top_level_row_heights(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Vec<u32> {
        self.measured_tables
            .get(section_idx)
            .and_then(|tables| {
                tables.iter().find(|t| {
                    t.para_index == parent_para_idx
                        && t.control_index == control_idx
                        && t.unwrapped_table_depth == 0
                })
            })
            .map(|t| {
                t.row_heights
                    .iter()
                    .map(|&h| crate::renderer::px_to_hwpunit(h, self.dpi).max(0) as u32)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 줄에 참여하는 표의 높이가 바뀌면 원래 표를 기준으로 저장한 줄 높이와 기준선도 만료된다.
    fn invalidate_resized_table_host(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
    ) -> Result<(), HwpError> {
        let paragraph = if path.is_empty() {
            &mut self.document.sections[section_idx].paragraphs[parent_para_idx]
        } else {
            self.get_cell_paragraph_mut_by_path(section_idx, parent_para_idx, path)?
        };
        paragraph.replace_line_segs(Vec::new());
        paragraph.invalidate_layout_inputs();
        Ok(())
    }

    /// 여러 셀의 width/height를 한 번에 조절한다 (네이티브).
    ///
    /// json 형식: `[{"cellIdx":0,"widthDelta":150},{"cellIdx":2,"heightDelta":-100}]`
    /// [#7189] 셀 크기 조절의 공통 본문 — 표 하나를 받아 갱신하고 리플로우 대상을 돌려준다.
    ///
    /// 종전에는 이 계산이 `resize_table_cells_native` 안에 통째로 있어 `(구역, 문단, 컨트롤)`
    /// 로만 닿는 **최상위 표 전용**이었다. 중첩 표는 그 좌표계로 가리킬 수 없어 studio 의
    /// 크기 조절이 아예 닿지 못했다. 본문을 `&mut Table` 기준으로 떼어 내 경로 변형과 공유한다.
    ///
    /// 폭이 바뀐 셀의 `(셀 번호, 문단 수)`와 표를 담은 줄의 높이 변경 여부를 돌려준다.
    fn apply_cell_resize_updates(
        table: &mut crate::model::table::Table,
        updates: &[CellResizeUpdate],
        drawn_rows: &[u32],
        object_height: Option<u32>,
    ) -> (Vec<(usize, usize)>, bool) {
        let original_width = table.common.width;
        let original_height = table.common.height;
        let height_surplus =
            if object_height.is_none() && updates.iter().any(|u| u.height_delta != 0) {
                table.row_height_surplus(drawn_rows)
            } else {
                0
            };
        // 높이만 바꿀 때는 열 격자를 다시 나누지 않으므로 행별 너비 검사도 생략한다.
        let columns_before = if updates.iter().any(|u| u.width_delta != 0) {
            table.column_bounds()
        } else {
            None
        };
        let mut applied_width_delta: i64 = 0;
        let mut applied_height_delta: i64 = 0;
        for update in updates {
            let Some(cell) = table.cells.get_mut(update.cell_idx) else {
                continue;
            };
            if update.width_delta != 0 {
                let old_width = cell.width;
                cell.width = (cell.width as i32 + update.width_delta)
                    .max(MIN_RESIZED_CELL_SIZE as i32) as u32;
                let delta = i64::from(cell.width) - i64::from(old_width);
                cell.shift_text_area_width(delta);
                applied_width_delta += delta;
            }
            if update.height_delta != 0 {
                let old_height = cell.height;
                cell.height = (cell.height as i32 + update.height_delta)
                    .max(MIN_RESIZED_CELL_SIZE as i32) as u32;
                applied_height_delta += i64::from(cell.height) - i64::from(old_height);
            }
        }
        // 일부 줄의 칸 너비만 바꿔 줄마다 경계가 달라지면 한컴처럼 그 경계로 열 격자를 나눈다.
        if let Some(before) = columns_before {
            if table.column_bounds().is_none() {
                table.regrid_columns_from_widths(&before);
            }
        }
        table.update_ctrl_dimensions();
        if let Some(height) = object_height {
            // 전체 표의 높이를 지정하면 이미 그 높이 안에서 행과 간격을 배분했다.
            // 칸 경계 조절에 쓰는 이전 여유분을 다시 더하지 않는다.
            table.sync_ctrl_height(height);
        } else if applied_height_delta == 0 {
            // 이웃 셀의 크기로 보상한 편집은 표 외곽 높이를 보존한다.
            // 최소 셀 크기에 걸릴 수 있으므로 실제 적용한 변화량을 합한다.
            table.sync_ctrl_height(original_height);
        } else {
            table.sync_ctrl_height_from_rows(drawn_rows, height_surplus);
        }
        if applied_width_delta == 0 {
            table.common.width = original_width;
            if table.raw_ctrl_data.len() >= common_obj_offsets::WIDTH.end {
                table.raw_ctrl_data[common_obj_offsets::WIDTH]
                    .copy_from_slice(&original_width.to_le_bytes());
            }
        }

        let reflow_cells = updates
            .iter()
            .filter(|u| u.width_delta != 0)
            .filter_map(|u| Some((u.cell_idx, table.cells.get(u.cell_idx)?.paragraphs.len())))
            .collect();
        let inline_height_changed =
            table.common.treat_as_char && table.common.height != original_height;
        (reflow_cells, inline_height_changed)
    }

    /// 셀 크기 조절 갱신 목록을 파싱한다 — `[{"cellIdx":N,"widthDelta":D,"heightDelta":D}, ...]`.
    fn parse_cell_resize_updates(json: &str) -> Result<(Vec<CellResizeUpdate>, bool), HwpError> {
        let trimmed = json.trim();
        if !trimmed.starts_with('[') || !trimmed.ends_with(']') {
            return Err(HwpError::RenderError("잘못된 JSON 배열 형식".to_string()));
        }
        let inner = &trimmed[1..trimmed.len() - 1];

        let mut updates: Vec<CellResizeUpdate> = Vec::new();
        let mut force_local_resize = false;
        let mut depth = 0i32;
        let mut start = 0usize;
        for (i, ch) in inner.char_indices() {
            match ch {
                '{' => {
                    if depth == 0 {
                        start = i;
                    }
                    depth += 1;
                }
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        let obj = &inner[start..=i];
                        let cell_idx = Self::parse_json_i32(obj, "cellIdx").unwrap_or(-1);
                        if cell_idx < 0 {
                            continue;
                        }
                        let width_delta = Self::parse_json_i32(obj, "widthDelta").unwrap_or(0);
                        let height_delta = Self::parse_json_i32(obj, "heightDelta").unwrap_or(0);
                        let local_resize = json_bool(obj, "localResize") == Some(true);
                        force_local_resize |= local_resize;
                        updates.push(CellResizeUpdate {
                            cell_idx: cell_idx as usize,
                            width_delta,
                            height_delta,
                        });
                    }
                }
                _ => {}
            }
        }
        Ok((updates, force_local_resize))
    }

    /// [#7189] 셀 경로가 가리키는 표를 가변으로 돌려준다.
    ///
    /// 읽기 전용 쌍둥이 `resolve_table_by_path` 와 같은 계약이다 — 경로의 **마지막** 항목이
    /// 표여야 하고 그 표를 돌려준다. 앞부분 순회는 이미 검증된
    /// `get_cell_paragraph_mut_by_path` 를 그대로 쓴다(표·글상자·그림 캡션을 함께 다룬다).
    pub(crate) fn resolve_table_mut_by_cell_path(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
    ) -> Result<&mut crate::model::table::Table, HwpError> {
        let Some(&(control_idx, _, _)) = path.last() else {
            return Err(HwpError::RenderError("경로가 비어있습니다".to_string()));
        };
        if path.len() == 1 {
            return self.get_table_mut(section_idx, parent_para_idx, control_idx);
        }
        let depth = path.len() - 1;
        let para =
            self.get_cell_paragraph_mut_by_path(section_idx, parent_para_idx, &path[..depth])?;
        match para.controls.get_mut(control_idx) {
            Some(Control::Table(table)) => Ok(table),
            _ => Err(HwpError::RenderError(format!(
                "경로[{}]: controls[{}]가 표가 아닙니다",
                depth, control_idx
            ))),
        }
    }

    /// [#7189] 중첩 표의 셀 크기를 셀 경로로 조절한다.
    ///
    /// 평면 API(`resize_table_cells_native`)는 `(구역, 문단, 컨트롤)` 로 최상위 표만 닿아,
    /// studio 가 중첩 표 경계를 잡아도 그 셀 번호가 **바깥 표에 적용**됐다. 깊이 1 경로는
    /// 평면 경로에 그대로 위임한다 — 다른 `*_by_path` 명령과 같은 규약이다.
    pub fn resize_table_cells_by_cell_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        json: &str,
    ) -> Result<String, HwpError> {
        let Some(&(control_idx, _, _)) = path.last() else {
            return Err(HwpError::RenderError("경로가 비어있습니다".to_string()));
        };
        if path.len() == 1 {
            return self.resize_table_cells_native(section_idx, parent_para_idx, control_idx, json);
        }

        let (updates, force_local_resize) = Self::parse_cell_resize_updates(json)?;
        if updates.is_empty() {
            return Ok("{\"ok\":true}".to_string());
        }
        if force_local_resize {
            return Err(HwpError::RenderError(LOCAL_RESIZE_UNSUPPORTED.to_string()));
        }

        let table = self.resolve_table_mut_by_cell_path(section_idx, parent_para_idx, path)?;
        // 최상위 표의 측정값을 같은 셀 번호의 중첩 표에 적용하지 않는다.
        let (reflow_cells, inline_height_changed) =
            Self::apply_cell_resize_updates(table, &updates, &[], None);
        if inline_height_changed {
            self.invalidate_resized_table_host(
                section_idx,
                parent_para_idx,
                &path[..path.len() - 1],
            )?;
        }

        // 리플로우는 **안쪽 셀 폭**을 기준으로 해야 한다 — 바깥 표의 셀 폭이나 본문 폭으로
        // 다시 재면 중첩 표 글줄이 제 칸을 넘는다. `reflow_cell_paragraph_by_path` 가
        // `resolve_innermost_cell_metrics` 로 그 폭을 찾는다.
        let depth = path.len() - 1;
        let mut inner_path: Vec<(usize, usize, usize)> = path[..depth].to_vec();
        inner_path.push((control_idx, 0, 0));
        for (cell_idx, para_count) in reflow_cells {
            for cell_para_idx in 0..para_count {
                inner_path[depth] = (control_idx, cell_idx, cell_para_idx);
                self.reflow_cell_paragraph_by_path(
                    section_idx,
                    parent_para_idx,
                    &inner_path,
                    cell_para_idx,
                );
            }
        }

        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        Ok("{\"ok\":true}".to_string())
    }

    pub(crate) fn resize_table_cells_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        json: &str,
    ) -> Result<String, HwpError> {
        self.resize_top_level_table_cells(section_idx, parent_para_idx, control_idx, json, None)
    }

    pub(crate) fn resize_top_level_table_cells(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        json: &str,
        object_height: Option<u32>,
    ) -> Result<String, HwpError> {
        let (updates, force_local_resize) = Self::parse_cell_resize_updates(json)?;

        if updates.is_empty() {
            return Ok("{\"ok\":true}".to_string());
        }

        if force_local_resize {
            return Err(HwpError::RenderError(LOCAL_RESIZE_UNSUPPORTED.to_string()));
        }

        let drawn_rows = if object_height.is_none() && updates.iter().any(|u| u.height_delta != 0) {
            self.measured_top_level_row_heights(section_idx, parent_para_idx, control_idx)
        } else {
            Vec::new()
        };
        let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
        let prior_height = table.common.height;
        let (reflow_cells, _) =
            Self::apply_cell_resize_updates(table, &updates, &drawn_rows, object_height);
        if table.common.treat_as_char && prior_height != table.common.height {
            self.invalidate_resized_table_host(section_idx, parent_para_idx, &[])?;
        }

        // 너비가 변경된 셀의 모든 문단에 대해 line_segs 재계산 (텍스트 리플로우)
        self.reflow_table_cell_paragraphs(section_idx, parent_para_idx, control_idx, &reflow_cells);

        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        Ok("{\"ok\":true}".to_string())
    }

    /// 셀 블록의 너비 또는 높이를 같게 맞춘다 (한컴 [표 - 셀 너비를 같게 / 셀 높이를 같게]).
    ///
    /// 블록은 `(start_row, start_col)`~`(end_row, end_col)` 격자 범위의 직사각형이다.
    /// 너비는 저장한 셀 너비로, 높이는 화면에 그린 행 높이로 블록 길이를 재고 블록의
    /// 셀 수로 나눈다. 블록 밖 셀은 제자리를 지키도록 격자를 다시 나눈다
    /// (`Table::equalize_cell_block`). 블록의 셀이 이미 거의 같은 크기면(한/글 2022 실측 50HU
    /// 이내) 문서를 바꾸지 않는다.
    ///
    /// 반환: `{"ok":true,"changed":..,"rowCount":..,"colCount":..,"cellMap":[..]}` —
    /// `cellMap[옛 셀 번호]`는 다시 정렬한 뒤의 셀 번호다. `changed`가 `false`면 표를 그대로
    /// 두었고 `cellMap`은 제자리 번호다.
    #[allow(clippy::too_many_arguments)]
    pub fn equalize_table_cell_sizes_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        block: (u16, u16, u16, u16),
        axis: crate::model::table::CellSizeAxis,
    ) -> Result<String, HwpError> {
        use crate::model::table::CellSizeAxis;
        self.ensure_table_cell_topology_supported(section_idx, parent_para_idx, control_idx)?;
        let bounds = match axis {
            CellSizeAxis::Width => self
                .get_table_mut(section_idx, parent_para_idx, control_idx)?
                .column_bounds(),
            CellSizeAxis::Height => {
                self.paginate_if_needed();
                let row_count = usize::from(
                    self.get_table_mut(section_idx, parent_para_idx, control_idx)?
                        .row_count,
                );
                let rows = self
                    .measured_tables
                    .get(section_idx)
                    .and_then(|tables| {
                        tables.iter().find(|t| {
                            t.para_index == parent_para_idx
                                && t.control_index == control_idx
                                && t.unwrapped_table_depth == 0
                                && t.row_heights.len() == row_count
                        })
                    })
                    .ok_or_else(|| {
                        HwpError::RenderError(
                            "표의 행 높이를 재지 못해 셀 높이를 같게 맞출 수 없습니다".to_string(),
                        )
                    })?;
                let mut bounds = vec![0i64];
                let mut total = 0.0f64;
                for height in &rows.row_heights {
                    total += height * 7200.0 / self.dpi;
                    bounds.push(total.round() as i64);
                }
                Some(bounds)
            }
        };
        let Some(answer) = self.equalize_cell_block_edit(
            section_idx,
            parent_para_idx,
            control_idx,
            block,
            axis,
            bounds.as_deref(),
        )?
        else {
            let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
            return Ok(equalize_unchanged(table));
        };
        // 편집 세션의 재측정은 직전 측정의 행 배분을 행별 하한으로 둔다. 맞춘 크기가 새 기준이므로
        // 이 표의 직전 측정을 버린다. 그대로 두면 행 수가 같은 블록에서 줄인 행이 옛 높이로 돌아간다.
        if let Some(measured) = self.measured_sections.get_mut(section_idx) {
            measured
                .tables
                .retain(|t| t.para_index != parent_para_idx || t.control_index != control_idx);
        }

        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::CellSplit {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
        });
        Ok(answer)
    }

    /// 셀 크기 같게 맞추기의 모델 부분 — 평면·경로판이 함께 쓴다. 표를 맞추고 너비가 바뀐 셀의
    /// 문단을 다시 배치한다. 블록의 셀이 이미 거의 같은 크기면 아무것도 바꾸지 않고 `None`이다.
    /// 다시 조판하기는 호출자가 맡는다.
    pub(super) fn equalize_cell_block_edit(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        block: (u16, u16, u16, u16),
        axis: crate::model::table::CellSizeAxis,
        bounds: Option<&[i64]>,
    ) -> Result<Option<String>, HwpError> {
        let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
        let Some((moved_to, widened)) = table
            .equalize_cell_block_for_edit(axis, block, bounds)
            .map_err(HwpError::RenderError)?
        else {
            return Ok(None);
        };
        let (row_count, col_count) = (table.row_count, table.col_count);
        let reflow: Vec<(usize, usize)> = widened
            .into_iter()
            .map(|i| (i, table.cells[i].paragraphs.len()))
            .collect();
        self.reflow_table_cell_paragraphs(section_idx, parent_para_idx, control_idx, &reflow);
        Ok(Some(equalize_answer(true, row_count, col_count, &moved_to)))
    }

    /// 셀 블록의 현재 칸 오른쪽(아래) 경계를 블록이 덮는 행(열)에서만 옮긴다
    /// (한/글 셀 블록 + Shift+방향키: 고른 칸만 크기를 바꾸고 표 크기는 그대로).
    ///
    /// `cell_idx`는 현재 칸, `block`은 블록이 덮는 행(`Width`)·열(`Height`) 범위(양 끝 포함),
    /// `delta`는 경계를 옮길 양(HWPUNIT, 오른쪽·아래가 +)이다. 경계에 닿은 칸은
    /// `Table::cell_edge_neighbours`로 찾는다. 너비는 그 칸들에 짝 변화량(앞 칸 +, 뒤 칸 −)을
    /// 주어 `resizeTableCells`와 같은 본문(`apply_cell_resize_updates` →
    /// `regrid_columns_from_widths`)으로 고친다. 높이는 화면에 그린 행 경계로 칸 좌표를 잡아
    /// 경계만 옮기고 `Table::regrid_rows_from_heights`로 행 격자를 다시 나눈다. 옮긴 칸이 내용
    /// 높이(너비는 `MIN_RESIZED_CELL_SIZE`)보다 작아지면 그 바닥까지만 옮긴다(한/글 2022 실측).
    /// 마지막 열·행이거나 더 옮길 수 없으면 문서를 바꾸지 않는다.
    ///
    /// 반환: `{"ok":true,"changed":false}` 또는
    /// `{"ok":true,"changed":true,"rowCount":..,"colCount":..,"cellMap":[..]}` —
    /// `cellMap[옛 칸 번호]`는 다시 정렬한 뒤의 칸 번호다.
    #[allow(clippy::too_many_arguments)]
    pub fn move_table_cell_edge_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        cell_idx: usize,
        block: (u16, u16),
        axis: crate::model::table::CellSizeAxis,
        delta: i32,
    ) -> Result<String, HwpError> {
        use crate::model::table::CellSizeAxis;
        self.ensure_table_cell_topology_supported(section_idx, parent_para_idx, control_idx)?;
        let path = [(control_idx, 0, 0)];
        let rows = match axis {
            CellSizeAxis::Width => Vec::new(),
            CellSizeAxis::Height => {
                self.paginate_if_needed();
                let table = self.resolve_table_by_path(section_idx, parent_para_idx, &path)?;
                let measured = self
                    .measured_tables
                    .get(section_idx)
                    .and_then(|tables| {
                        tables.iter().find(|t| {
                            t.para_index == parent_para_idx
                                && t.control_index == control_idx
                                && t.unwrapped_table_depth == 0
                                && t.row_heights.len() == usize::from(table.row_count)
                        })
                    })
                    .map(|t| t.row_heights.clone());
                self.drawn_row_bounds(table, measured)
            }
        };
        let table = self.resolve_table_by_path(section_idx, parent_para_idx, &path)?;
        let Some(plan) = self.plan_cell_edge_move(table, cell_idx, block, axis, delta, rows)?
        else {
            return Ok(EDGE_UNCHANGED.to_string());
        };
        let moved = self.apply_cell_edge_move(section_idx, parent_para_idx, control_idx, &plan)?;
        if axis == CellSizeAxis::Height {
            // 맞추기(`equalize_table_cell_sizes_native`)와 같은 까닭으로 이 표의 직전 측정을 버린다.
            if let Some(measured) = self.measured_sections.get_mut(section_idx) {
                measured
                    .tables
                    .retain(|t| t.para_index != parent_para_idx || t.control_index != control_idx);
            }
        }

        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::CellSplit {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
        });
        Ok(moved)
    }

    /// 행 높이(px)를 행 경계 좌표(HWPUNIT, 길이 = 행 수 + 1)로 바꾼다. 측정값이 없으면 지금
    /// 조판 정책의 측정기로 표를 잰다.
    pub(super) fn drawn_row_bounds(
        &self,
        table: &crate::model::table::Table,
        measured: Option<Vec<f64>>,
    ) -> Vec<i64> {
        let rows = measured.unwrap_or_else(|| {
            self.table_content_measurer()
                .measure_table(table, 0, 0, &self.styles)
                .row_heights
        });
        let mut bounds = vec![0i64];
        let mut total = 0.0f64;
        for height in &rows {
            total += height * 7200.0 / self.dpi;
            bounds.push(total.round() as i64);
        }
        bounds
    }

    /// 칸 내용의 하한을 재는 1×1 표. 같은 경계를 옮길 때 표 속성은 한 번만
    /// 복사하고 다른 칸의 문단·개체나 원래 격자는 복사하지 않는다.
    fn cell_floor_probe(table: &crate::model::table::Table) -> crate::model::table::Table {
        crate::model::table::Table {
            hwpx_label: table.hwpx_label.clone(),
            attr: table.attr,
            row_count: 1,
            col_count: 1,
            cell_spacing: table.cell_spacing,
            padding: table.padding,
            row_sizes: vec![1],
            border_fill_id: table.border_fill_id,
            zones: Vec::new(),
            cells: Vec::with_capacity(1),
            cell_grid: vec![Some(0)],
            page_break: table.page_break,
            repeat_header: table.repeat_header,
            caption: table.caption.clone(),
            common: crate::model::shape::CommonObjAttr {
                height: 0,
                ..table.common.clone()
            },
            outer_margin_left: table.outer_margin_left,
            outer_margin_right: table.outer_margin_right,
            outer_margin_top: table.outer_margin_top,
            outer_margin_bottom: table.outer_margin_bottom,
            raw_ctrl_data: table.raw_ctrl_data.clone(),
            raw_ctrl_seal: table.raw_ctrl_seal,
            raw_table_record_attr: table.raw_table_record_attr,
            raw_table_record_extra: table.raw_table_record_extra.clone(),
            layout_page_break_cache: Default::default(),
        }
    }

    /// 글줄·개체와 위아래 여백이 요구하는 높이(HWPUNIT). 칸을 바꾸면
    /// 세로쓰기 여부와 문단별 측정 캐시도 새 칸을 기준으로 다시 계산한다.
    fn cell_content_floor(
        &self,
        probe: &mut crate::model::table::Table,
        cell: &crate::model::table::Cell,
    ) -> i64 {
        probe.cells.clear();
        let mut one = cell.clone();
        (one.row, one.col, one.row_span, one.col_span, one.height) = (0, 0, 1, 1, 0);
        probe.cells.push(one);
        probe.invalidate_layout_page_break();
        self.table_content_measurer()
            .measure_table(probe, 0, 0, &self.styles)
            .row_heights
            .first()
            .map_or(0, |&px| (px * 7200.0 / self.dpi).round().max(0.0) as i64)
    }

    /// 경계 옮기기의 계획: 닿은 칸과 실제로 옮길 양. 더 옮길 수 없으면 `None`이다.
    /// `rows`는 높이일 때 그린 행 경계(`drawn_row_bounds`)다.
    pub(super) fn plan_cell_edge_move(
        &self,
        table: &crate::model::table::Table,
        cell_idx: usize,
        block: (u16, u16),
        axis: crate::model::table::CellSizeAxis,
        delta: i32,
        rows: Vec<i64>,
    ) -> Result<Option<CellEdgePlan>, HwpError> {
        use crate::model::table::CellSizeAxis;
        let Some(touched) = table
            .cell_edge_neighbours(cell_idx, axis, block)
            .map_err(HwpError::RenderError)?
        else {
            return Ok(None);
        };
        // 줄어드는 쪽에서 가장 먼저 바닥에 닿는 칸이 이동 거리를 정한다.
        let shrinking = if delta < 0 {
            &touched.before
        } else {
            &touched.after
        };
        let room = match axis {
            CellSizeAxis::Width => {
                if table.column_bounds().is_none() {
                    return Err(HwpError::RenderError(
                        "행마다 칸 경계가 달라 칸 경계를 옮길 수 없습니다".to_string(),
                    ));
                }
                shrinking
                    .iter()
                    .map(|&i| i64::from(table.cells[i].width) - i64::from(MIN_RESIZED_CELL_SIZE))
                    .min()
                    .unwrap_or(0)
                    .max(0)
            }
            CellSizeAxis::Height => {
                if rows.len() != usize::from(table.row_count) + 1 {
                    return Err(HwpError::RenderError(
                        "표의 행 높이를 재지 못해 줄 경계를 옮길 수 없습니다".to_string(),
                    ));
                }
                if delta == 0 {
                    return Ok(None);
                }
                let mut probe = Self::cell_floor_probe(table);
                let mut room = i64::from(delta).abs();
                for &i in shrinking {
                    let cell = &table.cells[i];
                    let start = usize::from(cell.row);
                    let end = start + usize::from(cell.row_span);
                    let height = rows[end] - rows[start];
                    room = room.min(height - self.cell_content_floor(&mut probe, cell));
                    if room <= 0 {
                        return Ok(None);
                    }
                }
                room
            }
        };
        let moved = i64::from(delta).clamp(-room, room);
        if moved == 0 {
            return Ok(None);
        }
        Ok(Some(CellEdgePlan {
            axis,
            touched,
            delta: moved,
            rows,
        }))
    }

    /// `plan_cell_edge_move`의 계획을 `(section, para, control)` 표에 적용하고 응답 JSON을 만든다.
    pub(super) fn apply_cell_edge_move(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        plan: &CellEdgePlan,
    ) -> Result<String, HwpError> {
        use crate::model::table::CellSizeAxis;
        let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
        let delta = i32::try_from(plan.delta)
            .map_err(|_| HwpError::RenderError("옮길 양이 너무 큽니다".to_string()))?;
        let cell_map: Vec<usize> = match plan.axis {
            CellSizeAxis::Width => {
                let updates: Vec<CellResizeUpdate> = plan
                    .touched
                    .before
                    .iter()
                    .map(|&cell_idx| (cell_idx, delta))
                    .chain(
                        plan.touched
                            .after
                            .iter()
                            .map(|&cell_idx| (cell_idx, -delta)),
                    )
                    .map(|(cell_idx, width_delta)| CellResizeUpdate {
                        cell_idx,
                        width_delta,
                        height_delta: 0,
                    })
                    .collect();
                let (reflow, _) = Self::apply_cell_resize_updates(table, &updates, &[], None);
                let cells = table.cells.len();
                self.reflow_table_cell_paragraphs(
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    &reflow,
                );
                (0..cells).collect()
            }
            CellSizeAxis::Height => {
                let rows = &plan.rows;
                let mut edges: Vec<(i64, i64)> = table
                    .cells
                    .iter()
                    .map(|c| {
                        let (s, e) = (usize::from(c.row), usize::from(c.row + c.row_span));
                        (rows[s], rows[e])
                    })
                    .collect();
                let mut resized = vec![false; edges.len()];
                for &i in &plan.touched.before {
                    edges[i].1 += plan.delta;
                    resized[i] = true;
                }
                for &i in &plan.touched.after {
                    edges[i].0 += plan.delta;
                    resized[i] = true;
                }
                table
                    .regrid_rows_from_heights(&edges, &resized, rows)
                    .map_err(HwpError::RenderError)?
            }
        };
        let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
        let cell_map: Vec<String> = cell_map.iter().map(usize::to_string).collect();
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"changed\":true,\"rowCount\":{},\"colCount\":{},\"cellMap\":[{}]",
            table.row_count,
            table.col_count,
            cell_map.join(",")
        )))
    }

    /// 표의 열별 폭(HWPUNIT)을 절대값으로 설정한다 (네이티브).
    ///
    /// `widths.len()` 은 표의 열 수와 같아야 한다. `insert_table_column` 과 달리
    /// 표 전체 폭이 입력한 폭들의 합이 되므로, 페이지를 넘지 않게 하려면
    /// 합을 본문 폭 이하로 전달하거나 `fit_table_to_page_native` 를 쓴다.
    pub fn set_table_column_widths_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        widths: Vec<u32>,
    ) -> Result<String, HwpError> {
        let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
        table
            .set_column_widths(&widths)
            .map_err(HwpError::RenderError)?;
        let col_count = table.col_count;
        let total = table.common.width;

        // 폭이 바뀐 셀의 모든 문단을 재배치(line_segs 재계산)한다.
        let reflow: Vec<(usize, usize)> = {
            let para = &self.document.sections[section_idx].paragraphs[parent_para_idx];
            if let Some(Control::Table(t)) = para.controls.get(control_idx) {
                t.cells
                    .iter()
                    .enumerate()
                    .map(|(i, c)| (i, c.paragraphs.len()))
                    .collect()
            } else {
                Vec::new()
            }
        };
        self.reflow_table_cell_paragraphs(section_idx, parent_para_idx, control_idx, &reflow);

        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        Ok(super::super::helpers::json_ok_with(&format!(
            "\"colCount\":{},\"tableWidth\":{}",
            col_count, total
        )))
    }

    /// 표를 본문(페이지 텍스트) 폭에 맞춰 비례 축소한다 (네이티브).
    ///
    /// 표의 열 폭 합이 본문 폭(페이지 본문 영역 폭 − 표 바깥 좌우 여백)을 넘으면
    /// 각 열을 같은 비율로 줄여 표가 페이지를 넘지 않게 한다. 이미 본문 폭 이하이면
    /// 변경하지 않는다(축소 전용).
    pub fn fit_table_to_page_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<String, HwpError> {
        const MIN_COL: u32 = 200; // 최소 열 폭 (HWPUNIT)

        // 현재 열 폭과 표 바깥 좌우 여백을 읽는다.
        let (widths, outer_lr) = {
            let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
            let outer = table.outer_margin_left as i64 + table.outer_margin_right as i64;
            (table.get_column_widths(), outer.max(0) as u32)
        };
        let total: u32 = widths.iter().sum();

        // 본문(텍스트) 폭 = 페이지 본문 영역 폭 − 표 바깥 좌우 여백.
        let page_def = &self.document.sections[section_idx].section_def.page_def;
        let body = crate::model::page::PageAreas::from_page_def(page_def).body_area;
        let body_w = (body.right - body.left).max(0) as u32;
        let target = body_w.saturating_sub(outer_lr);

        if total == 0 || target == 0 || total <= target {
            // 이미 페이지 폭 안에 들어옴 — 변경 없음.
            return Ok(super::super::helpers::json_ok_with(&format!(
                "\"colCount\":{},\"tableWidth\":{},\"pageContentWidth\":{},\"changed\":false",
                widths.len(),
                total,
                target
            )));
        }

        // 비례 축소(내림) 후 잔여분을 마지막 열에 더해 합이 정확히 target 이 되게 한다.
        let mut new_w: Vec<u32> = widths
            .iter()
            .map(|&w| ((w as u64 * target as u64) / total as u64) as u32)
            .collect();
        let assigned: u64 = new_w.iter().map(|&w| w as u64).sum();
        let remainder = target as u64 - assigned; // 내림이므로 항상 >= 0
        if let Some(last) = new_w.last_mut() {
            *last = (*last as u64 + remainder) as u32;
        }
        for w in &mut new_w {
            if *w < MIN_COL {
                *w = MIN_COL;
            }
        }

        self.set_table_column_widths_native(section_idx, parent_para_idx, control_idx, new_w)?;

        let new_total: u32 = {
            let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
            table.common.width
        };
        Ok(super::super::helpers::json_ok_with(&format!(
            "\"colCount\":{},\"tableWidth\":{},\"pageContentWidth\":{},\"changed\":true",
            widths.len(),
            new_total,
            target
        )))
    }

    /// JSON 객체 내 정수 키 값을 파싱하는 헬퍼.
    pub(crate) fn parse_json_i32(json: &str, key: &str) -> Option<i32> {
        super::super::helpers::json_i32(json, key)
    }

    /// 구역 정의나 다른 본문 내용을 옮기지 않고, 표 하나를 담은 TAC 문단을 이동할 수 있는지.
    pub fn can_move_standalone_table_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> bool {
        parent_para_idx > 0 && self.document.sections.get(section_idx)
            .and_then(|section| section.paragraphs.get(parent_para_idx))
            .is_some_and(|para| {
                control_idx == 0 && para.controls.len() == 1
                    && para.text.chars().all(|ch| ch == '\u{fffc}')
                    && matches!(&para.controls[0], Control::Table(table) if table.common.treat_as_char)
            })
    }

    /// 표 문단을 같은 구역의 지정한 문단 앞(구역 끝 포함)으로 통째로 이동한다.
    /// `before_para_idx`는 이동 전 문단 번호다. 이웃 문단과 개체 자체의 속성을 유지한다.
    pub fn move_standalone_table_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        before_para_idx: usize,
    ) -> Result<String, HwpError> {
        if !self.can_move_standalone_table_native(section_idx, parent_para_idx, control_idx) {
            return Err(HwpError::RenderError(
                "이동할 수 있는 독립 표 문단이 아닙니다".into(),
            ));
        }
        let count = self.document.sections[section_idx].paragraphs.len();
        if before_para_idx == 0 || before_para_idx > count {
            return Err(HwpError::RenderError(
                "표 문단의 이동 위치가 범위를 벗어났습니다".into(),
            ));
        }
        let target = if before_para_idx > parent_para_idx {
            before_para_idx - 1
        } else {
            before_para_idx
        };
        if target != parent_para_idx {
            self.materialize_managed_cell_metrics_for_edit(section_idx);
            let first = target.min(parent_para_idx);
            let last = target.max(parent_para_idx);
            let hwp3_layout = self.document.layout_profile().hwp3_layout();
            let section = &mut self.document.sections[section_idx];
            let para = section.paragraphs.remove(parent_para_idx);
            section.paragraphs.insert(target, para);
            section.raw_stream = None;
            crate::renderer::composer::recalculate_section_vpos(
                &mut section.paragraphs,
                first,
                Some(first..last + 1),
                None,
                &self.styles,
                self.dpi,
                hwp3_layout,
            );
            self.recompose_section(section_idx);
            self.paginate_if_needed();
        }
        Ok(format!(
            "{{\"ok\":true,\"ppi\":{},\"ci\":{}}}",
            target, control_idx
        ))
    }

    /// 표 위치 오프셋을 이동한다 (네이티브).
    ///
    /// treat_as_char(본문배치) 표의 경우, v_offset이 현재 줄 높이를 넘으면
    /// 다음/이전 문단으로 표를 이동시킨다 (문단 간 이동).
    pub fn move_table_offset_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        delta_h: i32,
        delta_v: i32,
    ) -> Result<String, HwpError> {
        let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;

        let is_treat_as_char = (table.attr & 0x01) != 0;

        // [#6388] 현재 오프셋은 `common` 에서 읽는다 — 종전에는 raw 에서 읽어서 raw 가 빈
        // 표(HWPX 파스본)를 다루려면 0 확장이 필요했고, 그 확장이 저장 경로를 파괴했다.
        // `common` 이 정본으로 안전한 근거: 파스본 표 6708개에서 raw V/H_OFFSET 과
        // `common.vertical_offset`/`horizontal_offset` 불일치가 0건이다(실측).
        // 쓰기는 `common` 에 하고 raw 에는 길이가 허락할 때만 덧쓴다(dual-write 유지).

        // vertical_offset: CommonObjAttr::V_OFFSET (i32 LE)
        let mut new_v = if delta_v != 0 {
            let nv = (table.common.vertical_offset as i32).wrapping_add(delta_v);
            table.common.vertical_offset = nv as u32;
            patch_raw_ctrl_field(
                &mut table.raw_ctrl_data,
                common_obj_offsets::V_OFFSET,
                &nv.to_le_bytes(),
            );
            nv
        } else {
            table.common.vertical_offset as i32
        };

        // horizontal_offset: CommonObjAttr::H_OFFSET (i32 LE)
        if delta_h != 0 {
            let new_h = (table.common.horizontal_offset as i32).wrapping_add(delta_h);
            table.common.horizontal_offset = new_h as u32;
            patch_raw_ctrl_field(
                &mut table.raw_ctrl_data,
                common_obj_offsets::H_OFFSET,
                &new_h.to_le_bytes(),
            );
        }

        // treat_as_char 표: 문단 경계를 넘으면 문단 이동 (다중 경계 루프)
        let mut result_ppi = parent_para_idx;
        if is_treat_as_char && delta_v != 0 {
            let para_count = self.document.sections[section_idx].paragraphs.len();

            // 아래로: v_offset >= line_height이면 반복적으로 다음 문단과 교환
            while result_ppi + 1 < para_count {
                let lh = self.document.sections[section_idx].paragraphs[result_ppi]
                    .line_segs
                    .first()
                    .map(|ls| ls.line_height)
                    .unwrap_or(1000);
                if new_v < lh {
                    break;
                }
                new_v -= lh;
                self.document.sections[section_idx]
                    .paragraphs
                    .swap(result_ppi, result_ppi + 1);
                result_ppi += 1;
            }

            // 위로: v_offset < 0이면 반복적으로 이전 문단과 교환
            while new_v < 0 && result_ppi > 0 {
                let prev_lh = self.document.sections[section_idx].paragraphs[result_ppi - 1]
                    .line_segs
                    .first()
                    .map(|ls| ls.line_height)
                    .unwrap_or(1000);
                new_v += prev_lh;
                self.document.sections[section_idx]
                    .paragraphs
                    .swap(result_ppi - 1, result_ppi);
                result_ppi -= 1;
            }

            // 최종 v_offset 갱신
            if result_ppi != parent_para_idx {
                let tbl = self.get_table_mut(section_idx, result_ppi, control_idx)?;
                tbl.common.vertical_offset = new_v as u32;
                patch_raw_ctrl_field(
                    &mut tbl.raw_ctrl_data,
                    common_obj_offsets::V_OFFSET,
                    &new_v.to_le_bytes(),
                );
            }
        }

        self.document.sections[section_idx].raw_stream = None;
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        Ok(format!(
            "{{\"ok\":true,\"ppi\":{},\"ci\":{}}}",
            result_ppi, control_idx
        ))
    }

    /// 표 속성을 조회한다 (네이티브).
    pub fn get_table_properties_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<String, HwpError> {
        let para = self
            .document
            .sections
            .get(section_idx)
            .ok_or_else(|| HwpError::RenderError(format!("구역 인덱스 {} 범위 초과", section_idx)))?
            .paragraphs
            .get(parent_para_idx)
            .ok_or_else(|| {
                HwpError::RenderError(format!("문단 인덱스 {} 범위 초과", parent_para_idx))
            })?;

        let table = match para.controls.get(control_idx) {
            Some(Control::Table(t)) => t,
            _ => {
                return Err(HwpError::RenderError(
                    "지정된 컨트롤이 표가 아닙니다".to_string(),
                ))
            }
        };
        self.table_properties_json(table)
    }

    /// `get_table_properties_native`의 응답 JSON 생성.
    pub(super) fn table_properties_json(
        &self,
        table: &crate::model::table::Table,
    ) -> Result<String, HwpError> {
        let pb = match table.page_break {
            crate::model::table::TablePageBreak::None => 0,
            crate::model::table::TablePageBreak::CellBreak => 1,
            crate::model::table::TablePageBreak::RowBreak => 2,
        };

        let bf_json = self.build_border_fill_json_by_id(table.border_fill_id);

        // #6950: 속성 조회는 조판·편집과 같은 공통 IR을 읽는다.
        // raw_ctrl_data는 저장용 원본이며 HWPX와 일부 HWP 표에서는 비어 있다.
        let common = &table.common;
        let table_width = common.width;
        let table_height = common.height;
        // 바깥 여백은 조판과 HWPX 저장이 읽는 표 필드에서 조회한다. 새로 만든 표는
        // `common.margin` 이 0이라, 그 값을 돌려주면 다시 쓸 때 여백이 사라진다.
        let outer_left = table.outer_margin_left;
        let outer_right = table.outer_margin_right;
        let outer_top = table.outer_margin_top;
        let outer_bottom = table.outer_margin_bottom;

        // 캡션 정보
        let caption_json = if let Some(ref cap) = table.caption {
            let dir = match cap.direction {
                crate::model::shape::CaptionDirection::Left => 0,
                crate::model::shape::CaptionDirection::Right => 1,
                crate::model::shape::CaptionDirection::Top => 2,
                crate::model::shape::CaptionDirection::Bottom => 3,
            };
            let va = match cap.vert_align {
                crate::model::shape::CaptionVertAlign::Top => 0,
                crate::model::shape::CaptionVertAlign::Center => 1,
                crate::model::shape::CaptionVertAlign::Bottom => 2,
            };
            format!(",\"captionDirection\":{},\"captionVertAlign\":{},\"captionWidth\":{},\"captionSpacing\":{},\"hasCaption\":true",
                dir, va, cap.width, cap.spacing)
        } else {
            ",\"hasCaption\":false".to_string()
        };

        // HWPX: common 필드에서 직접 읽기. HWP: attr 비트 연산 (common에도 동일하게 파싱됨)
        let treat_as_char = table.common.treat_as_char;
        let text_wrap = match table.common.text_wrap {
            crate::model::shape::TextWrap::Square => "Square",
            crate::model::shape::TextWrap::Tight => "Square",
            crate::model::shape::TextWrap::Through => "Square",
            crate::model::shape::TextWrap::TopAndBottom => "TopAndBottom",
            crate::model::shape::TextWrap::BehindText => "BehindText",
            crate::model::shape::TextWrap::InFrontOfText => "InFrontOfText",
        };
        let vert_rel_to = match table.common.vert_rel_to {
            crate::model::shape::VertRelTo::Paper => "Paper",
            crate::model::shape::VertRelTo::Page => "Page",
            crate::model::shape::VertRelTo::Para => "Para",
        };
        let vert_align = match table.common.vert_align {
            crate::model::shape::VertAlign::Top => "Top",
            crate::model::shape::VertAlign::Center => "Center",
            crate::model::shape::VertAlign::Bottom => "Bottom",
            crate::model::shape::VertAlign::Inside => "Inside",
            crate::model::shape::VertAlign::Outside => "Outside",
        };
        let horz_rel_to = match table.common.horz_rel_to {
            crate::model::shape::HorzRelTo::Paper => "Paper",
            crate::model::shape::HorzRelTo::Page => "Page",
            crate::model::shape::HorzRelTo::Column => "Column",
            crate::model::shape::HorzRelTo::Para => "Para",
        };
        let horz_align = match table.common.horz_align {
            crate::model::shape::HorzAlign::Left => "Left",
            crate::model::shape::HorzAlign::Center => "Center",
            crate::model::shape::HorzAlign::Right => "Right",
            crate::model::shape::HorzAlign::Inside => "Inside",
            crate::model::shape::HorzAlign::Outside => "Outside",
        };
        // HwpUnit은 u32 저장형이지만 위치 오프셋의 JSON 계약은 부호 있는 값이다.
        let vert_offset = common.vertical_offset as i32;
        let horz_offset = common.horizontal_offset as i32;
        let restrict_in_page = (table.attr >> 13) & 0x01 != 0;
        let allow_overlap = (table.attr >> 14) & 0x01 != 0;
        let keep_with_anchor = common.prevent_page_break != 0;

        Ok(format!(
            "{{\"cellSpacing\":{},\"paddingLeft\":{},\"paddingRight\":{},\"paddingTop\":{},\"paddingBottom\":{},\"pageBreak\":{},\"repeatHeader\":{},{},\"tableWidth\":{},\"tableHeight\":{},\"sizeProtect\":{},\"outerLeft\":{},\"outerRight\":{},\"outerTop\":{},\"outerBottom\":{}{},\"treatAsChar\":{},\"textWrap\":\"{}\",\"vertRelTo\":\"{}\",\"vertAlign\":\"{}\",\"horzRelTo\":\"{}\",\"horzAlign\":\"{}\",\"vertOffset\":{},\"horzOffset\":{},\"restrictInPage\":{},\"allowOverlap\":{},\"keepWithAnchor\":{}}}",
            table.cell_spacing,
            table.padding.left, table.padding.right, table.padding.top, table.padding.bottom,
            pb, table.repeat_header,
            bf_json,
            table_width, table_height, common.size_protect,
            outer_left, outer_right, outer_top, outer_bottom,
            caption_json,
            treat_as_char,
            text_wrap, vert_rel_to, vert_align, horz_rel_to, horz_align,
            vert_offset, horz_offset,
            restrict_in_page, allow_overlap, keep_with_anchor,
        ))
    }

    /// 표 속성을 수정한다 (네이티브).
    pub fn set_table_properties_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        json: &str,
    ) -> Result<String, HwpError> {
        let inline_box_before = self.inline_table_box(section_idx, parent_para_idx, control_idx);
        let stored_end_before = self
            .document
            .sections
            .get(section_idx)
            .and_then(|section| section.paragraphs.get(parent_para_idx))
            .and_then(crate::renderer::composer::paragraph_flow_end);
        let response =
            self.set_table_properties_edit(section_idx, parent_para_idx, control_idx, json)?;
        self.document.sections[section_idx].raw_stream = None;
        // 줄에서 차지하는 자리가 달라졌으면 그림·도형의 속성 변경처럼 줄을 다시 나눈다. 옛 줄을
        // 두면 떠 있는 표로 바꾼 뒤에도 표가 있던 자리만큼 줄이 비고, 그대로 저장된다(#10969).
        if self.inline_table_box(section_idx, parent_para_idx, control_idx) != inline_box_before {
            self.reflow_body_inline_object_change(section_idx, parent_para_idx, stored_end_before);
        }
        // 캡션의 자동 번호 변경은 다른 문단에도 영향을 줄 수 있다.
        if [
            "\"hasCaption\"",
            "\"captionDirection\"",
            "\"captionSpacing\"",
            "\"captionWidth\"",
            "\"captionVertAlign\"",
        ]
        .iter()
        .any(|&key| json.contains(key))
        {
            self.recompose_section(section_idx);
        } else {
            self.recompose_edited_hosts(section_idx, [parent_para_idx]);
        }
        self.paginate_if_needed();
        Ok(response)
    }

    /// 글자처럼 취급한 본문 표가 줄에서 차지하는 폭과 높이. 떠 있는 표는 줄에 자리가 없다.
    fn inline_table_box(
        &self,
        section_idx: usize,
        para_idx: usize,
        control_idx: usize,
    ) -> Option<(i32, i32)> {
        let control = self
            .document
            .sections
            .get(section_idx)?
            .paragraphs
            .get(para_idx)?
            .controls
            .get(control_idx)?;
        if !matches!(control, Control::Table(table) if table.common.treat_as_char) {
            return None;
        }
        crate::renderer::composer::inline_control_occupied_size_hwp(control, &self.styles, self.dpi)
    }

    /// `set_table_properties_native`의 모델 편집 부분. 호출자가 구역 재조판·쪽 나누기를 맡는다.
    pub(super) fn set_table_properties_edit(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        json: &str,
    ) -> Result<String, HwpError> {
        use super::super::helpers::{json_bool, json_i16, json_i32, json_str, json_u32, json_u8};

        let caption_style = self
            .document
            .doc_info
            .styles
            .iter()
            .position(|s| s.english_name == "Caption" || s.local_name == "캡션")
            .and_then(|idx| self.document.doc_info.styles.get(idx).map(|s| (idx, s)));
        let (caption_style_id, caption_para_shape_id, caption_char_shape_id) = caption_style
            .map(|(idx, s)| (idx as u8, s.para_shape_id, s.char_shape_id as u32))
            .unwrap_or((0, 0, 0));

        let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;

        if let Some(v) = json_i16(json, "cellSpacing") {
            table.cell_spacing = v;
        }
        let previous_padding = table.padding;
        if let Some(v) = json_i16(json, "paddingLeft") {
            table.padding.left = v;
        }
        if let Some(v) = json_i16(json, "paddingRight") {
            table.padding.right = v;
        }
        if let Some(v) = json_i16(json, "paddingTop") {
            table.padding.top = v;
        }
        if let Some(v) = json_i16(json, "paddingBottom") {
            table.padding.bottom = v;
        }
        if let Some(v) = json_u8(json, "pageBreak") {
            table.page_break = match v {
                1 => crate::model::table::TablePageBreak::CellBreak,
                2 => crate::model::table::TablePageBreak::RowBreak,
                _ => crate::model::table::TablePageBreak::None,
            };
        }
        if let Some(v) = json_bool(json, "repeatHeader") {
            table.repeat_header = v;
        }
        // [#7606] 넘긴 키가 바꾼 attr 비트. raw_ctrl_data FLAGS 에는 이 비트만 옮긴다.
        let mut touched_attr: u32 = 0;
        if let Some(v) = json_bool(json, "treatAsChar") {
            if v {
                table.attr |= 0x01;
            } else {
                table.attr &= !0x01;
            }
            table.common.treat_as_char = v;
            touched_attr |= 0x01;
        }

        // 위치 속성: attr 비트 필드
        if let Some(v) = json_str(json, "textWrap") {
            let bits: u32 = match v.as_str() {
                "Square" => 0,
                "TopAndBottom" => 1,
                "BehindText" => 2,
                "InFrontOfText" => 3,
                _ => 0,
            };
            table.attr = (table.attr & !(0x07 << 21)) | (bits << 21);
            touched_attr |= 0x07 << 21;
            table.common.text_wrap = match bits {
                1 => crate::model::shape::TextWrap::TopAndBottom,
                2 => crate::model::shape::TextWrap::BehindText,
                3 => crate::model::shape::TextWrap::InFrontOfText,
                _ => crate::model::shape::TextWrap::Square,
            };
        }
        if let Some(v) = json_str(json, "vertRelTo") {
            let bits: u32 = match v.as_str() {
                "Paper" => 0,
                "Page" => 1,
                "Para" => 2,
                _ => 0,
            };
            table.attr = (table.attr & !(0x03 << 3)) | (bits << 3);
            touched_attr |= 0x03 << 3;
            table.common.vert_rel_to = match bits {
                1 => crate::model::shape::VertRelTo::Page,
                2 => crate::model::shape::VertRelTo::Para,
                _ => crate::model::shape::VertRelTo::Paper,
            };
        }
        if let Some(v) = json_str(json, "vertAlign") {
            let bits: u32 = match v.as_str() {
                "Top" => 0,
                "Center" => 1,
                "Bottom" => 2,
                "Inside" => 3,
                "Outside" => 4,
                _ => 0,
            };
            table.attr = (table.attr & !(0x07 << 5)) | (bits << 5);
            touched_attr |= 0x07 << 5;
            table.common.vert_align = match bits {
                1 => crate::model::shape::VertAlign::Center,
                2 => crate::model::shape::VertAlign::Bottom,
                3 => crate::model::shape::VertAlign::Inside,
                4 => crate::model::shape::VertAlign::Outside,
                _ => crate::model::shape::VertAlign::Top,
            };
        }
        if let Some(v) = json_str(json, "horzRelTo") {
            let bits: u32 = match v.as_str() {
                "Paper" => 0,
                "Page" => 1,
                "Column" => 2,
                "Para" => 3,
                _ => 0,
            };
            table.attr = (table.attr & !(0x03 << 8)) | (bits << 8);
            touched_attr |= 0x03 << 8;
            table.common.horz_rel_to = match bits {
                1 => crate::model::shape::HorzRelTo::Page,
                2 => crate::model::shape::HorzRelTo::Column,
                3 => crate::model::shape::HorzRelTo::Para,
                _ => crate::model::shape::HorzRelTo::Paper,
            };
        }
        if let Some(v) = json_str(json, "horzAlign") {
            let bits: u32 = match v.as_str() {
                "Left" => 0,
                "Center" => 1,
                "Right" => 2,
                "Inside" => 3,
                "Outside" => 4,
                _ => 0,
            };
            table.attr = (table.attr & !(0x07 << 10)) | (bits << 10);
            touched_attr |= 0x07 << 10;
            table.common.horz_align = match bits {
                1 => crate::model::shape::HorzAlign::Center,
                2 => crate::model::shape::HorzAlign::Right,
                3 => crate::model::shape::HorzAlign::Inside,
                4 => crate::model::shape::HorzAlign::Outside,
                _ => crate::model::shape::HorzAlign::Left,
            };
        }
        table.common.attr = table.attr;
        // 위치 오프셋: CommonObjAttr [0..4]=flags, [4..8]=v_offset, [8..12]=h_offset
        // [#6388] raw 를 0 확장하지 않는다 — `common` 이 합성 원천이고 raw 는 길이가
        // 허락할 때만 덧쓴다.
        if let Some(v) = json_i32(json, "vertOffset") {
            table.common.vertical_offset = v as u32;
            patch_raw_ctrl_field(
                &mut table.raw_ctrl_data,
                common_obj_offsets::V_OFFSET,
                &v.to_le_bytes(),
            );
        }
        if let Some(v) = json_i32(json, "horzOffset") {
            table.common.horizontal_offset = v as u32;
            patch_raw_ctrl_field(
                &mut table.raw_ctrl_data,
                common_obj_offsets::H_OFFSET,
                &v.to_le_bytes(),
            );
        }
        // restrictInPage → attr bit 13
        if let Some(v) = json_bool(json, "restrictInPage") {
            if v {
                table.attr |= 1 << 13;
                table.common.flow_with_text = true;
            } else {
                table.attr &= !(1 << 13);
                table.common.flow_with_text = false;
            }
            table.common.attr = table.attr;
            touched_attr |= 1 << 13;
        }
        // allowOverlap → attr bit 14
        if let Some(v) = json_bool(json, "allowOverlap") {
            if v {
                table.attr |= 1 << 14;
                table.common.allow_overlap = true;
            } else {
                table.attr &= !(1 << 14);
                table.common.allow_overlap = false;
            }
            table.common.attr = table.attr;
            touched_attr |= 1 << 14;
        }
        // attr 비트 변경을 raw_ctrl_data FLAGS(0..4)에도 반영. HWP5 직렬화기
        // (serialize_table)는 raw_ctrl_data 가 있으면 그대로 기록하므로, 여기
        // 반영하지 않으면 글자처럼 취급/배치/기준/정렬/쪽영역제한/겹침 변경이
        // 저장 파일에서 통째로 유실되고 재로드 시 원복된다. V_OFFSET/H_OFFSET/
        // PREVENT_PAGE_BREAK/MARGIN_* 패치와 동일 규칙.
        // [#7606] 넘긴 키의 비트만 옮긴다. `table.attr` 를 통째로 쓰면 `table.attr` 가
        // raw FLAGS 와 다른 표(생성 경로)에서 손대지 않은 비트까지 덮인다 — 글자처럼
        // 취급으로 만든 표는 `table.attr` 가 0x04000006 이라 너비·높이 기준(bit 15–19)이
        // 용지(0)로 저장됐다. 파싱한 표는 `table.attr` 가 raw FLAGS 와 같아(`parse_table`)
        // 결과가 종전과 같다.
        // [#6388] raw 가 빌 수 있으므로(HWPX 파스본) 가드를 거친다. 종전에는 바로 위
        // 위치 오프셋 블록의 0 확장이 길이 4 를 보장해 무조건 색인해도 됐다.
        let raw_flags = table
            .raw_ctrl_data
            .get(common_obj_offsets::FLAGS)
            .and_then(|b| <[u8; 4]>::try_from(b).ok())
            .map(u32::from_le_bytes);
        if let Some(raw_flags) = raw_flags {
            let flags = (raw_flags & !touched_attr) | (table.attr & touched_attr);
            patch_raw_ctrl_field(
                &mut table.raw_ctrl_data,
                common_obj_offsets::FLAGS,
                &flags.to_le_bytes(),
            );
        }
        // keepWithAnchor → prevent_page_break
        // CommonObjAttr::PREVENT_PAGE_BREAK (parse_common_obj_attr 정합)
        if let Some(v) = json_bool(json, "keepWithAnchor") {
            let val: i32 = if v { 1 } else { 0 };
            table.common.prevent_page_break = val;
            if v {
                extend_raw_ctrl_for_prevent_page_break(&mut table.raw_ctrl_data);
            }
            patch_raw_ctrl_field(
                &mut table.raw_ctrl_data,
                common_obj_offsets::PREVENT_PAGE_BREAK,
                &val.to_le_bytes(),
            );
        }

        // 바깥 여백: 조판과 HWPX 저장은 `outer_margin_*`, HWP 저장 합성은 `common.margin` 을
        // 읽는다. 둘을 함께 바꾸고, raw 는 길이가 허락할 때만 덧쓴다(HWPX 파스본은 비어 있다).
        if let Some(v) = json_i16(json, "outerLeft") {
            table.outer_margin_left = v;
            table.common.margin.left = v;
            patch_raw_ctrl_field(
                &mut table.raw_ctrl_data,
                common_obj_offsets::MARGIN_LEFT,
                &v.to_le_bytes(),
            );
        }
        if let Some(v) = json_i16(json, "outerRight") {
            table.outer_margin_right = v;
            table.common.margin.right = v;
            patch_raw_ctrl_field(
                &mut table.raw_ctrl_data,
                common_obj_offsets::MARGIN_RIGHT,
                &v.to_le_bytes(),
            );
        }
        if let Some(v) = json_i16(json, "outerTop") {
            table.outer_margin_top = v;
            table.common.margin.top = v;
            patch_raw_ctrl_field(
                &mut table.raw_ctrl_data,
                common_obj_offsets::MARGIN_TOP,
                &v.to_le_bytes(),
            );
        }
        if let Some(v) = json_i16(json, "outerBottom") {
            table.outer_margin_bottom = v;
            table.common.margin.bottom = v;
            patch_raw_ctrl_field(
                &mut table.raw_ctrl_data,
                common_obj_offsets::MARGIN_BOTTOM,
                &v.to_le_bytes(),
            );
        }

        // 캡션 생성/수정
        let mut caption_created = false;
        let mut caption_changed = false;
        if let Some(has_cap) = json_bool(json, "hasCaption") {
            if has_cap && table.caption.is_none() {
                let mut cap = crate::model::shape::Caption::default();
                let an = crate::model::control::AutoNumber {
                    number_type: crate::model::control::AutoNumberType::Table,
                    ..Default::default()
                };
                // 한컴 표 캡션은 AutoNumber 앞에 "표" 접두어를 함께 표시한다.
                let mut cap_para =
                    crate::model::paragraph::Paragraph::new_auto_number_caption("표 ", an);
                cap_para.style_id = caption_style_id;
                cap_para.para_shape_id = caption_para_shape_id;
                cap_para.char_shapes = vec![crate::model::paragraph::CharShapeRef {
                    start_pos: 0,
                    char_shape_id: caption_char_shape_id,
                }];
                // max_width = 표 전체 폭 (열 폭 합산)
                let total_width: u32 = table
                    .cells
                    .iter()
                    .filter(|c| c.row == 0)
                    .map(|c| c.width as u32)
                    .sum();
                cap.max_width = total_width;
                // LineSeg의 segment_width를 표 폭으로 설정 (텍스트 레이아웃 폭)
                if let Some(ls) = cap_para.line_segs.first_mut() {
                    ls.segment_width = total_width as i32;
                }
                cap.paragraphs.push(cap_para);
                cap.width = 8504; // 기본 캡션 크기 약 30mm
                cap.direction = crate::model::shape::CaptionDirection::Bottom;
                cap.spacing = 850; // 약 3mm
                table.caption = Some(cap);
                caption_created = true;
                // attr bit 29: 캡션 존재 플래그 (한컴 호환성)
                // [#7288] 이것은 **개체 공통 속성**이다. `raw_table_record_attr`(HWPTAG_TABLE
                // 레코드 첫 UINT32)은 bit 0~1 «쪽 경계에서» · bit 2 제목 줄 반복으로 비트
                // 배치가 전혀 달라, 여기에 대입하면 그 두 속성이 통째로 뭉개진다.
                table.attr |= 1 << 29;
                table.common.attr = table.attr;
            } else if !has_cap && table.caption.is_some() {
                table.caption = None;
                table.attr &= !(1 << 29);
                table.common.attr = table.attr;
                caption_changed = true;
            }
        }
        // 캡션 속성 수정
        if let Some(ref mut cap) = table.caption {
            if let Some(v) = json_u8(json, "captionDirection") {
                cap.direction = match v {
                    0 => crate::model::shape::CaptionDirection::Left,
                    1 => crate::model::shape::CaptionDirection::Right,
                    2 => crate::model::shape::CaptionDirection::Top,
                    _ => crate::model::shape::CaptionDirection::Bottom,
                };
                caption_changed = true;
            }
            if let Some(v) = json_i16(json, "captionSpacing") {
                cap.spacing = v;
                caption_changed = true;
            }
            if let Some(v) = json_u32(json, "captionWidth") {
                cap.width = v;
                caption_changed = true;
            }
            if let Some(v) = json_u8(json, "captionVertAlign") {
                cap.vert_align = match v {
                    1 => crate::model::shape::CaptionVertAlign::Center,
                    2 => crate::model::shape::CaptionVertAlign::Bottom,
                    _ => crate::model::shape::CaptionVertAlign::Top,
                };
                caption_changed = true;
            }
        }
        // 셀 자체 여백은 축마다 표 기본값을 따를 수 있다. 실제 좌우 여백이나
        // 상하 여백의 합이 달라진 셀만 골라서 다시 짜기 전의 문단 위치를 보존한다.
        let mut repadded_cells = Vec::new();
        if previous_padding != table.padding {
            for (index, cell) in table.cells.iter().enumerate() {
                let insets = |padding: &crate::model::Padding| {
                    let p = cell.effective_padding(padding);
                    (p.left, p.right, i32::from(p.top) + i32::from(p.bottom))
                };
                if insets(&previous_padding) != insets(&table.padding) {
                    let flow = super::text_editing::stored_cell_flow(&cell.paragraphs);
                    repadded_cells.push((index, flow));
                }
            }
        }
        // 칸 여백을 직접 바꿀 때처럼 글 상자가 달라진 칸만 다시 짠다. 저장 줄을 그대로 두면
        // 늘어난 행이 이 편집의 결과로 기록되지 않아 표 높이가 옛값으로 저장된다.
        if !repadded_cells.is_empty() {
            let cells: Vec<_> = repadded_cells
                .iter()
                .map(|(cell_idx, flow)| (*cell_idx, flow.len()))
                .collect();
            self.reflow_table_cell_paragraphs(section_idx, parent_para_idx, control_idx, &cells);
            let styles = self.resolve_render_styles();
            let dpi = self.dpi;
            let is_hwp3_variant = self.document.layout_profile().hwp3_layout();
            let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
            for (cell_idx, flow) in &repadded_cells {
                super::text_editing::relink_reflowed_cell(
                    &mut table.cells[*cell_idx].paragraphs,
                    flow,
                    &styles,
                    dpi,
                    is_hwp3_variant,
                );
            }
        }
        // BorderFill 변경 — 표 테두리/배경/대각선 변경 시 모든 셀에도 동일 적용
        // (HWP 렌더링은 cell.border_fill_id를 사용, table.border_fill_id는 페이지 분할용)
        let has_border_fill_change = json.contains("\"borderLeft\"")
            || json.contains("\"fillType\"")
            || json.contains("\"diagonalLine\"")
            || json.contains("\"diagonalSlash\"")
            || json.contains("\"diagonalBackSlash\"")
            || json.contains("\"diagonalWidth\"")
            || json.contains("\"diagonalColor\"")
            || json.contains("\"centerLine\"");
        if has_border_fill_change {
            let new_bf_id = self.create_border_fill_from_json(json);
            let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
            table.border_fill_id = new_bf_id;
            for cell in &mut table.cells {
                cell.border_fill_id = new_bf_id;
            }
        }

        // 캡션 생성/수정/삭제 후에는 문서 전체 AutoNumber를 다시 배정한다.
        // 번호 종류를 가진 표는 캡션을 지워도 개체 순번을 계속 소유한다.
        if caption_created || caption_changed {
            crate::parser::assign_auto_numbers(&mut self.document);
            if let Some(crate::model::control::Control::Table(ref mut tbl)) =
                self.document.sections[section_idx].paragraphs[parent_para_idx]
                    .controls
                    .get_mut(control_idx)
            {
                if let Some(ref mut cap) = tbl.caption {
                    let available_width_hu = if matches!(
                        cap.direction,
                        crate::model::shape::CaptionDirection::Left
                            | crate::model::shape::CaptionDirection::Right
                    ) {
                        cap.width
                    } else {
                        cap.max_width
                    };
                    let available_width_px =
                        crate::renderer::hwpunit_to_px(available_width_hu as i32, self.dpi);
                    // 표 캡션 상자 — 캡션은 자기 열이 없으므로 미스냅.
                    crate::renderer::composer::reflow_line_segs(
                        &mut cap.paragraphs[0],
                        crate::renderer::composer::ParagraphBox::content_width_px(
                            available_width_px,
                            self.dpi,
                        ),
                        &self.styles,
                        self.dpi,
                    );
                }
            }
        }

        if (caption_created || caption_changed)
            && self
                .get_table_mut(section_idx, parent_para_idx, control_idx)?
                .common
                .treat_as_char
        {
            // 캡션 문단만 다시 조판하면 host의 저장 줄은 옛 상자 높이를
            // 유지한다. 인라인 표의 점유 결과를 본문 줄과 후속 문단도 소비한다.
            let stored_end = crate::renderer::composer::paragraph_flow_end(
                &self.document.sections[section_idx].paragraphs[parent_para_idx],
            );
            self.reflow_paragraph(section_idx, parent_para_idx);
            let hwp3_layout = self.document.layout_profile().hwp3_layout();
            crate::renderer::composer::recalculate_section_vpos(
                &mut self.document.sections[section_idx].paragraphs,
                parent_para_idx,
                None,
                stored_end,
                &self.styles,
                self.dpi,
                hwp3_layout,
            );
        }

        if caption_created {
            let char_offset = {
                let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
                table.caption.as_ref().map_or(0, |c| {
                    c.paragraphs.first().map_or(0, |p| p.text.chars().count())
                })
            };
            Ok(format!(
                "{{\"ok\":true,\"captionCharOffset\":{}}}",
                char_offset
            ))
        } else {
            Ok("{\"ok\":true}".to_string())
        }
    }

    fn validate_table_bbox_ref(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<(), HwpError> {
        let has_table = self
            .document
            .sections
            .get(section_idx)
            .and_then(|s| s.paragraphs.get(parent_para_idx))
            .and_then(|p| p.controls.get(control_idx))
            .map(|c| matches!(c, Control::Table(_)))
            .unwrap_or(false);
        if !has_table {
            return Err(HwpError::RenderError(format!(
                "표 노드를 찾을 수 없습니다 (sec={}, ppi={}, ci={})",
                section_idx, parent_para_idx, control_idx
            )));
        }
        Ok(())
    }

    fn find_table_bbox_on_page(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        page_idx: usize,
    ) -> Result<Option<String>, HwpError> {
        Ok(self
            .find_top_level_table_bounds(
                section_idx,
                parent_para_idx,
                control_idx,
                page_idx as u32,
            )?
            .map(|bounds| {
                format!(
                    "{{\"pageIndex\":{},\"x\":{:.1},\"y\":{:.1},\"width\":{:.1},\"height\":{:.1}}}",
                    page_idx, bounds.x, bounds.y, bounds.width, bounds.height
                )
            }))
    }

    pub(crate) fn find_top_level_table_bounds(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        page: u32,
    ) -> Result<Option<crate::renderer::render_tree::BoundingBox>, HwpError> {
        use crate::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

        fn find_table_bbox(
            node: &RenderNode,
            sec: usize,
            ppi: usize,
            ci: usize,
        ) -> Option<BoundingBox> {
            if node.node_type.is_page_area() {
                return None;
            }
            if let RenderNodeType::Table(ref tn) = node.node_type {
                if tn.section_index == Some(sec)
                    && tn.para_index == Some(ppi)
                    && tn.control_index == Some(ci)
                    && tn.cell_context.is_none()
                {
                    return Some(node.bbox);
                }
            }
            node.children
                .iter()
                .find_map(|child| find_table_bbox(child, sec, ppi, ci))
        }

        self.with_page_tree_cached(page, |tree| {
            Ok(find_table_bbox(
                &tree.root,
                section_idx,
                parent_para_idx,
                control_idx,
            ))
        })
    }

    /// 표 전체의 첫 번째 fragment 바운딩박스를 반환한다 (네이티브).
    ///
    /// page 를 모르는 기존 호출자의 호환 계약이다. pointer 처럼 현재 page 를 아는 호출자는
    /// `get_table_bbox_at_page_native` 를 사용해야 한다.
    pub(crate) fn get_table_bbox_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<String, HwpError> {
        self.validate_table_bbox_ref(section_idx, parent_para_idx, control_idx)?;

        let total_pages = self.page_count() as usize;
        for page_num in 0..total_pages {
            if let Some(result) =
                self.find_table_bbox_on_page(section_idx, parent_para_idx, control_idx, page_num)?
            {
                return Ok(result);
            }
        }

        Err(HwpError::RenderError(format!(
            "표 노드를 찾을 수 없습니다 (sec={}, ppi={}, ci={})",
            section_idx, parent_para_idx, control_idx
        )))
    }

    /// 지정 page 에 배치된 표 fragment 의 바운딩박스를 반환한다 (네이티브).
    ///
    /// 다른 page 의 첫 fragment 로 fallback 하지 않는다. page-local pointer 좌표와 다른
    /// fragment bbox 를 비교하면 텍스트 클릭이 표 경계로 오인될 수 있기 때문이다 (#2400).
    pub(crate) fn get_table_bbox_at_page_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        page_idx: usize,
    ) -> Result<String, HwpError> {
        self.validate_table_bbox_ref(section_idx, parent_para_idx, control_idx)?;
        let total_pages = self.page_count() as usize;
        if page_idx >= total_pages {
            return Err(HwpError::RenderError(format!(
                "페이지 인덱스 {} 범위 초과 (pageCount={})",
                page_idx, total_pages
            )));
        }

        self.find_table_bbox_on_page(section_idx, parent_para_idx, control_idx, page_idx)?
            .ok_or_else(|| {
                HwpError::RenderError(format!(
                    "페이지 {}에서 표 노드를 찾을 수 없습니다 (sec={}, ppi={}, ci={})",
                    page_idx, section_idx, parent_para_idx, control_idx
                ))
            })
    }

    /// [Task #919] 글상자/도형 컨트롤의 페이지 좌표 바운딩박스를 반환한다 (네이티브).
    ///
    /// 렌더 트리의 도형 노드 중 (sec, ppi, ci)와 일치하는 것을 찾아
    /// bbox 를 반환. `getTableBBox` 동등 패턴. studio 의 `isShapeBorderClick` 에서 사용.
    pub(crate) fn get_shape_bbox_native(
        &self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<String, HwpError> {
        use crate::renderer::render_tree::{RenderNode, RenderNodeType};

        // 해당 문단에 Shape 컨트롤이 실제로 있는지 사전 확인
        let has_shape = self
            .document
            .sections
            .get(section_idx)
            .and_then(|s| s.paragraphs.get(parent_para_idx))
            .and_then(|p| p.controls.get(control_idx))
            .map(|c| matches!(c, Control::Shape(_)))
            .unwrap_or(false);
        if !has_shape {
            return Err(HwpError::RenderError(format!(
                "글상자/도형 노드를 찾을 수 없습니다 (sec={}, ppi={}, ci={})",
                section_idx, parent_para_idx, control_idx
            )));
        }

        fn find_shape_bbox(
            node: &RenderNode,
            sec: usize,
            ppi: usize,
            ci: usize,
            page_idx: usize,
        ) -> Option<String> {
            let meta: Option<(Option<usize>, Option<usize>, Option<usize>)> = match &node.node_type
            {
                RenderNodeType::Rectangle(r) => {
                    Some((r.section_index, r.para_index, r.control_index))
                }
                RenderNodeType::Ellipse(e) => {
                    Some((e.section_index, e.para_index, e.control_index))
                }
                RenderNodeType::Path(p) => Some((p.section_index, p.para_index, p.control_index)),
                RenderNodeType::Line(l) => Some((l.section_index, l.para_index, l.control_index)),
                RenderNodeType::Group(g) => Some((g.section_index, g.para_index, g.control_index)),
                _ => None,
            };
            if let Some((Some(si), Some(pi), Some(cidx))) = meta {
                if si == sec && pi == ppi && cidx == ci {
                    return Some(format!(
                        "{{\"pageIndex\":{},\"x\":{:.1},\"y\":{:.1},\"width\":{:.1},\"height\":{:.1}}}",
                        page_idx,
                        node.bbox.x, node.bbox.y, node.bbox.width, node.bbox.height
                    ));
                }
            }
            for child in &node.children {
                if let Some(result) = find_shape_bbox(child, sec, ppi, ci, page_idx) {
                    return Some(result);
                }
            }
            None
        }

        let total_pages = self.page_count() as usize;
        for page_num in 0..total_pages {
            if let Some(result) = self.with_page_tree_cached(page_num as u32, |tree| {
                Ok(find_shape_bbox(
                    &tree.root,
                    section_idx,
                    parent_para_idx,
                    control_idx,
                    page_num,
                ))
            })? {
                return Ok(result);
            }
        }

        Err(HwpError::RenderError(format!(
            "글상자/도형 노드를 찾을 수 없습니다 (sec={}, ppi={}, ci={})",
            section_idx, parent_para_idx, control_idx
        )))
    }

    /// 표 컨트롤을 문단에서 삭제한다 (네이티브).
    ///
    /// 확장 컨트롤은 para.text에 포함되지 않고 char_offsets 간의 갭(8 code unit)에 배치된다.
    /// 컨트롤 제거 시 해당 갭을 닫기 위해 후속 char_offsets를 8씩 감소시킨다.
    pub fn delete_table_control_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<String, HwpError> {
        self.delete_control_native_impl(section_idx, parent_para_idx, control_idx, true)
    }

    /// 문단이 담은 컨트롤 하나를 지운다 — 갈래를 가리지 않는다(웹한글컨트롤 `DeleteCtrl`).
    ///
    /// 표 전용 경로와 같은 몸을 쓴다. 확장 컨트롤이 차지하던 여덟 칸을 닫는 일(뒤따르는
    /// `char_offsets` 를 8씩 당기고 `char_count` 를 줄이는 것)이 갈래와 무관하기 때문이다.
    pub fn delete_control_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
    ) -> Result<String, HwpError> {
        self.delete_control_native_impl(section_idx, parent_para_idx, control_idx, false)
    }

    fn delete_control_native_impl(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        require_table: bool,
    ) -> Result<String, HwpError> {
        if section_idx >= self.document.sections.len() {
            return Err(HwpError::RenderError(format!(
                "구역 인덱스 {} 범위 초과",
                section_idx
            )));
        }
        let removed_table_key = {
            let section = &mut self.document.sections[section_idx];
            if parent_para_idx >= section.paragraphs.len() {
                return Err(HwpError::RenderError(format!(
                    "부모 문단 인덱스 {} 범위 초과",
                    parent_para_idx
                )));
            }
            let para = &mut section.paragraphs[parent_para_idx];
            if control_idx >= para.controls.len() {
                return Err(HwpError::RenderError(format!(
                    "컨트롤 인덱스 {} 범위 초과",
                    control_idx
                )));
            }
            // 표 컨트롤인지 확인
            if require_table
                && !matches!(
                    &para.controls[control_idx],
                    crate::model::control::Control::Table(_)
                )
            {
                return Err(HwpError::RenderError(
                    "지정된 컨트롤이 표가 아닙니다".to_string(),
                ));
            }

            let removed = para.remove_control(control_idx);

            section.raw_stream = None;
            match removed {
                Control::Table(table) => Some(super::super::TableTextReflowKey::from_table(&table)),
                _ => None,
            }
        };
        if let Some(key) = removed_table_key {
            self.render_normalization.text_reflowed_tables.remove(&key);
        }

        // [Task #2299] 리셋 판별용 — reflow 이전 저장 흐름 end 캡처.
        let stored_end_for_reset = crate::renderer::composer::paragraph_flow_end(
            &self.document.sections[section_idx].paragraphs[parent_para_idx],
        );
        self.reflow_paragraph(section_idx, parent_para_idx);
        let doc_hwp3_layout = self.document.layout_profile().hwp3_layout();
        crate::renderer::composer::recalculate_section_vpos(
            &mut self.document.sections[section_idx].paragraphs,
            parent_para_idx,
            None,
            stored_end_for_reset,
            &self.styles,
            self.dpi,
            doc_hwp3_layout,
        );
        self.recompose_section(section_idx);
        self.paginate_if_needed();

        self.event_log.push(DocumentEvent::TableColumnDeleted {
            section: section_idx,
            para: parent_para_idx,
            ctrl: control_idx,
        });
        Ok("{\"ok\":true}".to_string())
    }

    /// 표 셀에서 계산식을 실행하고 결과를 반환한다.
    ///
    /// # Arguments
    /// * `section_idx` - 구역 인덱스
    /// * `parent_para_idx` - 표가 포함된 문단 인덱스
    /// * `control_idx` - 표 컨트롤 인덱스
    /// * `target_row` - 계산식이 입력될 셀 행 (0-based)
    /// * `target_col` - 계산식이 입력될 셀 열 (0-based)
    /// * `formula` - 계산식 문자열 (예: "=SUM(A1:A5)")
    /// * `write_result` - true이면 결과를 셀에 기록
    pub fn evaluate_table_formula(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        target_row: usize,
        target_col: usize,
        formula: &str,
        write_result: bool,
    ) -> Result<String, HwpError> {
        let table = match self
            .document
            .sections
            .get(section_idx)
            .ok_or_else(|| HwpError::RenderError("구역 초과".into()))?
            .paragraphs
            .get(parent_para_idx)
            .ok_or_else(|| HwpError::RenderError("문단 초과".into()))?
            .controls
            .get(control_idx)
        {
            Some(Control::Table(t)) => t,
            _ => return Err(HwpError::RenderError("표 컨트롤이 아님".into())),
        };
        let (result, target_cell) =
            evaluate_formula_in_table(table, target_row, target_col, formula)?;

        // 결과를 셀에 기록
        if write_result {
            let (cell_idx, old_len) = target_cell?;
            // 직접 text 필드만 덮으면 표의 측정 캐시와 문단 layout 입력이 남아 두 자릿수
            // 결과의 마지막 글자가 보이지 않을 수 있으므로, 일반 셀 텍스트 교체 경로로
            // 모든 불변식을 함께 갱신한다.
            self.replace_text_in_cell_native_impl(
                section_idx,
                parent_para_idx,
                control_idx,
                cell_idx,
                0,
                0,
                old_len,
                &formula_result_text(result),
                true,
            )?;
        }

        Ok(formula_result_json(result, formula))
    }

    /// `evaluate_table_formula` 의 경로판 — 표 안의 표에서 쓴다.
    ///
    /// `path` 의 마지막 항목이 계산할 표를 가리킨다. 그 항목의 셀·문단 번호는 쓰지 않고
    /// `target_row`·`target_col` 로 결과 셀을 정한다.
    pub fn evaluate_table_formula_by_path_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        path: &[(usize, usize, usize)],
        target_row: usize,
        target_col: usize,
        formula: &str,
        write_result: bool,
    ) -> Result<String, HwpError> {
        let table = self.resolve_table_by_path(section_idx, parent_para_idx, path)?;
        let (result, target_cell) =
            evaluate_formula_in_table(table, target_row, target_col, formula)?;
        if write_result {
            let (cell_idx, old_len) = target_cell?;
            let mut target = path.to_vec();
            if let Some(last) = target.last_mut() {
                (last.1, last.2) = (cell_idx, 0);
            }
            self.replace_text_in_cell_by_path(
                section_idx,
                parent_para_idx,
                &target,
                0,
                old_len,
                &formula_result_text(result),
                false, // old_len은 개체를 제외한 글자 수다.
            )?;
        }
        Ok(formula_result_json(result, formula))
    }

    /// 표의 칸 크기를 한 걸음 바꾼다 — 웹한글컨트롤 `Run("TableResize*")` 계열 열둘.
    ///
    /// 한글 저장본의 앞뒤 두 벌을 견줘 실측했다(`probes/pT-*.json`, 계획서 §4.21). 어느 API 도
    /// 결과를 안 비추지만 파일에는 그대로 적힌다.
    ///
    /// | 갈래 | 잰 규칙 |
    /// |---|---|
    /// | 평범 (`TableResizeRight` 따위) | 캐럿 칸의 **열/행 전체**가 ±283. 표의 선언 크기는 그대로다 |
    /// | `Line` | **경계를 옮긴다** — 캐럿 칸의 오른쪽·아래 이웃과 짝으로 ∓283 |
    /// | `Ex` | 평범한 것과 자취가 **완전히 같다**(네 방향 중 셋은 집합이 일치) |
    ///
    /// 걸음은 **283 HWPUNIT** 으로 개체 크기 조절과 같다(개체 이동의 56 과 다르다).
    ///
    /// **`raw_list_extra` 를 함께 고쳐야 한다.** 그 앞머리 u32 가 텍스트 영역 폭인데
    /// (7384 → `[216,28]`) LIST_HEADER 뒤의 보존 바이트라 `cell.width` 만 고치면 저장에서
    /// 묻힌다. `attr`·`raw_rendering`·배치 비트에 이은 네 번째 같은 덫이다. 세로 조절에서는
    /// 안 건드린다 — 폭 필드이기 때문이다(실측: 높이가 바뀌어도 0건).
    ///
    /// 안 다루는 것: 병합된 칸(`col_span`/`row_span` > 1)이 걸린 표는 잰 적이 없다. 마지막
    /// 열·행에서 `Line` 을 걸면 옮길 경계가 없어 아무 일도 하지 않는다(이것도 안 쟀다).
    pub fn resize_table_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        row: u16,
        col: u16,
        vertical: bool,
        forward: bool,
        line_mode: bool,
    ) -> Result<String, HwpError> {
        /// 한 걸음. 개체 크기 조절과 같은 값이다(실측).
        const STEP: i64 = 283;
        /// LIST_HEADER 속성 상위 절반의 bit 8 — "이 칸의 크기를 방금 바꿨다"(실측 §4.21).
        const CELL_FLAG_JUST_RESIZED: u16 = 0x0100;

        let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
        if table.cells.iter().any(|c| c.col_span > 1 || c.row_span > 1) {
            return Ok(r#"{"ok":false,"reason":"병합된 칸이 있는 표는 아직 안 쟀다"}"#.to_string());
        }
        let primary = if vertical { row } else { col };
        let neighbour = primary + 1;
        let last = if vertical {
            table.row_count.saturating_sub(1)
        } else {
            table.col_count.saturating_sub(1)
        };
        if line_mode && primary >= last {
            // 옮길 경계가 없다. 한글이 무엇을 하는지 안 쟀으므로 아무 일도 하지 않는다.
            return Ok(r#"{"ok":true,"moved":false}"#.to_string());
        }
        let delta = if forward { STEP } else { -STEP };

        let mut moved = false;
        for cell in table.cells.iter_mut() {
            let at = if vertical { cell.row } else { cell.col };
            let step = if at == primary {
                delta
            } else if line_mode && at == neighbour {
                -delta
            } else {
                cell.set_list_header_flag_pub(CELL_FLAG_JUST_RESIZED, false);
                continue;
            };
            moved = true;
            cell.set_list_header_flag_pub(CELL_FLAG_JUST_RESIZED, true);
            if vertical {
                cell.height = (cell.height as i64 + step).max(0) as u32;
            } else {
                cell.width = (cell.width as i64 + step).max(0) as u32;
                // 보존 바이트(텍스트 영역 폭)도 **같은 델타**로 옮긴다 — 폭과 다른 셀이 있어
                // 절대값으로 덮으면 오프셋을 지운다(§4.21).
                cell.shift_text_area_width(step);
            }
        }
        self.document.sections[section_idx].raw_stream = None;
        if moved {
            self.mark_cell_control_dirty(section_idx, parent_para_idx, control_idx);
            self.mark_section_dirty(section_idx);
            self.paginate_if_needed();
        }
        Ok(format!(r#"{{"ok":true,"moved":{}}}"#, moved))
    }

    /// **한 칸만** 크기를 바꾼다 — 웹한글컨트롤 `Run("TableResizeCell*")` 넷.
    ///
    /// 한글 저장본 실측(`probes/pT-TableResizeCell*.json`, 계획서 §4.21): 캐럿 칸의
    /// **오른쪽/아래 경계**를 그 행·열에서만 ±283 옮긴다 — 캐럿 칸이 ±283, 같은 행의 오른쪽
    /// (세로면 같은 열의 아래) 이웃이 ∓283. 다른 행·열은 그대로라 **경계가 어긋나 격자가
    /// 갈라진다**: 147행 3열에서 (0,0) 폭을 늘리면 열이 넷이 되고 (0,0)은 `col_span` 2,
    /// 다른 행의 1열 칸들이 `col_span` 2 가 된다(전부 실측 그대로).
    ///
    /// 격자 재유도는 좌표로 한다 — 행마다 폭을 누적해 **경계 집합의 합집합**을 새 격자 열로
    /// 삼고, 각 칸의 `col`/`col_span` 을 제 구간이 덮는 경계 수로 다시 매긴다(세로는 대칭).
    ///
    /// 안 다루는 것(전부 잰 적이 없어서다): 병합 칸이 이미 있는 표는 거부하고, 마지막
    /// 열·행(옮길 경계가 없다)과 이웃이 한 걸음(283)보다 얇은 자리는 무동작이다.
    #[allow(clippy::too_many_arguments)]
    pub fn resize_table_cell_native(
        &mut self,
        section_idx: usize,
        parent_para_idx: usize,
        control_idx: usize,
        row: u16,
        col: u16,
        vertical: bool,
        forward: bool,
    ) -> Result<String, HwpError> {
        use std::collections::BTreeSet;

        const STEP: i64 = 283;
        const CELL_FLAG_JUST_RESIZED: u16 = 0x0100;

        let table = self.get_table_mut(section_idx, parent_para_idx, control_idx)?;
        if table.cells.iter().any(|c| c.col_span > 1 || c.row_span > 1) {
            return Ok(r#"{"ok":false,"reason":"병합된 칸이 있는 표는 아직 안 쟀다"}"#.to_string());
        }
        let (primary, last) = if vertical {
            (row, table.row_count.saturating_sub(1))
        } else {
            (col, table.col_count.saturating_sub(1))
        };
        if primary >= last {
            return Ok(r#"{"ok":true,"moved":false}"#.to_string());
        }
        let delta = if forward { STEP } else { -STEP };

        // 캐럿 칸과 그 이웃의 크기를 바꾼다. 이웃이 한 걸음보다 얇으면 무동작.
        let mut hit = 0usize;
        for pass in 0..2 {
            for cell in table.cells.iter_mut() {
                let (a, b) = if vertical {
                    (cell.row, cell.col)
                } else {
                    (cell.col, cell.row)
                };
                let cross = if vertical { col } else { row };
                if b != cross {
                    continue;
                }
                let step = if a == primary {
                    delta
                } else if a == primary + 1 {
                    -delta
                } else {
                    continue;
                };
                let size = if vertical { cell.height } else { cell.width };
                if pass == 0 {
                    if (size as i64 + step) <= 0 {
                        return Ok(r#"{"ok":true,"moved":false}"#.to_string());
                    }
                    continue;
                }
                hit += 1;
                cell.set_list_header_flag_pub(CELL_FLAG_JUST_RESIZED, true);
                if vertical {
                    cell.height = (cell.height as i64 + step) as u32;
                } else {
                    cell.width = (cell.width as i64 + step) as u32;
                    cell.shift_text_area_width(step);
                }
            }
        }
        if hit == 0 {
            return Ok(r#"{"ok":true,"moved":false}"#.to_string());
        }

        // 격자 재유도 — 경계 집합의 합집합으로 열(행)을 다시 매긴다.
        if vertical {
            let mut bounds: BTreeSet<u64> = BTreeSet::from([0]);
            let cols: BTreeSet<u16> = table.cells.iter().map(|c| c.col).collect();
            for &c in &cols {
                let mut acc = 0u64;
                let mut in_col: Vec<&crate::model::table::Cell> =
                    table.cells.iter().filter(|x| x.col == c).collect();
                in_col.sort_by_key(|x| x.row);
                for cell in in_col {
                    acc += u64::from(cell.height);
                    bounds.insert(acc);
                }
            }
            let xs: Vec<u64> = bounds.into_iter().collect();
            // 각 열을 위에서부터 다시 매긴다.
            let mut order: Vec<usize> = (0..table.cells.len()).collect();
            order.sort_by_key(|&i| (table.cells[i].col, table.cells[i].row));
            let mut acc_by_col: std::collections::BTreeMap<u16, u64> = Default::default();
            for i in order {
                let cell = &mut table.cells[i];
                let start = *acc_by_col.entry(cell.col).or_insert(0);
                let end = start + u64::from(cell.height);
                let s = xs.partition_point(|&x| x < start);
                let e = xs.partition_point(|&x| x < end);
                cell.row = s as u16;
                cell.row_span = (e - s).max(1) as u16;
                acc_by_col.insert(cell.col, end);
            }
            table.row_count = (xs.len() - 1) as u16;
        } else {
            let mut bounds: BTreeSet<u64> = BTreeSet::from([0]);
            let rows: BTreeSet<u16> = table.cells.iter().map(|c| c.row).collect();
            for &r in &rows {
                let mut acc = 0u64;
                let mut in_row: Vec<&crate::model::table::Cell> =
                    table.cells.iter().filter(|x| x.row == r).collect();
                in_row.sort_by_key(|x| x.col);
                for cell in in_row {
                    acc += u64::from(cell.width);
                    bounds.insert(acc);
                }
            }
            let xs: Vec<u64> = bounds.into_iter().collect();
            let mut order: Vec<usize> = (0..table.cells.len()).collect();
            order.sort_by_key(|&i| (table.cells[i].row, table.cells[i].col));
            let mut acc_by_row: std::collections::BTreeMap<u16, u64> = Default::default();
            for i in order {
                let cell = &mut table.cells[i];
                let start = *acc_by_row.entry(cell.row).or_insert(0);
                let end = start + u64::from(cell.width);
                let s = xs.partition_point(|&x| x < start);
                let e = xs.partition_point(|&x| x < end);
                cell.col = s as u16;
                cell.col_span = (e - s).max(1) as u16;
                acc_by_row.insert(cell.row, end);
            }
            table.col_count = (xs.len() - 1) as u16;
        }
        table.cells.sort_by_key(|c| (c.row, c.col));
        table.rebuild_grid();
        table.rebuild_row_sizes();
        self.document.sections[section_idx].raw_stream = None;
        self.mark_cell_control_dirty(section_idx, parent_para_idx, control_idx);
        self.mark_section_dirty(section_idx);
        self.paginate_if_needed();
        Ok(r#"{"ok":true,"moved":true}"#.to_string())
    }
}

/// 셀 텍스트에서 숫자를 추출한다 (콤마 제거, 공백 무시).
pub(super) fn parse_cell_number(text: &str) -> Option<f64> {
    let cleaned: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != ',')
        .collect();
    if cleaned.is_empty() {
        return None;
    }
    cleaned.parse::<f64>().ok()
}

/// 한 표 안에서 계산식을 계산한다. 결과값과, 결과를 쓸 셀의 (배열 번호, 첫 문단 글자 수)를 준다.
///
/// 셀 값은 첫 문단 텍스트를 숫자로 파싱한다. 병합 뒤에는 비주 셀이 제거되어 cells 배열 인덱스와
/// row * col_count + col이 일치하지 않으므로, 저장된 논리 좌표로 찾아야 한다. 병합 셀이 덮는
/// 비-anchor 좌표는 별도 셀이 아니어서 값 없음으로 처리한다.
fn evaluate_formula_in_table(
    table: &crate::model::table::Table,
    target_row: usize,
    target_col: usize,
    formula: &str,
) -> Result<(f64, Result<(usize, usize), HwpError>), HwpError> {
    let cell_at = |row: usize, col: usize| {
        table
            .cells
            .iter()
            .position(|cell| cell.row as usize == row && cell.col as usize == col)
    };
    let get_cell = |col: usize, row: usize| -> Option<f64> {
        cell_at(row, col)
            .and_then(|index| table.cells[index].paragraphs.first())
            .and_then(|para| parse_cell_number(&para.text))
    };
    let ctx = crate::document_core::table_calc::TableContext {
        row_count: table.row_count as usize,
        col_count: table.col_count as usize,
        current_row: target_row,
        current_col: target_col,
    };
    let result = crate::document_core::table_calc::evaluate_formula(formula, &ctx, &get_cell)
        .map_err(|e| HwpError::RenderError(format!("계산식 오류: {}", e)))?;
    let target = cell_at(target_row, target_col)
        .ok_or_else(|| {
            HwpError::RenderError(format!(
                "결과 셀을 찾을 수 없음: row={target_row}, col={target_col}"
            ))
        })
        .and_then(|index| {
            let para = table.cells[index]
                .paragraphs
                .first()
                .ok_or_else(|| HwpError::RenderError("결과 셀 문단을 찾을 수 없음".into()))?;
            Ok((index, para.text.chars().count()))
        });
    Ok((result, target))
}

/// 셀에 쓰는 계산 결과 — 정수이면 정수로, 아니면 소수점 표시한다.
fn formula_result_text(result: f64) -> String {
    if result == result.trunc() && result.abs() < 1e15 {
        format!("{}", result as i64)
    } else {
        format!("{}", result)
    }
}

fn formula_result_json(result: f64, formula: &str) -> String {
    format!(
        "{{\"ok\":true,\"result\":{},\"formula\":{}}}",
        result,
        json_escape(formula)
    )
}

fn json_escape(s: &str) -> String {
    let mut r = String::with_capacity(s.len() + 2);
    r.push('"');
    for c in s.chars() {
        match c {
            '"' => r.push_str("\\\""),
            '\\' => r.push_str("\\\\"),
            _ => r.push(c),
        }
    }
    r.push('"');
    r
}

#[cfg(test)]
mod tests {
    use crate::model::shape::common_obj_offsets;
    use crate::parser::control::parse_common_obj_attr;

    #[test]
    fn raw_ctrl_data_offsets_match_parser() {
        // CommonObjAttr layout: [0..4]=flags, [4..8]=v_offset, [8..12]=h_offset, [12..16]=width
        let mut data = vec![0u8; 36];
        let flags: u32 = (2 << 3) | (3 << 8) | (1 << 21); // vert=Para, horz=Para, wrap=TopAndBottom
        data[common_obj_offsets::FLAGS].copy_from_slice(&flags.to_le_bytes());
        data[common_obj_offsets::V_OFFSET].copy_from_slice(&42_u32.to_le_bytes());
        data[common_obj_offsets::H_OFFSET].copy_from_slice(&99_u32.to_le_bytes());
        data[common_obj_offsets::WIDTH].copy_from_slice(&5000_u32.to_le_bytes());
        data[common_obj_offsets::HEIGHT].copy_from_slice(&3000_u32.to_le_bytes());

        assert_eq!(
            common_obj_offsets::MIN_LEN,
            common_obj_offsets::INSTANCE_ID.end
        );
        assert_eq!(
            common_obj_offsets::MIN_LEN_WITH_PREVENT_PAGE_BREAK,
            common_obj_offsets::PREVENT_PAGE_BREAK.end
        );

        let common = parse_common_obj_attr(&data);
        assert_eq!(
            common.vertical_offset, 42,
            "v_offset must be at bytes [4..8]"
        );
        assert_eq!(
            common.horizontal_offset, 99,
            "h_offset must be at bytes [8..12]"
        );
        assert_eq!(common.width, 5000);
        assert_eq!(common.height, 3000);
    }

    #[test]
    fn update_ctrl_dimensions_writes_correct_slots() {
        use crate::model::table::{Cell, Table};

        let mut tbl = Table::default();
        tbl.col_count = 2;
        tbl.row_count = 1;
        tbl.cells = vec![
            Cell {
                row: 0,
                col: 0,
                col_span: 1,
                row_span: 1,
                width: 5000,
                height: 3000,
                ..Default::default()
            },
            Cell {
                row: 0,
                col: 1,
                col_span: 1,
                row_span: 1,
                width: 4000,
                height: 3000,
                ..Default::default()
            },
        ];
        tbl.raw_ctrl_data = vec![0u8; 36];

        tbl.update_ctrl_dimensions();

        let common = parse_common_obj_attr(&tbl.raw_ctrl_data);
        assert_eq!(common.width, 9000, "width at [12..16]");
        assert_eq!(common.height, 3000, "height at [16..20]");
        assert_eq!(common.horizontal_offset, 0, "h_offset at [8..12] untouched");
    }
}

#[cfg(test)]
mod table_frame_reflow_batch_tests {
    use crate::document_core::DocumentCore;
    use crate::model::control::Control;
    use crate::model::document::{Document, Section};
    use crate::model::paragraph::Paragraph;
    use crate::model::table::{Cell, Table};

    const ROWS: u16 = 2;
    const COLUMNS: u16 = 2;
    const PARAGRAPHS_PER_CELL: usize = 2;

    fn core_with_two_by_two_table() -> DocumentCore {
        let mut table = Table {
            row_count: ROWS,
            col_count: COLUMNS,
            row_sizes: vec![COLUMNS as i16; ROWS as usize],
            ..Default::default()
        };
        table.cells = (0..ROWS)
            .flat_map(|row| {
                (0..COLUMNS).map(move |col| Cell {
                    row,
                    col,
                    row_span: 1,
                    col_span: 1,
                    width: 5_000,
                    height: 1_000,
                    paragraphs: vec![Paragraph::new_empty(); PARAGRAPHS_PER_CELL],
                    ..Default::default()
                })
            })
            .collect();
        table.update_ctrl_dimensions();
        table.rebuild_grid();

        let mut host = Paragraph::new_empty();
        host.controls.push(Control::Table(Box::new(table)));

        let mut section = Section::default();
        section.paragraphs.push(host);

        let mut document = Document::default();
        document.sections.push(section);

        let mut core = DocumentCore::new_empty();
        core.set_document(document);
        core
    }

    #[test]
    fn edge_move_stops_at_the_first_shrinking_cell_to_reach_its_content_height() {
        use crate::model::table::CellSizeAxis;
        let mut doc = core_with_two_by_two_table().document().clone();
        let Control::Table(table) = &mut doc.sections[0].paragraphs[0].controls[0] else {
            unreachable!()
        };
        for cell in &mut table.cells {
            cell.height = 6_000;
        }
        // 위로 옮기면 위쪽 오른칸, 아래로 옮기면 아래쪽 왼칸이 먼저 한계에 닿는다.
        for (index, padding) in [(1, 1_300), (2, 700)] {
            table.cells[index].set_apply_inner_margin(true);
            table.cells[index].padding.top = padding;
        }
        table.update_ctrl_dimensions();

        let top_height = |first: u16, last, delta| {
            let mut core = DocumentCore::new_empty();
            core.set_document(doc.clone());
            core.move_table_cell_edge_native(
                0,
                0,
                0,
                usize::from(first),
                (first, last),
                CellSizeAxis::Height,
                delta,
            )
            .unwrap();
            let Control::Table(table) = &core.document().sections[0].paragraphs[0].controls[0]
            else {
                unreachable!()
            };
            table.cells[usize::from(first)].height
        };

        let up = top_height(0, 1, -10_000);
        assert!(top_height(0, 0, -10_000) < up && up < 6_000);
        assert_eq!(up, top_height(1, 1, -10_000));
        let down = top_height(0, 1, 10_000);
        assert!(6_000 < down && down < top_height(1, 1, 10_000));
        assert_eq!(down, top_height(0, 0, 10_000));
        assert_eq!(top_height(0, 1, 0), 6_000);
    }

    fn core_with_residual_owner_width_table() -> DocumentCore {
        let mut core = core_with_two_by_two_table();
        let Control::Table(table) = &mut core.document.sections[0].paragraphs[0].controls[0] else {
            unreachable!("fixture host must contain a table");
        };
        for cell in &mut table.cells {
            cell.width = 4_998;
            cell.paragraphs.truncate(1);
            cell.paragraphs[0].line_segs[0].segment_width = 5_002;
        }
        table.update_ctrl_dimensions();
        table.common.width = 10_000;
        table.rebuild_grid();
        core
    }

    fn split_and_join_remap_text_reflow_provenance_with_table_lifecycle() {
        let mut core = core_with_two_by_two_table();
        core.mark_table_text_reflowed_after_edit(0, 0, 0)
            .expect("front table provenance");

        core.split_table_native(0, 0, 0, 1).expect("split table");
        assert!(core.table_text_reflowed_path_exists(0, 0, 0));
        assert!(core.table_text_reflowed_path_exists(0, 2, 0));

        core.merge_table_with_next_native(0, 0, 0)
            .expect("join tables");
        assert!(core.table_text_reflowed_path_exists(0, 0, 0));
        assert_eq!(core.render_normalization.text_reflowed_tables.len(), 1);
    }

    fn deleting_one_table_cannot_transfer_reflow_provenance_to_its_neighbor() {
        let mut core = core_with_two_by_two_table();
        let second = core.document.sections[0].paragraphs[0].controls[0].clone();
        core.document.sections[0].paragraphs[0]
            .controls
            .push(second);
        core.mark_table_text_reflowed_after_edit(0, 0, 0)
            .expect("first table provenance");
        core.compute_render_normalized();
        let controls = &core.document.sections[0].paragraphs[0].controls;
        let (Control::Table(first), Control::Table(second)) = (&controls[0], &controls[1]) else {
            unreachable!()
        };
        assert!(core.render_normalization.overlay.table_text_reflowed(first));
        assert!(
            !core
                .render_normalization
                .overlay
                .table_text_reflowed(second),
            "equal format instance IDs must not alias live derived identity"
        );

        core.delete_table_control_native(0, 0, 0)
            .expect("delete first table");

        assert!(!core.table_text_reflowed_path_exists(0, 0, 0));
        assert!(core.render_normalization.text_reflowed_tables.is_empty());
    }

    fn copied_edited_table_inherits_provenance_only_when_pasted() {
        let mut core = core_with_two_by_two_table();
        core.mark_table_text_reflowed_after_edit(0, 0, 0)
            .expect("source provenance");
        core.copy_control_native(0, 0, &[], 0)
            .expect("copy table control");
        let pasted = core
            .paste_control_native(0, 0, 0)
            .expect("paste table control");
        let pasted: serde_json::Value = serde_json::from_str(&pasted).expect("paste result");
        let pasted_para = pasted["paraIdx"].as_u64().expect("pasted paragraph") as usize;

        assert!(core.table_text_reflowed_path_exists(0, 0, 0));
        assert!(core.table_text_reflowed_path_exists(0, pasted_para, 0));
        assert_eq!(core.render_normalization.text_reflowed_tables.len(), 2);
    }

    fn deleting_edited_table_host_retires_live_identity() {
        let mut core = core_with_two_by_two_table();
        core.document.sections[0]
            .paragraphs
            .push(Paragraph::new_empty());
        core.recompose_section(0);
        core.mark_table_text_reflowed_after_edit(0, 0, 0)
            .expect("table provenance");

        core.delete_paragraph_native(0, 0)
            .expect("delete table host paragraph");

        assert!(core.render_normalization.text_reflowed_tables.is_empty());
    }

    #[test]
    fn transpose_reflows_all_changed_cells_from_one_owner_width_plan() {
        split_and_join_remap_text_reflow_provenance_with_table_lifecycle();
        deleting_one_table_cannot_transfer_reflow_provenance_to_its_neighbor();
        copied_edited_table_inherits_provenance_only_when_pasted();
        deleting_edited_table_host_retires_live_identity();

        let mut core = core_with_two_by_two_table();
        core.begin_batch_native().expect("begin batch");
        Table::reset_paragraph_frame_owner_widths_calls_for_test();

        core.transpose_table_cells_in_place_native(0, 0, 0)
            .expect("transpose 2x2 table");

        assert_eq!(
            Table::paragraph_frame_owner_widths_calls_for_test(),
            1,
            "one owner-width plan must serve all {} changed-cell paragraphs",
            usize::from(ROWS) * usize::from(COLUMNS) * PARAGRAPHS_PER_CELL,
        );
    }

    #[test]
    fn column_width_change_reflows_all_cells_from_one_owner_width_plan() {
        let mut core = core_with_two_by_two_table();
        core.begin_batch_native().expect("begin batch");
        Table::reset_paragraph_frame_owner_widths_calls_for_test();

        core.set_table_column_widths_native(0, 0, 0, vec![4_000, 6_000])
            .expect("set 2x2 column widths");

        assert_eq!(
            Table::paragraph_frame_owner_widths_calls_for_test(),
            1,
            "one owner-width plan must serve all {} changed-cell paragraphs",
            usize::from(ROWS) * usize::from(COLUMNS) * PARAGRAPHS_PER_CELL,
        );
    }

    #[test]
    fn split_keeps_valid_residual_owner_width_line_segs_after_vertical_merge() {
        let mut core = core_with_residual_owner_width_table();
        core.merge_table_cells_native(0, 0, 0, 0, 0, 1, 0)
            .expect("vertically merge the left cells");
        core.split_table_cell_native(0, 0, 0, 0, 0)
            .expect("split the left cell back into two rows");

        let Control::Table(table) = &core.document.sections[0].paragraphs[0].controls[0] else {
            unreachable!("fixture host must still contain a table");
        };
        assert_eq!(
            table.paragraph_frame_owner_widths(),
            vec![4_998, 5_002, 4_998, 5_002],
            "the residual belongs to the last column's paragraph frame"
        );
        let right_line_widths: Vec<_> = table
            .cells
            .iter()
            .filter(|cell| cell.col == 1)
            .map(|cell| cell.paragraphs[0].line_segs[0].segment_width)
            .collect();
        assert_eq!(
            right_line_widths,
            vec![5_002, 5_002],
            "the untouched right cells already match their resolved owner width"
        );
    }
}

#[cfg(test)]
mod table_attr_save_roundtrip_tests {
    //! 표 배치 속성(attr 비트) 변경의 HWP5 저장 유실 회귀 테스트.
    //!
    //! set_table_properties_native 는 글자처럼 취급/배치/기준/정렬/제한/겹침을
    //! table.attr/common 에만 반영하고 raw_ctrl_data FLAGS(0..4)를 패치하지
    //! 않았다. HWP5 직렬화기는 raw_ctrl_data 를 그대로 기록하므로(HWP5 에서
    //! 파싱된 표는 raw 가 항상 보존됨) 변경이 저장 파일에서 통째로 유실되고
    //! 재로드 시 원복됐다. 화면(getter)은 common 필드로 정상 표시되어
    //! "소리 없는" 유실이었다.

    use crate::document_core::DocumentCore;
    use crate::model::control::Control;
    use crate::model::shape::{TextWrap, VertRelTo};

    const SAMPLE: &str = "samples/calc-cell.hwp";

    fn load() -> DocumentCore {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {SAMPLE}: {e}"));
        DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("load {SAMPLE}: {e}"))
    }

    fn find_first_table(core: &DocumentCore) -> (usize, usize) {
        for (pi, para) in core.document().sections[0].paragraphs.iter().enumerate() {
            for (ci, ctrl) in para.controls.iter().enumerate() {
                if matches!(ctrl, Control::Table(_)) {
                    return (pi, ci);
                }
            }
        }
        panic!("{SAMPLE}: 표 컨트롤이 필요함");
    }

    fn table_attrs(core: &DocumentCore, pi: usize, ci: usize) -> (bool, TextWrap, bool, VertRelTo) {
        match &core.document().sections[0].paragraphs[pi].controls[ci] {
            Control::Table(t) => (
                t.common.treat_as_char,
                t.common.text_wrap,
                t.common.allow_overlap,
                t.common.vert_rel_to,
            ),
            _ => unreachable!(),
        }
    }

    #[test]
    fn table_attr_changes_survive_hwp_save_roundtrip() {
        let mut core = load();
        let (pi, ci) = find_first_table(&core);
        let (orig_tac, orig_wrap, _, _) = table_attrs(&core, pi, ci);

        // 파싱 원본과 반드시 달라지는 값으로 변경
        let new_tac = !orig_tac;
        let new_wrap = if matches!(orig_wrap, TextWrap::TopAndBottom) {
            "Square"
        } else {
            "TopAndBottom"
        };
        let json = format!(
            r#"{{"treatAsChar":{new_tac},"textWrap":"{new_wrap}","vertRelTo":"Para","allowOverlap":true}}"#
        );
        core.set_table_properties_native(0, pi, ci, &json)
            .expect("set_table_properties_native");

        // 메모리(IR) 반영 확인
        let (mem_tac, mem_wrap, mem_overlap, mem_vrel) = table_attrs(&core, pi, ci);
        assert_eq!(mem_tac, new_tac);
        assert_eq!(format!("{mem_wrap:?}"), new_wrap);
        assert!(mem_overlap);
        assert!(matches!(mem_vrel, VertRelTo::Para));

        // HWP5 저장 → 재로드 후에도 보존되어야 한다.
        // (수정 전에는 raw_ctrl_data FLAGS 가 파싱 원본 그대로 기록되어 전부 원복)
        let saved = core.export_hwp_with_adapter().expect("export_hwp");
        let reloaded = DocumentCore::from_bytes(&saved).expect("재로드");
        let (pi2, ci2) = find_first_table(&reloaded);
        let (tac, wrap, overlap, vrel) = table_attrs(&reloaded, pi2, ci2);
        assert_eq!(tac, new_tac, "treatAsChar 변경이 HWP5 저장에서 유실됨");
        assert_eq!(
            format!("{wrap:?}"),
            new_wrap,
            "textWrap 변경이 HWP5 저장에서 유실됨"
        );
        assert!(overlap, "allowOverlap 변경이 HWP5 저장에서 유실됨");
        assert!(
            matches!(vrel, VertRelTo::Para),
            "vertRelTo 변경이 HWP5 저장에서 유실됨 (실제: {vrel:?})"
        );
    }
}

#[cfg(test)]
mod neighbor_border_raw_data_tests {
    //! 이웃 셀 테두리 갱신의 raw_data 유실 회귀 테스트.
    //!
    //! update_neighbor_borders 는 이웃 셀의 BorderFill 을 clone 해 한 방향만 바꾸는데,
    //! 파싱된 문서에서 물려온 raw_data 를 비우지 않으면 직렬화기가 원본 바이트를 그대로
    //! 써서 방금 바꾼 방향이 저장 시 사라진다. 이웃 셀의 공유 변이 옛 테두리로 되돌아간다.
    //! 같은 커맨드의 형제 create_border_fill_from_json 은 이미 raw_data 를 비운다.

    use crate::document_core::DocumentCore;
    use crate::model::control::Control;
    use crate::model::document::{Document, Section};
    use crate::model::paragraph::Paragraph;
    use crate::model::style::{BorderFill, BorderLine, BorderLineType};
    use crate::model::table::{Cell, Table};

    /// 2 칸짜리 표 한 줄. 셀 0(target)과 셀 1(neighbor)이 세로 변을 공유한다.
    fn core_with_two_cell_row() -> DocumentCore {
        let mut doc = Document::default();

        // border_fills[0] (id=1): target 셀(0)의 fill — 이 테스트에서는 무관.
        let mut bf_target = BorderFill::default();
        bf_target.raw_data = Some(vec![0xAA; 39]);
        doc.doc_info.border_fills.push(bf_target);

        // border_fills[1] (id=2): 이웃 셀(1)의 fill — clone 되어 갱신되는 대상.
        let mut bf_neighbor = BorderFill::default();
        bf_neighbor.raw_data = Some(vec![0xBB; 39]);
        doc.doc_info.border_fills.push(bf_neighbor);

        let mut table = Table::default();
        table.row_count = 1;
        table.col_count = 2;
        table.cells = vec![
            Cell {
                row: 0,
                col: 0,
                col_span: 1,
                row_span: 1,
                border_fill_id: 1,
                ..Default::default()
            },
            Cell {
                row: 0,
                col: 1,
                col_span: 1,
                row_span: 1,
                border_fill_id: 2,
                ..Default::default()
            },
        ];

        let mut para = Paragraph::default();
        para.controls.push(Control::Table(Box::new(table)));

        let mut section = Section::default();
        section.paragraphs.push(para);
        doc.sections.push(section);

        let mut core = DocumentCore::new_empty();
        core.document = doc;
        core
    }

    #[test]
    fn neighbor_border_update_drops_stale_raw_data() {
        let mut core = core_with_two_cell_row();
        let new_border = BorderLine {
            line_type: BorderLineType::Double,
            width: 3,
            color: 0x00FF0000,
        };
        // target = 셀 0, 우측 엣지(target_col=0, span=1)를 셀 1 이 공유 → 셀 1 의 좌측(dir=0)
        // 이 new_borders[1] 로 갱신된다("대상 셀의 우측 엣지 공유 → 이웃 좌측").
        core.update_neighbor_borders(
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            &[
                BorderLine::default(),
                new_border,
                BorderLine::default(),
                BorderLine::default(),
            ],
        );

        let table = match &core.document.sections[0].paragraphs[0].controls[0] {
            Control::Table(t) => t,
            _ => panic!("표 컨트롤이어야 함"),
        };
        let updated_bf_id = table.cells[1].border_fill_id;
        assert_ne!(
            updated_bf_id, 2,
            "테두리가 바뀌었으니 새 BorderFill 이 push 돼야 함"
        );

        let bf = &core.document.doc_info.border_fills[(updated_bf_id as usize) - 1];
        assert!(
            bf.raw_data.is_none(),
            "raw_data 가 남으면 저장 시 이웃 셀의 공유 변이 옛 테두리로 되돌아간다"
        );
        assert_eq!(
            bf.borders[0].width, 3,
            "이웃 셀 기준 좌측 테두리가 갱신돼야 함"
        );
        assert!(matches!(bf.borders[0].line_type, BorderLineType::Double));
    }

    /// [#2555] 새 BorderFill push 시 DocInfo 패스스루를 무효화해야 한다.
    ///
    /// 이 함수는 섹션 스트림만 지우는데 섹션과 DocInfo 는 별개 계층이다.
    /// 무효화가 없으면 serialize_doc_info 가 원본 스트림을 그대로 반환해
    /// (serializer/doc_info.rs:23-33) 새 BORDER_FILL 이 저장되지 않고, 본문의
    /// border_fill_id 만 범위를 벗어나 dangling 이 된다.
    #[test]
    fn neighbor_border_push_marks_doc_info_dirty() {
        let mut core = core_with_two_cell_row();
        // 파싱된 문서 상태 재현: 원본 DocInfo 스트림이 있고 아직 깨끗하다.
        core.document.doc_info.raw_stream = Some(vec![0xCC; 64]);
        core.document.doc_info.raw_stream_dirty = false;
        let before_len = core.document.doc_info.border_fills.len();

        let new_border = BorderLine {
            line_type: BorderLineType::Double,
            width: 3,
            color: 0x00FF0000,
        };
        core.update_neighbor_borders(
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            1,
            &[
                BorderLine::default(),
                new_border,
                BorderLine::default(),
                BorderLine::default(),
            ],
        );

        assert_eq!(
            core.document.doc_info.border_fills.len(),
            before_len + 1,
            "새 조합이므로 BorderFill 이 push 돼야 함(전제 확인)"
        );
        assert!(
            core.document.doc_info.raw_stream_dirty,
            "DocInfo 패스스루가 무효화되지 않으면 push 한 BORDER_FILL 이 저장되지 않아 \
             본문의 border_fill_id 가 dangling 이 된다"
        );
    }
    /// §4.21 실측 — 한 칸만 크기를 바꾸면 경계가 어긋나 격자가 갈라진다.
    mod resize_cell {
        use super::super::super::super::DocumentCore;
        use crate::model::control::Control;
        use crate::model::document::Section;
        use crate::model::paragraph::Paragraph;
        use crate::model::table::{Cell, Table};

        /// 2행 2열 균일 격자(폭 1000·높이 500).
        fn core_with_grid() -> DocumentCore {
            let mut table = Table {
                row_count: 2,
                col_count: 2,
                ..Default::default()
            };
            for r in 0..2u16 {
                for c in 0..2u16 {
                    table.cells.push(Cell {
                        row: r,
                        col: c,
                        col_span: 1,
                        row_span: 1,
                        width: 1000,
                        height: 500,
                        ..Default::default()
                    });
                }
            }
            table.rebuild_grid();
            table.rebuild_row_sizes();
            let mut para = Paragraph::default();
            para.controls.push(Control::Table(Box::new(table)));
            let mut section = Section::default();
            section.paragraphs.push(para);
            let mut core = DocumentCore::new_empty();
            core.document.sections.push(section);
            core
        }

        fn table(core: &DocumentCore) -> &Table {
            match &core.document.sections[0].paragraphs[0].controls[0] {
                Control::Table(t) => t,
                _ => unreachable!(),
            }
        }

        /// (0,0) 폭을 늘리면 그 행만 경계가 옮아 열이 셋으로 갈라진다 — 오라클 관측 그대로다.
        #[test]
        fn widening_one_cell_splits_the_columns() {
            let mut core = core_with_grid();
            core.resize_table_cell_native(0, 0, 0, 0, 0, false, true)
                .unwrap();
            let t = table(&core);
            assert_eq!(t.col_count, 3, "경계 0·1000·1283·2000 → 열 셋");
            let cell = |r: u16, c: u16| t.cells.iter().find(|x| x.row == r && x.col == c).unwrap();
            assert_eq!((cell(0, 0).width, cell(0, 0).col_span), (1283, 2));
            assert_eq!((cell(0, 2).width, cell(0, 2).col_span), (717, 1));
            assert_eq!((cell(1, 0).width, cell(1, 0).col_span), (1000, 1));
            assert_eq!((cell(1, 1).width, cell(1, 1).col_span), (1000, 2));
        }

        /// (0,0) 높이를 늘리면 행이 갈라진다 — 세로 대칭.
        #[test]
        fn growing_one_cell_splits_the_rows() {
            let mut core = core_with_grid();
            core.resize_table_cell_native(0, 0, 0, 0, 0, true, true)
                .unwrap();
            let t = table(&core);
            assert_eq!(t.row_count, 3);
            let cell = |r: u16, c: u16| t.cells.iter().find(|x| x.row == r && x.col == c).unwrap();
            assert_eq!((cell(0, 0).height, cell(0, 0).row_span), (783, 2));
            assert_eq!((cell(2, 0).height, cell(2, 0).row_span), (217, 1));
            assert_eq!((cell(0, 1).height, cell(0, 1).row_span), (500, 1));
            assert_eq!((cell(1, 1).height, cell(1, 1).row_span), (500, 2));
        }

        /// 폭과 다른 텍스트 영역 폭(폭+30 셀)은 리사이즈 뒤에도 그 오프셋을 지킨다.
        /// 절대값으로 덮던 옛 코드는 이 +30 을 지웠다(전수 스캔에서 414셀 발견).
        #[test]
        fn text_area_width_keeps_its_offset() {
            let mut core = core_with_grid();
            match &mut core.document.sections[0].paragraphs[0].controls[0] {
                Control::Table(t) => {
                    for cell in &mut t.cells {
                        // 폭 1000, 보존 바이트엔 1030 — 상수 +30.
                        cell.raw_list_extra = 1030u16.to_le_bytes().to_vec();
                    }
                }
                _ => unreachable!(),
            }
            core.resize_table_cell_native(0, 0, 0, 0, 0, false, true)
                .unwrap();
            let t = table(&core);
            let c00 = t.cells.iter().find(|x| x.row == 0 && x.col == 0).unwrap();
            let field = u16::from_le_bytes([c00.raw_list_extra[0], c00.raw_list_extra[1]]);
            // 폭이 1000→1283(+283)이면 보존 바이트도 1030→1313 — 오프셋 30 유지.
            assert_eq!(field, 1313, "폭+283 이면 텍스트폭도 +283");
        }

        /// 마지막 열에는 옮길 경계가 없다 — 무동작(안 잰 자리라 지어내지 않는다).
        #[test]
        fn last_column_is_a_noop() {
            let mut core = core_with_grid();
            let out = core
                .resize_table_cell_native(0, 0, 0, 0, 1, false, true)
                .unwrap();
            assert!(out.contains("\"moved\":false"), "{out}");
            assert_eq!(table(&core).col_count, 2);
        }
    }
}
