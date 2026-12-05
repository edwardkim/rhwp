//! HWP/HWPX 하이퍼링크 Command의 공통 주소 인코딩 (#6963).

use crate::error::HwpError;

/// 첫 번째 비이스케이프 세미콜론 앞의 주소를 읽는다.
/// 기존 문서의 mail/file/bookmark도 조회할 수 있도록 읽기에는 scheme 제한을 두지 않는다.
/// 책갈피 주소는 이름의 앞뒤 공백까지 그대로 돌려준다.
pub fn command_uri(command: &str) -> String {
    let (address, kind) = command_parts(command);
    if bookmark_name(&address, kind).is_some() {
        address
    } else {
        address.trim().to_string()
    }
}

/// 주소(이스케이프를 푼 첫 필드)와 그 다음 필드(링크 종류)를 나눈다.
fn command_parts(command: &str) -> (String, Option<&str>) {
    let mut out = String::new();
    let mut chars = command.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' => {
                if let Some((_, next)) = chars.next() {
                    out.push(next);
                }
            }
            ';' => return (out, command[i + 1..].split(';').next()),
            _ => out.push(c),
        }
    }
    (out, None)
}

/// 책갈피 링크의 이름. 이 crate는 책갈피를 종류 `0`(`?<이름>;0;0;0;`),
/// 웹·파일 목적지를 종류 `1`(`<주소>;1;0;0;`)로 쓰므로 종류 `1`은 `?`로 시작해도 책갈피가 아니다.
fn bookmark_name<'a>(address: &'a str, kind: Option<&str>) -> Option<&'a str> {
    address
        .strip_prefix('?')
        .filter(|name| !name.trim().is_empty() && kind != Some("1"))
}

/// 웹 주소를 한컴의 URL 형식 Command로 만든다. 입력을 자동 정규화하지 않는다.
/// 이 검사는 scheme/authority/공백 계약이며 DNS 조회나 접속 가능성 검사가 아니다.
pub fn web_command(uri: &str) -> Result<String, HwpError> {
    let invalid = || HwpError::InvalidField("공백 없는 HTTP/HTTPS 절대 주소가 필요합니다".into());
    let (scheme, rest) = uri.split_once("://").ok_or_else(invalid)?;
    if !(scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
        || uri
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
    {
        return Err(invalid());
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.starts_with(':') || authority.contains('@') {
        return Err(invalid());
    }
    let mut command = String::with_capacity(uri.len() + 16);
    for c in uri.chars() {
        if matches!(c, '\\' | ':' | ';' | '#') {
            command.push('\\');
        }
        command.push(c);
    }
    command.push_str(";1;0;0;");
    checked_length(command)
}

/// 문서 내부 책갈피 링크의 한컴 Command(`?<이름>;0;0;0;`)를 만든다.
/// 한컴 실측(HWP `hwpctl_Action_Table__v1.1.hwp`, HWPX `TargetType=BOOKMARK`)처럼 `\ : ;`만 escape한다.
pub fn bookmark_command(name: &str) -> Result<String, HwpError> {
    if name.trim().is_empty() || name.chars().any(char::is_control) {
        return Err(HwpError::InvalidField(
            "책갈피 이름이 비어 있거나 제어 문자를 포함합니다".into(),
        ));
    }
    let mut command = String::with_capacity(name.len() + 8);
    command.push('?');
    for c in name.chars() {
        if matches!(c, '\\' | ':' | ';') {
            command.push('\\');
        }
        command.push(c);
    }
    command.push_str(";0;0;0;");
    checked_length(command)
}

/// Command가 문서 내부 책갈피 링크이면 책갈피 이름을 돌려준다.
pub fn command_bookmark(command: &str) -> Option<String> {
    let (address, kind) = command_parts(command);
    bookmark_name(&address, kind).map(str::to_string)
}

fn checked_length(command: String) -> Result<String, HwpError> {
    // HWP5 CTRL_HEADER의 command 길이는 u16 UTF-16 code unit 수다.
    if command.encode_utf16().count() > u16::MAX as usize {
        return Err(HwpError::InvalidField(
            "하이퍼링크 주소가 너무 깁니다".into(),
        ));
    }
    Ok(command)
}

/// Destination semantics shared by editing, output and host click routing.
/// Classification never opens a file, network connection or application.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LinkDestinationKind {
    Web,
    Mail,
    DocumentAnchor,
    RelativeFile,
    LocalFile,
    RegisteredApplication,
}

pub fn classify_destination(uri: &str) -> Option<LinkDestinationKind> {
    use LinkDestinationKind::*;
    if uri.is_empty() || uri.chars().any(char::is_control) {
        return None;
    }
    if let Some(anchor) = uri.strip_prefix('#') {
        // Match the complete bookmark name, including its leading and trailing spaces.
        return (!anchor.trim().is_empty()).then_some(DocumentAnchor);
    }
    if uri.trim() != uri {
        return None;
    }
    if uri.starts_with('/')
        || uri.starts_with("\\\\")
        || (uri.as_bytes().get(1) == Some(&b':')
            && uri.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            && uri
                .as_bytes()
                .get(2)
                .is_some_and(|b| matches!(b, b'/' | b'\\')))
    {
        return Some(LocalFile);
    }
    if let Some((scheme, rest)) = uri.split_once(':') {
        if rest.is_empty()
            || !scheme
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphabetic)
            || !scheme
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
        {
            return None;
        }
        return match scheme.to_ascii_lowercase().as_str() {
            "http" | "https" => web_command(uri).ok().map(|_| Web),
            "mailto" => (!rest.trim().is_empty()).then_some(Mail),
            "file" => Some(LocalFile),
            "javascript" | "vbscript" | "data" => None,
            _ => Some(RegisteredApplication),
        };
    }
    Some(RelativeFile)
}

/// Preserve the selected destination verbatim through HWP/HWPX command escaping.
pub fn destination_command(uri: &str) -> Result<String, HwpError> {
    classify_destination(uri)
        .ok_or_else(|| HwpError::InvalidField("유효한 링크 목적지가 필요합니다".into()))?;
    let mut command = String::with_capacity(uri.len() + 16);
    for c in uri.chars() {
        if matches!(c, '\\' | ':' | ';' | '#') {
            command.push('\\');
        }
        command.push(c);
    }
    command.push_str(";1;0;0;");
    if command.encode_utf16().count() > u16::MAX as usize {
        return Err(HwpError::InvalidField(
            "하이퍼링크 주소가 너무 깁니다".into(),
        ));
    }
    Ok(command)
}
