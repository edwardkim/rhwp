//! 고정형(오류 분류 계약) — 파서 오류 분류만 검사하며 조판·렌더링 출력을 검증하지 않는다.
//! 주석 갱신: 2026-12-05 KST. 새 파일이라 직전 파일 변경 커밋은 없다.
//! 시각 측정 비해당: 배포용 HWPX 는 열지 못하는 문서라 렌더링 출력이 없고, 이 검사는
//! 오류 종류(비밀번호 문서 / 배포용 미지원)만 본다. 입력은 저장소의 비밀번호 HWPX
//! `samples/HWP5-password-123456.hwpx`(manifest 의 ODF encryption-data, AES-256-CBC + PBKDF2)
//! 와, 같은 패키지의 평문 `Contents/content.hpf` 루트에 `hpf:distribution` 만 더한 파생본이다.
//! 근거: 한컴 2022 배포용 저장본 3건(10k 코퍼스 156644057·156672807·156711328, 한컴 Print 26·71·26쪽)의
//! content.hpf 루트가 `hpf:distribution="1"` 이고 모든 본문 엔트리가 ODF encryption-data 다(#8561).
//! 수정 전(devel `60db1898c7`): 파생본도 「비밀번호가 필요한 암호 문서」(EncryptedDocument) 로 분류된다.

use rhwp::parser::{parse_document, parse_document_with_password, ParseError};
use std::io::{Read, Write};

const SAMPLE: &str = "samples/HWP5-password-123456.hwpx";
const PASSWORD: &[u8] = b"123456";

fn sample() -> Vec<u8> {
    std::fs::read(SAMPLE).expect("비밀번호 HWPX 표본")
}

/// 표본 패키지를 그대로 복사하고 `Contents/content.hpf` 루트에 속성 하나만 더한다.
fn with_root_attribute(attribute: &str) -> Vec<u8> {
    let source = sample();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&source)).expect("ZIP");
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let mut patched = false;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).expect("엔트리");
        if entry.name().ok().as_deref() != Some("Contents/content.hpf") {
            out.raw_copy_file(entry).expect("원본 엔트리 복사");
            continue;
        }
        let mut text = String::new();
        entry
            .read_to_string(&mut text)
            .expect("content.hpf 는 평문");
        let start = text.find("<opf:package").expect("opf:package 루트");
        let end = start + text[start..].find('>').expect("루트 끝");
        text.insert_str(end, &format!(" {attribute}"));
        patched = true;
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        out.start_file("Contents/content.hpf", options)
            .expect("content.hpf 쓰기");
        out.write_all(text.as_bytes()).expect("content.hpf 본문");
    }
    assert!(patched, "content.hpf 를 고쳐야 한다");
    out.finish().expect("ZIP 닫기").into_inner()
}

fn unsupported_code(error: &ParseError) -> Option<&'static str> {
    match error {
        ParseError::UnsupportedFormat { code, .. } => Some(code),
        _ => None,
    }
}

#[test]
fn distribution_hwpx_is_not_reported_as_password_document() {
    let package = with_root_attribute(r#"hpf:distribution="1""#);
    let error = parse_document(&package).expect_err("배포용 HWPX 는 열지 못한다");
    assert_eq!(
        unsupported_code(&error),
        Some(rhwp::parser::HWPX_DISTRIBUTION_CODE),
        "비밀번호 문서가 아니라 배포용 미지원으로 분류: {error}"
    );
    assert!(error.to_string().contains("배포용"), "{error}");
    assert!(!error.to_string().contains("비밀번호가 필요한"), "{error}");

    // 배포용 문서에는 사용자 비밀번호가 없다. 어떤 입력도 「비밀번호 불일치」가 아니다.
    for password in [&b""[..], PASSWORD, b"wrong"] {
        let error =
            parse_document_with_password(&package, password).expect_err("비밀번호로도 열지 않는다");
        assert_eq!(
            unsupported_code(&error),
            Some(rhwp::parser::HWPX_DISTRIBUTION_CODE),
            "비밀번호 {:?}: {error}",
            String::from_utf8_lossy(password)
        );
    }
}

#[test]
fn password_hwpx_keeps_password_contract() {
    // 반례 1: 배포용 표식이 없는 원래 비밀번호 문서는 종전처럼 비밀번호를 요구하고 그 비밀번호로 열린다.
    let original = sample();
    assert!(matches!(
        parse_document(&original),
        Err(ParseError::EncryptedDocument)
    ));
    let document = parse_document_with_password(&original, PASSWORD).expect("비밀번호로 연다");
    assert!(document.header.encrypted);

    // 반례 2: 표식 값이 1 이 아니면 배포용 근거가 아니다.
    let not_distribution = with_root_attribute(r#"hpf:distribution="0""#);
    assert!(matches!(
        parse_document(&not_distribution),
        Err(ParseError::EncryptedDocument)
    ));
    parse_document_with_password(&not_distribution, PASSWORD).expect("비밀번호로 연다");
}

#[test]
fn distribution_attribute_allows_xml_spacing_and_quoted_values() {
    let package = with_root_attribute(r#"probe="a > b" hpf:distribution = '1'"#);
    for parsed in [
        parse_document(&package),
        parse_document_with_password(&package, PASSWORD),
    ] {
        let Err(error) = parsed else {
            panic!("배포용 HWPX는 열리지 않아야 한다");
        };
        assert_eq!(
            unsupported_code(&error),
            Some(rhwp::parser::HWPX_DISTRIBUTION_CODE),
            "{error}"
        );
    }
}
