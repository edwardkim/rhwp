//! #7634: appended paragraph owns the character shape at the merge boundary.

use rhwp::model::{
    control::Control,
    image::Picture,
    paragraph::{CharShapeRef, Paragraph},
    shape::CommonObjAttr,
};

fn make_picture_control() -> Control {
    Control::Picture(Box::new(Picture {
        common: CommonObjAttr {
            treat_as_char: true,
            width: 5000,
            height: 5000,
            ..Default::default()
        },
        ..Default::default()
    }))
}

fn runs(para: &Paragraph) -> Vec<(u32, u32)> {
    para.char_shapes
        .iter()
        .map(|shape| (shape.start_pos, shape.char_shape_id))
        .collect()
}

fn shape(start_pos: u32, char_shape_id: u32) -> CharShapeRef {
    CharShapeRef {
        start_pos,
        char_shape_id,
    }
}

#[test]
fn controls_only_merge_drops_the_stale_end_shape() {
    let mut head = Paragraph {
        char_count: 25,
        controls: (0..3).map(|_| make_picture_control()).collect(),
        ctrl_data_records: vec![None; 3],
        char_shapes: vec![shape(0, 11), shape(24, 49)],
        has_para_text: true,
        ..Default::default()
    };
    let cover = Paragraph {
        char_count: 17,
        controls: (0..2).map(|_| make_picture_control()).collect(),
        ctrl_data_records: vec![None; 2],
        char_shapes: vec![shape(0, 22)],
        has_para_text: true,
        ..Default::default()
    };

    head.merge_from(&cover);
    assert_eq!(runs(&head), vec![(0, 11), (24, 22)]);
    assert_eq!(head.controls.len(), 5);
}

#[test]
fn added_text_uses_its_first_shape_at_the_join() {
    let mut head = Paragraph {
        text: "가".into(),
        char_count: 2,
        char_offsets: vec![0],
        char_shapes: vec![shape(0, 11), shape(1, 49)],
        has_para_text: true,
        ..Default::default()
    };
    let tail = Paragraph {
        text: "나다".into(),
        char_count: 3,
        char_offsets: vec![0, 1],
        // 오래된 원본의 첫 ref는 시작 위치보다 뒤에 저장될 수 있다.
        char_shapes: vec![shape(1, 22), shape(1, 33)],
        has_para_text: true,
        ..Default::default()
    };
    assert_eq!(tail.char_shape_id_at(0), Some(22));
    assert_eq!(tail.char_shape_id_at(1), Some(33));

    head.merge_from(&tail);
    assert_eq!(head.text, "가나다");
    assert_eq!(runs(&head), vec![(0, 11), (1, 22), (2, 33)]);
    assert_eq!(head.char_shape_id_at(1), Some(22));
    assert_eq!(head.char_shape_id_at(2), Some(33));
}

#[test]
fn added_text_without_shapes_preserves_the_inherited_shape() {
    let mut head = Paragraph {
        text: "가".into(),
        char_count: 2,
        char_offsets: vec![0],
        char_shapes: vec![shape(0, 11), shape(1, 49)],
        has_para_text: true,
        ..Default::default()
    };
    let tail = Paragraph {
        text: "나".into(),
        char_count: 2,
        char_offsets: vec![0],
        has_para_text: true,
        ..Default::default()
    };
    head.merge_from(&tail);
    assert_eq!(runs(&head), vec![(0, 11), (1, 49)]);
    assert_eq!(head.char_shape_id_at(1), Some(49));
}
