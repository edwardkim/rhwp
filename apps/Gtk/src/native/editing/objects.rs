pub mod cell_block;
pub mod editable;
use super::features::{FormattingValue, check_target};
use super::{EditReceipt, EditorInfo, Page, Selection, Worker};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fs::OpenOptions;
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

const MAX_PICTURE_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ObjectCapabilities {
    pub create_table: bool,
    pub table_grid_editing: bool,
    pub table_object_properties: bool,
    pub insert_picture: bool,
    pub picture_object_properties: bool,
    pub editable_object_at: bool,
    pub export_picture_original: bool,
    pub delete_table_and_picture_objects: bool,
    pub min_shape_size: u32,
    pub max_shape_size: u32,
    max_picture_object_size: u32,
    pub insert_equation: bool,
    pub character_decoration_formatting: bool,
    pub character_font_color_formatting: bool,
    pub character_highlight_formatting: bool,
    create_table_in_cell: bool,
    table_cell_selection: bool,
    pub table_cell_appearance: bool,
    pub table_cell_grid_range: bool,
    insert_picture_in_cell: bool,
    max_create_table_rows: u16,
    max_create_table_columns: u16,
    max_create_table_cells: u32,
    max_picture_bytes: usize,
    pub max_equation_script_bytes: usize,
    pub min_equation_font_size: u32,
    pub max_equation_font_size: u32,
}

#[derive(Clone, Debug)]
pub enum CharacterAppearance {
    Italic,
    Underline,
    Strikethrough,
    FontFamily(String),
    TextColor(String),
    Highlight(String),
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TableGridAction {
    InsertRowAbove,
    InsertRowBelow,
    InsertColumnLeft,
    InsertColumnRight,
    DeleteRow,
    DeleteColumn,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableGridContext {
    #[serde(flatten)]
    selection: Selection,
    pub row_count: u16,
    pub column_count: u16,
    pub grid_editable: bool,
}

#[derive(Clone, Deserialize, PartialEq, Serialize)]
struct BodyObjectAddress {
    section: u32,
    paragraph: u32,
    control: u32,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableProperties {
    pub table_width: u32,
    pub table_height: u32,
    #[serde(flatten)]
    pub layout: TableLayout,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TableLayout {
    pub cell_spacing: i16,
    pub padding_left: i16,
    pub padding_right: i16,
    pub padding_top: i16,
    pub padding_bottom: i16,
    pub outer_left: i16,
    pub outer_right: i16,
    pub outer_top: i16,
    pub outer_bottom: i16,
    pub page_break: u8,
    pub repeat_header: bool,
}

#[derive(Clone)]
pub enum TableChange {
    Layout(TableLayout),
    Size { width: u32, height: u32 },
}

impl TableChange {
    fn command(&self, table: &TableObject) -> Result<Option<Value>> {
        ensure!(table.editable, "이 표의 속성은 읽기 전용입니다.");
        Ok(Some(match self {
            Self::Layout(layout) => {
                let previous = serde_json::to_value(&table.properties.layout)?;
                let mut changes = json!(layout);
                let changes = changes
                    .as_object_mut()
                    .context("표 속성 목록을 만들 수 없습니다.")?;
                changes.retain(|key, value| previous.get(key) != Some(value));
                if changes.is_empty() {
                    return Ok(None);
                }
                ensure!(
                    changes
                        .get("pageBreak")
                        .and_then(Value::as_u64)
                        .is_none_or(|v| v <= 2),
                    "쪽 나눔 방식을 확인해 주세요."
                );
                ensure!(
                    changes.values().all(|v| v.as_i64().is_none_or(|n| n >= 0)),
                    "셀 간격과 여백은 0 이상이어야 합니다."
                );
                json!({"command":"setTableObjectProperties","table":table.address,"properties":changes})
            }
            Self::Size { width, height } => {
                ensure!(table.can_resize, "이 표의 크기는 읽기 전용입니다.");
                if (*width, *height)
                    == (table.properties.table_width, table.properties.table_height)
                {
                    return Ok(None);
                }
                ensure!(
                    [*width, *height]
                        .iter()
                        .all(|n| (1..=i32::MAX as u32).contains(n)),
                    "표의 너비와 높이는 0보다 큰 값이어야 합니다."
                );
                json!({"command":"resizeTableObject","table":table.address,"width":width,"height":height})
            }
        }))
    }
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableObject {
    address: BodyObjectAddress,
    #[serde(default)]
    can_delete: bool,
    pub editable: bool,
    pub can_resize: bool,
    pub row_count: u16,
    pub column_count: u16,
    pub properties: TableProperties,
}

#[derive(Clone)]
pub struct TablePropertyContext {
    page: Page,
    pub table: TableObject,
    selection: Selection,
}

#[derive(Clone, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct PictureAddress {
    section: u32,
    paragraph: u32,
    control: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    cell_path: Vec<super::CellPathEntry>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PictureDimensions {
    pub width: u32,
    pub height: u32,
    pub original_width: u32,
    pub original_height: u32,
    pub size_protect: bool,
    pub locked: bool,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PictureObject {
    address: PictureAddress,
    #[serde(default)]
    pub can_delete: bool,
    pub properties: PictureDimensions,
    pub can_resize: bool,
}

#[derive(Clone)]
pub struct PictureContext {
    source: Page,
    edit_start: Option<super::Position>,
    pub picture: PictureObject,
    pub maximum: u32,
}

#[derive(Clone)]
pub struct OriginalPicture {
    pub extension: String,
    pub source: Page,
    bytes: std::sync::Arc<Vec<u8>>,
}

impl ObjectCapabilities {
    pub fn supports_cell_blocks(self) -> bool {
        self.table_cell_selection && self.table_cell_grid_range && self.table_cell_appearance
    }
}

impl Worker {
    pub fn original_picture(
        &mut self,
        page: Page,
        context: &PictureContext,
        stop: &AtomicBool,
    ) -> Result<OriginalPicture> {
        ensure!(
            page.same_document_revision(context.source),
            "문서가 바뀌었습니다. 그림을 다시 선택해 주세요."
        );
        let target = self.feature_document(page, stop)?.document.target;
        let limit = crate::file_store::MAX_DOCUMENT_BYTES;
        let reply = self.current(json!({"op":"exportPictureOriginal","address":context.picture.address,"maxOutputBytes":limit}), stop)?;
        let buffer = reply["buffer"]
            .as_u64()
            .context("원본 그림 버퍼가 없습니다.")?;
        let copied = (|| {
            check_target(&reply, "pictureOriginal", target)?;
            let extension = reply["extension"]
                .as_str()
                .filter(|ext| {
                    !ext.is_empty()
                        && ext.len() <= 16
                        && ext.bytes().all(|b| b.is_ascii_alphanumeric())
                })
                .context("원본 그림의 확장자를 확인할 수 없습니다.")?;
            let length = reply["byteLength"]
                .as_u64()
                .filter(|n| (1..=limit).contains(n))
                .context("원본 그림의 크기가 올바르지 않습니다.")?
                as usize;
            let mut bytes = vec![0; length];
            let copy = self
                .api
                .response(unsafe { (self.api.copy)(buffer, bytes.as_mut_ptr(), length) })?;
            ensure!(
                copy["byteLength"].as_u64() == Some(length as u64),
                "원본 그림을 읽을 수 없습니다."
            );
            Ok::<_, anyhow::Error>(OriginalPicture {
                extension: extension.to_owned(),
                source: page,
                bytes: bytes.into(),
            })
        })();
        let released = self.api.release_buffer(buffer);
        let picture = copied?;
        released?;
        Ok(picture)
    }

    pub fn save_original_picture(
        &mut self,
        page: Page,
        picture: &OriginalPicture,
        path: &Path,
        stop: &AtomicBool,
    ) -> Result<()> {
        ensure!(
            page.same_document_revision(picture.source),
            "문서가 바뀌었습니다. 그림을 다시 선택해 주세요."
        );
        self.feature_document(page, stop)?;
        ensure!(
            path.extension()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case(&picture.extension)),
            "원본 그림의 확장자는 .{}입니다.",
            picture.extension
        );
        use gtk::gio::{self, prelude::*};
        let destination = gio::File::for_path(path);
        match destination.query_info(
            "standard::type,etag::value",
            gio::FileQueryInfoFlags::NOFOLLOW_SYMLINKS,
            gio::Cancellable::NONE,
        ) {
            Ok(info) => {
                ensure!(
                    info.file_type() == gio::FileType::Regular,
                    "일반 파일에만 저장할 수 있습니다."
                );
                let path = path.canonicalize()?;
                ensure!(
                    self.source.as_ref().is_none_or(|doc| doc.path != path),
                    "열려 있는 문서에 그림을 저장할 수 없습니다."
                );
                let tag = info
                    .etag()
                    .context("저장할 파일의 변경 여부를 확인할 수 없습니다.")?;
                destination.replace_contents(
                    &picture.bytes,
                    Some(tag.as_str()),
                    false,
                    gio::FileCreateFlags::NONE,
                    gio::Cancellable::NONE,
                )?;
            }
            Err(error) if error.matches(gio::IOErrorEnum::NotFound) => {
                crate::file_store::SourceFile::publish(None, path, &picture.bytes)?;
            }
            Err(error) => return Err(error.into()),
        }
        Ok(())
    }

    pub fn delete_picture(
        &mut self,
        page: Page,
        context: &PictureContext,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        ensure!(
            page.same_document_revision(context.source),
            "문서가 바뀌었습니다. 그림을 다시 선택해 주세요."
        );
        ensure!(
            context.picture.can_delete,
            "잠긴 그림은 삭제할 수 없습니다."
        );
        let info = self.feature_document(page, stop)?;
        self.begin_object_edit_at(&info, context.edit_start.as_ref(), stop)?;
        self.edit_command(json!({"op":"executeCommand","command":{"command":"deletePictureObject","picture":context.picture.address}}), stop)?;
        self.preferred_x = None;
        self.editor_receipt(page.index, false, stop)
    }

    pub fn delete_table(&mut self, page: Page, stop: &AtomicBool) -> Result<EditReceipt> {
        let current = self.table_properties(page, stop)?;
        ensure!(
            current.table.can_delete,
            "잠긴 표 또는 보호된 개체가 있는 표는 삭제할 수 없습니다."
        );
        let focus = current.selection.focus;
        self.edit_command(json!({"op":"executeCommand","command":{"command":"deleteTableObject","position":focus}}), stop)?;
        self.preferred_x = None;
        self.editor_receipt(page.index, false, stop)
    }

    pub fn resize_picture(
        &mut self,
        displayed: Page,
        context: &PictureContext,
        width: u32,
        height: u32,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        ensure!(
            displayed.same_document_revision(context.source),
            "문서가 바뀌었습니다. 그림 속성을 다시 열어 주세요."
        );
        let info = self.feature_document(displayed, stop)?;
        ensure!(
            context.picture.can_resize
                && (1..=context.maximum).contains(&width)
                && (1..=context.maximum).contains(&height),
            "그림 크기를 변경할 수 없습니다."
        );
        let old = &context.picture.properties;
        if width == old.width && height == old.height {
            return self.editor_receipt(displayed.index, false, stop);
        }
        self.begin_object_edit_at(&info, context.edit_start.as_ref(), stop)?;
        self.edit_object_command(displayed, json!({"command":"resizePictureObject","picture":context.picture.address,"width":width,"height":height}), stop)
    }

    fn begin_object_edit(
        &mut self,
        info: &EditorInfo,
        sheet: u32,
        stop: &AtomicBool,
    ) -> Result<()> {
        if info.selection.is_none() {
            let setup = self.current(json!({"op":"pageSetup","page": sheet}), stop)?;
            check_target(&setup, "pageSetup", info.document.target)?;
            let start: super::Position =
                serde_json::from_value(setup["pageSetup"]["startPosition"].clone())
                    .context("개체를 편집할 본문 위치를 찾을 수 없습니다.")?;
            self.begin_object_edit_at(info, Some(&start), stop)?;
        }
        Ok(())
    }

    fn begin_object_edit_at(
        &mut self,
        info: &EditorInfo,
        start: Option<&super::Position>,
        stop: &AtomicBool,
    ) -> Result<()> {
        if info.selection.is_none() {
            let start = start.context("개체를 편집할 본문 위치가 없습니다.")?;
            self.edit_command(
                json!({"op":"beginEdit","selection":{"anchor":start,"focus":start}}),
                stop,
            )?;
        }
        Ok(())
    }

    fn section_edit_start(
        &self,
        info: &EditorInfo,
        section: u32,
        stop: &AtomicBool,
    ) -> Result<Option<super::Position>> {
        let reply = self.current(json!({"op":"pageSetup","section":section}), stop)?;
        check_target(&reply, "pageSetup", info.document.target)?;
        let setup = &reply["pageSetup"];
        ensure!(
            setup["section"].as_u64() == Some(section.into()),
            "개체의 구역이 바뀌었습니다."
        );
        let position: Option<super::Position> =
            serde_json::from_value(setup["startPosition"].clone())?;
        ensure!(
            position
                .as_ref()
                .is_none_or(|p| p.section == section && p.cell_path.is_empty()),
            "개체를 편집할 본문 위치가 올바르지 않습니다."
        );
        Ok(position)
    }

    pub fn object_capabilities(&self) -> Result<ObjectCapabilities> {
        let reply = self.api.response(unsafe { (self.api.capabilities)() })?;
        Ok(serde_json::from_value(reply)?)
    }

    pub fn change_character_appearance(
        &mut self,
        page: Page,
        appearance: CharacterAppearance,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        use CharacterAppearance as Appearance;
        let capabilities = self.object_capabilities()?;
        let (key, value) = match appearance {
            Appearance::Italic | Appearance::Underline | Appearance::Strikethrough => {
                ensure!(
                    capabilities.character_decoration_formatting,
                    "이 Native 라이브러리는 글자 장식을 지원하지 않습니다."
                );
                let style = self.formatting(page, stop)?;
                let (key, current) = match appearance {
                    Appearance::Italic => ("italic", style.italic),
                    Appearance::Underline => ("underline", style.underline),
                    Appearance::Strikethrough => ("strikethrough", style.strikethrough),
                    _ => unreachable!(),
                };
                let current = current.context("현재 글자 장식을 읽을 수 없습니다.")?;
                (key, json!(current != FormattingValue::Uniform(true)))
            }
            Appearance::FontFamily(name) => {
                ensure!(
                    capabilities.character_font_color_formatting,
                    "이 Native 라이브러리는 글꼴 변경을 지원하지 않습니다."
                );
                let trimmed = name.trim();
                ensure!(
                    (1..=64).contains(&trimmed.chars().count())
                        && !name.chars().any(char::is_control),
                    "1~64자의 글꼴 이름을 입력해 주세요."
                );
                ("fontName", json!(trimmed))
            }
            Appearance::TextColor(color) => {
                ensure!(
                    capabilities.character_font_color_formatting,
                    "이 Native 라이브러리는 글자색 변경을 지원하지 않습니다."
                );
                ("textColor", appearance_color(&color)?)
            }
            Appearance::Highlight(color) => {
                ensure!(
                    capabilities.character_highlight_formatting,
                    "이 Native 라이브러리는 형광펜 색 변경을 지원하지 않습니다."
                );
                ("shadeColor", appearance_color(&color)?)
            }
        };
        let info = self.feature_document(page, stop)?;
        ensure!(
            info.selection.is_some(),
            "서식을 적용할 본문이나 표의 셀을 클릭해 주세요."
        );
        let mut command = json!({"command": "formatCharacters"});
        command[key] = value;
        self.edit_object_command(page, command, stop)
    }

    pub fn create_table(
        &mut self,
        page: Page,
        rows: u16,
        columns: u16,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        let capabilities = self.object_capabilities()?;
        ensure!(
            capabilities.create_table,
            "이 Native 라이브러리는 표 삽입을 지원하지 않습니다."
        );
        ensure!(
            (1..=capabilities.max_create_table_rows).contains(&rows)
                && (1..=capabilities.max_create_table_columns).contains(&columns)
                && u32::from(rows) * u32::from(columns) <= capabilities.max_create_table_cells,
            "표의 행·열과 셀 수가 허용 범위를 벗어났습니다."
        );
        let info = self.feature_document(page, stop)?;
        let selection = insertion_selection(&info)?;
        ensure!(
            selection.focus.cell_path.is_empty() || capabilities.create_table_in_cell,
            "이 Native 라이브러리는 표 셀 안에 표를 삽입할 수 없습니다."
        );
        self.edit_object_command(
            page,
            json!({"command": "createTable", "rows": rows, "columns": columns}),
            stop,
        )
    }

    pub fn table_grid(&mut self, page: Page, stop: &AtomicBool) -> Result<TableGridContext> {
        let capabilities = self.object_capabilities()?;
        ensure!(
            capabilities.table_cell_selection && capabilities.table_grid_editing,
            "이 Native 라이브러리는 표의 행·열 편집을 지원하지 않습니다."
        );
        let info = self.feature_document(page, stop)?;
        let selection = info.selection.context("표의 셀을 클릭해 주세요.")?;
        ensure!(
            !selection.focus.cell_path.is_empty(),
            "표의 셀을 클릭해 주세요."
        );

        // A text selection can span paragraphs but row and column commands
        // always operate on the cell containing its focus.
        let mut response = self.current(
            json!({
                "op": "tableCellSelection", "fontGeneration": info.document.font_generation,
                "page": page.index, "focus": selection.focus
            }),
            stop,
        )?;
        check_target(&response, "tableCellSelection", info.document.target)?;
        ensure!(
            response["fontGeneration"].as_u64() == Some(info.document.font_generation)
                && response["page"].as_u64() == Some(u64::from(page.index)),
            "Native 표 응답의 문서 위치가 일치하지 않습니다."
        );
        let context: TableGridContext = serde_json::from_value(response["selection"].take())?;
        ensure!(
            context.selection.focus == selection.focus
                && context.selection.anchor == selection.focus
                && context.row_count > 0
                && context.column_count > 0,
            "Native 표의 행·열 또는 셀 위치가 일치하지 않습니다."
        );
        Ok(context)
    }

    pub fn table_properties(
        &mut self,
        page: Page,
        stop: &AtomicBool,
    ) -> Result<TablePropertyContext> {
        ensure!(
            self.object_capabilities()?.table_object_properties,
            "Native 표 속성을 지원하지 않습니다."
        );
        let info = self.feature_document(page, stop)?;
        let selection = info.selection.context("표의 셀을 클릭해 주세요.")?;
        let focus = &selection.focus;
        let [cell] = focus.cell_path.as_slice() else {
            anyhow::bail!("속성을 볼 본문 표의 셀을 클릭해 주세요.");
        };
        let caret = self.current(json!({"op": "caretRect", "position": focus}), stop)?;
        let caret_page = caret["caret"]["page"]
            .as_u64()
            .context("표의 셀 위치를 찾을 수 없습니다.")?;
        let mut reply = self.current(
            json!({"op": "tableObject", "position": focus, "page": caret_page}),
            stop,
        )?;
        check_target(&reply, "tableObject", info.document.target)?;
        ensure!(
            reply["page"].as_u64() == Some(caret_page),
            "Native 표의 쪽이 일치하지 않습니다."
        );
        let table: TableObject = serde_json::from_value(reply["table"].take())?;
        ensure!(
            table.address
                == BodyObjectAddress {
                    section: focus.section,
                    paragraph: focus.paragraph,
                    control: cell.control
                },
            "Native 표의 위치가 일치하지 않습니다."
        );
        Ok(TablePropertyContext {
            page,
            table,
            selection,
        })
    }

    pub fn set_table_properties(
        &mut self,
        page: Page,
        original: &TablePropertyContext,
        change: &TableChange,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        ensure!(
            page.same_document_revision(original.page),
            "문서가 바뀌었습니다. 표 속성을 다시 열어 주세요."
        );
        let current = self.table_properties(page, stop)?;
        ensure!(
            original.table.address == current.table.address,
            "선택한 표가 바뀌었습니다."
        );
        let Some(command) = change.command(&current.table)? else {
            return self.editor_receipt(page.index, false, stop);
        };
        // Table layout commands require a caret but keep the cell's text positions valid.
        let selection = current.selection;
        let ranged = selection.anchor != selection.focus;
        if ranged {
            self.edit_command(
                json!({"op":"setSelection", "selection":{
                    "anchor": selection.focus, "focus": selection.focus
                }}),
                stop,
            )?;
        }
        let edit = self.edit_command(json!({"op":"executeCommand","command":command}), stop);
        let restored = if ranged {
            self.edit_command(json!({"op":"setSelection", "selection":selection}), stop)
                .map(|_| ())
        } else {
            Ok(())
        };
        edit?;
        restored?;
        self.preferred_x = None;
        self.editor_receipt(page.index, true, stop)
    }

    pub fn edit_table_grid(
        &mut self,
        page: Page,
        action: TableGridAction,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        let context = self.table_grid(page, stop)?;
        ensure!(
            context.grid_editable,
            "중첩된 표나 보호된 표의 행·열은 변경할 수 없습니다."
        );
        ensure!(
            !matches!(action, TableGridAction::DeleteRow) || context.row_count > 1,
            "표의 마지막 행은 삭제할 수 없습니다."
        );
        ensure!(
            !matches!(action, TableGridAction::DeleteColumn) || context.column_count > 1,
            "표의 마지막 열은 삭제할 수 없습니다."
        );
        self.edit_object_command(
            page,
            json!({"command": "editTableGrid", "selection": context.selection, "action": action}),
            stop,
        )
    }

    pub fn insert_picture(
        &mut self,
        page: Page,
        path: &Path,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        let capabilities = self.object_capabilities()?;
        ensure!(
            capabilities.insert_picture,
            "이 Native 라이브러리는 그림 삽입을 지원하지 않습니다."
        );
        let info = self.feature_document(page, stop)?;
        let selection = insertion_selection(&info)?;
        ensure!(
            selection.focus.cell_path.is_empty() || capabilities.insert_picture_in_cell,
            "이 Native 라이브러리는 표 셀 안에 그림을 삽입할 수 없습니다."
        );
        let bytes = read_picture(path, capabilities.max_picture_bytes.min(MAX_PICTURE_BYTES))?;
        ensure!(!stop.load(Ordering::Relaxed), "그림 삽입을 취소했습니다.");
        let response = self.wait(self.api.send(json!({
            "op": "workerInsertPicture", "worker": self.handle, "target": info.document.target,
        }), &bytes)?, stop)?;
        ensure!(
            response["kind"] == "edited",
            "Native 그림 삽입 응답을 읽을 수 없습니다."
        );
        self.apply_outcome(&response)?;
        self.preferred_x = None;
        self.editor_receipt(page.index, true, stop)
    }

    pub fn insert_equation(
        &mut self,
        page: Page,
        script: &str,
        font_size: u32,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        let capabilities = self.object_capabilities()?;
        ensure!(
            capabilities.insert_equation,
            "이 Native 라이브러리는 수식 삽입을 지원하지 않습니다."
        );
        ensure!(
            !script.trim().is_empty() && script.len() <= capabilities.max_equation_script_bytes,
            "수식을 입력해 주세요. 수식 길이는 UTF-8 기준 최대 {}바이트입니다.",
            capabilities.max_equation_script_bytes
        );
        ensure!(
            (capabilities.min_equation_font_size..=capabilities.max_equation_font_size)
                .contains(&font_size),
            "수식 글자 크기가 허용 범위를 벗어났습니다."
        );
        let info = self.feature_document(page, stop)?;
        let selection = insertion_selection(&info)?;
        ensure!(
            selection.focus.cell_path.is_empty(),
            "수식을 넣을 본문 위치를 클릭해 주세요."
        );
        self.edit_object_command(
            page,
            json!({"command": "insertEquation", "script": script, "fontSize": font_size}),
            stop,
        )
    }

    fn edit_object_command(
        &mut self,
        page: Page,
        command: Value,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        self.edit_command(json!({"op": "executeCommand", "command": command}), stop)?;
        self.preferred_x = None;
        self.editor_receipt(page.index, true, stop)
    }
}

fn insertion_selection(info: &EditorInfo) -> Result<&Selection> {
    let selection = info
        .selection
        .as_ref()
        .context("개체를 넣을 문서 위치를 클릭해 주세요.")?;
    ensure!(
        selection.anchor == selection.focus,
        "개체를 넣을 한 지점을 클릭해 주세요."
    );
    Ok(selection)
}

fn appearance_color(color: &str) -> Result<Value> {
    let color = color.trim();
    ensure!(
        color
            .as_bytes()
            .split_first()
            .is_some_and(|(prefix, digits)| {
                *prefix == b'#' && digits.len() == 6 && digits.iter().all(u8::is_ascii_hexdigit)
            }),
        "색을 #RRGGBB 형식으로 입력해 주세요."
    );
    Ok(json!(color))
}

fn read_picture(path: &Path, limit: usize) -> Result<Vec<u8>> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)
        .context("그림 파일을 읽을 수 없습니다.")?;
    let metadata = file.metadata()?;
    ensure!(
        metadata.is_file() && (1..=limit as u64).contains(&metadata.len()),
        "일반 그림 파일만 열 수 있으며 크기는 최대 {limit}바이트입니다."
    );
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 == metadata.len(),
        "읽는 동안 그림 파일이 바뀌었습니다."
    );
    ensure!(
        bytes.starts_with(b"\x89PNG\r\n\x1a\n") || bytes.starts_with(b"\xff\xd8\xff"),
        "PNG 또는 JPEG 파일을 선택해 주세요."
    );
    Ok(bytes)
}

#[cfg(test)]
mod table_tests {
    use super::*;

    #[test]
    fn editing_one_margin_preserves_unmodified_legacy_values() {
        let table: TableObject = serde_json::from_value(json!({
            "address": {"section": 0, "paragraph": 6, "control": 1},
            "editable": true, "canResize": false, "rowCount": 2, "columnCount": 2,
            "properties": {
                "tableWidth": 40000, "tableHeight": 5000,
                "cellSpacing": 0, "pageBreak": 3, "repeatHeader": false,
                "paddingLeft": -32, "paddingRight": 0, "paddingTop": 0, "paddingBottom": 0,
                "outerLeft": 0, "outerRight": 0, "outerTop": 0, "outerBottom": 0
            }
        }))
        .unwrap();
        let mut layout = table.properties.layout.clone();
        assert!(
            TableChange::Layout(layout.clone())
                .command(&table)
                .unwrap()
                .is_none()
        );
        layout.outer_bottom = 72;
        let command = TableChange::Layout(layout.clone())
            .command(&table)
            .unwrap()
            .unwrap();
        assert_eq!(command["properties"], json!({"outerBottom": 72}));
        layout.outer_bottom = -1;
        assert!(TableChange::Layout(layout).command(&table).is_err());
        assert!(
            TableChange::Size {
                width: 45000,
                height: 5000
            }
            .command(&table)
            .is_err()
        );
    }
}
