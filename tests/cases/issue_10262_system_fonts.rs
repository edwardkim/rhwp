//! [#10262] 시스템 글꼴은 이미 연 파일 매핑으로 다시 열고, 매핑을 주지 않는 플랫폼의 사본 경로와 같은 화소를 그린다.
//! 검사만의 Fontconfig 목록을 쓰는 자식 프로세스에서 실행하므로 호스트에 설치된 글꼴에 기대지 않는다.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use rhwp::diagnostics::perf_counters::thread_skia_font_source_copies;
use rhwp::paint::{LayerNode, PageLayerTree, PaintOp};
use rhwp::renderer::render_tree::{BoundingBox, TextRunNode};
use rhwp::renderer::skia::{with_copied_font_programs, SkiaLayerRenderer};
use rhwp::renderer::TextStyle;

/// 서로 다른 스레드는 글꼴 cache를 공유하지 않는다. 그린 화소와 그동안 소유한 원본 사본 수를 돌려준다.
fn draw(requests: &[(&str, bool, bool)], supplied: &[Vec<u8>]) -> (Vec<Vec<u8>>, u64) {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let renderer = SkiaLayerRenderer::new()
                    .try_with_font_data(supplied)
                    .expect("검사용 공급 글꼴");
                let before = thread_skia_font_source_copies();
                let pages = requests
                    .iter()
                    .map(|&(family, bold, italic)| page(&renderer, family, bold, italic))
                    .collect();
                (pages, thread_skia_font_source_copies() - before)
            })
            .join()
            .unwrap()
    })
}

fn draw_with_copies(requests: &[(&str, bool, bool)]) -> (Vec<Vec<u8>>, u64) {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                with_copied_font_programs(|| {
                    let renderer = SkiaLayerRenderer::new();
                    let before = thread_skia_font_source_copies();
                    let pages = requests
                        .iter()
                        .map(|&(family, bold, italic)| page(&renderer, family, bold, italic))
                        .collect();
                    (pages, thread_skia_font_source_copies() - before)
                })
            })
            .join()
            .unwrap()
    })
}

fn page(renderer: &SkiaLayerRenderer, family: &str, bold: bool, italic: bool) -> Vec<u8> {
    let bounds = BoundingBox::new(30.0, 0.0, 100.0, 100.0);
    let run = TextRunNode {
        text: "A".into(),
        style: TextStyle {
            font_family: family.into(),
            font_size: 64.0,
            bold,
            italic,
            ..Default::default()
        },
        char_shape_id: None,
        para_shape_id: None,
        section_index: None,
        para_index: None,
        char_start: None,
        cell_context: None,
        is_para_end: false,
        is_line_break_end: false,
        rotation: 0.0,
        is_vertical: false,
        char_overlap: None,
        border_fill_id: 0,
        baseline: 78.0,
        field_marker: Default::default(),
        layout_positions: Some(vec![0.0, 64.0]),
        display_text: None,
    };
    let tree = PageLayerTree::new(
        160.0,
        110.0,
        LayerNode::leaf(bounds, None, vec![PaintOp::text_run(bounds, run)]),
    );
    let pixels = renderer
        .render_pixels_with_options(&tree, Default::default())
        .expect("공개 Native 화소");
    assert!(
        pixels.bytes.chunks_exact(4).any(|rgba| rgba[3] > 128),
        "{family}의 글자가 보인다"
    );
    pixels.bytes
}

#[test]
fn an_installed_family_draws_the_same_pixels_from_a_mapping_or_a_copy() {
    // 각 CI 운영체제의 실제 글꼴 관리자를 쓴다. macOS·Windows에서는 원래부터 사본 경로다.
    let installed: Vec<String> = skia_safe::FontMgr::default().family_names().collect();
    for family in ["Arial", "Helvetica", "DejaVu Sans", "Liberation Sans"] {
        if !installed.iter().any(|name| name == family) {
            continue;
        }
        let requests = [
            (family, false, false),
            (family, true, false),
            (family, false, true),
        ];
        assert!(
            draw(&requests, &[]).0 == draw_with_copies(&requests).0,
            "{family}"
        );
    }
}

#[cfg(target_os = "linux")]
mod fontconfig {
    use super::{draw, draw_with_copies};
    use std::path::{Path, PathBuf};

    const CHILD: &str = "RHWP_SYSTEM_FONT_MAPPING_CHILD";
    const CONTRACT: &[u8] =
        include_bytes!("../fixtures/native_font_family_names/family-contract.ttf");
    const COLLECTION: &[u8] = include_bytes!("../fixtures/fonts/RHWPNativeContainer.ttc");
    const HOST: &[u8] = include_bytes!("../fixtures/fonts/RHWPHostFixture-Regular.ttf");
    const KERNING: &[u8] = include_bytes!("../fixtures/fonts/RHWPExactKerningSmoke.ttf");
    const VARIABLE: &[u8] =
        include_bytes!("../../ttfs/redistributable/happiness-sans/HappinessSansVF.ttf");

    struct Directory(PathBuf);

    impl Directory {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "rhwp-font-mapping-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Directory {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).expect("이 검사만 만든 글꼴·cache 디렉터리 정리");
        }
    }

    /// 뒤에 0을 채운 희소 파일이다. 표 위치는 그대로라 글꼴로 유효하고 디스크는 거의 쓰지 않는다.
    fn write(path: &Path, bytes: &[u8], length: usize) {
        std::fs::write(path, bytes).unwrap();
        if length > bytes.len() {
            let file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
            file.set_len(length as u64).unwrap();
        }
    }

    /// 현재 검사를 `fonts`만 설치된 자식 프로세스에서 다시 실행한다. 자식이면 `check`를 부른다.
    /// Fontconfig는 `listed` 폴더만 열거하고, 표준 사용자 글꼴 폴더는 `data/fonts`다.
    fn isolated(fonts: &[(&str, &[u8], usize)], check: fn()) {
        if std::env::var_os(CHILD).is_some() {
            return check();
        }
        let directory = Directory::new();
        for (name, bytes, length) in fonts {
            let path = directory.0.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            write(&path, bytes, *length);
        }
        let config = directory.0.join("fonts.conf");
        // 두 규칙은 배포판의 90-synthetic.conf와 같은 가상 굵기·기울임이다.
        std::fs::write(
            &config,
            format!(
                r#"<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<fontconfig><dir>{}</dir><cachedir>{}</cachedir>
<match target="font"><test name="slant"><const>roman</const></test>
<test target="pattern" name="slant" compare="not_eq"><const>roman</const></test>
<edit name="matrix" mode="assign"><times><name>matrix</name><matrix><double>1</double>
<double>0.2</double><double>0</double><double>1</double></matrix></times></edit>
<edit name="slant" mode="assign"><const>oblique</const></edit></match>
<match target="font"><test name="weight" compare="less_eq"><const>medium</const></test>
<test target="pattern" name="weight" compare="more_eq"><const>bold</const></test>
<edit name="embolden" mode="assign"><bool>true</bool></edit>
<edit name="weight" mode="assign"><const>bold</const></edit></match>
</fontconfig>"#,
                directory.0.join("listed").display(),
                directory.0.join("cache").display()
            ),
        )
        .unwrap();
        let name = std::thread::current().name().unwrap().to_owned();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &name, "--nocapture"])
            .env(CHILD, "1")
            .env("FONTCONFIG_FILE", &config)
            .env("HOME", &directory.0)
            .env("XDG_DATA_HOME", directory.0.join("data"))
            .env_remove("FONTCONFIG_PATH")
            .env_remove("RHWP_FONT_PATH")
            .output()
            .expect("격리된 시스템 글꼴 계약 실행");
        assert!(
            output.status.success(),
            "격리된 자식 검사 실패:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn system_faces_are_reopened_from_their_mapping_with_the_same_program() {
        isolated(
            &[
                ("listed/contract.ttf", CONTRACT, 0),
                ("listed/collection.ttc", COLLECTION, 0),
                ("listed/variable.ttf", VARIABLE, 0),
                // 글꼴 관리자의 목록에 없어 설치 파일로 복구하는 family다.
                ("data/fonts/unlisted.ttf", HOST, 0),
            ],
            || {
                let requests = [
                    ("Rhwp Family Contract", false, false),
                    ("Rhwp Family Contract", true, false),
                    ("Rhwp Family Contract", false, true),
                    ("RHWP Native Container Probe Control", false, false),
                    ("RHWP Native Container Probe", false, false),
                    ("Happiness Sans VF", false, false),
                    ("Happiness Sans VF", true, false),
                    ("RHWP Host Fixture", false, false),
                ];
                let (mapped, copies) = draw(&requests, &[]);
                let (copied, owned) = draw_with_copies(&requests);
                assert!(owned > 0, "매핑을 주지 않는 플랫폼의 경로를 실제로 지난다");
                for ((request, mapped), copied) in requests.iter().zip(&mapped).zip(&copied) {
                    assert!(mapped == copied, "{request:?}");
                }
                for (a, b, what) in [
                    (0, 1, "가상 굵기"),
                    (0, 2, "가상 기울임"),
                    (3, 4, "TTC의 두 면"),
                    (5, 6, "가변 축의 두 위치"),
                ] {
                    assert!(mapped[a] != mapped[b], "{what}");
                }
                // 같은 프로그램을 앱이 직접 공급한 결과와도 같다. collection index와 가변 축이 남는다.
                let supplied = [COLLECTION.to_vec(), HOST.to_vec()];
                let (direct, _) = draw(&[requests[3], requests[4], requests[7]], &supplied);
                assert!([3, 4, 7].iter().map(|&i| &mapped[i]).eq(&direct));
                assert_eq!(copies, 0, "매핑이 있는 원본은 복사하지 않는다");
            },
        );
    }

    #[test]
    fn only_owned_copies_use_the_retained_byte_budget() {
        const LARGE: usize = 25 * 1024 * 1024;
        isolated(
            &[
                ("listed/contract.ttf", CONTRACT, LARGE),
                ("listed/host.ttf", HOST, LARGE),
                ("listed/kerning.ttf", KERNING, LARGE),
                ("listed/collection.ttc", COLLECTION, 33 * 1024 * 1024),
            ],
            || {
                let families = [
                    "Rhwp Family Contract",
                    "RHWP Host Fixture",
                    "RHWP Kerning Boundary",
                ];
                let twice: Vec<_> = families
                    .iter()
                    .chain(&families)
                    .map(|family| (*family, false, false))
                    .collect();
                // 셋을 합치면 64 MiB를 넘는다. 사본은 비우고 다시 만들지만 매핑은 예산을 쓰지 않는다.
                let (copied, owned) = draw_with_copies(&twice);
                assert!(owned > families.len() as u64, "{owned}");
                // 파일당 32 MiB를 넘는 글꼴은 두 경로 모두 다시 열지 않고 고른 face로 그린다.
                let oversized = [("RHWP Native Container Probe", false, false)];
                let (original, unopened) = draw_with_copies(&oversized);
                assert_eq!(unopened, 0);
                assert!(draw(&oversized, &[]) == (original, 0));
                // 문서를 열 때마다 새 스레드를 만들어도 스레드마다 사본이 쌓이지 않는다.
                for _ in 0..4 {
                    let (mapped, copies) = draw(&twice, &[]);
                    assert!(mapped == copied);
                    assert_eq!(copies, 0);
                }
            },
        );
    }
}
