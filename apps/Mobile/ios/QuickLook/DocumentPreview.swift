import Foundation

/// Both Files extensions render a read-only snapshot. All worker and buffer calls for
/// one request run synchronously on its owning thread.
enum DocumentPreview {
    private static let inputLimit = 16 * 1024 * 1024
    private static let pdfLimit = 8 * 1024 * 1024
    private static let slot = DispatchSemaphore(value: 1)

    private static let queue = DispatchQueue(label: "kr.rhwp.mobile.quicklook", qos: .userInitiated,
                                             autoreleaseFrequency: .workItem)

    private final class Reply: @unchecked Sendable {
        let ready = DispatchSemaphore(value: 0)
        // The owner writes once. Only a successful wait reads the value.
        var result: Result<Data, Error>?
    }

    static func pdf(at url: URL, firstPageOnly: Bool) throws -> Data {
        let deadline = DispatchTime.now() + .seconds(firstPageOnly ? 5 : 10)
        return try onOwner(before: deadline) {
            try render(url, firstPageOnly: firstPageOnly, before: deadline)
        }
    }

    static func onOwner(before deadline: DispatchTime,
                        _ operation: @escaping @Sendable () throws -> Data) throws -> Data {
        guard slot.wait(timeout: min(deadline, .now() + .seconds(5))) == .success else {
            throw CocoaError(.userCancelled)
        }
        let reply = Reply()
        queue.async {
            defer { slot.signal() }
            reply.result = Result {
                guard DispatchTime.now() < deadline else { throw CocoaError(.userCancelled) }
                return try operation()
            }
            reply.ready.signal()
        }
        guard reply.ready.wait(timeout: deadline) == .success, let result = reply.result else {
            throw CocoaError(.userCancelled)
        }
        return try result.get()
    }

    private static func render(_ url: URL, firstPageOnly: Bool, before deadline: DispatchTime) throws -> Data {
        #if canImport(Darwin)
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        #endif
        let properties = try url.resourceValues(forKeys: [.isRegularFileKey, .fileSizeKey])
        guard properties.isRegularFile == true, let length = properties.fileSize,
              (1...inputLimit).contains(length) else { throw CocoaError(.fileReadTooLarge) }
        let file = try FileHandle(forReadingFrom: url)
        defer { try? file.close() }
        var input = Data()
        while let bytes = try file.read(upToCount: min(256 * 1024, inputLimit + 1 - input.count)),
              !bytes.isEmpty {
            input.append(bytes)
            guard input.count <= inputLimit else { throw CocoaError(.fileReadTooLarge) }
        }
        guard input.count == length else { throw CocoaError(.fileReadCorruptFile) }

        let created = try Rhwp.hostRequest(request: ["op": "workerCreate", "config": ["maxOutstanding": 1]])
        guard let worker = created["worker"] as? UInt64 else { throw RhwpNativeHostError.invalidResponse }
        // Keep the sole slot until a claimed Native command has actually finished.
        defer { close(worker) }
        let opened = try complete(worker, accepted: Rhwp.hostRequest(
            request: ["op": "workerOpen", "worker": worker], data: input), before: deadline)
        guard let info = opened["info"] as? [String: Any], let id = info["documentId"] as? UInt64,
              let revision = info["revision"] as? UInt64, let fonts = info["fontGeneration"] as? UInt64,
              let pages = info["pageCount"] as? Int, pages > 0 else { throw RhwpNativeHostError.invalidResponse }
        let count = firstPageOnly ? 1 : min(pages, 12)
        let command: [String: Any] = ["op": "exportPdf", "target": ["documentId": id, "revision": revision],
                                     "fontGeneration": fonts, "firstPage": 0, "pageCount": count, "maxOutputBytes": pdfLimit]
        let reply = try complete(worker, accepted: Rhwp.hostRequest(
            request: ["op": "workerSubmit", "worker": worker, "command": command]), before: deadline)
        guard let buffer = reply["buffer"] as? UInt64 else { throw RhwpNativeHostError.invalidResponse }
        defer { try? Rhwp.sessionBufferRelease(buffer: buffer) }
        guard reply["kind"] as? String == "exportedPdf", reply["pageCount"] as? Int == count,
              let size = reply["byteLength"] as? Int, (1...pdfLimit).contains(size) else {
            throw RhwpNativeHostError.invalidResponse
        }
        return try Rhwp.sessionBufferCopy(buffer: buffer, byteLength: size)
    }

    private static func complete(_ worker: UInt64, accepted: [String: Any], before deadline: DispatchTime) throws -> [String: Any] {
        guard let id = accepted["requestId"] as? UInt64 else { throw RhwpNativeHostError.invalidResponse }
        while DispatchTime.now() < deadline {
            let result = try Rhwp.hostRequest(request: ["op": "workerPoll", "worker": worker, "waitMs": 10])
            if result["completion"] is NSNull { continue }
            guard let reply = result["completion"] as? [String: Any], reply["requestId"] as? UInt64 == id else {
                throw RhwpNativeHostError.invalidResponse
            }
            guard reply["ok"] as? Bool == true else {
                throw RhwpError.exportFailed(reply["error"] as? String ?? "미리보기를 만들 수 없습니다.")
            }
            return reply
        }
        _ = try? Rhwp.hostRequest(request: ["op": "workerCancel", "worker": worker, "requestId": id])
        throw CocoaError(.userCancelled)
    }

    private static func close(_ worker: UInt64) {
        guard var status = try? Rhwp.hostRequest(request: ["op": "workerClose", "worker": worker]) else { return }
        while status["isFinished"] as? Bool == false {
            Thread.sleep(forTimeInterval: 0.005)
            guard let next = try? Rhwp.hostRequest(request: ["op": "workerStatus", "worker": worker]) else { return }
            status = next
        }
        _ = try? Rhwp.hostRequest(request: ["op": "workerRelease", "worker": worker])
    }
}
