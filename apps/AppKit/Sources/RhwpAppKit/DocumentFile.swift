import Foundation

#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif

struct DocumentFile {
    static let byteLimit = 128 * 1024 * 1024

    let url: URL
    let bytes: Data
    private let identity: Identity
    private let permissions: mode_t

    private struct Identity: Equatable {
        let device: dev_t
        let inode: ino_t
        let size: off_t
        let seconds: Int
        let nanoseconds: Int

        init(_ metadata: stat) {
            device = metadata.st_dev
            inode = metadata.st_ino
            size = metadata.st_size
            #if canImport(Darwin)
            seconds = metadata.st_mtimespec.tv_sec
            nanoseconds = metadata.st_mtimespec.tv_nsec
            #else
            seconds = metadata.st_mtim.tv_sec
            nanoseconds = metadata.st_mtim.tv_nsec
            #endif
        }
    }

    static func read(_ url: URL, limit: Int = byteLimit, allowEmpty: Bool = false) throws -> DocumentFile {
        let url = url.standardizedFileURL
        let descriptor = try url.withUnsafeFileSystemRepresentation { path -> Int32 in
            guard let path else { throw ViewerError.invalidFileSize }
            let flags = O_RDONLY | O_NONBLOCK | O_CLOEXEC | O_NOFOLLOW
            #if canImport(Darwin)
            let descriptor = Darwin.open(path, flags)
            #else
            let descriptor = Glibc.open(path, flags)
            #endif
            guard descriptor >= 0 else { throw lastError() }
            return descriptor
        }
        let file = FileHandle(fileDescriptor: descriptor, closeOnDealloc: true)
        defer { try? file.close() }
        var opened = stat()
        guard fstat(descriptor, &opened) == 0 else { throw lastError() }
        guard opened.st_mode & mode_t(S_IFMT) == mode_t(S_IFREG),
              opened.st_size >= (allowEmpty ? 0 : 1), opened.st_size <= limit else { throw ViewerError.invalidFileSize }
        let identity = Identity(opened)
        let bytes = try file.read(upToCount: Int(identity.size) + 1) ?? Data()
        guard bytes.count == identity.size, fstat(descriptor, &opened) == 0,
              Identity(opened) == identity else { throw ViewerError.destinationChanged }
        var current = stat()
        guard url.withUnsafeFileSystemRepresentation({ path in
            guard let path else { return false }
            return lstat(path, &current) == 0
        }), Identity(current) == identity else { throw ViewerError.destinationChanged }
        return DocumentFile(url: url, bytes: bytes, identity: identity,
                            permissions: opened.st_mode & mode_t(0o777))
    }

    private func matches(_ other: DocumentFile) -> Bool {
        identity == other.identity && permissions == other.permissions && bytes == other.bytes
    }

    static func publish(_ bytes: Data, to destination: URL, replacing original: DocumentFile?) throws -> DocumentFile {
        guard !bytes.isEmpty, bytes.count <= byteLimit else { throw ViewerError.invalidFileSize }
        let destination = destination.standardizedFileURL
        if let original {
            guard let current = try? read(destination, allowEmpty: original.bytes.isEmpty), original.matches(current) else {
                throw ViewerError.destinationChanged
            }
        }
        let directory = destination.deletingLastPathComponent()
        var template = Array(directory.appendingPathComponent(".rhwp-save-XXXXXX").path.utf8CString)
        let descriptor = mkstemp(&template)
        guard descriptor >= 0 else { throw lastError() }
        let stage = URL(fileURLWithPath: String(cString: template))
        let handle = FileHandle(fileDescriptor: descriptor, closeOnDealloc: true)
        var preserveDisplacedFile = false
        defer {
            try? handle.close()
            if !preserveDisplacedFile {
                stage.withUnsafeFileSystemRepresentation { if let path = $0 { _ = unlink(path) } }
            }
        }
        if let original {
            guard fchmod(descriptor, original.permissions) == 0 else { throw lastError() }
        }
        try handle.write(contentsOf: bytes)
        try handle.synchronize()
        try handle.close()

        if let original {
            // Keep the displaced directory entry until we verify both revisions.
            guard let current = try? read(destination, allowEmpty: original.bytes.isEmpty), original.matches(current) else {
                throw ViewerError.destinationChanged
            }
            try swapFiles(stage, destination)
            preserveDisplacedFile = true
            guard let displaced = try? read(stage, allowEmpty: original.bytes.isEmpty), original.matches(displaced) else {
                throw ViewerError.publicationUnconfirmed(destination, stage)
            }
        } else {
            // Exclusive publication leaves any late-created destination intact.
            try FileManager.default.linkItem(at: stage, to: destination)
        }
        guard let written = try? read(destination), written.bytes == bytes else {
            throw ViewerError.publicationUnconfirmed(destination, preserveDisplacedFile ? stage : nil)
        }
        do {
            try synchronizeDirectory(directory)
        } catch {
            throw ViewerError.publicationUnconfirmed(destination, preserveDisplacedFile ? stage : nil)
        }
        preserveDisplacedFile = false
        return written
    }

    private static func swapFiles(_ staged: URL, _ destination: URL) throws {
        let result = try staged.withUnsafeFileSystemRepresentation { stagedPath in
            try destination.withUnsafeFileSystemRepresentation { destinationPath -> Int32 in
                guard let stagedPath, let destinationPath else { throw ViewerError.invalidFileSize }
                #if canImport(Darwin)
                return renameatx_np(AT_FDCWD, stagedPath, AT_FDCWD, destinationPath, UInt32(RENAME_SWAP))
                #else
                typealias Exchange = @convention(c) (Int32, UnsafePointer<CChar>, Int32, UnsafePointer<CChar>, UInt32) -> Int32
                guard let symbol = dlsym(nil, "renameat2") else {
                    throw POSIXError(POSIXErrorCode(rawValue: ENOTSUP) ?? .EIO)
                }
                let exchange = unsafeBitCast(symbol, to: Exchange.self)
                return exchange(AT_FDCWD, stagedPath, AT_FDCWD, destinationPath, 2)
                #endif
            }
        }
        guard result == 0 else { throw lastError() }
    }

    private static func synchronizeDirectory(_ url: URL) throws {
        let descriptor = url.withUnsafeFileSystemRepresentation { path -> Int32 in
            guard let path else { return -1 }
            #if canImport(Darwin)
            return Darwin.open(path, O_RDONLY | O_DIRECTORY | O_CLOEXEC)
            #else
            return Glibc.open(path, O_RDONLY | O_DIRECTORY | O_CLOEXEC)
            #endif
        }
        guard descriptor >= 0 else { throw lastError() }
        defer { _ = close(descriptor) }
        if fsync(descriptor) != 0 {
            #if canImport(Darwin)
            if errno == EINVAL || errno == ENOTSUP { return }
            #endif
            throw lastError()
        }
    }

    private static func lastError() -> POSIXError {
        POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO)
    }
}
