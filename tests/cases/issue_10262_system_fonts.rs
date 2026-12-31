//! 관계형·고정형. #10262 글꼴 매핑과 사본의 화소를 대조하고 격리한 글꼴의 이름 수를 확인한다.
//! 주석 갱신 2027-01-01T07:38:15+09:00. 직전 파일 변경 2026-12-31T23:25:49+09:00 (f5c4c0b0ad46c3de0e7c95e3b2fb445cbefee18b).
//! 합성 글자 A를 Native Skia로 그려 파일 매핑·사본·직접 공급이 같은 화소를 내는지 본다.
//! 호스트 검사는 Arial, Helvetica, DejaVu Sans, Liberation Sans 중 설치된 계열만 비교한다.
//! Linux 자식 프로세스는 별도 Fontconfig 목록과 다음 글꼴로 이름 탐색·중복 복사·메모리 한도를 검사한다.
//! - tests/fixtures/native_font_family_names/family-contract.ttf
//! - tests/fixtures/fonts/RHWPNativeContainer.ttc
//! - tests/fixtures/fonts/RHWPHostFixture-Regular.ttf
//! - tests/fixtures/fonts/RHWPHostFixture-Italic.ttf
//! - tests/fixtures/fonts/RHWPExactKerningSmoke.ttf
//! - ttfs/redistributable/happiness-sans/HappinessSansVF.ttf
//! 세 파일을 등록한 탐색 검사에서 PostScript 이름 4개를 고정한다. 문서 쪽수나 인쇄 좌표는 고정하지 않는다.
//! HWP·HWPX를 열지 않으므로 한컴 인쇄본과의 Native·fresh WASM 실루엣 비교는 비해당이다.
//! Linux의 가변 글꼴은 축을 붙인 이름과 fvar가 선언한 인스턴스 이름을 모두 검사 대상으로 삼는다.
//! HappinessSansVF의 ID 25와 명시적 이름 260·261을 함께 바꿔 기본 face와 다른 출력을 요구한다.
//! 통합 검토 기록 mydocs/pr/archives/pr_10962_review.md.
#![cfg(all(feature = "native-skia", not(target_arch = "wasm32")))]

use rhwp::diagnostics::perf_counters::{
    thread_skia_font_source_copies, thread_skia_postscript_name_reads,
};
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
    use super::{draw, draw_with_copies, page, thread_skia_postscript_name_reads};
    use rhwp::renderer::skia::SkiaLayerRenderer;
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};

    const CHILD: &str = "RHWP_SYSTEM_FONT_MAPPING_CHILD";
    const CONTRACT: &[u8] =
        include_bytes!("../fixtures/native_font_family_names/family-contract.ttf");
    const COLLECTION: &[u8] = include_bytes!("../fixtures/fonts/RHWPNativeContainer.ttc");
    const HOST: &[u8] = include_bytes!("../fixtures/fonts/RHWPHostFixture-Regular.ttf");
    const ITALIC: &[u8] = include_bytes!("../fixtures/fonts/RHWPHostFixture-Italic.ttf");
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
    /// Fontconfig는 두 `listed` 폴더만 열거하고, 표준 사용자 글꼴 폴더는 `data/fonts`다.
    /// 이름이 `regrouped`로 시작하는 파일은 설정이 다른 family로 묶는다.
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
        // 앞의 두 규칙은 배포판의 90-synthetic.conf와 같은 가상 굵기·기울임이다.
        std::fs::write(
            &config,
            format!(
                r#"<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<fontconfig><dir>{0}/listed</dir><dir>{0}/data/fonts/listed</dir><cachedir>{0}/cache</cachedir>
<match target="font"><test name="slant"><const>roman</const></test>
<test target="pattern" name="slant" compare="not_eq"><const>roman</const></test>
<edit name="matrix" mode="assign"><times><name>matrix</name><matrix><double>1</double>
<double>0.2</double><double>0</double><double>1</double></matrix></times></edit>
<edit name="slant" mode="assign"><const>oblique</const></edit></match>
<match target="font"><test name="weight" compare="less_eq"><const>medium</const></test>
<test target="pattern" name="weight" compare="more_eq"><const>bold</const></test>
<edit name="embolden" mode="assign"><bool>true</bool></edit>
<edit name="weight" mode="assign"><const>bold</const></edit></match>
<match target="scan"><test name="family"><string>RHWP Kerning Boundary</string></test>
<test name="file" compare="contains"><string>/regrouped</string></test>
<edit name="family" mode="assign"><string>RHWP Host Fixture</string></edit></match>
</fontconfig>"#,
                directory.0.display()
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

    /// 글꼴 관리자가 열거하는 모든 face를 열어 만든 name ID 6의 원본 목록.
    fn every_postscript_name() -> (BTreeMap<String, Vec<u8>>, usize) {
        let manager = skia_safe::FontMgr::default();
        let (mut names, mut faces) = (BTreeMap::new(), 0);
        for family in 0..manager.count_families() {
            let mut styles = manager.new_style_set(family);
            for style in 0..styles.count() {
                let face = styles.new_typeface(style).unwrap();
                faces += 1;
                names
                    .entry(face.post_script_name().unwrap())
                    .or_insert_with(|| face.to_font_bytes().unwrap().0);
            }
        }
        (names, faces)
    }

    #[test]
    fn a_postscript_name_opens_only_the_family_that_declares_it() {
        isolated(
            &[
                ("data/fonts/listed/contract.ttf", CONTRACT, 0),
                ("data/fonts/listed/collection.ttc", COLLECTION, 0),
                ("data/fonts/listed/kerning.ttf", KERNING, 0),
            ],
            || {
                let (names, faces) = every_postscript_name();
                assert_eq!(names.len(), 4, "{:?}", names.keys());
                let renderer = SkiaLayerRenderer::new();
                let start = thread_skia_postscript_name_reads();
                for (name, program) in &names {
                    let before = thread_skia_postscript_name_reads();
                    let system = page(&renderer, name, false, false);
                    let opened = thread_skia_postscript_name_reads() - before;
                    assert!(opened < faces as u64, "{name}: {opened}");
                    let supplied = draw(&[(name, false, false)], std::slice::from_ref(program));
                    assert!(system == supplied.0[0], "{name}");
                }
                // 이름을 모두 찾아도 설치된 face보다 많이 열지 않고, 다른 모양으로 다시 찾으면 열지 않는다.
                let opened = thread_skia_postscript_name_reads();
                assert!(0 < opened - start && opened - start <= faces as u64);
                for name in names.keys() {
                    page(&renderer, name, true, true);
                }
                assert_eq!(thread_skia_postscript_name_reads(), opened);
                // 설치하지 않은 글꼴 이름은 흔하다. 이름을 찾으려고 설치된 face를 열지 않는다.
                let before = thread_skia_postscript_name_reads();
                for missing in ["RHWP-NoSuchFace", "RHWP-NoSuchFace-Bold"] {
                    page(&renderer, missing, false, false);
                }
                assert_eq!(thread_skia_postscript_name_reads(), before);
            },
        );
    }

    #[test]
    fn a_postscript_name_unknown_to_the_font_folders_is_still_found() {
        isolated(
            &[
                // 표준 폴더에 있는 family의 다른 face와 따로 떨어진 family다.
                ("data/fonts/listed/host.ttf", HOST, 0),
                ("listed/italic.ttf", ITALIC, 0),
                ("listed/collection.ttc", COLLECTION, 0),
                ("data/fonts/listed/variable.ttf", VARIABLE, 0),
                // Fontconfig가 파일의 family와 다른 family로 묶는다. DirectWrite의 WWS와 같다.
                ("data/fonts/listed/regrouped.ttf", KERNING, 0),
            ],
            || {
                let (names, _) = every_postscript_name();
                let renderer = SkiaLayerRenderer::new();
                for name in [
                    "RHWPHostFixture-Regular",
                    "RHWPHostFixture-Italic",
                    "RHWPNativeContainerProbeControl-Control",
                    "RHWPNativeContainerProbe-TTC",
                    "RHWP-Kerning-Boundary",
                ] {
                    let system = page(&renderer, name, false, false);
                    let program = std::slice::from_ref(&names[name]);
                    assert!(
                        system == draw(&[(name, false, false)], program).0[0],
                        "{name}"
                    );
                }
                // name ID 6은 HappinessSansVF 하나다. FreeType에 따라 축 값을 붙이거나
                // fvar에 명시한 인스턴스 이름을 쓴다. 기본 face는 대조에서 제외한다.
                let instance = names
                    .keys()
                    .find(|name| {
                        name.starts_with("HappinessSansVF_")
                            || matches!(
                                name.as_str(),
                                "HappinessSansVF-Bold" | "HappinessSansVF-Title"
                            )
                    })
                    .expect("글꼴 관리자가 열거한 가변 인스턴스");
                assert_finds_another_face(&renderer, instance, "RHWPNoSuchFace_900wght");
            },
        );
    }

    /// 두 이름의 차이는 설치 여부뿐이다. `name`은 face를 열어 찾고 기본 글꼴과 다르게 그린다.
    fn assert_finds_another_face(renderer: &SkiaLayerRenderer, name: &str, missing: &str) {
        let fallback = page(renderer, missing, false, false);
        let before = thread_skia_postscript_name_reads();
        assert!(page(renderer, name, false, false) != fallback, "{name}");
        assert!(thread_skia_postscript_name_reads() > before, "{name}");
    }

    #[test]
    fn a_name_the_database_drops_is_still_found() {
        // fontdb는 앞에 있는 Macintosh 이름만 남기고 FreeType은 Windows 이름을 쓴다.
        let two_names = with_name(KERNING, (1, 0, 0), 6, b"RHWPOther-Regular");
        // family와 다른 이름을 인스턴스의 접두사로 선언한 가변 글꼴이다.
        // 이름을 합성할 때 쓰는 ID 25와 이 표본의 fvar가 직접 지정한 굵은 인스턴스
        // 두 개의 PostScript 이름을 함께 바꾼다. family와 ID 6은 바꾸지 않는다.
        let mut prefixed = VARIABLE.to_vec();
        for (id, name) in [
            (25, "Prefixed"),
            (260, "Prefixed-Bold"),
            (261, "Prefixed-Title"),
        ] {
            let value: Vec<_> = name.encode_utf16().flat_map(u16::to_be_bytes).collect();
            prefixed = with_name(&prefixed, (3, 1, 0x409), id, &value);
        }
        isolated(
            &[
                ("data/fonts/listed/two-names.ttf", &two_names, 0),
                ("data/fonts/listed/prefixed.ttf", &prefixed, 0),
                ("data/fonts/listed/host.ttf", HOST, 0),
            ],
            || {
                let (names, _) = every_postscript_name();
                let renderer = SkiaLayerRenderer::new();
                assert!(names.contains_key("RHWP-Kerning-Boundary"));
                assert_finds_another_face(&renderer, "RHWP-Kerning-Boundary", "RHWP-NoSuchFace");
                let instance = names
                    .keys()
                    .find(|name| {
                        name.starts_with("Prefixed_")
                            || matches!(name.as_str(), "Prefixed-Bold" | "Prefixed-Title")
                    })
                    .expect("선언한 접두사를 쓰는 가변 인스턴스");
                assert_finds_another_face(&renderer, instance, "NoSuchFace_900wght");
            },
        );
    }

    #[test]
    fn a_regrouped_face_scans_the_installed_faces_once() {
        isolated(
            &[
                ("data/fonts/listed/regrouped.ttf", KERNING, 0),
                ("data/fonts/listed/host.ttf", HOST, 0),
                ("data/fonts/listed/collection.ttc", COLLECTION, 0),
            ],
            || {
                let (_, faces) = every_postscript_name();
                let renderer = SkiaLayerRenderer::new();
                let before = thread_skia_postscript_name_reads();
                for (bold, italic) in [(false, false), (true, false), (false, true), (true, true)] {
                    page(&renderer, "RHWP-Kerning-Boundary", bold, italic);
                }
                assert_eq!(
                    thread_skia_postscript_name_reads() - before,
                    faces as u64,
                    "굵기와 기울임이 달라도 전체 목록은 한 번만 연다"
                );
            },
        );
    }

    /// 플랫폼의 이름 하나를 바꾸거나 더한 글꼴. 바꾼 레코드가 이름 표의 맨 앞에 온다.
    /// 새 표는 파일 끝에 두고 표 목록만 고친다.
    fn with_name(
        font: &[u8],
        (platform, encoding, language): (u16, u16, u16),
        id: u16,
        value: &[u8],
    ) -> Vec<u8> {
        let half = |at: usize| u16::from_be_bytes([font[at], font[at + 1]]) as usize;
        let word = |at: usize| half(at) << 16 | half(at + 2);
        let entry = (0..half(4))
            .map(|table| 12 + 16 * table)
            .find(|&entry| &font[entry..entry + 4] == b"name")
            .unwrap();
        let (start, length) = (word(entry + 8), word(entry + 12));
        let (count, strings) = (half(start + 2), half(start + 4));
        let kept: Vec<&[u8]> = font[start + 6..start + 6 + 12 * count]
            .chunks_exact(12)
            .filter(|record| {
                record[..2] != platform.to_be_bytes() || record[6..8] != id.to_be_bytes()
            })
            .collect();
        let mut table = font[start..start + 2].to_vec();
        for field in [
            kept.len() as u16 + 1,
            6 + 12 * (kept.len() as u16 + 1),
            platform,
            encoding,
            language,
            id,
            value.len() as u16,
            (length - strings) as u16,
        ] {
            table.extend(field.to_be_bytes());
        }
        table.extend(kept.concat());
        table.extend(&font[start + strings..start + length]);
        table.extend(value);
        let mut result = font.to_vec();
        result.resize(font.len().next_multiple_of(4), 0);
        let moved = result.len() as u32;
        result[entry + 8..entry + 12].copy_from_slice(&moved.to_be_bytes());
        result[entry + 12..entry + 16].copy_from_slice(&(table.len() as u32).to_be_bytes());
        result.extend(table);
        result
    }
}
