//! Native 출력용 공개 글꼴 공급. 문서 이름은 URL을 만들지 않는다.
//!
//! 호출자가 지정한 글꼴과 설치된 글꼴 프로그램을 먼저 확인하며, 고정된 공급
//! 원장에 있는 글꼴만 사용자 캐시에 내려받는다.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::font_environment::FontEnvironment;
use crate::error::HwpError;
use crate::model::document::DocInfo;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const REGISTRY: &str = include_str!("../../assets/font-rules/font_rule_registry_v2.json");
const MAX_FONT_BYTES: usize = 32 * 1024 * 1024;
const GENERIC_SANS_WEBFONT: &str = "fonts/NotoSansKR-Regular.woff2";
const GENERIC_SERIF_WEBFONT: &str = "fonts/NotoSerifKR-Regular.woff2";
const PROJECT_FONT_COMMIT: &str = "7d06d5c706f1d89f1662e739abf2b1b25d2a98e4";
const NOTO_SERIF: &str = "https://cdn.jsdelivr.net/gh/google/fonts@2fe1e8c6b137fb13041a7cfca6fdcd8a910ea4dc/ofl/notoserif/NotoSerif%5Bwdth,wght%5D.ttf";
const HANCOM_BATANG: &str =
    "https://cdn.jsdelivr.net/gh/projectnoonnu/noonfonts_2104@512436cbf5ffdd5806e355c58586947096016dd5/HANBatang.woff";

/// 실제 공급 결과. 미지원·네트워크 실패는 출력하지 못한 이름으로 구분한다.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeWebfontSupply {
    pub paths: Vec<PathBuf>,
    pub mappings: BTreeMap<String, String>,
    pub generic_fallbacks: Vec<String>,
    pub glyph_fallbacks: Vec<serde_json::Value>,
    pub unavailable: Vec<String>,
    pub web_fonts: BTreeMap<String, String>,
    pub web_font_styles: BTreeMap<String, NativeWebfontStyle>,
    pub resources: Vec<NativeWebfontResource>,
}

/// CSS에도 실제 프로그램의 굵기·기울기를 전달해 중복 합성을 피한다.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeWebfontStyle {
    pub weight: u16,
    pub italic: bool,
    pub weight_range: Option<(f32, f32)>,
}

/// 다운로드 원본과 Native 변환본의 신원을 구분한다.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeWebfontResource {
    pub url: String,
    pub source_sha256: String,
    pub native_sha256: String,
    pub native_bytes: usize,
}

impl NativeWebfontSupply {
    /// 공급 결과를 문서 환경에 합쳐 쪽수·측정·paint가 쓸 환경 한 세대를 만든다.
    ///
    /// 공급 매핑이 덮어쓴 원본에는 문서 선택의 흔적(프로그램·문서 치환·선택 규칙)을
    /// 남기지 않는다. 문자 대체는 원본과 다른 글꼴만 가리킨다.
    pub fn merge_into_environment(
        &self,
        native: Option<FontEnvironment>,
    ) -> Result<Option<FontEnvironment>, HwpError> {
        let fallbacks = self.distinct_glyph_fallbacks();
        if self.mappings.is_empty() && fallbacks.is_empty() {
            return Ok(native);
        }
        let mut value =
            serde_json::to_value(native).map_err(|e| HwpError::RenderError(e.to_string()))?;
        if value.is_null() {
            value = serde_json::json!({"id":"native-webfont-supply", "substitutions":{}, "preserveSourceMetrics":true});
        }
        let object = value
            .as_object_mut()
            .ok_or_else(|| HwpError::RenderError("글꼴 환경이 올바르지 않습니다".into()))?;
        let mappings = object
            .entry("substitutions")
            .or_insert_with(|| serde_json::json!({}))
            .as_object_mut()
            .ok_or_else(|| HwpError::RenderError("글꼴 치환이 올바르지 않습니다".into()))?;
        for (source, target) in &self.mappings {
            mappings.insert(source.clone(), target.clone().into());
        }
        for field in ["selectedPrograms", "selectionRules"] {
            if let Some(entries) = object.get_mut(field).and_then(|v| v.as_object_mut()) {
                for source in self.mappings.keys() {
                    entries.remove(source);
                }
            }
        }
        if let Some(entries) = object
            .get_mut("documentSubstitutions")
            .and_then(|v| v.as_array_mut())
        {
            entries.retain(|entry| {
                !entry["source"]
                    .as_str()
                    .is_some_and(|source| self.mappings.contains_key(source))
            });
        }
        if !fallbacks.is_empty() {
            object.insert("documentGlyphFallbacks".into(), fallbacks.into());
        }
        let identity = serde_json::to_vec(&(&value, &self.resources))
            .map_err(|e| HwpError::RenderError(e.to_string()))?;
        let digest: String = Sha256::digest(identity)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        value["id"] = format!("native-webfont-{}", &digest[..24]).into();
        FontEnvironment::from_json(&value.to_string()).map(Some)
    }

    /// 원본 자신은 대체가 아니다. 보조 공급이 문서 글꼴과 같은 프로그램이면
    /// 해당 글꼴은 이미 원본으로 그려지므로 문자 대체 항목을 만들지 않는다.
    fn distinct_glyph_fallbacks(&self) -> Vec<serde_json::Value> {
        self.glyph_fallbacks
            .iter()
            .filter_map(|entry| {
                let mut entry = entry.clone();
                let source = entry["source"].as_str()?.to_owned();
                let faces = entry["faces"].as_array_mut()?;
                faces.retain(|face| face.as_str() != Some(source.as_str()));
                (!faces.is_empty()).then_some(entry)
            })
            .collect()
    }

    /// SVG를 여는 호스트에서도 같은 공급원을 읽도록 한다. 로컬 face가 우선한다.
    pub fn svg_style(&self) -> String {
        let mut css = String::new();
        for (family, url) in &self.web_fonts {
            let style = self.web_font_styles.get(family);
            let weight = style
                .map(|style| {
                    style
                        .weight_range
                        .map(|(min, max)| format!("{min} {max}"))
                        .unwrap_or_else(|| style.weight.to_string())
                })
                .unwrap_or_else(|| "400".into());
            let slant = if style.is_some_and(|style| style.italic) {
                "italic"
            } else {
                "normal"
            };
            let family = serde_json::to_string(family).unwrap();
            let url = serde_json::to_string(url).unwrap();
            css.push_str(&format!(
                "@font-face{{font-family:{family};font-weight:{weight};font-style:{slant};src:local({family}),url({url});}}\n"
            ));
        }
        if css.is_empty() {
            String::new()
        } else {
            super::svg::svg_font_style_element(&css)
        }
    }
}

fn normalized(name: &str) -> String {
    name.chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn cache_dir() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("RHWP_WEBFONT_CACHE").filter(|p| !p.is_empty()) {
        return Ok(PathBuf::from(path));
    }
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("LOCALAPPDATA").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".cache")))
        .ok_or("사용자 캐시 경로가 없습니다")?;
    Ok(base.join("rhwp").join("webfonts"))
}

fn source_url(source: &str) -> Option<String> {
    // 일반 공개 웹폰트의 부분집합은 원본 글리프를 빠뜨릴 수 있다.
    // KoPub의 경우 실제 설치본과 바이트가 같은 공개 TTF를 쓴다.
    if let Some(name) = source.rsplit('/').next() {
        let family = if name.starts_with("KoPubBatang-") {
            "KoPubBatang"
        } else if name.starts_with("KoPubDotum-") {
            "KoPubDotum"
        } else {
            ""
        };
        if !family.is_empty() && name.ends_with(".woff") {
            let revision = if family == "KoPubBatang" {
                "7ef37ed4015cf0f638952e3d9937e4192f7cea97"
            } else {
                "295e0fc83931fda749f129b6690c0fa93f798007"
            };
            return Some(format!(
                "https://cdn.jsdelivr.net/gh/fonts-archive/{family}@{revision}/{}.ttf",
                name.trim_end_matches(".woff")
            ));
        }
    }
    if let Some(name) = source.strip_prefix("fonts/") {
        if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains("..") {
            return None;
        }
        return Some(format!(
            "https://cdn.jsdelivr.net/gh/edwardkim/rhwp@{PROJECT_FONT_COMMIT}/assets/fonts/{name}"
        ));
    }
    if source.starts_with("https://cdn.jsdelivr.net/") && !source.contains(['?', '#', '\\']) {
        return Some(source.to_owned());
    }
    None
}

fn expected_font_hash(url: &str) -> Option<&'static str> {
    match url.rsplit('/').next()? {
        "HANBatang.woff" => {
            Some("b3192018e3bd4da76b29b0530f71c79fb6f465a2b7cd41308bc38f9a4ae09a6c")
        }
        "KoPubBatang-Light.ttf" => {
            Some("b7438d61595fe9584706ab2cb3c9aa2acdc486d61c8299374a30b3e77bc2045f")
        }
        "KoPubBatang-Medium.ttf" => {
            Some("7a798592beb0d35bb557b010c2794cbcc988e89fcbcee0eb5edbb35161141ab4")
        }
        "KoPubBatang-Bold.ttf" => {
            Some("94de26a11aa25619526ac8183fde4f46e74e22c527acb42aea2e93f5313bbc5b")
        }
        "KoPubDotum-Light.ttf" => {
            Some("018a0f18613a98d446696ea3d36194e288d5d8004aa58327789c830f6179e23d")
        }
        "KoPubDotum-Medium.ttf" => {
            Some("d0adfdcb40b7e73389128cc0222b53a91e5aa0e653f89967485a1f8b46124eb7")
        }
        "KoPubDotum-Bold.ttf" => {
            Some("967efe18063dd971c63dde3e8fcb247e0fcf16486a24ba2e284a716e44b90275")
        }
        "NotoSerif%5Bwdth,wght%5D.ttf" => {
            Some("4d8e6761424656867019081a1a01336f3cb086982682698714054fc33f782713")
        }
        _ => None,
    }
}

/// WOFF/WOFF2 또는 SFNT를 크기 제한과 함께 Native SFNT로 읽는다.
pub fn decode_font(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if bytes.len() < 20 || bytes.len() > MAX_FONT_BYTES {
        return Err("글꼴 크기가 허용 범위 밖입니다".into());
    }
    let magic = &bytes[..4];
    let font = if magic == b"wOFF" || magic == b"wOF2" {
        let expected = u32::from_be_bytes(bytes[16..20].try_into().unwrap()) as usize;
        if expected == 0 || expected > MAX_FONT_BYTES {
            return Err("압축 해제 글꼴 크기가 허용 범위 밖입니다".into());
        }
        if magic == b"wOFF" {
            wuff::decompress_woff1(bytes)
        } else {
            wuff::decompress_woff2(bytes)
        }
        .map_err(|e| format!("웹폰트 변환 실패: {e:?}"))?
    } else {
        bytes.to_vec()
    };
    if font.len() > MAX_FONT_BYTES || ttf_parser::Face::parse(&font, 0).is_err() {
        return Err("유효한 Native 글꼴이 아닙니다".into());
    }
    Ok(font)
}

fn prepare_resource(source: &str, cache: &Path) -> Result<(PathBuf, String), String> {
    let url = source_url(source).ok_or("허용되지 않은 글꼴 공급 주소")?;
    let folder = cache.join(hex(url.as_bytes()));
    let program = folder.join("font.otf");
    let receipt_path = folder.join("resource.json");
    let cached = (|| {
        let metadata = std::fs::symlink_metadata(&program).ok()?;
        if !metadata.is_file() || metadata.len() > MAX_FONT_BYTES as u64 {
            return None;
        }
        let receipt_metadata = std::fs::symlink_metadata(&receipt_path).ok()?;
        if !receipt_metadata.is_file() || receipt_metadata.len() > 64 * 1024 {
            return None;
        }
        let receipt: NativeWebfontResource =
            serde_json::from_slice(&std::fs::read(&receipt_path).ok()?).ok()?;
        let data = std::fs::read(&program).ok()?;
        (receipt.url == url
            && receipt.native_bytes == data.len()
            && receipt.native_sha256 == hex(&data)
            && expected_font_hash(&url).is_none_or(|expected| receipt.source_sha256 == expected)
            && decode_font(&data).is_ok())
        .then_some(data)
    })();
    let data = match cached {
        Some(data) => data,
        None => {
            if std::env::var_os("RHWP_WEBFONT_OFFLINE").is_some_and(|value| value == "1") {
                return Err("오프라인 모드이며 검증된 캐시가 없습니다".into());
            }
            let bytes = download_font(&url)?;
            if expected_font_hash(&url).is_some_and(|expected| hex(&bytes) != expected) {
                return Err("공개 원본 글꼴의 SHA-256이 다릅니다".into());
            }
            let data = decode_font(&bytes)?;
            std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
            atomic_write(&program, &data)?;
            let receipt = NativeWebfontResource {
                url: url.clone(),
                source_sha256: hex(&bytes),
                native_sha256: hex(&data),
                native_bytes: data.len(),
            };
            atomic_write(
                &receipt_path,
                &serde_json::to_vec(&receipt).map_err(|e| e.to_string())?,
            )?;
            data
        }
    };
    let mut database = usvg::fontdb::Database::new();
    database.load_font_data(data);
    let face = database.faces().next().ok_or("글꼴 이름이 없습니다")?;
    let name = if face.post_script_name.is_empty() {
        face.families
            .first()
            .map(|family| family.0.clone())
            .ok_or("글꼴 family가 없습니다")?
    } else {
        face.post_script_name.clone()
    };
    Ok((folder, name))
}

fn atomic_write(path: &Path, data: &[u8]) -> Result<(), String> {
    let mut nonce = [0u8; 16];
    getrandom::fill(&mut nonce).map_err(|e| e.to_string())?;
    let temp = path.with_file_name(format!(".font-{}-{}", std::process::id(), hex(&nonce)));
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .map_err(|e| e.to_string())?;
    if let Err(error) = file.write_all(data) {
        let _ = std::fs::remove_file(&temp);
        return Err(error.to_string());
    }
    drop(file);
    if let Err(error) = std::fs::rename(&temp, path) {
        // Windows는 기존 파일을 rename으로 교체하지 못한다. 이 사용자 캐시만 교체한다.
        if path.is_file() {
            std::fs::remove_file(path).map_err(|e| e.to_string())?;
            if std::fs::rename(&temp, path).is_ok() {
                return Ok(());
            }
        }
        let _ = std::fs::remove_file(&temp);
        return Err(error.to_string());
    }
    Ok(())
}

/// Installed-font inventory for repeated preparation in a caller-owned session.
/// Recreate it when the caller's font directories change. Webfont receipts and
/// each document's requirements are still evaluated for every preparation.
#[derive(Clone, Debug)]
pub struct NativeWebfontInventory {
    paths: Vec<PathBuf>,
    installed_names: BTreeSet<String>,
    compact_postscript: BTreeMap<String, BTreeSet<String>>,
}

impl NativeWebfontInventory {
    pub fn new(paths: &[PathBuf]) -> Self {
        let mut database = usvg::fontdb::Database::new();
        for path in super::font_paths::search_dirs(paths) {
            if path.is_dir() {
                database.load_fonts_dir(path);
            } else if path.is_file() {
                let _ = database.load_font_file(path);
            }
        }
        super::font_paths::retain_fontdb_family_aliases(&mut database);
        let mut installed_names = BTreeSet::new();
        let mut compact_postscript = BTreeMap::<String, BTreeSet<String>>::new();
        for face in database.faces() {
            let name = normalized(&face.post_script_name);
            compact_postscript
                .entry(name.replace('-', ""))
                .or_default()
                .insert(face.post_script_name.clone());
            installed_names.insert(name);
            installed_names.extend(face.families.iter().map(|(family, _)| normalized(family)));
        }
        Self {
            paths: paths.to_vec(),
            installed_names,
            compact_postscript,
        }
    }

    fn present(&self, name: &str) -> bool {
        let target = normalized(name);
        self.installed_names.contains(&target)
            || self
                .compact_postscript
                .get(&target.replace('-', ""))
                .is_some_and(|matches| matches.len() == 1)
    }

    pub fn prepare(&self, doc_info: &DocInfo) -> Result<NativeWebfontSupply, String> {
        prepare_with_inventory(doc_info, self)
    }
}

/// 출력 시작 전 실행한다. 문서 글꼴 프로그램이 있으면 외부 공급을 건너뛴다.
pub fn prepare(doc_info: &DocInfo, paths: &[PathBuf]) -> Result<NativeWebfontSupply, String> {
    NativeWebfontInventory::new(paths).prepare(doc_info)
}

fn prepare_with_inventory(
    doc_info: &DocInfo,
    inventory: &NativeWebfontInventory,
) -> Result<NativeWebfontSupply, String> {
    static PARSED_REGISTRY: std::sync::OnceLock<Result<serde_json::Value, serde_json::Error>> =
        std::sync::OnceLock::new();
    let registry = PARSED_REGISTRY
        .get_or_init(|| serde_json::from_str(REGISTRY))
        .as_ref()
        .map_err(|error| error.to_string())?;
    let rules = registry["rules"]
        .as_array()
        .ok_or("글꼴 원장이 올바르지 않습니다")?;
    let present = |name: &str| inventory.present(name);
    let embedded: BTreeSet<_> = doc_info
        .font_faces
        .iter()
        .flatten()
        .filter(|face| face.is_embedded)
        .map(|face| normalized(&face.name))
        .collect();
    let mut grouped =
        BTreeMap::<String, (Vec<String>, Vec<String>, Vec<String>, Vec<String>)>::new();
    for request in FontEnvironment::document_requests(doc_info) {
        let entry = grouped.entry(request.source).or_default();
        entry.0.extend(request.primary);
        entry.1.extend(request.substitute);
        entry.2.extend(request.hancom_missing_default);
        entry.3.extend(request.display_aliases);
    }
    let cache = cache_dir().ok();
    let mut result = NativeWebfontSupply::default();
    let mut original_programs = BTreeSet::new();
    let mut priority_paths = Vec::new();
    let mut face_paths = BTreeMap::<String, PathBuf>::new();
    for (source, (primary, substitute, hancom_default, display_aliases)) in grouped {
        if embedded.contains(&normalized(&source)) || primary.iter().any(|face| present(face)) {
            continue;
        }
        let rule = [source.as_str()]
            .into_iter()
            .chain(primary.iter().map(String::as_str))
            .find_map(|name| {
                rules.iter().find(|r| {
                    r["status"] == "active"
                        && r["supply"]["kind"] == "canvas2d-webfont"
                        && r["supply"]["unicodeRange"].is_null()
                        && r["sourceFace"]
                            .as_str()
                            .is_some_and(|face| normalized(face) == normalized(name))
                })
            });
        let generic = rule.is_none();
        // 문서에 선언된 실제 로컬 대체는 registry의 웹 face보다 우선한다.
        // 공급 원본이 없는 generic 진단은 유지하되 대체 프로그램은 덮어쓰지 않는다.
        if substitute.iter().any(|face| present(face)) {
            if generic {
                result.unavailable.push(source.clone());
            }
            continue;
        }
        // 공급 원장에 없는 TTF 원본은 한컴이 표시에 쓰는 기본 대체(한컴바탕)가 실제로
        // 있으면 그 face로 그린다. 서체 분류와 무관한 일반 Noto 치환보다 앞선다.
        // 일반 Noto 공급과 같은 표시 치환이며, 선언 이름으로 치환해 문서 대체 필드가
        // 선택한 같은 프로그램의 TrueType 전진 소유를 원본 측정에 넘기지 않는다.
        let hancom_face = hancom_default.iter().find(|face| present(face));
        if let (true, Some(face)) = (generic, hancom_face) {
            result.unavailable.push(source.clone());
            result.mappings.insert(source, face.clone());
            continue;
        }
        let url = if generic {
            // 원 프로그램의 공급과 일반 문자 대체는 구분한다. 문서가 선언한
            // 설치 대체 글꼴은 유지하고, 그것도 없을 때 공개 Noto를 사용한다.
            result.unavailable.push(source.clone());
            // [#886] 렌더러가 원 프로그램 부재 시의 표시 대체로 선언한 설치 face
            // (요청의 `display_aliases`, 예: #6171 한양견고딕 → HY견고딕)가 있으면 공개
            // Noto로 치환하지 않는다. SVG/Canvas(fresh WASM)·Skia는 같은 사슬로 그 face를
            // 고르는데, 여기서 Noto로 바꾸면 Native만 가는 Regular 고딕으로 그려졌다.
            // 원 프로그램이 없다는 진단(unavailable)은 그대로 남긴다.
            // 한컴 기본 대체(위 분기, edwardkim/rhwp#9208)가 적용되는 원본은 공통 환경이
            // 그 face로 치환하므로 이 분기에 오지 않는다.
            if display_aliases.iter().any(|face| present(face)) {
                continue;
            }
            let (local_faces, public_font): (&[&str], _) =
                if super::font_fallback::generic_fallback(&source).ends_with(",serif") {
                    // The pinned WOFF2's PostScript name differs from its file name.
                    // Linux fonts-noto-cjk ships the second name in this list.
                    (
                        &["NotoSerifKRExtraLight-Regular", "NotoSerifCJKkr-Regular"],
                        GENERIC_SERIF_WEBFONT,
                    )
                } else {
                    (&["NotoSansKR-Regular"], GENERIC_SANS_WEBFONT)
                };
            if let Some(face) = local_faces.iter().find(|face| present(face)) {
                result.generic_fallbacks.push(source.clone());
                result.mappings.insert(source, (*face).into());
                continue;
            }
            public_font
        } else {
            rule.and_then(|rule| rule["supply"]["sourceUrl"].as_str())
                .ok_or("등록된 공개 글꼴의 공급 주소가 없습니다")?
        };
        let supplied = cache
            .as_deref()
            .ok_or("사용자 캐시 경로가 없습니다".to_string())
            .and_then(|cache| prepare_resource(url, cache));
        match supplied {
            Ok((folder, face)) => {
                let resolved_url = source_url(url).ok_or("공개 글꼴 주소가 올바르지 않습니다")?;
                face_paths.insert(face.clone(), folder.clone());
                result.web_fonts.insert(face.clone(), resolved_url.clone());
                // KoPub의 고정 원본 TTF는 같은 프로그램의 공급이다. 전역 치환으로
                // 표시하면 원본 조판 메트릭의 소유가 대체 글꼴로 바뀐다.
                let original_kopub = source_url(url).as_deref().is_some_and(|url| {
                    url.contains("/fonts-archive/KoPub") && expected_font_hash(url).is_some()
                });
                if original_kopub {
                    for alias in std::iter::once(&source).chain(primary.iter()) {
                        face_paths.insert(alias.clone(), folder.clone());
                        result.web_fonts.insert(alias.clone(), resolved_url.clone());
                    }
                    priority_paths.push(folder);
                    original_programs.insert(source);
                } else {
                    result.paths.push(folder);
                    if generic {
                        result.generic_fallbacks.push(source.clone());
                    }
                    result.mappings.insert(source, face);
                }
            }
            Err(error) => result.unavailable.push(format!("{source}: {error}")),
        }
    }
    // 원본이 공급돼도 일부 문자는 문서가 선언한 보조 프로그램이 필요하다.
    // 언어 슬롯과 글꼴 레코드 주소를 보존하며 전역 치환으로 합치지 않는다.
    let mut resources = BTreeMap::<String, (PathBuf, String)>::new();
    for (slot, font_id, request) in FontEnvironment::document_requests_with_slots(doc_info) {
        if embedded.contains(&normalized(&request.source))
            || !(request.primary.iter().any(|face| present(face))
                || result.mappings.contains_key(&request.source)
                || original_programs.contains(&request.source))
            || request.substitute.is_empty()
            || request.substitute.iter().any(|face| present(face))
        {
            continue;
        }
        let Some(rule) = request.substitute.iter().find_map(|name| {
            rules.iter().find(|r| {
                r["status"] == "active"
                    && r["supply"]["kind"] == "canvas2d-webfont"
                    && r["supply"]["unicodeRange"].is_null()
                    && r["sourceFace"]
                        .as_str()
                        .is_some_and(|face| normalized(face) == normalized(name))
            })
        }) else {
            continue;
        };
        let Some(url) = rule["supply"]["sourceUrl"].as_str() else {
            continue;
        };
        if !resources.contains_key(url) {
            let supplied = cache
                .as_deref()
                .ok_or("사용자 캐시 경로가 없습니다".to_string())
                .and_then(|cache| prepare_resource(url, cache));
            match supplied {
                Ok(font) => {
                    resources.insert(url.to_owned(), font);
                }
                Err(error) => {
                    result
                        .unavailable
                        .push(format!("{}: {error}", request.source));
                    continue;
                }
            }
        }
        let (path, face) = resources.get(url).unwrap();
        priority_paths.push(path.clone());
        let mut faces = vec![face.clone()];
        if url == HANCOM_BATANG
            && slot == 5
            && matches!(
                normalized(&request.source).as_str(),
                "kopub바탕체light" | "kopubbatanglight"
            )
        {
            if !present("Noto Serif") {
                if !resources.contains_key(NOTO_SERIF) {
                    if let Some(cache) = cache.as_deref() {
                        match prepare_resource(NOTO_SERIF, cache) {
                            Ok(font) => {
                                resources.insert(NOTO_SERIF.into(), font);
                            }
                            Err(error) => result.unavailable.push(format!("Noto Serif: {error}")),
                        }
                    }
                }
                if let Some((path, _)) = resources.get(NOTO_SERIF) {
                    priority_paths.insert(0, path.clone());
                }
            }
            if present("Noto Serif") || resources.contains_key(NOTO_SERIF) {
                faces.insert(0, "Noto Serif".into());
            }
        } else if url == HANCOM_BATANG
            // 한글과 함께 쓰는 U+FF65도 기호 슬롯에서 같은 공개 대체 글꼴을 쓴다.
            && matches!(slot, 0 | 5)
            && matches!(
                normalized(&request.source).as_str(),
                "kopub돋움체light" | "kopubdotumlight"
            )
        {
            const NOTO_SANS: &str = "fonts/NotoSansKR-ExtraLight.woff2";
            if !present("Noto Sans KR ExtraLight") && !resources.contains_key(NOTO_SANS) {
                if let Some(cache) = cache.as_deref() {
                    match prepare_resource(NOTO_SANS, cache) {
                        Ok(font) => {
                            resources.insert(NOTO_SANS.into(), font);
                        }
                        Err(error) => result
                            .unavailable
                            .push(format!("Noto Sans KR ExtraLight: {error}")),
                    }
                }
            }
            if let Some((path, face)) = resources.get(NOTO_SANS) {
                priority_paths.insert(0, path.clone());
                faces.insert(0, face.clone());
            } else if present("Noto Sans KR ExtraLight") {
                faces.insert(0, "NotoSansKRExtraLight".into());
            }
        }
        result.glyph_fallbacks.push(serde_json::json!({"languageSlot":slot,"fontId":font_id,"source":request.source,"faces":faces}));
    }
    for (url, (path, face)) in &resources {
        let resolved = source_url(url).ok_or("문자 대체 글꼴 주소가 올바르지 않습니다")?;
        result.web_fonts.insert(face.clone(), resolved.clone());
        face_paths.insert(face.clone(), path.clone());
        if url == NOTO_SERIF {
            result.web_fonts.insert("Noto Serif".into(), resolved);
            face_paths.insert("Noto Serif".into(), path.clone());
        }
    }
    priority_paths.append(&mut result.paths);
    result.paths = priority_paths;
    let mut seen = BTreeSet::new();
    result.paths.retain(|path| seen.insert(path.clone()));
    // Skia 경로 적재와 같은 파일 선택 규칙으로 판정한다. 받아들이지 않는
    // 프로그램을 layout에만 넘겨 실제 paint도 공급됐다고 오인하지 않는다.
    // 렌더러는 호출자 경로 뒤에 이 공급 경로를 붙여 읽는다(#8597).
    let loader_paths: Vec<PathBuf> = inventory
        .paths
        .iter()
        .chain(&result.paths)
        .cloned()
        .collect();
    let scan = super::font_paths::scan_native_custom_font_files(
        &super::font_paths::custom_font_dirs(&loader_paths),
    );
    let accepted: BTreeSet<PathBuf> = scan.files.into_iter().flatten().collect();
    result.paths.retain(|path| {
        let program = path.join("font.otf");
        if accepted.contains(&program) {
            true
        } else {
            let reason = scan
                .skipped
                .iter()
                .find(|skipped| skipped.path == program)
                .map_or("Native 글꼴 공급 한도 초과", |skipped| {
                    skipped.reason.as_str()
                });
            result
                .unavailable
                .push(format!("{}: {reason}", path.display()));
            false
        }
    });
    let retained: BTreeSet<_> = result.paths.iter().cloned().collect();
    let available_face = |face: &str| {
        present(face)
            || face_paths
                .get(face)
                .is_none_or(|path| retained.contains(path))
    };
    result.mappings.retain(|_, face| available_face(face));
    result
        .generic_fallbacks
        .retain(|source| result.mappings.contains_key(source));
    result.web_fonts.retain(|face, _| available_face(face));
    for (face_name, path) in &face_paths {
        if !result.web_fonts.contains_key(face_name) {
            continue;
        }
        if let Ok(data) = std::fs::read(path.join("font.otf")) {
            if let Ok(face) = ttf_parser::Face::parse(&data, 0) {
                let range = face
                    .variation_axes()
                    .into_iter()
                    .find(|axis| axis.tag == ttf_parser::Tag::from_bytes(b"wght"))
                    .map(|axis| (axis.min_value, axis.max_value));
                result.web_font_styles.insert(
                    face_name.clone(),
                    NativeWebfontStyle {
                        weight: face.weight().to_number(),
                        italic: face.is_italic(),
                        weight_range: range,
                    },
                );
            }
        }
    }
    for fallback in &mut result.glyph_fallbacks {
        if let Some(faces) = fallback["faces"].as_array_mut() {
            faces.retain(|face| face.as_str().is_some_and(available_face));
        }
    }
    result.glyph_fallbacks.retain(|entry| {
        entry["faces"]
            .as_array()
            .is_some_and(|faces| !faces.is_empty())
    });
    for path in &result.paths {
        if let Ok(data) = std::fs::read(path.join("resource.json")) {
            if let Ok(receipt) = serde_json::from_slice(&data) {
                result.resources.push(receipt);
            }
        }
    }
    result.unavailable.sort();
    result.unavailable.dedup();
    Ok(result)
}

/// 공개 글꼴 공급 주소에서 원본을 받는다. 리다이렉트 없이 15초, [`MAX_FONT_BYTES`]까지만 읽는다.
#[cfg(feature = "native-webfont-download")]
fn download_font(url: &str) -> Result<Vec<u8>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(15)))
        .max_redirects(0)
        .build()
        .into();
    let mut response = agent
        .get(url)
        .call()
        .map_err(|e| format!("글꼴 다운로드 실패: {e}"))?;
    response
        .body_mut()
        .with_config()
        .limit(MAX_FONT_BYTES as u64)
        .read_to_vec()
        .map_err(|e| format!("글꼴 읽기 실패: {e}"))
}

/// `native-webfont-download` 없이 빌드하면 네트워크 연결을 열지 않는다. 검증된 캐시만 쓸 수 있다.
#[cfg(not(feature = "native-webfont-download"))]
fn download_font(_url: &str) -> Result<Vec<u8>, String> {
    Err("글꼴 내려받기를 넣지 않은 빌드이며 검증된 캐시가 없습니다".into())
}
