use anyhow::{Context, Result, bail, ensure};
use gtk::glib;
use std::ffi::CString;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

pub const MAX_DOCUMENT_BYTES: u64 = 128 * 1024 * 1024;

#[derive(Clone, PartialEq, Eq)]
struct FileStamp {
    device: u64,
    inode: u64,
    size: u64,
    modified: (i64, i64),
    mode: u32,
    digest: glib::GString,
}

impl FileStamp {
    fn read(metadata: &fs::Metadata, digest: glib::GString) -> Self {
        Self {
            device: metadata.dev(),
            inode: metadata.ino(),
            size: metadata.len(),
            modified: (metadata.mtime(), metadata.mtime_nsec()),
            mode: metadata.mode(),
            digest,
        }
    }
}

pub struct SourceFile {
    pub path: PathBuf,
    stamp: FileStamp,
}

fn read_file(path: &Path) -> Result<(Vec<u8>, FileStamp)> {
    let mut file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(path)?;
    let before = file.metadata()?;
    ensure!(
        before.is_file() && (1..=MAX_DOCUMENT_BYTES).contains(&before.len()),
        "크기가 1바이트부터 128 MiB인 일반 파일을 열 수 있습니다."
    );
    let mut data = Vec::new();
    (&mut file)
        .take(MAX_DOCUMENT_BYTES + 1)
        .read_to_end(&mut data)?;
    let after = file.metadata()?;
    let digest = digest(&data)?;
    let before = FileStamp::read(&before, digest.clone());
    let after = FileStamp::read(&after, digest);
    ensure!(
        before == after && data.len() as u64 == after.size,
        "읽는 동안 파일이 바뀌었습니다."
    );
    Ok((data, after))
}

fn digest(data: &[u8]) -> Result<glib::GString> {
    glib::compute_checksum_for_data(glib::ChecksumType::Sha256, data)
        .context("파일의 지문을 계산할 수 없습니다.")
}

impl SourceFile {
    pub fn open(path: &Path) -> Result<(Vec<u8>, Self)> {
        let path = path.canonicalize().context("문서 경로를 열 수 없습니다.")?;
        let (data, stamp) = read_file(&path).context("문서를 읽을 수 없습니다.")?;
        Ok((data, Self { path, stamp }))
    }

    pub fn publish(source: Option<&Self>, requested: &Path, data: &[u8]) -> Result<Self> {
        let filename = requested
            .file_name()
            .context("저장할 파일 이름이 없습니다.")?;
        let directory = requested
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .canonicalize()?;
        let path = directory.join(filename);
        let replacing = source.filter(|source| path == source.path);
        if let Some(source) = replacing {
            source.require_unchanged()?;
        }
        let mut staged = tempfile::Builder::new()
            .prefix(".rhwp-save-")
            .tempfile_in(&directory)?;
        if let Some(source) = replacing {
            staged
                .as_file()
                .set_permissions(fs::Permissions::from_mode(source.stamp.mode & 0o777))?;
        }
        staged.write_all(data)?;
        staged.as_file().sync_all()?;
        let stamp = FileStamp::read(&staged.as_file().metadata()?, digest(data)?);
        if let Some(source) = replacing {
            source.require_unchanged()?;
            exchange(staged.path(), &path)
                .context("원본 파일을 안전하게 교체할 수 없습니다. 다른 이름으로 저장해 주세요.")?;
            // The exchanged file remains reachable until its identity and bytes are verified.
            // Preserve it as a recovery file if another process changed the destination.
            if !read_file(staged.path()).is_ok_and(|(_, displaced)| displaced == source.stamp) {
                staged.disable_cleanup(true);
                bail!(
                    "저장 도중 원본 경로에서 충돌을 감지했습니다. 기존 파일을 보존했습니다. {}",
                    staged.path().display()
                );
            }
            staged.close()?;
        } else {
            staged
                .persist_noclobber(&path)
                .context("새 파일을 저장할 수 없습니다. 기존 파일을 확인해 주세요.")?;
        }
        File::open(directory)?.sync_all()?;
        ensure!(
            read_file(&path).is_ok_and(|(_, observed)| observed == stamp),
            "게시한 파일을 확인할 수 없습니다. 편집 내용을 유지합니다."
        );
        Ok(Self { path, stamp })
    }

    fn require_unchanged(&self) -> Result<()> {
        ensure!(
            read_file(&self.path).is_ok_and(|(_, stamp)| stamp == self.stamp),
            "열어 둔 원본이 외부에서 바뀌었습니다. 다른 이름으로 저장해 주세요."
        );
        Ok(())
    }
}

fn exchange(first: &Path, second: &Path) -> std::io::Result<()> {
    let first = CString::new(first.as_os_str().as_bytes())?;
    let second = CString::new(second.as_os_str().as_bytes())?;
    // Both C strings are NUL-terminated and live for this synchronous syscall.
    let status = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            first.as_ptr(),
            libc::AT_FDCWD,
            second.as_ptr(),
            libc::RENAME_EXCHANGE,
        )
    };
    if status == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guards_external_writes_and_keeps_successive_saves() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("sample.hwp");
        fs::write(&path, b"original")?;
        let (_, source) = SourceFile::open(&path)?;
        let source = SourceFile::publish(Some(&source), &path, b"first save")?;
        let source = SourceFile::publish(Some(&source), &path, b"second save")?;
        assert_eq!(fs::read(&path)?, b"second save");
        fs::write(&path, b"external")?;
        assert!(SourceFile::publish(Some(&source), &path, b"edited").is_err());
        assert_eq!(fs::read(&path)?, b"external");
        let copy = dir.path().join("copy.hwpx");
        SourceFile::publish(None, &copy, b"edited")?;
        assert!(SourceFile::publish(None, &copy, b"other").is_err());
        assert_eq!(fs::read(&copy)?, b"edited");
        Ok(())
    }
}
