use super::*;

#[derive(Clone)]
pub enum ObjectContext {
    Picture(PictureContext),
    Body(BodyObjectContext),
}

impl ObjectContext {
    pub fn menu_label(&self) -> &'static str {
        match self {
            Self::Picture(_) => "그림 속성…",
            Self::Body(context) => match context.object {
                BodyObject::Shape { .. } => "도형 속성…",
                BodyObject::Equation { .. } => "수식 속성…",
            },
        }
    }
}

#[derive(Clone, Deserialize)]
#[serde(
    tag = "kind",
    content = "properties",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum BodyObject {
    Shape {
        shape_type: ShapeType,
        width: u32,
        height: u32,
    },
    Equation {
        script: Option<String>,
        font_size: u32,
        width: u32,
        height: u32,
    },
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShapeType {
    Rectangle,
    Ellipse,
    Line,
}

impl ShapeType {
    pub fn name(self) -> &'static str {
        match self {
            Self::Rectangle => "사각형",
            Self::Ellipse => "타원",
            Self::Line => "선",
        }
    }
}

#[derive(Clone, Deserialize)]
struct ObjectHit {
    address: BodyObjectAddress,
    editable: bool,
    #[serde(flatten)]
    object: BodyObject,
}

#[derive(Clone)]
pub struct BodyObjectContext {
    source: Page,
    sheet: u32,
    address: BodyObjectAddress,
    pub editable: bool,
    pub object: BodyObject,
    pub limits: ObjectCapabilities,
}

#[derive(Clone)]
pub enum BodyObjectChange {
    Shape { width: u32, height: u32 },
    Equation { script: String, font_size: u32 },
}

impl BodyObjectContext {
    fn command(&self, change: BodyObjectChange) -> Result<Option<Value>> {
        ensure!(self.editable, "이 개체는 읽기 전용입니다.");
        let mut properties = serde_json::Map::new();
        let command = match (&self.object, change) {
            (
                BodyObject::Shape { width, height, .. },
                BodyObjectChange::Shape {
                    width: w,
                    height: h,
                },
            ) => {
                for (key, old, new) in [("width", *width, w), ("height", *height, h)] {
                    if old != new {
                        ensure!(
                            (self.limits.min_shape_size..=self.limits.max_shape_size)
                                .contains(&new),
                            "도형 크기가 허용 범위를 벗어났습니다."
                        );
                        properties.insert(key.into(), new.into());
                    }
                }
                json!({"command":"updateShapeObject","shape":self.address,"properties":properties})
            }
            (
                BodyObject::Equation {
                    script: Some(old),
                    font_size,
                    ..
                },
                BodyObjectChange::Equation {
                    script,
                    font_size: size,
                },
            ) => {
                if old != &script {
                    ensure!(
                        !script.trim().is_empty()
                            && script.len() <= self.limits.max_equation_script_bytes,
                        "수식을 입력해 주세요. 수식 길이는 UTF-8 기준 최대 {}바이트입니다.",
                        self.limits.max_equation_script_bytes
                    );
                    properties.insert("script".into(), script.into());
                }
                if *font_size != size {
                    ensure!(
                        (self.limits.min_equation_font_size..=self.limits.max_equation_font_size)
                            .contains(&size),
                        "수식 글자 크기가 허용 범위를 벗어났습니다."
                    );
                    properties.insert("fontSize".into(), size.into());
                }
                json!({"command":"updateEquationObject","equation":self.address,"properties":properties})
            }
            _ => anyhow::bail!("개체의 종류를 확인해 주세요."),
        };
        Ok((!properties.is_empty()).then_some(command))
    }
}

impl Worker {
    pub fn object_at(
        &mut self,
        source: Page,
        sheet: u32,
        x: f64,
        y: f64,
        limits: ObjectCapabilities,
        stop: &AtomicBool,
    ) -> Result<Option<ObjectContext>> {
        let info = self.feature_document(source, stop)?;
        let query = |request: Value, kind: &str| -> Result<Value> {
            let reply = self.current(request, stop)?;
            check_target(&reply, kind, info.document.target)?;
            ensure!(
                reply["fontGeneration"].as_u64() == Some(info.document.font_generation)
                    && reply["page"].as_u64() == Some(sheet.into()),
                "개체의 위치를 다시 확인해 주세요."
            );
            Ok(reply)
        };
        let selected_picture: Option<PictureAddress> = if limits.editable_object_at {
            let mut reply = query(
                json!({"op":"editableObjectAt","page":sheet,"x":x,"y":y}),
                "editableObject",
            )?;
            if let Some(hit) = serde_json::from_value::<Option<ObjectHit>>(reply["object"].take())?
            {
                return Ok(Some(ObjectContext::Body(BodyObjectContext {
                    source,
                    sheet,
                    address: hit.address,
                    editable: hit.editable,
                    object: hit.object,
                    limits,
                })));
            }
            let Some(address) = serde_json::from_value(reply["pictureAddress"].take())? else {
                return Ok(None);
            };
            Some(address)
        } else {
            None
        };
        if !limits.picture_object_properties {
            return Ok(None);
        }
        let request = match &selected_picture {
            Some(address) => json!({"op":"pictureObject","page":sheet,"address":address}),
            None => json!({"op":"pictureObjectAt","page":sheet,"x":x,"y":y}),
        };
        let mut reply = query(request, "pictureObject")?;
        let picture: Option<PictureObject> = serde_json::from_value(reply["picture"].take())?;
        if let Some(expected) = selected_picture {
            ensure!(
                picture.as_ref().is_some_and(|p| p.address == expected),
                "선택한 그림이 바뀌었습니다."
            );
        }
        let Some(mut picture) = picture else {
            return Ok(None);
        };
        let mut edit_start = None;
        if info.selection.is_none()
            && (picture.can_resize
                || (limits.delete_table_and_picture_objects && picture.can_delete))
        {
            // The original bytes are readable even when the section has no editable paragraph.
            edit_start = self
                .section_edit_start(&info, picture.address.section, stop)
                .ok()
                .flatten();
            if edit_start.is_none() {
                picture.can_resize = false;
                picture.can_delete = false;
            }
        }
        Ok(Some(ObjectContext::Picture(PictureContext {
            source,
            edit_start,
            picture,
            maximum: limits.max_picture_object_size,
        })))
    }

    pub fn change_body_object(
        &mut self,
        page: Page,
        context: &BodyObjectContext,
        change: BodyObjectChange,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        ensure!(
            page.same_document_revision(context.source),
            "문서가 바뀌었습니다. 개체 속성을 다시 열어 주세요."
        );
        let info = self.feature_document(page, stop)?;
        let Some(command) = context.command(change)? else {
            return self.editor_receipt(page.index, false, stop);
        };
        self.begin_object_edit(&info, context.sheet, stop)?;
        self.edit_object_command(page, command, stop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_libraries_keep_the_existing_picture_menu() {
        let caps: ObjectCapabilities =
            serde_json::from_value(json!({"pictureObjectProperties":true})).unwrap();
        assert!(caps.picture_object_properties);
        assert!(!caps.editable_object_at);
    }

    #[test]
    fn locked_or_oversized_equations_can_still_be_inspected() {
        let hit: ObjectHit = serde_json::from_value(json!({
            "kind":"equation","address":{"section":0,"paragraph":1,"control":0},
            "bounds":{"x":10,"y":20,"width":30,"height":40}, "editable":false,
            "properties":{"script":null,"fontSize":1100,"width":1400,"height":720}
        }))
        .unwrap();
        assert!(!hit.editable);
        assert!(matches!(
            hit.object,
            BodyObject::Equation {
                script: None,
                font_size: 1100,
                ..
            }
        ));
    }
}
