//! 같은 그림이 연달아 나올 때만 직전 data URI를 재사용한다.

use base64::Engine;
use std::sync::Arc;

const MAX_RETAINED_BYTES: usize = 4 * 1024 * 1024;

struct Entry {
    mime: &'static str,
    bytes: Box<[u8]>,
    uri: Arc<String>,
}

#[derive(Default)]
pub(super) struct ImageUris {
    last: Option<Entry>,
    disabled: bool,
}

impl ImageUris {
    pub(super) fn clear(&mut self) {
        self.last = None;
    }

    /// 출력 예약량을 따르는 경로에서는 별도의 그림 사본을 보관하지 않는다.
    pub(super) fn disable(&mut self) {
        self.clear();
        self.disabled = true;
    }

    pub(super) fn encode(&mut self, mime: &'static str, bytes: &[u8]) -> Arc<String> {
        // 호출자가 같은 버퍼나 BinData 번호를 다시 쓸 수 있다. 효과와 EXIF
        // 방향 보정까지 마친 실제 입력을 비교해야 한다.
        if let Some(last) = &self.last {
            if last.mime == mime && last.bytes.as_ref() == bytes {
                return Arc::clone(&last.uri);
            }
        }
        self.clear();
        let prefix_len = "data:".len() + mime.len() + ";base64,".len();
        let mut uri = String::with_capacity(prefix_len + bytes.len().div_ceil(3) * 4);
        uri.push_str("data:");
        uri.push_str(mime);
        uri.push_str(";base64,");
        base64::engine::general_purpose::STANDARD.encode_string(bytes, &mut uri);
        let uri = Arc::new(uri);
        if !self.disabled && bytes.len().saturating_add(uri.capacity()) <= MAX_RETAINED_BYTES {
            self.last = Some(Entry {
                mime,
                bytes: bytes.into(),
                uri: Arc::clone(&uri),
            });
        }
        uri
    }
}
