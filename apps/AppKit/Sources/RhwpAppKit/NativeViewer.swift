import Foundation
import Rhwp

#if canImport(CoreGraphics)
import CoreGraphics
#endif

struct ViewerDocument: Equatable, Sendable {
    let id: UInt64
    let revision: UInt64
    let fontGeneration: UInt64
    let pageCount: Int
    let isDirty: Bool

    var target: [String: Any] { ["documentId": id, "revision": revision] }

    func matchesEditingContext(_ expected: Self) -> Bool {
        id == expected.id && revision == expected.revision && fontGeneration == expected.fontGeneration
    }

    init(info: [String: Any]) throws {
        guard let id = info["documentId"] as? UInt64,
              let revision = info["revision"] as? UInt64,
              let generation = info["fontGeneration"] as? UInt64,
              let pageCount = info["pageCount"] as? Int, pageCount > 0,
              let dirty = info["isDirty"] as? Bool else { throw ViewerError.invalidReply }
        self.id = id
        self.revision = revision
        fontGeneration = generation
        self.pageCount = pageCount
        isDirty = dirty
    }
}

struct ViewerPage: Equatable, Sendable {
    let document: ViewerDocument
    let index: Int
    let width: Double
    let height: Double
}

struct RasterRequest: Equatable, Sendable {
    let page: ViewerPage
    let rect: CGRect
    let scale: Double

    init?(page: ViewerPage, visible: CGRect, zoom: Double, backingScale: Double) {
        guard zoom.isFinite, zoom > 0, backingScale.isFinite, backingScale > 0 else { return nil }
        let rect = visible.intersection(CGRect(x: 0, y: 0, width: page.width, height: page.height))
        guard !rect.isEmpty else { return nil }
        self.page = page
        self.rect = rect
        // Leave room to round both fractional viewport edges outward.
        scale = min(zoom * backingScale, 2046 / max(rect.width, rect.height))
    }
}

struct ViewerRaster: Sendable {
    let request: RasterRequest
    let originX: Int
    let originY: Int
    let width: Int
    let height: Int
    let stride: Int
    let bytes: Data

    #if canImport(CoreGraphics)
    func image() throws -> CGImage {
        let bitmapInfo = CGBitmapInfo.byteOrder32Big.union(
            CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue))
        guard let provider = CGDataProvider(data: bytes as CFData),
              let colorSpace = CGColorSpace(name: CGColorSpace.sRGB),
              let image = CGImage(width: width, height: height, bitsPerComponent: 8,
                                  bitsPerPixel: 32, bytesPerRow: stride, space: colorSpace,
                                  bitmapInfo: bitmapInfo, provider: provider, decode: nil,
                                  shouldInterpolate: true, intent: .defaultIntent) else {
            throw ViewerError.invalidReply
        }
        return image
    }
    #endif
}

enum ViewerError: LocalizedError {
    case invalidReply
    case native(String)
    case unsupportedLibrary
    case invalidFileSize
    case invalidSaveFormat
    case previewUnavailable
    case destinationChanged
    case contentLoss(Int)
    case publicationUnconfirmed(URL, URL?)

    var errorDescription: String? {
        switch self {
        case .invalidReply: return "문서 엔진에서 올바르지 않은 결과를 받았습니다."
        case .native(let message): return message
        case .unsupportedLibrary: return "CPU 타일을 지원하는 native-skia 라이브러리가 필요합니다."
        case .invalidFileSize: return "128 MiB 이하의 비어 있지 않은 문서 파일을 선택해 주세요."
        case .invalidSaveFormat: return "파일 이름에 .hwp 또는 .hwpx 확장자를 사용해 주세요."
        case .previewUnavailable: return "지금은 문서 미리보기를 만들 수 없습니다."
        case .destinationChanged: return "열어 둔 파일이 디스크에서 변경되었습니다. 새 이름으로 저장해 주세요."
        case .contentLoss(let count): return "이 형식으로 저장하면 문서 항목 \(count)개가 손실될 수 있습니다."
        case .publicationUnconfirmed(let destination, let backup):
            let message = "저장한 파일 \(destination.path)의 상태를 확인하지 못했습니다."
            if let backup { return "\(message) 이전 파일 보관 위치는 \(backup.path)입니다." }
            return message
        }
    }
}

// Only this OS thread touches the worker and its buffers. AppKit receives Swift-owned values.
final class ViewerThread {
    private let condition = NSCondition()
    private var jobs: [(NativeViewer) -> Void] = []
    private var onStop: (() -> Void)?

    init() {
        let thread = Thread { self.run() }
        thread.name = "RHWP Native owner"
        thread.start()
    }

    func perform<T>(_ operation: @escaping (NativeViewer) throws -> T,
                    completion: @escaping (Result<T, Error>) -> Void) {
        condition.lock()
        defer { condition.unlock() }
        guard onStop == nil else { return }
        jobs.append { viewer in
            let result = Result { try operation(viewer) }
            DispatchQueue.main.async { completion(result) }
        }
        condition.signal()
    }

    func performAndWait<T>(_ operation: @escaping (NativeViewer) throws -> T) throws -> T {
        precondition(Thread.isMainThread)
        let ready = DispatchSemaphore(value: 0)
        var result: Result<T, Error>?
        condition.lock()
        guard onStop == nil else {
            condition.unlock()
            throw ViewerError.invalidReply
        }
        jobs.append { viewer in
            result = Result { try operation(viewer) }
            ready.signal()
        }
        condition.signal()
        condition.unlock()
        ready.wait()
        guard let result else { throw ViewerError.invalidReply }
        return try result.get()
    }

    func stop(completion: @escaping () -> Void) {
        condition.lock()
        onStop = completion
        jobs.removeAll()
        condition.signal()
        condition.unlock()
    }

    private func run() {
        let viewer = NativeViewer()
        while true {
            condition.lock()
            while jobs.isEmpty && onStop == nil { condition.wait() }
            if let onStop {
                condition.unlock()
                do {
                    try viewer.shutdown()
                } catch {
                    FileHandle.standardError.write(Data("RHWP: \(error.localizedDescription)\n".utf8))
                }
                DispatchQueue.main.async { onStop() }
                return
            }
            let job = jobs.removeFirst()
            condition.unlock()
            #if canImport(ObjectiveC)
            autoreleasepool { job(viewer) }
            #else
            job(viewer)
            #endif
        }
    }
}

final class NativeViewer {
    private var worker: UInt64?
    private let deadline: DispatchTime?
    private let requiresTiledRendering: Bool
    private var supportsWorkerWait = false
    var document: ViewerDocument?
    var source: DocumentFile?
    var preferredColumn: Double?

    init(deadline: DispatchTime? = nil, requiresTiledRendering: Bool = true) {
        self.deadline = deadline
        self.requiresTiledRendering = requiresTiledRendering
    }

    func open(_ url: URL, limit: Int = DocumentFile.byteLimit) throws -> ViewerDocument {
        let file = try DocumentFile.read(url, limit: limit)
        try checkDeadline()
        let worker = try ensureWorker()
        var request: [String: Any] = ["op": "workerOpen", "worker": worker]
        request["replace"] = document?.target
        let opened = try poll(worker, accepted: Rhwp.hostRequest(request: request, data: file.bytes))
        guard let info = opened["info"] as? [String: Any], let openedDocument = try? ViewerDocument(info: info) else {
            // A successful open has already replaced the previous document.
            try shutdown()
            throw ViewerError.invalidReply
        }
        document = openedDocument
        source = file
        preferredColumn = nil
        return openedDocument
    }

    func openRecovery(_ bytes: Data) throws -> ViewerDocument {
        let worker = try ensureWorker()
        var request: [String: Any] = ["op": "workerOpenRecovery", "worker": worker]
        request["replace"] = document?.target
        let opened = try poll(worker, accepted: Rhwp.hostRequest(request: request, data: bytes))
        guard let info = opened["info"] as? [String: Any],
              let reopened = try? ViewerDocument(info: info), reopened.isDirty else {
            try shutdown()
            throw ViewerError.invalidReply
        }
        document = reopened
        source = nil
        preferredColumn = nil
        return reopened
    }

    func newDocument() throws -> ViewerDocument {
        _ = try ensureWorker()
        var command: [String: Any] = ["op": "new"]
        command["replace"] = document?.target
        let reply = try submit(command)
        guard let info = reply["info"] as? [String: Any],
              let created = try? ViewerDocument(info: info), created.isDirty else {
            try shutdown()
            throw ViewerError.invalidReply
        }
        document = created
        source = nil
        preferredColumn = nil
        return created
    }

    func page(_ index: Int, document: ViewerDocument) throws -> ViewerPage {
        guard index >= 0, index < document.pageCount else { throw ViewerError.invalidReply }
        let reply = try submit(["op": "pageSize", "page": index, "target": document.target])
        guard let size = reply["size"] as? [String: Any],
              let width = size["width"] as? Double, width.isFinite, width > 0,
              let height = size["height"] as? Double, height.isFinite, height > 0 else {
            throw ViewerError.invalidReply
        }
        return ViewerPage(document: document, index: index, width: width, height: height)
    }

    func configurePresentation(_ stamp: [String: Any]) throws {
        guard let worker else { throw ViewerError.invalidReply }
        _ = try Rhwp.hostRequest(request: ["op": "presentationConfigure", "worker": worker, "stamp": stamp])
    }

    func exportSnapshot(_ page: ViewerPage) throws -> UInt64 {
        let reply = try submit(["op": "exportRenderSnapshot", "target": page.document.target, "page": page.index,
                                "fontGeneration": page.document.fontGeneration, "profile": "screen"])
        guard reply["kind"] as? String == "renderSnapshot", let id = reply["snapshot"] as? UInt64, id > 0
        else { throw ViewerError.invalidReply }
        return id
    }

    func render(_ request: RasterRequest) throws -> ViewerRaster {
        let document = request.page.document
        let rect = request.rect
        let scale = request.scale
        let reply = try submit([
            "op": "renderTiledRegion", "target": document.target, "fontGeneration": document.fontGeneration,
            "page": request.page.index, "scale": scale,
            "region": ["x": Double(rect.minX), "y": Double(rect.minY),
                       "width": Double(rect.width), "height": Double(rect.height)],
        ])
        guard let buffer = reply["buffer"] as? UInt64 else { throw ViewerError.invalidReply }
        defer { try? Rhwp.sessionBufferRelease(buffer: buffer) }
        guard reply["documentId"] as? UInt64 == document.id,
              reply["revision"] as? UInt64 == document.revision,
              reply["fontGeneration"] as? UInt64 == document.fontGeneration,
              reply["pixelFormat"] as? String == "rgba8Premultiplied",
              reply["colorSpace"] as? String == "srgb",
              let x = reply["originX"] as? Int,
              matchesPixelEdge(Double(x), scaled: rect.minX * scale, rounding: .down),
              let y = reply["originY"] as? Int,
              matchesPixelEdge(Double(y), scaled: rect.minY * scale, rounding: .down),
              let width = reply["width"] as? Int, (1...2048).contains(width),
              matchesPixelEdge(Double(x) + Double(width), scaled: (rect.minX + rect.width) * scale, rounding: .up),
              let height = reply["height"] as? Int, (1...2048).contains(height),
              matchesPixelEdge(Double(y) + Double(height), scaled: (rect.minY + rect.height) * scale, rounding: .up),
              let stride = reply["stride"] as? Int, (width * 4...2048 * 4).contains(stride),
              let length = reply["byteLength"] as? Int, length == stride * height else {
            throw ViewerError.invalidReply
        }
        let bytes = try Rhwp.sessionBufferCopy(buffer: buffer, byteLength: length)
        return ViewerRaster(request: request, originX: x, originY: y, width: width, height: height,
                            stride: stride, bytes: bytes)
    }

    private func matchesPixelEdge(_ pixel: Double, scaled: Double, rounding: FloatingPointRoundingRule) -> Bool {
        // JSON decoding can move a scaled edge across an exact integer boundary.
        let tolerance = scaled.ulp * 4
        return pixel >= (scaled - tolerance).rounded(rounding) && pixel <= (scaled + tolerance).rounded(rounding)
    }

    func exportedPDF(_ document: ViewerDocument, firstPage: Int, count: Int, limit: Int,
                     whole: Bool = false) throws -> Data {
        var fields: [String: Any] = ["fontGeneration": document.fontGeneration, "maxOutputBytes": limit]
        if !whole {
            fields["firstPage"] = firstPage
            fields["pageCount"] = count
        }
        fields["target"] = document.target
        fields["op"] = whole ? "exportDocumentPdf" : "exportPdf"
        let response = try submit(fields)
        guard let buffer = response["buffer"] as? UInt64 else { throw ViewerError.invalidReply }
        defer { try? Rhwp.sessionBufferRelease(buffer: buffer) }
        guard response["kind"] as? String == "exportedPdf",
              let target = response["target"] as? [String: Any],
              target["documentId"] as? UInt64 == document.id, target["revision"] as? UInt64 == document.revision,
              response["fontGeneration"] as? UInt64 == document.fontGeneration,
              response["firstPage"] as? Int == firstPage, response["pageCount"] as? Int == count,
              let length = response["byteLength"] as? Int, (1...limit).contains(length) else {
            throw ViewerError.invalidReply
        }
        let data = try Rhwp.sessionBufferCopy(buffer: buffer, byteLength: length)
        guard data.starts(with: Data("%PDF-".utf8)),
              data.suffix(32).range(of: Data("%%EOF".utf8)) != nil else { throw ViewerError.invalidReply }
        return data
    }

    func closeDocument() throws {
        guard let document else { return }
        _ = try submit(["op": "closeDocument", "target": document.target])
        self.document = nil
        source = nil
        preferredColumn = nil
    }

    func shutdown() throws {
        guard let worker else { return }
        var status = try Rhwp.hostRequest(request: ["op": "workerClose", "worker": worker])
        while status["isFinished"] as? Bool == false {
            Thread.sleep(forTimeInterval: 0.01)
            status = try Rhwp.hostRequest(request: ["op": "workerStatus", "worker": worker])
        }
        guard status["isFinished"] as? Bool == true else { throw ViewerError.invalidReply }
        _ = try Rhwp.hostRequest(request: ["op": "workerRelease", "worker": worker])
        self.worker = nil
        document = nil
        source = nil
        preferredColumn = nil
    }

    private func ensureWorker() throws -> UInt64 {
        if let worker { return worker }
        let capabilities = try Rhwp.sessionCapabilities()
        guard capabilities["abiVersion"] as? Int == 1,
              capabilities["worker"] as? Bool == true,
              !requiresTiledRendering || capabilities["renderTiledRegion"] as? Bool == true else {
            throw ViewerError.unsupportedLibrary
        }
        let created = try Rhwp.hostRequest(request: ["op": "workerCreate", "config": ["maxOutstanding": 1]])
        guard let handle = created["worker"] as? UInt64 else { throw ViewerError.invalidReply }
        worker = handle
        supportsWorkerWait = capabilities["workerWait"] as? Bool == true
        return handle
    }

    func submit(_ command: [String: Any]) throws -> [String: Any] {
        try checkDeadline()
        guard let worker else { throw ViewerError.invalidReply }
        let accepted = try Rhwp.hostRequest(request: ["op": "workerSubmit", "worker": worker, "command": command])
        return try poll(worker, accepted: accepted)
    }

    func submitHostPayload(_ operation: String, data: Data) throws -> [String: Any] {
        guard let worker, let document else { throw ViewerError.invalidReply }
        let accepted = try Rhwp.hostRequest(
            request: ["op": operation, "worker": worker, "target": document.target], data: data)
        return try poll(worker, accepted: accepted)
    }

    private func checkDeadline() throws {
        if let deadline, DispatchTime.now() >= deadline { throw ViewerError.previewUnavailable }
    }

    private func poll(_ worker: UInt64, accepted: [String: Any]) throws -> [String: Any] {
        guard let id = accepted["requestId"] as? UInt64 else { throw ViewerError.invalidReply }
        var request: [String: Any] = ["op": "workerPoll", "worker": worker]
        if supportsWorkerWait { request["waitMs"] = 10 }
        while true {
            if let deadline, DispatchTime.now() >= deadline {
                _ = try? Rhwp.hostRequest(request: ["op": "workerCancel", "worker": worker, "requestId": id])
                throw ViewerError.previewUnavailable
            }
            let reply = try Rhwp.hostRequest(request: request)
            if reply["completion"] is NSNull {
                if !supportsWorkerWait { Thread.sleep(forTimeInterval: 0.005) }
                continue
            }
            guard let completion = reply["completion"] as? [String: Any],
                  completion["requestId"] as? UInt64 == id else {
                if let completion = reply["completion"] as? [String: Any],
                   let buffer = completion["buffer"] as? UInt64 {
                    try? Rhwp.sessionBufferRelease(buffer: buffer)
                }
                throw ViewerError.invalidReply
            }
            guard completion["ok"] as? Bool == true, completion["kind"] as? String != "cancelled" else {
                throw ViewerError.native(completion["error"] as? String ?? "문서 작업이 끝나지 않았습니다.")
            }
            return completion
        }
    }
}
