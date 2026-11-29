import Foundation
import Rhwp

#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif

struct RecoveryImage {
    let format: String
    let revision: UInt64
    let bytes: Data
}

extension NativeViewer {
    func recoveryImage(for expected: ViewerDocument) throws -> RecoveryImage? {
        let info = try currentInfo()
        guard let document, document.id == expected.id, document.revision == expected.revision,
              document.isDirty, info["compositionId"] is NSNull else { return nil }
        for format in ["hwpx", "hwp"] {
            if let image = try recoveryImage(format: format, document: document) { return image }
        }
        return nil
    }

    private func recoveryImage(format: String, document: ViewerDocument) throws -> RecoveryImage? {
        let reply = try editorRequest("prepareSave", ["format": format])
        let buffer = reply["buffer"] as? UInt64
        defer { if let buffer { try? Rhwp.sessionBufferRelease(buffer: buffer) } }
        guard let token = reply["token"] as? UInt64 else { throw ViewerError.invalidReply }
        let cancel: [String: Any] = ["op": "cancelSave", "documentId": document.id, "token": token]
        let bytes: Data?
        do {
            guard reply["documentId"] as? UInt64 == document.id,
                  reply["revision"] as? UInt64 == document.revision,
                  let report = reply["report"] as? [String: Any], let losses = report["count"] as? Int,
                  let buffer, let length = reply["byteLength"] as? Int else { throw ViewerError.invalidReply }
            bytes = losses == 0 ? try Rhwp.sessionBufferCopy(buffer: buffer, byteLength: length) : nil
        } catch {
            _ = try? submit(cancel)
            throw error
        }
        // A recovery never acknowledges a document save or adopts a source path.
        _ = try submit(cancel)
        return bytes.map { RecoveryImage(format: format, revision: document.revision, bytes: $0) }
    }
}

struct RecoveryCandidate {
    let lease: RecoveryLease
    let info: RecoveryInfo
    let bytes: Data
}

struct RecoveryInfo: Codable {
    let format: String
    let revision: UInt64
    let name: String
    let savedAt: Date
    let byteCount: Int
    let checksum: UInt64
}

struct RecoveryStore {
    let directory: URL

    static func applicationStore() throws -> RecoveryStore {
        let root = try FileManager.default.url(for: .applicationSupportDirectory, in: .userDomainMask,
                                               appropriateFor: nil, create: true)
        return RecoveryStore(directory: root.appendingPathComponent("kr.rhwp.appkit/Recovery", isDirectory: true))
    }

    func newLease() throws -> RecoveryLease {
        try ensureDirectory()
        guard let lease = try claim(UUID()) else { throw ViewerError.invalidReply }
        return lease
    }

    func latest() throws -> RecoveryCandidate? {
        try ensureDirectory()
        let keys: Set<URLResourceKey> = [.contentModificationDateKey, .isRegularFileKey]
        let paths = try checkpointPaths()
            .compactMap { path -> (UUID, Date)? in
                let values = try? path.resourceValues(forKeys: keys)
                guard let id = UUID(uuidString: path.deletingPathExtension().lastPathComponent),
                      values?.isRegularFile == true else { return nil }
                return (id, values?.contentModificationDate ?? .distantPast)
            }
            .sorted { $0.1 > $1.1 }
        for (id, _) in paths {
            guard let lease = try claim(id) else { continue }
            if let candidate = try? lease.read() { return candidate }
        }
        return nil
    }

    fileprivate func withBudget(size: Int, replacing destination: URL, publish: () throws -> Void) throws {
        guard let lock = try RecoveryLock.claim(directory.appendingPathComponent("quota.lock")) else {
            throw ViewerError.native("다른 RHWP 창에서 복구 사본을 저장하고 있습니다.")
        }
        try withExtendedLifetime(lock) {
            let paths = try checkpointPaths().filter { $0 != destination }
            let limit = 256 * 1024 * 1024
            var total = size
            for path in paths {
                let values = try path.resourceValues(forKeys: [.fileSizeKey])
                guard let size = values.fileSize, size >= 0, size <= limit - total else {
                    throw ViewerError.native("복구 사본 저장 공간이 부족합니다.")
                }
                total += size
            }
            guard paths.count < 32 else { throw ViewerError.native("복구 사본은 최대 32개까지 보관합니다.") }
            try publish()
        }
    }

    private func checkpointPaths() throws -> [URL] {
        let files = try FileManager.default.contentsOfDirectory(at: directory, includingPropertiesForKeys: nil)
        guard files.count <= 4096 else { throw ViewerError.native("복구 폴더에 파일이 너무 많습니다.") }
        return files.filter {
            $0.pathExtension == "rhwp-recovery" && UUID(uuidString: $0.deletingPathExtension().lastPathComponent) != nil
        }
    }

    private func ensureDirectory() throws {
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true,
                                                attributes: [.posixPermissions: 0o700])
        let attributes = try directory.resourceValues(forKeys: [.isDirectoryKey, .isSymbolicLinkKey])
        guard attributes.isDirectory == true, attributes.isSymbolicLink != true else {
            throw ViewerError.native("복구 위치는 일반 폴더여야 합니다.")
        }
    }

    private func claim(_ id: UUID) throws -> RecoveryLease? {
        let destination = directory.appendingPathComponent(id.uuidString + ".rhwp-recovery")
        let lockPath = destination.appendingPathExtension("lock")
        guard let lock = try RecoveryLock.claim(lockPath) else { return nil }
        return RecoveryLease(store: self, destination: destination, lock: lock)
    }
}

fileprivate final class RecoveryLock {
    private let descriptor: Int32

    private init(descriptor: Int32) { self.descriptor = descriptor }

    deinit { _ = close(descriptor) }

    static func claim(_ url: URL) throws -> RecoveryLock? {
        let descriptor = url.withUnsafeFileSystemRepresentation { path -> Int32 in
            guard let path else { return -1 }
            let flags = O_RDWR | O_CREAT | O_NOFOLLOW | O_CLOEXEC | O_NONBLOCK
            #if canImport(Darwin)
            return Darwin.open(path, flags, mode_t(0o600))
            #else
            return Glibc.open(path, flags, mode_t(0o600))
            #endif
        }
        guard descriptor >= 0 else { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
        var metadata = stat()
        if fstat(descriptor, &metadata) == 0, metadata.st_mode & mode_t(S_IFMT) == mode_t(S_IFREG),
           flock(descriptor, LOCK_EX | LOCK_NB) == 0 {
            return RecoveryLock(descriptor: descriptor)
        }
        _ = close(descriptor)
        return nil
    }
}

final class RecoveryLease {
    private static let magic = Data("RHWP-APPKIT-RECOVERY-1\n".utf8)
    private static let headerLimit = 16 * 1024
    private let store: RecoveryStore
    private let destination: URL
    private let lock: RecoveryLock

    fileprivate init(store: RecoveryStore, destination: URL, lock: RecoveryLock) {
        self.store = store
        self.destination = destination
        self.lock = lock
    }

    func write(_ image: RecoveryImage, name: String) throws {
        let name = String(URL(fileURLWithPath: name).lastPathComponent.prefix(128))
        let info = RecoveryInfo(format: image.format, revision: image.revision, name: name, savedAt: Date(),
                                byteCount: image.bytes.count, checksum: Self.checksum(image.bytes))
        let header = try JSONEncoder().encode(info)
        let prefix = Self.magic.count + MemoryLayout<UInt32>.size
        guard (1...Self.headerLimit).contains(header.count),
              image.bytes.count <= DocumentFile.byteLimit - prefix - header.count else { throw ViewerError.invalidFileSize }
        var data = Self.magic
        var headerLength = UInt32(header.count).littleEndian
        withUnsafeBytes(of: &headerLength) { data.append(contentsOf: $0) }
        data.append(header)
        data.append(image.bytes)
        try store.withBudget(size: data.count, replacing: destination) {
            let existing = try? DocumentFile.read(destination)
            _ = try DocumentFile.publish(data, to: destination, replacing: existing)
        }
    }

    func read() throws -> RecoveryCandidate {
        let data = try DocumentFile.read(destination).bytes
        let offset = Self.magic.count
        let start = offset + MemoryLayout<UInt32>.size
        guard data.count > start, data.starts(with: Self.magic) else { throw ViewerError.invalidReply }
        let headerLength = data[offset..<start].enumerated().reduce(0) { partial, byte in
            partial | (Int(byte.element) << (8 * byte.offset))
        }
        guard (1...Self.headerLimit).contains(headerLength), headerLength < data.count - start else {
            throw ViewerError.invalidReply
        }
        let end = start + headerLength
        let info = try JSONDecoder().decode(RecoveryInfo.self, from: data[start..<end])
        let payload = data[end...]
        guard info.name.count <= 128, info.byteCount == payload.count, Self.checksum(payload) == info.checksum,
              Self.matchesFormat(payload, format: info.format) else { throw ViewerError.invalidReply }
        return RecoveryCandidate(lease: self, info: info, bytes: payload)
    }

    func remove() {
        let removed = destination.withUnsafeFileSystemRepresentation { path in
            guard let path else { return false }
            return unlink(path) == 0 || errno == ENOENT
        }
        if removed {
            // UUIDs are never reused after a lease is deleted.
            destination.appendingPathExtension("lock").withUnsafeFileSystemRepresentation {
                if let path = $0 { _ = unlink(path) }
            }
        }
    }

    private static func matchesFormat(_ bytes: Data, format: String) -> Bool {
        switch format {
        case "hwp": return bytes.starts(with: [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1])
        case "hwpx": return bytes.starts(with: [0x50, 0x4b, 0x03, 0x04])
        default: return false
        }
    }

    private static func checksum(_ bytes: Data) -> UInt64 {
        // Detect corrupt checkpoints before opening their Native payload.
        bytes.withUnsafeBytes { data in
            data.reduce(UInt64(0xcbf29ce484222325)) { ($0 ^ UInt64($1)) &* 0x100000001b3 }
        }
    }
}

func runRecoverySmoke(_ viewer: NativeViewer, fixture: URL) throws {
    let directory = FileManager.default.temporaryDirectory.appendingPathComponent("rhwp-recovery-\(UUID())",
                                                                                 isDirectory: true)
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: false,
                                            attributes: [.posixPermissions: 0o700])
    defer { try? FileManager.default.removeItem(at: directory) }
    let store = RecoveryStore(directory: directory)
    let opened = try viewer.open(fixture)
    let cleanImage = try viewer.recoveryImage(for: opened)
    guard cleanImage == nil else { throw ViewerError.invalidReply }
    let point = TextPosition(section: 0, paragraph: 0, scalarOffset: 0, cellPath: [])
    _ = try viewer.select(TextSelection(anchor: point, focus: point))
    let edited = try viewer.replaceText("복구")
    guard edited.committedEdit == true, let image = try viewer.recoveryImage(for: edited.document),
          viewer.document?.isDirty == true else { throw ViewerError.invalidReply }
    var lease: RecoveryLease? = try store.newLease()
    try lease?.write(image, name: fixture.lastPathComponent)
    try lease?.write(image, name: fixture.lastPathComponent)
    let active = try store.latest()
    guard active == nil else { throw ViewerError.invalidReply }
    lease = nil
    guard let candidate = try store.latest(), candidate.bytes == image.bytes else { throw ViewerError.invalidReply }
    let recovered = try viewer.openRecovery(candidate.bytes)
    guard recovered.id != edited.document.id, recovered.isDirty, viewer.source == nil else {
        throw ViewerError.invalidReply
    }
    let selected = try viewer.select(TextSelection(anchor: point, focus: point))
    guard selected.input?.text.hasPrefix("복구") == true else { throw ViewerError.invalidReply }
    let saved = try viewer.save(to: directory.appendingPathComponent("saved.hwpx"))
    guard !saved.document.isDirty else { throw ViewerError.invalidReply }
    candidate.lease.remove()
    let removed = try store.latest()
    guard removed == nil else { throw ViewerError.invalidReply }
    let newDocument = try viewer.newDocument()
    guard newDocument.id != saved.document.id, newDocument.isDirty, viewer.source == nil else {
        throw ViewerError.invalidReply
    }
    _ = try viewer.select(TextSelection(anchor: point, focus: point))
    let newText = try viewer.replaceText("새 문서")
    guard newText.input?.text == "새 문서" else { throw ViewerError.invalidReply }
    print("AppKit recovery passed: dirty checkpoint with cancelled save token, active lease, reopen, clean save and removal, new document")
}
