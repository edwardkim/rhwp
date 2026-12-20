use super::super::Target;
use super::{EditReceipt, EditorInfo, Page, Worker};
use crate::file_store::MAX_DOCUMENT_BYTES;
use anyhow::{Context, Result, ensure};
use gtk::glib;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::SystemTime;

const MAGIC: &[u8] = b"RHWP-GTK-RECOVERY-1\n";
const EXTENSION: &str = "rhwp-recovery";
const MAX_HEADER_BYTES: usize = 8 * 1024;
const MAX_FILES: usize = 32;
const MAX_DIRECTORY_FILES: usize = 4096;
const MAX_TOTAL_BYTES: u64 = 256 * 1024 * 1024;
const MAX_ENVELOPE_BYTES: u64 =
    MAX_DOCUMENT_BYTES + MAX_HEADER_BYTES as u64 + MAGIC.len() as u64 + 4;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum RecoveryFormat {
    Hwpx,
    Hwp,
}

impl RecoveryFormat {
    fn matches_bytes(self, bytes: &[u8]) -> bool {
        match self {
            Self::Hwpx => bytes.starts_with(b"PK\x03\x04"),
            Self::Hwp => bytes.starts_with(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"),
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct RecoveryHeader {
    name: String,
    format: RecoveryFormat,
    revision: u64,
    byte_length: u64,
    checksum: String,
}

struct RecoveryLease {
    path: PathBuf,
    lock_path: PathBuf,
    _lock: File,
    discarded: Mutex<bool>,
}

impl RecoveryLease {
    fn new(path: PathBuf, lock_path: PathBuf, lock: File) -> Self {
        Self {
            path,
            lock_path,
            _lock: lock,
            discarded: Mutex::new(false),
        }
    }

    fn state(&self) -> Result<MutexGuard<'_, bool>> {
        self.discarded
            .lock()
            .map_err(|_| anyhow::anyhow!("복구 사본 상태를 읽을 수 없습니다."))
    }
}

impl Drop for RecoveryLease {
    fn drop(&mut self) {
        // No data file can be discovered for reopening while its unused lock is removed.
        if fs::symlink_metadata(&self.path)
            .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
        {
            let _ = fs::remove_file(&self.lock_path);
        }
    }
}

#[derive(Clone)]
pub struct RecoveryFile {
    lease: Arc<RecoveryLease>,
    name: String,
    modified: SystemTime,
    captured: Option<Target>,
}

impl RecoveryFile {
    pub fn display_name(&self) -> &str {
        &self.name
    }

    pub fn modified(&self) -> SystemTime {
        self.modified
    }

    pub fn candidates() -> Result<Vec<Self>> {
        let directory = recovery_directory()?;
        let mut candidates = Vec::new();
        for path in checkpoints(&directory)? {
            let lock_path = path.with_extension("lock");
            let Some(lock) = claim(&lock_path)? else {
                continue;
            };
            let lease = Arc::new(RecoveryLease::new(path, lock_path, lock));
            if let Ok((_, header, modified)) = read_header(&lease.path) {
                candidates.push(Self {
                    lease,
                    name: header.name,
                    modified,
                    captured: None,
                });
            }
        }
        candidates.sort_unstable_by_key(|file| std::cmp::Reverse(file.modified));
        Ok(candidates)
    }

    pub fn discard(&self) -> Result<()> {
        let mut discarded = self.lease.state()?;
        match fs::remove_file(&self.lease.path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error).context("복구 사본을 지울 수 없습니다."),
        }
        *discarded = true;
        Ok(())
    }

    fn read(&self) -> Result<Vec<u8>> {
        let discarded = self.lease.state()?;
        ensure!(!*discarded, "이미 지운 복구 사본입니다.");
        let (file, header, _) = read_header(&self.lease.path)?;
        let mut bytes = Vec::with_capacity(header.byte_length as usize);
        file.take(header.byte_length + 1).read_to_end(&mut bytes)?;
        ensure!(
            bytes.len() as u64 == header.byte_length
                && header.format.matches_bytes(&bytes)
                && checksum(&bytes)? == header.checksum,
            "복구 사본의 문서가 손상되었습니다."
        );
        Ok(bytes)
    }
}

impl Worker {
    pub fn capture_recovery(
        &mut self,
        page: Page,
        previous: Option<&RecoveryFile>,
        stop: &AtomicBool,
    ) -> Result<RecoveryFile> {
        let info = self.feature_document(page, stop)?;
        ensure!(info.is_dirty, "복구할 변경 사항이 없습니다.");
        let target = info.document.target;
        let previous = previous.filter(|file| {
            file.captured
                .is_none_or(|old| old.document_id == target.document_id)
        });
        if let Some(file) = previous.filter(|file| file.captured == Some(target)) {
            return Ok(file.clone());
        }
        let name: String = self
            .source
            .as_ref()
            .and_then(|source| source.path.file_name())
            .map(|name| {
                name.to_string_lossy()
                    .chars()
                    .filter(|ch| !ch.is_control())
                    .take(128)
                    .collect()
            })
            .filter(|name: &String| !name.is_empty())
            .or_else(|| previous.map(|file| file.name.clone()))
            .unwrap_or_else(|| "제목 없는 문서".into());
        let (format, bytes) =
            if let Some(bytes) = self.recovery_bytes(&info, RecoveryFormat::Hwpx, stop)? {
                (RecoveryFormat::Hwpx, bytes)
            } else {
                (
                    RecoveryFormat::Hwp,
                    self.recovery_bytes(&info, RecoveryFormat::Hwp, stop)?
                        .context("편집 내용을 손실 없이 복구 사본에 저장할 수 없습니다.")?,
                )
            };
        let directory = recovery_directory()?;
        let lease = match previous {
            Some(file) => file.lease.clone(),
            None => {
                let temporary = tempfile::Builder::new()
                    .prefix("checkpoint-")
                    .rand_bytes(16)
                    .suffix(".lock")
                    .tempfile_in(&directory)?;
                let (lock, lock_path) = temporary.keep()?;
                ensure!(try_lock(&lock)?, "복구 사본을 잠글 수 없습니다.");
                Arc::new(RecoveryLease::new(
                    lock_path.with_extension(EXTENSION),
                    lock_path,
                    lock,
                ))
            }
        };
        let header = RecoveryHeader {
            name: name.clone(),
            format,
            revision: target.revision,
            byte_length: bytes.len() as u64,
            checksum: checksum(&bytes)?,
        };
        write_checkpoint(&directory, &lease, &header, &bytes, stop)?;
        Ok(RecoveryFile {
            lease,
            name,
            modified: SystemTime::now(),
            captured: Some(target),
        })
    }

    fn recovery_bytes(
        &self,
        info: &EditorInfo,
        format: RecoveryFormat,
        stop: &AtomicBool,
    ) -> Result<Option<Vec<u8>>> {
        ensure!(
            !stop.load(Ordering::Relaxed),
            "복구 사본 저장을 취소했습니다."
        );
        let target = info.document.target;
        // Drain this request while closing so every acquired buffer and token is retired.
        let drain = AtomicBool::new(false);
        let prepared = self.current(json!({"op": "prepareSave", "format": format}), &drain)?;
        let token = prepared["token"].as_u64();
        let buffer = prepared["buffer"].as_u64();
        let copied = (|| {
            ensure!(
                prepared["kind"] == "preparedSave"
                    && token.is_some()
                    && prepared["documentId"].as_u64() == Some(target.document_id)
                    && prepared["revision"].as_u64() == Some(target.revision),
                "현재 문서와 다른 복구 결과를 받았습니다."
            );
            let losses = prepared["report"]["count"]
                .as_u64()
                .context("복구 문서의 손실 여부를 읽을 수 없습니다.")?;
            let buffer = buffer.context("복구 문서 버퍼가 없습니다.")?;
            if losses != 0 {
                return Ok(None);
            }
            let length = prepared["byteLength"]
                .as_u64()
                .filter(|size| (1..=MAX_DOCUMENT_BYTES).contains(size))
                .context("복구 문서의 크기가 올바르지 않습니다.")?;
            let mut bytes = vec![0; length as usize];
            // Native retains the buffer on the current worker-owner thread.
            let reply = self
                .api
                .response(unsafe { (self.api.copy)(buffer, bytes.as_mut_ptr(), bytes.len()) })?;
            ensure!(
                reply["byteLength"].as_u64() == Some(length) && format.matches_bytes(&bytes),
                "복구 문서의 바이트가 일치하지 않습니다."
            );
            Ok::<_, anyhow::Error>(Some(bytes))
        })();
        let released = buffer.map(|id| self.api.release_buffer(id)).transpose();
        let cancelled = token
            .map(|token| {
                self.submit(
                    json!({"op": "cancelSave", "documentId": target.document_id, "token": token}),
                    &drain,
                )
            })
            .transpose();
        let copied = copied?;
        released?;
        let status = cancelled?.context("복구 문서의 저장 상태를 확인할 수 없습니다.")?;
        ensure!(
            status["kind"] == "saveStatus"
                && status["documentId"].as_u64() == Some(target.document_id)
                && status["status"]["revision"].as_u64() == Some(target.revision)
                && status["isDirty"] == true,
            "복구 사본 저장 후 편집 상태를 확인할 수 없습니다."
        );
        Ok(copied)
    }

    pub fn open_recovery(
        &mut self,
        recovery: &RecoveryFile,
        stop: &AtomicBool,
    ) -> Result<EditReceipt> {
        let capabilities = self.api.response(unsafe { (self.api.capabilities)() })?;
        ensure!(
            capabilities["recoveryOpen"] == true,
            "이 Native 라이브러리는 복구 문서 열기를 지원하지 않습니다."
        );
        let bytes = recovery.read()?;
        ensure!(
            !stop.load(Ordering::Relaxed),
            "복구 문서 열기를 취소했습니다."
        );
        let replace = self.active.map(|document| document.target);
        let response = self.wait(
            self.api.send(
                json!({"op": "workerOpenRecovery", "worker": self.handle,
            "replace": replace}),
                &bytes,
            )?,
            stop,
        )?;
        let info: EditorInfo = serde_json::from_value(response["info"].clone())?;
        ensure!(
            response["kind"] == "info" && info.is_dirty,
            "Native 복구 문서의 편집 상태를 확인할 수 없습니다."
        );
        self.active = Some(info.document);
        self.source = None;
        self.preferred_x = None;
        self.editor_receipt(0, false, stop)
    }
}

fn recovery_directory() -> Result<PathBuf> {
    let app = glib::user_data_dir().join("kr.rhwp.GtkViewer");
    fs::create_dir_all(&app)?;
    let directory = app.join("recovery");
    match DirBuilder::new().mode(0o700).create(&directory) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error).context("복구 폴더를 만들 수 없습니다."),
    }
    let info = fs::symlink_metadata(&directory)?;
    // geteuid does not depend on any borrowed pointer.
    ensure!(
        info.is_dir() && info.uid() == unsafe { libc::geteuid() } && info.mode() & 0o077 == 0,
        "복구 폴더의 소유자 또는 권한이 올바르지 않습니다."
    );
    Ok(directory)
}

fn checkpoints(directory: &Path) -> Result<Vec<PathBuf>> {
    let mut result = Vec::new();
    for (index, entry) in fs::read_dir(directory)?.enumerate() {
        ensure!(
            index < MAX_DIRECTORY_FILES,
            "복구 폴더에 파일이 너무 많습니다."
        );
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_file()
            && path.extension().is_some_and(|ext| ext == EXTENSION)
            && path
                .file_stem()
                .and_then(|name| name.to_str())
                .and_then(|name| name.strip_prefix("checkpoint-"))
                .is_some_and(|id| {
                    id.len() == 16 && id.bytes().all(|byte| byte.is_ascii_alphanumeric())
                })
        {
            result.push(path);
        }
    }
    ensure!(result.len() <= MAX_FILES, "복구 사본이 너무 많습니다.");
    Ok(result)
}

fn claim(path: &Path) -> Result<Option<File>> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    ensure!(
        file.metadata()?.is_file(),
        "복구 잠금 파일이 올바르지 않습니다."
    );
    Ok(try_lock(&file)?.then_some(file))
}

fn try_lock(file: &File) -> Result<bool> {
    // The descriptor is held for the lifetime of this advisory lock.
    let result = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if result == 0 {
        return Ok(true);
    }
    let error = io::Error::last_os_error();
    if error.kind() == io::ErrorKind::WouldBlock {
        Ok(false)
    } else {
        Err(error.into())
    }
}

fn checksum(bytes: &[u8]) -> Result<String> {
    Ok(
        glib::compute_checksum_for_data(glib::ChecksumType::Sha256, bytes)
            .context("복구 문서의 지문을 계산할 수 없습니다.")?
            .to_string(),
    )
}

fn read_header(path: &Path) -> Result<(File, RecoveryHeader, SystemTime)> {
    let mut file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    let info = file.metadata()?;
    ensure!(
        info.is_file() && info.len() <= MAX_ENVELOPE_BYTES && info.mode() & 0o077 == 0,
        "복구 사본 파일의 크기 또는 권한이 올바르지 않습니다."
    );
    let mut magic = [0; MAGIC.len()];
    file.read_exact(&mut magic)?;
    ensure!(magic == MAGIC, "복구 사본의 형식이 올바르지 않습니다.");
    let mut size = [0; 4];
    file.read_exact(&mut size)?;
    let size = u32::from_le_bytes(size) as usize;
    ensure!(
        (1..=MAX_HEADER_BYTES).contains(&size),
        "복구 사본의 정보가 너무 큽니다."
    );
    let mut json = vec![0; size];
    file.read_exact(&mut json)?;
    let header: RecoveryHeader = serde_json::from_slice(&json)?;
    ensure!(
        (1..=128).contains(&header.name.chars().count())
            && !header.name.chars().any(char::is_control)
            && (1..=MAX_DOCUMENT_BYTES).contains(&header.byte_length)
            && header.byte_length + (MAGIC.len() + 4 + size) as u64 == info.len(),
        "복구 사본의 문서 정보가 올바르지 않습니다."
    );
    Ok((file, header, info.modified()?))
}

fn write_checkpoint(
    directory: &Path,
    lease: &RecoveryLease,
    header: &RecoveryHeader,
    bytes: &[u8],
    stop: &AtomicBool,
) -> Result<()> {
    let discarded = lease.state()?;
    ensure!(!*discarded, "이미 지운 복구 사본입니다.");
    let header = serde_json::to_vec(header)?;
    ensure!(
        header.len() <= MAX_HEADER_BYTES,
        "복구 사본의 정보가 너무 큽니다."
    );
    let _quota = claim(&directory.join("quota.lock"))?
        .context("다른 RHWP 창에서 복구 사본을 저장하고 있습니다.")?;
    let mut total = (MAGIC.len() + 4 + header.len() + bytes.len()) as u64;
    let mut count = 1;
    for path in checkpoints(directory)?
        .into_iter()
        .filter(|path| *path != lease.path)
    {
        match fs::symlink_metadata(path) {
            Ok(info) => {
                total = total.saturating_add(info.len());
                count += 1;
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    ensure!(
        total <= MAX_TOTAL_BYTES && count <= MAX_FILES,
        "복구 사본 저장 공간이 부족합니다."
    );
    let mut temporary = tempfile::Builder::new()
        .prefix(".rhwp-checkpoint-")
        .tempfile_in(directory)?;
    temporary.write_all(MAGIC)?;
    temporary.write_all(&(header.len() as u32).to_le_bytes())?;
    temporary.write_all(&header)?;
    temporary.write_all(bytes)?;
    temporary.as_file().sync_all()?;
    ensure!(
        !stop.load(Ordering::Relaxed),
        "복구 사본 저장을 취소했습니다."
    );
    temporary
        .persist(&lease.path)
        .context("복구 사본을 게시할 수 없습니다.")?;
    File::open(directory)?.sync_all()?;
    Ok(())
}
