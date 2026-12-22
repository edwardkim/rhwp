//! Issue #2225: 그림 미지정 placeholder 컨텍스트 분기.
//!
//! 한컴 동작(작업지시자 확인): 편집기 = 점선 테두리 + 그림-없음 아이콘으로
//! 정보 제공 / 인쇄·인쇄 등가 출력 = 미출력.
//!
//! 재현: 36389312 결재문서 "심볼" 필드(그림 bin_id=0 미지정, 외부 경로 없음).
//! 정정: layout 이 미지정 그림을 Placeholder(MissingPicture) 노드로 방출 —
//! web_canvas(편집 뷰) = 편집기식 표시 / svg·skia(export) = 무방출.

#[cfg(feature = "native-skia")]
use rhwp::renderer::render_tree::BoundingBox;
use rhwp::renderer::render_tree::{PlaceholderKind, RenderNode, RenderNodeType};
use std::fs;
use std::path::Path;
#[cfg(feature = "native-skia")]
use std::process::Command;

const SAMPLE: &str =
    "samples/hwpx/opengov/36389312_결재문서본문_특정소방대상물 화재발생 알림(화재번호 2026-177).hwpx";

fn count_kinds(n: &RenderNode, missing: &mut usize, images: &mut usize) {
    match &n.node_type {
        RenderNodeType::Placeholder(ph) if ph.kind == PlaceholderKind::MissingPicture => {
            *missing += 1;
        }
        RenderNodeType::Image(_) => *images += 1,
        _ => {}
    }
    for c in &n.children {
        count_kinds(c, missing, images);
    }
}

#[cfg(feature = "native-skia")]
fn missing_picture_bbox(node: &RenderNode) -> Option<BoundingBox> {
    match &node.node_type {
        RenderNodeType::Placeholder(ph) if ph.kind == PlaceholderKind::MissingPicture => {
            Some(node.bbox)
        }
        _ => node.children.iter().find_map(missing_picture_bbox),
    }
}

#[test]
fn issue_2225_missing_picture_placeholder_split() {
    let repo_root = env!("CARGO_MANIFEST_DIR");
    let p = Path::new(repo_root).join(SAMPLE);
    let doc =
        rhwp::wasm_api::HwpDocument::from_bytes(&fs::read(&p).unwrap()).expect("parse 36389312");
    let tree = doc.build_page_render_tree(0).expect("render p1");

    // 1) 렌더 트리: 미지정 그림 → MissingPicture placeholder (수정 전: 회색 Image).
    let (mut missing, mut images) = (0usize, 0usize);
    count_kinds(&tree.root, &mut missing, &mut images);
    assert!(
        missing >= 1,
        "MissingPicture placeholder 부재 (미지정 '심볼' 필드) — #2225 회귀"
    );
    // 2) 정상 그림(로고 bin_id=1 등)은 Image 노드 유지.
    assert!(images >= 1, "정상 그림 Image 노드가 사라짐 — #2225 과억제");

    // 3) export SVG(인쇄 등가): placeholder 회색 박스 무방출.
    let svg = doc.render_page_svg_native(0).expect("svg p1");
    assert!(
        !svg.contains("#f0f0f0"),
        "export SVG 에 미지정 placeholder 회색 박스가 방출됨 — #2225 회귀"
    );
    // 정상 그림 이미지는 방출 유지.
    assert!(svg.contains("<image"), "export SVG 에서 정상 그림이 사라짐");
}

#[cfg(feature = "native-skia")]
#[test]
fn issue_2225_export_png_defaults_to_screen_skia_profile() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let sample_path = repo_root.join(SAMPLE);
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    let output_root =
        std::env::temp_dir().join(format!("rhwp-issue-2225-{}-{nonce}", std::process::id()));
    let default_dir = output_root.join("default");
    let screen_dir = output_root.join("screen");

    let default_output = Command::new(rhwp_bin())
        .arg("export-png")
        .arg(&sample_path)
        .args(["--page", "0", "--output"])
        .arg(&default_dir)
        .output()
        .expect("run default export-png");
    assert!(
        default_output.status.success(),
        "default export-png failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&default_output.stdout),
        String::from_utf8_lossy(&default_output.stderr)
    );

    let screen_output = Command::new(rhwp_bin())
        .arg("export-png")
        .arg(&sample_path)
        .args(["--page", "0", "--output"])
        .arg(&screen_dir)
        .args(["--profile", "screen"])
        .output()
        .expect("run screen export-png");
    assert!(
        screen_output.status.success(),
        "screen export-png failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&screen_output.stdout),
        String::from_utf8_lossy(&screen_output.stderr)
    );

    let file_name = format!(
        "{}.png",
        sample_path
            .file_stem()
            .and_then(|value| value.to_str())
            .expect("UTF-8 sample stem")
    );
    let default_image = image::open(default_dir.join(&file_name))
        .expect("decode default PNG")
        .to_rgba8();
    let screen_image = image::open(screen_dir.join(&file_name))
        .expect("decode screen PNG")
        .to_rgba8();
    assert_eq!(default_image.dimensions(), screen_image.dimensions());
    let _ = fs::remove_dir_all(&output_root);

    // 편집용 표시는 바탕을 채우지 않고 회색 점선 테두리·회색 아이콘 윤곽·붉은 사선만 그린다.
    let doc = rhwp::wasm_api::HwpDocument::from_bytes(&fs::read(&sample_path).unwrap()).unwrap();
    let bbox = missing_picture_bbox(&doc.build_page_render_tree(0).unwrap().root)
        .expect("MissingPicture placeholder");
    let (left, top) = (bbox.x as u32, bbox.y as u32);
    let (right, bottom) = (
        (bbox.x + bbox.width).ceil() as u32,
        (bbox.y + bbox.height).ceil() as u32,
    );
    let count_marks = |image: &image::RgbaImage| {
        let (mut frame, mut icon, mut slash, mut ink) = (0usize, 0usize, 0usize, 0usize);
        for (x, y) in (top..bottom).flat_map(|y| (left..right).map(move |x| (x, y))) {
            let [r, g, b, _] = image.get_pixel(x, y).0;
            let on_frame = x < left + 2 || y < top + 2 || x + 2 >= right || y + 2 >= bottom;
            ink += usize::from(r.min(g).min(b) < 250);
            if r > g.saturating_add(64) && r > b.saturating_add(64) {
                slash += 1;
            } else if r < 0xD8 && r.abs_diff(g) <= 4 && r.abs_diff(b) <= 4 {
                *(if on_frame { &mut frame } else { &mut icon }) += 1;
            }
        }
        (frame, icon, slash, ink)
    };
    let marks = count_marks(&default_image);
    assert_eq!(
        marks,
        count_marks(&screen_image),
        "default export-png did not match the explicit screen profile"
    );
    let (frame, icon, slash, ink) = marks;
    assert!(
        frame > 0 && icon > 0 && slash > 0,
        "export-png did not emit the missingPicture editor visual: {marks:?}"
    );
    let area = ((right - left) * (bottom - top)) as usize;
    assert!(
        ink < area / 2,
        "missingPicture editor visual filled its box: {marks:?} of {area}"
    );
}

/// [#3289] 아카이브 실행 시 컴파일타임 경로는 빌드 러너 전용이므로,
/// nextest가 런타임에 재매핑해 주입하는 CARGO_BIN_EXE_rhwp를 우선한다.
fn rhwp_bin() -> String {
    std::env::var("CARGO_BIN_EXE_rhwp").unwrap_or_else(|_| env!("CARGO_BIN_EXE_rhwp").to_string())
}
