//! 내장 EMF가 좌표 변환으로 돌린 글자를 바깥 WMF의 글자 레코드에 되살린다.
//!
//! WMF에는 좌표 변환이 없다. GDI는 돌린 글줄을 옮길 때 글자마다 자리를 계산해 따로
//! 적지만 글꼴의 `Escapement`는 0으로 남긴다. 그래서 WMF만 읽으면 글자가 선 채로
//! 쌓인다. DBCS 글자는 바이트마다 나뉘어 글자도 알아볼 수 없게 된다.

use std::collections::VecDeque;

use crate::wmf::parser::CharacterSet;

/// 내장 EMF의 글자 레코드 하나.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EnhancedText {
    pub(crate) text: String,
    /// 좌표 변환이 글줄을 돌린 각도(반시계 방향, 0.1도).
    pub(crate) escapement: i16,
}

/// 바깥 WMF의 글자 레코드 하나가 대응하는 원문 조각.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RotatedPiece {
    /// 이 레코드의 바이트에서 시작하는 글자. 앞 레코드가 시작한 글자의 나머지면 비어 있다.
    pub(super) text: String,
    pub(super) escapement: i16,
}

#[derive(Debug, Default)]
pub(super) struct EnhancedTexts {
    texts: VecDeque<EnhancedText>,
    /// 맨 앞 글줄에서 이미 대응시킨 바이트 수.
    consumed: usize,
}

impl EnhancedTexts {
    pub(super) fn new(texts: VecDeque<EnhancedText>) -> Self {
        Self { texts, consumed: 0 }
    }

    /// 두 글자 순서가 어긋나면 대응하지 않는 그림이므로 남은 원문을 쓰지 않는다.
    pub(super) fn forget(&mut self) {
        self.texts.clear();
        self.consumed = 0;
    }

    /// 글자 레코드의 바이트를 원문에서 차례로 소비한다. 돌린 글줄의 조각만 돌려준다.
    pub(super) fn take(&mut self, bytes: &[u8], charset: CharacterSet) -> Option<RotatedPiece> {
        if bytes.is_empty() {
            return None;
        }
        let front = self.texts.front()?;
        let start = self.consumed;
        let end = start + bytes.len();
        let mut offset = 0;
        let mut text = String::new();
        let mut matches = true;
        for ch in front.text.chars() {
            let (encoded, exact) = encode(ch, charset);
            for (index, byte) in encoded.iter().enumerate() {
                let position = offset + index;
                if (start..end).contains(&position) {
                    matches &= !exact || bytes[position - start] == *byte;
                }
            }
            if (start..end).contains(&offset) {
                text.push(ch);
            }
            offset += encoded.len();
        }
        if !matches || end > offset {
            self.forget();
            return None;
        }
        let escapement = front.escapement;
        if end == offset {
            self.texts.pop_front();
            self.consumed = 0;
        } else {
            self.consumed = end;
        }
        (escapement != 0).then_some(RotatedPiece { text, escapement })
    }
}

/// 글자를 글꼴 문자 집합의 바이트로 바꾼다. 옮길 수 없는 글자는 GDI가 비슷한
/// 한 바이트로 바꾸므로 길이만 맞추고 값은 대조하지 않는다.
fn encode(ch: char, charset: CharacterSet) -> (Vec<u8>, bool) {
    if charset != CharacterSet::SYMBOL_CHARSET {
        let encoding: &'static encoding_rs::Encoding = charset.into();
        let mut buffer = [0; 4];
        let (bytes, _, errors) = encoding.encode(ch.encode_utf8(&mut buffer));
        if !errors {
            return (bytes.into_owned(), true);
        }
    }
    (vec![0; ch.len_utf16()], false)
}
