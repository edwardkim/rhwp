//! 검사 유형: 관계형·고정형.
//! 주석 갱신 2027-01-02T15:23:15+09:00. 새 파일.
//! 2027-01-02 한글 독립 Print(주 문서 2024), 96 DPI, 2px 보정 전 실루엣 일치율(Native / fresh WASM).
//! text-below-topbottom-objects 4쪽 전쪽 최저 99.23/99.27%.
//! 1쪽 99.37/99.39% · 2쪽 99.59/99.60% · 3쪽 99.23/99.27% · 4쪽 99.52/99.56%
//! exambank_math_equations_min.hwpx 1쪽(한글 2024) 전쪽 최저 100.00/100.00%. 모든 쪽이 100%다.
//! 143E433F503322BD33.hwpx 1쪽(한글 2020) 전쪽 최저 99.77/99.71%.
//! 1쪽 99.77/99.71%
//! kgs-paper-template-dummy.hwp 3쪽(한글 2024) 전쪽 최저 98.50/98.22%.
//! 1쪽 98.50/98.22% · 2쪽 98.94/98.52% · 3쪽 99.96/99.88%
//! multiline_tac_picture_para_topandbottom_offset_above.hwp 1쪽(한글 2020) 전쪽 최저 100.00/100.00%. 모든 쪽이 100%다.
//! multiline_tac_picture_para_topandbottom_offset_below.hwp 1쪽(한글 2020) 전쪽 최저 100.00/100.00%. 모든 쪽이 100%다.
//! pic2.hwpx 2쪽(한글 2024) 전쪽 최저 100.00/99.96%.
//! 1쪽 100.00/99.96%
//! 인쇄본은 pdf/, 쪽별 원값은 mydocs/pr/assets/text-below-topbottom-objects/ 참조.
//!
//! 글이 있는 문단에 자리차지 그림·도형·수식을 넣었을 때 글줄과 개체가 편집 화면, 저장한 뒤
//! 다시 연 HWP·HWPX에서 한글과 같은 자리에 놓이는지 본다. 기대값은 같은 문서를 한글 2024로 인쇄해 잰 글줄 위와
//! 개체 위(px, 96dpi)다.

use rhwp::wasm_api::HwpDocument;

const TWO_LINES: &str =
    "가나다라 마바사 아자차카 타파하 거너더러 머버서 어저처커 터퍼허 고노도로 모보소 오조초코 \
                         토포호 구누두루 무부수 우주추쿠 투푸후";

/// 문단에 넣을 개체. `at`은 글자 위치이고 높이·오프셋은 HWPUNIT이다. 너비는 모두 9000이다.
enum Object {
    Picture {
        at: usize,
        height: u32,
        offset: u32,
        left: u32,
        margins: (u32, u32),
    },
    Shape {
        at: usize,
    },
    Equation {
        at: usize,
    },
    /// 속성을 더 바꾼 그림. 높이는 HWPUNIT이다.
    PictureWith {
        at: usize,
        height: u32,
        props: &'static str,
    },
}

fn picture_with(at: usize, height: u32, props: &'static str) -> Object {
    Object::PictureWith { at, height, props }
}

fn picture(at: usize, offset: u32) -> Object {
    Object::Picture {
        at,
        height: 4500,
        offset,
        left: 0,
        margins: (0, 0),
    }
}

/// 글 두 줄짜리 문단 하나와 그 다음 문단.
struct Case {
    objects: Vec<Object>,
    spaced: bool,
    /// 첫 줄, 둘째 줄, 다음 문단의 위.
    lines: [f64; 3],
    /// 개체의 위.
    object_tops: Vec<f64>,
}

fn control_index(result: &str) -> usize {
    let result: serde_json::Value = serde_json::from_str(result).unwrap();
    result["controlIdx"].as_u64().unwrap() as usize
}

fn place(doc: &mut HwpDocument, para: usize, object: &Object) {
    if let Object::PictureWith { at, height, props } = *object {
        let base = Object::Picture {
            at,
            height,
            offset: 0,
            left: 0,
            margins: (0, 0),
        };
        let index = place_object(doc, para, &base);
        doc.set_picture_properties_native(0, para, index, props)
            .unwrap();
    } else {
        place_object(doc, para, object);
    }
}

/// 개체를 넣고 컨트롤 번호를 돌려준다.
fn place_object(doc: &mut HwpDocument, para: usize, object: &Object) -> usize {
    let props = |offset: u32, left: u32, margins: (u32, u32)| {
        serde_json::json!({
            "treatAsChar": false, "textWrap": "TopAndBottom", "vertRelTo": "Para", "horzRelTo": "Para",
            "vertOffset": offset, "horzOffset": left,
            "outerMarginTop": margins.0, "outerMarginBottom": margins.1,
        })
        .to_string()
    };
    match *object {
        Object::Picture {
            at,
            height,
            offset,
            left,
            margins,
        } => {
            let result = doc
                .insert_picture_native(
                    0,
                    para,
                    at,
                    &[],
                    include_bytes!("../../assets/logo/logo-16.png"),
                    9000,
                    height,
                    16,
                    16,
                    "png",
                    "",
                    None,
                    None,
                )
                .unwrap();
            let index = control_index(&result);
            doc.set_picture_properties_native(0, para, index, &props(offset, left, margins))
                .unwrap();
            index
        }
        Object::Shape { at } => {
            let result = doc
                .create_shape_control_native(
                    0,
                    para,
                    at,
                    9000,
                    4500,
                    0,
                    0,
                    false,
                    "TopAndBottom",
                    "rectangle",
                    false,
                    false,
                    &[],
                )
                .unwrap();
            let index = control_index(&result);
            doc.set_shape_properties_native(0, para, index, &props(0, 0, (0, 0)))
                .unwrap();
            index
        }
        Object::Equation { at } => {
            let result = doc
                .insert_equation_native(0, para, at, "a over b", 1000, 0)
                .unwrap();
            let index = control_index(&result);
            doc.set_equation_properties_native(0, para, index, None, None, &props(0, 0, (0, 0)))
                .unwrap();
            index
        }
        Object::PictureWith { .. } => unreachable!("그림을 넣은 뒤 속성을 바꾼다"),
    }
}

fn line_tops(doc: &HwpDocument, page: u32) -> Vec<f64> {
    let layout: serde_json::Value =
        serde_json::from_str(&doc.get_page_text_layout_native(page).unwrap()).unwrap();
    let mut tops: Vec<f64> = layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|run| !run["text"].as_str().unwrap().trim().is_empty())
        .map(|run| run["y"].as_f64().unwrap())
        .collect();
    tops.sort_by(f64::total_cmp);
    tops.dedup_by(|a, b| (*a - *b).abs() < 3.0);
    tops
}

fn object_tops(doc: &HwpDocument, page: u32) -> Vec<f64> {
    let layout: serde_json::Value =
        serde_json::from_str(&doc.get_page_control_layout_native(page).unwrap()).unwrap();
    let mut tops: Vec<f64> = layout["controls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|control| control["y"].as_f64().unwrap())
        .collect();
    tops.sort_by(f64::total_cmp);
    tops
}

fn assert_tops(screen: &str, kind: &str, drawn: &[f64], expected: &[f64]) {
    let close = drawn.len() == expected.len()
        && drawn.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1.0);
    assert!(
        close,
        "{screen} {kind}\n rhwp {drawn:.1?}\n 한글 {expected:.1?}"
    );
}

fn check(cases: &[Case]) {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "앞문단").unwrap();
    doc.split_paragraph_native(0, 0, 3, None).unwrap();
    let mut lines = vec![132.3];
    let mut objects = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let para = 1 + index * 2;
        doc.insert_text_native(0, para, 0, TWO_LINES).unwrap();
        doc.split_paragraph_native(0, para, TWO_LINES.chars().count(), None)
            .unwrap();
        doc.insert_text_native(0, para + 1, 0, "다음").unwrap();
        doc.split_paragraph_native(0, para + 1, 2, None).unwrap();
        if case.spaced {
            doc.apply_para_format_native(0, para, r#"{"spacingBefore":2000,"spacingAfter":1400}"#)
                .unwrap();
        }
        for object in &case.objects {
            place(&mut doc, para, object);
        }
        lines.extend(case.lines);
        objects.extend(&case.object_tops);
    }
    objects.sort_by(f64::total_cmp);

    for (screen, doc) in screens(doc) {
        assert_tops(screen, "글줄", &line_tops(&doc, 0), &lines);
        assert_tops(screen, "개체", &object_tops(&doc, 0), &objects);
    }
}

/// 편집 화면과, 저장한 뒤 다시 연 HWP·HWPX.
fn screens(doc: HwpDocument) -> [(&'static str, HwpDocument); 3] {
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    [
        ("편집 화면", doc),
        ("HWP로 다시 열기", hwp),
        ("HWPX로 다시 열기", hwpx),
    ]
}

/// 한 줄 문단 `filler`개 뒤에 문단을 차례로 넣은 문서.
fn after_filler(filler: usize, paragraphs: &[(&str, Option<Object>, bool)]) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    let mut append = |para: usize, text: &str| {
        doc.insert_text_native(0, para, 0, text).unwrap();
        doc.split_paragraph_native(0, para, text.chars().count(), None)
            .unwrap();
    };
    for para in 0..filler {
        append(para, "채움");
    }
    for (index, (text, _, _)) in paragraphs.iter().enumerate() {
        append(filler + index, text);
    }
    for (index, (_, object, spaced)) in paragraphs.iter().enumerate() {
        let para = filler + index;
        if *spaced {
            doc.apply_para_format_native(0, para, r#"{"spacingBefore":2000,"spacingAfter":1400}"#)
                .unwrap();
        }
        if let Some(object) = object {
            place(&mut doc, para, object);
        }
    }
    doc
}

fn small_picture(at: usize, left: u32) -> Object {
    Object::Picture {
        at,
        height: 3000,
        offset: 0,
        left,
        margins: (0, 0),
    }
}

/// 첫 줄에 달린 개체. 문단 위 간격이 있으면 개체는 간격 앞 문단 상단에 놓인다.
#[test]
fn objects_on_the_first_line_push_both_lines() {
    check(&[
        Case {
            objects: vec![picture(2, 0)],
            spaced: true,
            lines: [213.7, 235.1, 265.6],
            object_tops: vec![153.7],
        },
        Case {
            objects: vec![picture(2, 0)],
            spaced: true,
            lines: [347.0, 368.3, 398.9],
            object_tops: vec![287.0],
        },
        Case {
            objects: vec![Object::Picture {
                at: 2,
                height: 4500,
                offset: 0,
                left: 0,
                margins: (600, 900),
            }],
            spaced: false,
            lines: [500.1, 521.4, 542.8],
            object_tops: vec![428.1],
        },
        Case {
            objects: vec![picture(2, 0), small_picture(20, 20000)],
            spaced: false,
            lines: [624.0, 645.2, 666.6],
            object_tops: vec![564.0, 564.0],
        },
        Case {
            objects: vec![Object::Equation { at: 2 }],
            spaced: false,
            lines: [717.8, 739.2, 760.5],
            object_tops: vec![687.8],
        },
    ]);
}

/// 「쪽 영역 안으로 제한」을 켜든 끄든 그림과 겹치는 줄은 그림 아래로 내려간다.
#[test]
fn the_page_area_limit_does_not_change_which_lines_move() {
    let tops = |restrict: &str| {
        let mut doc = HwpDocument::create_empty();
        doc.create_blank_document_native().unwrap();
        doc.insert_text_native(0, 0, 0, TWO_LINES).unwrap();
        for object in [picture(2, 0), small_picture(20, 20000)] {
            let index = place_object(&mut doc, 0, &object);
            doc.set_picture_properties_native(0, 0, index, restrict)
                .unwrap();
        }
        screens(doc).map(|(_, doc)| (line_tops(&doc, 0), object_tops(&doc, 0)))
    };
    let limited = tops(r#"{"restrictInPage":true}"#);
    let free = tops(r#"{"restrictInPage":false}"#);
    for ((lines, objects), (free_lines, free_objects)) in limited.iter().zip(&free) {
        assert!(
            lines[0] - objects[0] > 59.0,
            "첫 줄이 그림 아래로 내려가야 한다: {lines:.1?} {objects:.1?}"
        );
        assert_tops("제한 끔", "글줄", free_lines, lines);
        assert_tops("제한 끔", "개체", free_objects, objects);
    }
}

/// 둘째 줄에 달리거나 오프셋이 있는 개체는 겹치는 줄만 아래로 민다.
#[test]
fn objects_below_the_first_line_push_only_the_lines_they_meet() {
    check(&[
        Case {
            objects: vec![picture(80, 0)],
            spaced: false,
            lines: [153.8, 235.1, 256.4],
            object_tops: vec![175.1],
        },
        Case {
            objects: vec![picture(80, 1500)],
            spaced: false,
            lines: [277.6, 299.1, 379.0],
            object_tops: vec![319.0],
        },
        Case {
            objects: vec![picture(2, 2500)],
            spaced: true,
            lines: [413.5, 493.4, 524.1],
            object_tops: vec![433.4],
        },
        Case {
            objects: vec![Object::Shape { at: 2 }],
            spaced: false,
            lines: [605.3, 626.7, 647.9],
            object_tops: vec![545.3],
        },
    ]);
}

/// 뒤 줄에 달린 개체는 앞 줄이 밀린 뒤의 끝에서 자리를 잰다.
#[test]
fn an_object_on_a_later_line_starts_where_the_previous_line_ends() {
    check(&[
        Case {
            objects: vec![picture(80, 0)],
            spaced: true,
            lines: [167.2, 248.4, 279.1],
            object_tops: vec![188.4],
        },
        Case {
            objects: vec![picture(80, 1500)],
            spaced: true,
            lines: [313.6, 335.0, 414.9],
            object_tops: vec![354.9],
        },
        Case {
            objects: vec![Object::Equation { at: 80 }],
            spaced: false,
            lines: [436.2, 487.5, 508.7],
            object_tops: vec![457.5],
        },
        Case {
            objects: vec![picture(2, 0), small_picture(80, 0)],
            spaced: false,
            lines: [589.9, 651.3, 672.6],
            object_tops: vec![529.9, 611.3],
        },
    ]);
}

/// 겹침을 허용하지 않는 개체가 같은 자리를 가리키면 뒤 개체가 앞 개체 아래로 내려가고 글줄은 그 아래에서 시작한다.
/// 좌우 바깥 여백이 겹쳐도 같다. 한글은 그림의 투명한 테두리를 잘라 인쇄하므로, 그림의 위는 인쇄본에서 그 아래 글줄
/// 위에서 개체 높이를 뺀 값이다.
#[test]
fn objects_at_the_same_place_stack_and_push_the_lines_below_all_of_them() {
    const MARGINS: &str = r#"{"outerMarginLeft":850,"outerMarginRight":850,"outerMarginTop":300,"outerMarginBottom":300}"#;
    const BESIDE: &str = r#"{"horzOffset":9000,"outerMarginLeft":850,"outerMarginRight":850,"outerMarginTop":300,"outerMarginBottom":300}"#;
    check(&[
        Case {
            objects: vec![picture(2, 0), small_picture(4, 0)],
            spaced: false,
            lines: [253.7, 275.1, 296.3],
            object_tops: vec![153.7, 213.7],
        },
        Case {
            objects: vec![picture(2, 0), Object::Shape { at: 4 }],
            spaced: false,
            lines: [437.5, 458.9, 480.1],
            object_tops: vec![317.5, 377.5],
        },
        Case {
            objects: vec![
                picture_with(2, 4500, MARGINS),
                picture_with(4, 3000, BESIDE),
            ],
            spaced: false,
            lines: [617.3, 638.7, 659.9],
            object_tops: vec![505.3, 573.3],
        },
        // 앞 줄에 든 그림의 띠를 뒷줄에 든 그림이 비켜 간다.
        Case {
            objects: vec![picture(2, 3000), small_picture(80, 0)],
            spaced: false,
            lines: [681.2, 702.6, 821.0],
            object_tops: vec![721.0, 781.0],
        },
    ]);
}

/// 한쪽이라도 겹침을 허용하거나, 가로로 비켜 있거나, 앞 개체 위에 들어가면 뒤 개체는 제자리에 놓인다. 가로 자리는
/// 기준이 달라도 실제로 놓이는 곳으로 견준다.
#[test]
fn objects_that_do_not_collide_keep_their_own_place() {
    check(&[
        Case {
            objects: vec![
                picture(2, 0),
                picture_with(4, 3000, r#"{"allowOverlap":true}"#),
            ],
            spaced: false,
            lines: [213.7, 235.1, 256.4],
            object_tops: vec![153.7, 153.7],
        },
        Case {
            objects: vec![
                picture(2, 0),
                picture_with(4, 3000, r#"{"horzAlign":"Right"}"#),
            ],
            spaced: false,
            lines: [337.6, 359.0, 380.2],
            object_tops: vec![277.6, 277.6],
        },
        Case {
            objects: vec![picture(2, 0), small_picture(4, 9000)],
            spaced: false,
            lines: [461.4, 482.8, 504.1],
            object_tops: vec![401.4, 401.4],
        },
        Case {
            objects: vec![picture(2, 3000), small_picture(4, 0)],
            spaced: false,
            lines: [625.3, 646.7, 667.9],
            object_tops: vec![525.3, 565.3],
        },
        // 용지 왼쪽에서 잰 그림은 문단 기준 그림과 가로로 겹친다.
        Case {
            objects: vec![
                picture_with(2, 4500, r#"{"horzRelTo":"Paper","horzOffset":9000}"#),
                small_picture(4, 0),
            ],
            spaced: false,
            lines: [789.1, 810.5, 831.7],
            object_tops: vec![689.1, 749.1],
        },
    ]);
}

/// 쪽 아래에 첫 줄까지만 들어가면 개체와 첫 줄은 남고 둘째 줄부터 다음 쪽으로 간다.
#[test]
fn a_paragraph_splits_below_the_line_its_object_pushed() {
    let doc = after_filler(
        31,
        &[
            (TWO_LINES, Some(picture(2, 0)), false),
            ("간격", None, false),
            (TWO_LINES, Some(picture(2, 0)), true),
            ("다음", None, false),
        ],
    );
    for (screen, doc) in screens(doc) {
        assert_eq!(doc.page_count(), 2, "{screen} 쪽 수");
        let first = line_tops(&doc, 0);
        assert_tops(
            screen,
            "1쪽 글줄",
            &first[31..],
            &[852.9, 874.4, 895.6, 976.8],
        );
        assert_tops(screen, "1쪽 개체", &object_tops(&doc, 0), &[793.6, 917.6]);
        assert_tops(screen, "2쪽 글줄", &line_tops(&doc, 1), &[132.4, 163.1]);
        assert_tops(screen, "2쪽 개체", &object_tops(&doc, 1), &[]);
    }
}

/// 개체는 쪽 아래에 들어가도 그 아래에 첫 줄이 들어가지 않으면 함께 다음 쪽 맨 위에서 시작한다.
#[test]
fn a_line_that_does_not_fit_below_its_object_takes_it_to_the_next_page() {
    let doc = after_filler(
        38,
        &[
            (TWO_LINES, Some(picture(2, 0)), false),
            ("다음", None, false),
        ],
    );
    for (screen, doc) in screens(doc) {
        assert_eq!(doc.page_count(), 2, "{screen} 쪽 수");
        assert_eq!(line_tops(&doc, 0).len(), 38, "{screen} 1쪽 줄 수");
        assert_tops(
            screen,
            "2쪽 글줄",
            &line_tops(&doc, 1),
            &[192.4, 213.7, 235.1],
        );
        assert_tops(screen, "2쪽 개체", &object_tops(&doc, 1), &[132.3]);
    }
}

/// 위·아래 캡션도 개체가 차지한 자리에 든다. 글줄은 캡션 아래에서 시작한다.
#[test]
fn captions_above_and_below_the_picture_push_the_lines_too() {
    let paragraphs: Vec<_> = [
        ("앞문단", None),
        (TWO_LINES, Some(picture(2, 0))),
        ("다음", None),
        (TWO_LINES, Some(picture(2, 0))),
        ("다음", None),
    ]
    .into_iter()
    .map(|(text, object)| (text, object, false))
    .collect();
    let mut doc = after_filler(0, &paragraphs);
    for (para, direction) in [(1, "Bottom"), (3, "Top")] {
        let props = serde_json::json!({
            "hasCaption": true, "captionDirection": direction, "captionSpacing": 850, "captionWidth": 8504,
        });
        doc.set_picture_properties_native(0, para, 0, &props.to_string())
            .unwrap();
    }
    for (screen, doc) in screens(doc) {
        assert_tops(
            screen,
            "글줄",
            &line_tops(&doc, 0),
            &[
                132.4, 225.0, 238.2, 259.7, 280.9, 302.2, 386.9, 408.1, 429.4,
            ],
        );
        assert_tops(screen, "개체", &object_tops(&doc, 0), &[153.7, 327.0]);
    }
}

/// 문단이 쪽 끝에서 나뉜 뒤의 쪽에서도 개체가 민 거리를 한 번만 더한다. 저장한 줄 위치는 앞 쪽에서 이어진다.
#[test]
fn objects_after_a_split_paragraph_push_the_lines_once() {
    let margins = Object::Picture {
        at: 2,
        height: 4500,
        offset: 0,
        left: 0,
        margins: (600, 900),
    };
    let objects = [
        (picture(2, 0), false),
        (picture(2, 0), true),
        (margins, false),
        (picture(2, 0), false),
        (Object::Equation { at: 2 }, false),
        (picture(80, 0), false),
        (picture(80, 1500), true),
        (Object::Shape { at: 2 }, false),
        (Object::Equation { at: 80 }, false),
        (picture(2, 0), false),
    ];
    let mut paragraphs = Vec::new();
    for (object, spaced) in objects {
        paragraphs.push(("제목", None, false));
        paragraphs.push((TWO_LINES, Some(object), spaced));
    }
    paragraphs.push(("끝", None, false));
    let mut doc = after_filler(30, &paragraphs);
    place(&mut doc, 37, &small_picture(20, 20000));
    place(&mut doc, 49, &small_picture(80, 0));
    for (screen, doc) in screens(doc) {
        assert_eq!(doc.page_count(), 3, "{screen}");
        assert_tops(
            screen,
            "1쪽 끝 글줄",
            &line_tops(&doc, 0)[30..],
            &[771.8, 853.0, 874.4, 895.7, 976.9],
        );
        assert_tops(
            screen,
            "2쪽 글줄",
            &line_tops(&doc, 1),
            &[
                132.5, 163.2, 264.4, 285.6, 307.0, 388.2, 409.5, 430.9, 482.0, 503.5, 524.7, 546.0,
                627.3, 648.6, 683.3, 704.5, 784.4, 865.6, 887.0, 908.3, 929.5, 980.8,
            ],
        );
        assert_tops(
            screen,
            "3쪽 글줄",
            &line_tops(&doc, 2),
            &[132.6, 213.9, 275.4, 296.6],
        );
    }
}

fn open(path: &str) -> HwpDocument {
    let path = format!("{}/samples/{path}", env!("CARGO_MANIFEST_DIR"));
    HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

/// 저장된 문서의 문단을 편집해도 개체와 뒤 문단은 한글이 놓은 자리에 남고, 저장해 다시 열어도 같다. 수식이 든
/// 문단이 이어지는 이 문서의 수식 간격은 한글 2024 인쇄에서도 96px이다.
#[test]
fn editing_a_stored_paragraph_keeps_the_following_objects_in_place() {
    let mut doc = open("hml/exambank_math_equations_min.hwpx");
    let opened = object_tops(&doc, 0);
    assert_tops("연 화면", "수식", &opened, &[143.6, 239.6, 335.6, 431.6]);
    doc.insert_text_native(0, 2, 0, "가").unwrap();
    for (screen, doc) in screens(doc) {
        assert_tops(screen, "수식", &object_tops(&doc, 0), &opened);
    }
}

/// 여러 줄 문단에 수식이나 책갈피를 넣어도 그 문단에 달린 자리차지 도형은 옮겨지지 않는다.
#[test]
fn inserting_into_a_paragraph_keeps_its_stored_shape_in_place() {
    for (name, equation, shape) in [("above", true, 228.7), ("below", false, 344.7)] {
        let mut doc = open(&format!(
            "issue8168/multiline_tac_picture_para_topandbottom_offset_{name}.hwp"
        ));
        if equation {
            doc.insert_equation_native(0, 0, 0, "x+y", 1000, 0).unwrap();
        } else {
            doc.add_bookmark_native(0, 0, 0, "b").unwrap();
        }
        for (screen, doc) in screens(doc) {
            let tops = object_tops(&doc, 0);
            assert_tops(screen, name, &tops[tops.len() - 1..], &[shape]);
        }
    }
}

/// 어울림 도형이나 그림이 든 문단에 수식을 넣으면 줄 폭과 줄 자리는 그대로이고, 저장해 다시 열어도 같다.
#[test]
fn inserting_beside_a_wrapping_object_keeps_the_lines() {
    for (sample, para) in [
        ("hwpx/143E433F503322BD33.hwpx", 1),
        ("hwpx/143E433F503322BD33.hwpx", 4),
        ("pic2.hwpx", 7),
    ] {
        let mut doc = open(sample);
        doc.insert_equation_native(0, para, 1, "a+b", 1000, 0)
            .unwrap();
        let [(_, edited), reopened @ ..] = screens(doc);
        for (screen, doc) in reopened {
            assert_eq!(doc.page_count(), edited.page_count(), "{sample} {screen}");
            for page in 0..edited.page_count() {
                assert_tops(
                    screen,
                    sample,
                    &line_tops(&doc, page),
                    &line_tops(&edited, page),
                );
            }
        }
    }
}

/// 개체가 다음 문단보다 아래에 놓이면 실제로 닿는 줄부터 개체 아래로 내려간다. 닿는 줄은 그 뒤 문단의 첫
/// 줄일 수도, 여러 줄 문단의 가운데 줄일 수도 있다. 다시 연 문서를 편집해도 같다.
#[test]
fn an_object_far_below_its_paragraph_pushes_the_first_line_it_meets() {
    let expected: [(u32, [f64; 13]); 4] = [
        (
            5200,
            [
                132.4, 163.8, 201.7, 292.4, 313.6, 335.0, 372.9, 411.0, 432.2, 453.5, 491.5, 529.4,
                567.4,
            ],
        ),
        (
            8000,
            [
                132.4, 163.8, 201.7, 239.8, 329.6, 351.0, 388.9, 426.9, 448.2, 469.5, 507.5, 545.4,
                583.4,
            ],
        ),
        (
            9600,
            [
                132.4, 163.8, 201.7, 239.8, 261.0, 351.0, 388.9, 426.9, 448.2, 469.5, 507.5, 545.4,
                583.4,
            ],
        ),
        (
            13000,
            [
                132.4, 163.8, 201.7, 239.8, 261.0, 282.2, 396.2, 434.1, 455.6, 476.8, 514.8, 552.6,
                590.8,
            ],
        ),
    ];
    for (offset, lines) in expected {
        let mut doc = HwpDocument::create_empty();
        doc.create_blank_document_native().unwrap();
        let long = "가나다라마바사 아자차카타파하 ".repeat(8);
        for para in 0..9 {
            if para > 0 {
                let end = doc.get_paragraph_length_native(0, para - 1).unwrap();
                doc.split_paragraph_native(0, para - 1, end, None).unwrap();
            }
            let text = match para {
                0 => "머리".to_string(),
                1 => "주인 ".to_string(),
                3 | 5 => format!("뒤{para} {long}"),
                _ => format!("뒤{para} "),
            };
            doc.insert_text_native(0, para, 0, &text).unwrap();
        }
        for para in 1..9 {
            doc.apply_para_format_native(0, para, r#"{"spacingBefore":1500,"spacingAfter":1000}"#)
                .unwrap();
        }
        let object = Object::Picture {
            at: 2,
            height: 4500,
            offset,
            left: 0,
            margins: (300, 400),
        };
        place(&mut doc, 1, &object);
        for (screen, mut doc) in screens(doc) {
            let name = format!("오프셋 {offset} {screen}");
            assert_tops(&name, "글줄", &line_tops(&doc, 0), &lines);
            doc.insert_text_native(0, 7, 0, "가").unwrap();
            assert_tops(&name, "편집한 글줄", &line_tops(&doc, 0), &lines);
        }
    }
}

/// 저장된 문서의 첫 문단을 편집해도, 문단 두 개 아래에 놓인 그림과 그 앞뒤 문단은 연 화면의 자리에 남는다.
#[test]
fn editing_elsewhere_keeps_the_lines_around_a_stored_object_far_below() {
    let mut doc = open("issue7282/kgs-paper-template-dummy.hwp");
    let (lines, objects) = (line_tops(&doc, 1), object_tops(&doc, 1));
    doc.insert_text_native(0, 0, 0, "가").unwrap();
    assert_tops("편집 화면", "글줄", &line_tops(&doc, 1), &lines);
    assert_tops("편집 화면", "개체", &object_tops(&doc, 1), &objects);
}

/// 개체가 든 문단의 앞 문단을 고쳐도 개체 아래 글은 개체 아래에 남는다. 이 문서는 줄 자리가 저장되지 않은
/// HWPX이고, 연 화면의 글줄 60개는 모두 한글 2024 인쇄본과 0.5px 안에서 같다.
#[test]
fn editing_the_paragraph_above_keeps_the_text_below_the_objects() {
    let open = || open("text-below-topbottom-objects/text-below-topbottom-objects.hwpx");
    let lines = |doc: &HwpDocument| -> Vec<Vec<f64>> {
        (0..doc.page_count())
            .map(|page| line_tops(doc, page))
            .collect()
    };
    let opened = lines(&open());
    assert_eq!(opened.iter().map(Vec::len).sum::<usize>(), 60);
    assert_tops(
        "연 화면",
        "첫 글줄",
        &opened[0][..4],
        &[132.3, 213.6, 234.9, 256.3],
    );

    let mut typed = open();
    typed.insert_text_native(0, 0, 0, "가").unwrap();
    for (screen, doc) in screens(typed) {
        for (drawn, expected) in lines(&doc).iter().zip(&opened) {
            assert_tops(screen, "글자를 넣은 글줄", drawn, expected);
        }
    }

    // 줄 하나가 늘면 개체와 글이 함께 그만큼 내려간다.
    let mut split = open();
    split.split_paragraph_native(0, 0, 0, None).unwrap();
    let [(_, edited), reopened @ ..] = screens(split);
    let edited = lines(&edited);
    assert_tops(
        "편집 화면",
        "엔터 뒤 글줄",
        &edited[0][..3],
        &[153.6, 234.9, 256.3],
    );
    for (screen, doc) in reopened {
        for (drawn, expected) in lines(&doc).iter().zip(&edited) {
            assert_tops(screen, "엔터 뒤 글줄", drawn, expected);
        }
    }
}
