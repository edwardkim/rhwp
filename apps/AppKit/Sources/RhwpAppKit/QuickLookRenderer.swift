import Foundation

struct QuickLookThumbnail: Sendable {
    let raster: ViewerRaster
    let contentSize: CGSize
    let pageRect: CGRect
}

enum QuickLookRenderer {
    static let maximumDocumentBytes = 16 * 1024 * 1024
    static let maximumPreviewPages = 12
    static let maximumPDFBytes = 8 * 1024 * 1024
    private static let requestSlot = DispatchSemaphore(value: 1)

    static func preview(_ url: URL) throws -> Data {
        try read(url, timeout: .seconds(5)) { viewer, document in
            try viewer.exportedPDF(document, firstPage: 0, count: min(document.pageCount, maximumPreviewPages),
                                   limit: maximumPDFBytes)
        }
    }

    static func thumbnail(_ url: URL, maximumSize: CGSize, minimumSize: CGSize,
                          backingScale: Double) throws -> QuickLookThumbnail {
        guard backingScale.isFinite, backingScale > 0,
              maximumSize.width.isFinite, maximumSize.height.isFinite,
              minimumSize.width.isFinite, minimumSize.height.isFinite else { throw ViewerError.previewUnavailable }
        // Leave room to round a fractional pixel edge in the Native buffer and the Quick Look context.
        let maxDimension = 510 / backingScale
        let available = CGSize(width: min(maximumSize.width, maxDimension),
                               height: min(maximumSize.height, maxDimension))
        guard available.width > 0, available.height > 0,
              minimumSize.width <= available.width, minimumSize.height <= available.height else {
            throw ViewerError.previewUnavailable
        }
        return try read(url, timeout: .seconds(2)) { viewer, document in
            let page = try viewer.page(0, document: document)
            let fit = min(available.width / page.width, available.height / page.height)
            let size = CGSize(width: page.width * fit, height: page.height * fit)
            let context = CGSize(width: max(size.width, minimumSize.width), height: max(size.height, minimumSize.height))
            let rect = CGRect(x: (context.width - size.width) / 2, y: (context.height - size.height) / 2,
                              width: size.width, height: size.height)
            let visible = CGRect(x: 0, y: 0, width: page.width, height: page.height)
            guard let request = RasterRequest(page: page, visible: visible, zoom: fit, backingScale: backingScale) else {
                throw ViewerError.previewUnavailable
            }
            return QuickLookThumbnail(raster: try viewer.render(request), contentSize: context, pageRect: rect)
        }
    }

    private static func read<Value: Sendable>(
        _ url: URL, timeout: DispatchTimeInterval, render: @escaping @Sendable (NativeViewer, ViewerDocument) throws -> Value
    ) throws -> Value {
        guard url.isFileURL, ["hwp", "hwpx"].contains(url.pathExtension.lowercased()),
              requestSlot.wait(timeout: .now()) == .success else { throw ViewerError.previewUnavailable }
        let deadline = DispatchTime.now() + timeout
        let reply = Reply<Value>()
        // The Native host's worker and buffers are thread-bound. Retain the only
        // slot until cleanup finishes, even when Finder's reply has timed out.
        let thread = Thread {
            let viewer = NativeViewer(deadline: deadline)
            let result = Result {
                #if os(macOS)
                let scoped = url.startAccessingSecurityScopedResource()
                defer { if scoped { url.stopAccessingSecurityScopedResource() } }
                #endif
                return try render(viewer, viewer.open(url, limit: maximumDocumentBytes))
            }
            try? viewer.shutdown()
            requestSlot.signal()
            reply.complete(result)
        }
        thread.name = "RHWP Quick Look"
        thread.qualityOfService = .userInitiated
        thread.start()
        return try reply.get(before: deadline)
    }

    private final class Reply<Value: Sendable>: @unchecked Sendable {
        private let available = DispatchSemaphore(value: 0)
        private var result: Result<Value, Error>?

        func complete(_ result: Result<Value, Error>) {
            self.result = result
            available.signal()
        }

        // Only the owner writes the result and only after the signal can the caller read it.
        func get(before deadline: DispatchTime) throws -> Value {
            guard available.wait(timeout: deadline) == .success, let result else {
                throw ViewerError.previewUnavailable
            }
            return try result.get()
        }
    }
}
