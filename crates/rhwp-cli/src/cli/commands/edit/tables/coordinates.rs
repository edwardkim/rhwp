/// 본문 최상위 표 번호 → (section, paragraph, control).
pub(super) fn resolve_top_table(
    document: &rhwp::model::document::Document,
    table_no: usize,
) -> Result<(usize, usize, usize), String> {
    use rhwp::document_core::queries::table_extract::extract_tables;
    let grids = extract_tables(document);
    match grids
        .iter()
        .find(|g| g.index == table_no && g.container_path.is_empty())
    {
        Some(g) => Ok((g.section, g.paragraph, g.control)),
        None => {
            let n = grids.iter().filter(|g| g.container_path.is_empty()).count();
            Err(format!(
                "오류: 본문 최상위 표 {table_no} 번이 없습니다 (최상위 표 {n}개)."
            ))
        }
    }
}
/// [#3603] 격자 주소(export-tables 좌표) → 모델 좌표 해석.
/// CLI(edit set-cell)와 세션 도구(hwp_doc_set_cell)가 공유한다 — 병합으로 덮인 칸은
/// 앵커 좌표를 안내하며 실패한다(보호 동작). 반환: (sec, para, ctrl, cell_idx,
/// 문단별 글자 수, 기존 텍스트).
pub(crate) enum CellResolveError {
    Usage(String),
    Runtime(String),
}
#[allow(clippy::type_complexity)]
pub(crate) fn resolve_table_cell(
    document: &rhwp::model::document::Document,
    table_no: usize,
    row: u16,
    col: u16,
) -> Result<(usize, usize, usize, usize, Vec<usize>, String), CellResolveError> {
    use rhwp::document_core::queries::table_extract::extract_tables;
    use rhwp::model::control::Control;
    let grids = extract_tables(document);
    let Some(grid) = grids
        .iter()
        .find(|g| g.index == table_no && g.container_path.is_empty())
    else {
        let top_level = grids.iter().filter(|g| g.container_path.is_empty()).count();
        return Err(CellResolveError::Runtime(format!(
            "오류: 본문 최상위 표 {} 번이 없습니다 (최상위 표 {}개; 중첩 표는 v1 범위 밖).",
            table_no, top_level
        )));
    };
    let Some(Control::Table(table)) = document.sections[grid.section].paragraphs[grid.paragraph]
        .controls
        .get(grid.control)
    else {
        return Err(CellResolveError::Runtime(
            "오류: 표 컨트롤 좌표 해석 실패 (내부 불일치).".into(),
        ));
    };
    let (cell_idx, para_lens, old_text) = anchor_cell(table, &table_no.to_string(), row, col)?;
    Ok((
        grid.section,
        grid.paragraph,
        grid.control,
        cell_idx,
        para_lens,
        old_text,
    ))
}

/// [#9587] 칸 글 명령의 `--table` 주소.
///
/// 본문 최상위 표 번호 뒤에 `/행,열/안쪽 표 번호` 를 이어 칸 안의 표로 내려간다
/// (`3/1,2/0` = 표 3 의 (1,2) 칸에 든 안쪽 표 0). 값은 모두 `export-tables` 의 `index`,
/// `cells[].row`·`col`, `cells[].nested[].index` 다. 안쪽 표 번호는 칸마다 0부터 다시
/// 매겨지므로 그 번호 하나만으로는 표를 가리킬 수 없다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TableAddress {
    pub(crate) top: usize,
    pub(crate) nested: Vec<(u16, u16, usize)>,
}

impl TableAddress {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        let mut parts = value.split('/');
        let top = parts.next()?.parse().ok()?;
        let rest: Vec<&str> = parts.collect();
        if !rest.len().is_multiple_of(2) {
            return None;
        }
        let mut nested = Vec::new();
        for hop in rest.chunks(2) {
            let (row, col) = hop[0].split_once(',')?;
            nested.push((row.parse().ok()?, col.parse().ok()?, hop[1].parse().ok()?));
        }
        Some(Self { top, nested })
    }

    /// `--json` 봉투의 `table` 값. 최상위 표는 지금처럼 숫자, 칸 안의 표는 받은 주소 문자열이다.
    pub(crate) fn to_json(&self) -> serde_json::Value {
        if self.nested.is_empty() {
            serde_json::json!(self.top)
        } else {
            serde_json::json!(self.to_string())
        }
    }
}

impl std::fmt::Display for TableAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.top)?;
        for (row, col, index) in &self.nested {
            write!(f, "/{row},{col}/{index}")?;
        }
        Ok(())
    }
}

pub(crate) const TABLE_ADDRESS_USAGE: &str =
    "오류: --table 뒤에 표 번호(예: 3) 또는 칸 안의 표 주소(예: 3/1,2/0)가 필요합니다";

/// [#9587] 주소가 가리키는 칸. 엔진 경로 API 의 단계 `(controlIndex, cellIndex, cellParaIndex)`
/// 로 칸까지 내려간다. 최상위 표면 `outer` 가 비어 평면 좌표와 같다.
pub(crate) struct CellTarget {
    pub(crate) section: usize,
    pub(crate) paragraph: usize,
    pub(crate) outer: Vec<(usize, usize, usize)>,
    pub(crate) control: usize,
    pub(crate) cell: usize,
}

impl CellTarget {
    pub(crate) fn top(section: usize, paragraph: usize, control: usize, cell: usize) -> Self {
        Self {
            section,
            paragraph,
            outer: Vec::new(),
            control,
            cell,
        }
    }

    pub(crate) fn is_nested(&self) -> bool {
        !self.outer.is_empty()
    }

    pub(crate) fn path(&self, cell_para: usize) -> Vec<(usize, usize, usize)> {
        let mut path = self.outer.clone();
        path.push((self.control, self.cell, cell_para));
        path
    }

    pub(crate) fn cell<'a>(
        &self,
        document: &'a rhwp::model::document::Document,
    ) -> Option<&'a rhwp::model::table::Cell> {
        use rhwp::model::control::Control;
        let mut controls = &document
            .sections
            .get(self.section)?
            .paragraphs
            .get(self.paragraph)?
            .controls;
        for &(control, cell, cell_para) in &self.outer {
            let Some(Control::Table(table)) = controls.get(control) else {
                return None;
            };
            controls = &table.cells.get(cell)?.paragraphs.get(cell_para)?.controls;
        }
        match controls.get(self.control) {
            Some(Control::Table(table)) => table.cells.get(self.cell),
            _ => None,
        }
    }

    pub(crate) fn cell_mut<'a>(
        &self,
        document: &'a mut rhwp::model::document::Document,
    ) -> Option<&'a mut rhwp::model::table::Cell> {
        use rhwp::model::control::Control;
        let mut controls = &mut document
            .sections
            .get_mut(self.section)?
            .paragraphs
            .get_mut(self.paragraph)?
            .controls;
        for &(control, cell, cell_para) in &self.outer {
            let Some(Control::Table(table)) = controls.get_mut(control) else {
                return None;
            };
            controls = &mut table
                .cells
                .get_mut(cell)?
                .paragraphs
                .get_mut(cell_para)?
                .controls;
        }
        match controls.get_mut(self.control) {
            Some(Control::Table(table)) => table.cells.get_mut(self.cell),
            _ => None,
        }
    }
}

/// [#9587] `--table` 주소(최상위 표 또는 칸 안의 표) + 격자 좌표 → (칸, 문단별 글자 수,
/// 기존 텍스트).
///
/// 칸 문단에 바로 놓인 안쪽 표만 따라간다. 칸 안 글상자에 든 표는 엔진 경로 API 가
/// 중간 단계 글상자를 받지 않으므로 문서를 바꾸기 전에 거절한다.
pub(crate) fn resolve_cell_target(
    document: &rhwp::model::document::Document,
    address: &TableAddress,
    row: u16,
    col: u16,
) -> Result<(CellTarget, Vec<usize>, String), CellResolveError> {
    use rhwp::document_core::queries::table_extract::extract_tables;
    use rhwp::model::control::Control;
    let grids = extract_tables(document);
    let Some(mut grid) = grids
        .iter()
        .find(|g| g.index == address.top && g.container_path.is_empty())
    else {
        let top_level = grids.iter().filter(|g| g.container_path.is_empty()).count();
        return Err(CellResolveError::Runtime(format!(
            "오류: 본문 최상위 표 {} 번이 없습니다 (최상위 표 {}개).",
            address.top, top_level
        )));
    };
    let Some(Control::Table(top_table)) = document.sections[grid.section].paragraphs
        [grid.paragraph]
        .controls
        .get(grid.control)
    else {
        return Err(CellResolveError::Runtime(
            "오류: 표 컨트롤 좌표 해석 실패 (내부 불일치).".into(),
        ));
    };
    let mut table: &rhwp::model::table::Table = top_table;
    let mut label = address.top.to_string();
    let mut outer = Vec::new();
    let mut control = grid.control;
    for &(hop_row, hop_col, nested_no) in &address.nested {
        let (cell_idx, _, _) = anchor_cell(table, &label, hop_row, hop_col)?;
        let nested = grid
            .cells
            .iter()
            .find(|c| c.row == hop_row && c.col == hop_col)
            .map(|c| c.nested.as_slice())
            .unwrap_or_default();
        let Some(child) = nested.get(nested_no) else {
            return Err(CellResolveError::Runtime(format!(
                "오류: 표 {label} 의 ({hop_row},{hop_col}) 칸에 안쪽 표 {nested_no} 번이 없습니다 (안쪽 표 {}개).",
                nested.len()
            )));
        };
        label = format!("{label}/{hop_row},{hop_col}/{nested_no}");
        let step = match child.container_path.last() {
            Some(step)
                if step.kind == "tableCell"
                    && child.container_path.len() == grid.container_path.len() + 1 =>
            {
                step
            }
            _ => {
                return Err(CellResolveError::Runtime(format!(
                    "오류: 표 {label} 는 칸 안 글상자에 있어 칸 명령으로 고칠 수 없습니다."
                )));
            }
        };
        let Some(Control::Table(inner)) = table.cells[cell_idx]
            .paragraphs
            .get(step.paragraph)
            .and_then(|p| p.controls.get(child.control))
        else {
            return Err(CellResolveError::Runtime(
                "오류: 안쪽 표 컨트롤 좌표 해석 실패 (내부 불일치).".into(),
            ));
        };
        outer.push((control, cell_idx, step.paragraph));
        control = child.control;
        table = inner;
        grid = child;
    }
    let (cell, para_lens, old_text) = anchor_cell(table, &label, row, col)?;
    let target = CellTarget {
        section: grid.section,
        paragraph: grid.paragraph,
        outer,
        control,
        cell,
    };
    Ok((target, para_lens, old_text))
}

/// 표 안 격자 좌표의 앵커 칸 → (칸 인덱스, 문단별 글자 수, 기존 텍스트).
fn anchor_cell(
    table: &rhwp::model::table::Table,
    label: &str,
    row: u16,
    col: u16,
) -> Result<(usize, Vec<usize>, String), CellResolveError> {
    if row >= table.row_count || col >= table.col_count {
        return Err(CellResolveError::Usage(format!(
            "오류: 좌표가 격자를 벗어났습니다 — 표 {} 는 {}x{} 입니다.",
            label, table.row_count, table.col_count
        )));
    }
    match table
        .cells
        .iter()
        .enumerate()
        .find(|(_, c)| c.row == row && c.col == col)
    {
        Some((cell_idx, c)) => {
            let para_lens: Vec<usize> = c
                .paragraphs
                .iter()
                .map(|p| p.text.chars().count())
                .collect();
            let old_text = c
                .paragraphs
                .iter()
                .map(|p| p.text.as_str())
                .collect::<Vec<_>>()
                .join(
                    "
",
                )
                .trim()
                .to_string();
            Ok((cell_idx, para_lens, old_text))
        }
        None => {
            let anchor = table.cells.iter().find(|c| {
                c.row <= row && row < c.row + c.row_span && c.col <= col && col < c.col + c.col_span
            });
            Err(CellResolveError::Usage(match anchor {
                Some(a) => format!(
                    "오류: ({},{}) 는 병합으로 덮인 칸입니다 — 앵커 ({},{}) 를 지정하세요.",
                    row, col, a.row, a.col
                ),
                None => format!("오류: ({},{}) 위치에 셀이 없습니다.", row, col),
            }))
        }
    }
}
