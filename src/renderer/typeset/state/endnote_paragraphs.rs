//! 조판 상태가 보관하는 미주 문단과 문단마다의 판 번호.
//!
//! 미주 단 재생은 같은 문단을 재생마다 복제하고 구성한다. 문단이 앞 재생 때와 같은지 알 수
//! 있어야 그 준비를 다시 쓸 수 있으므로, 문단을 넣거나 고칠 때마다 그 자리에 새 판 번호를 준다.

use crate::model::paragraph::Paragraph;
use std::sync::atomic::{AtomicU64, Ordering};

/// 0 은 본문 문단의 자리로 남겨 둔다(`replay_slots::BODY_VERSION`).
static NEXT_VERSION: AtomicU64 = AtomicU64::new(1);

fn next_version() -> u64 {
    NEXT_VERSION.fetch_add(1, Ordering::Relaxed)
}

/// 읽기는 `Vec<Paragraph>` 그대로이고, 쓰기는 판 번호를 바꾸는 메서드만 거친다.
///
/// 판 번호는 프로세스 전역에서 한 번만 발급하므로 번호가 같은 두 문단은 내용이 같다.
/// 상태를 복제하면 번호도 따라가고, 어느 쪽이든 다음 쓰기에서 새 번호를 받는다.
#[derive(Clone, Default)]
pub(in crate::renderer::typeset) struct EndnoteParagraphs {
    paragraphs: Vec<Paragraph>,
    versions: Vec<u64>,
}

impl std::ops::Deref for EndnoteParagraphs {
    type Target = Vec<Paragraph>;
    fn deref(&self) -> &Vec<Paragraph> {
        &self.paragraphs
    }
}

impl EndnoteParagraphs {
    pub(super) fn push(&mut self, paragraph: Paragraph) {
        self.paragraphs.push(paragraph);
        self.versions.push(next_version());
    }

    /// 고칠 수 있는 참조를 내주는 순간 판이 바뀐 것으로 본다.
    pub(super) fn get_mut(&mut self, index: usize) -> Option<&mut Paragraph> {
        let paragraph = self.paragraphs.get_mut(index)?;
        self.versions[index] = next_version();
        Some(paragraph)
    }

    pub(in crate::renderer::typeset) fn version(&self, index: usize) -> Option<u64> {
        self.versions.get(index).copied()
    }

    pub(super) fn into_vec(self) -> Vec<Paragraph> {
        self.paragraphs
    }
}
