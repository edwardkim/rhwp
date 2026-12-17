import QuickLook
import UniformTypeIdentifiers

final class PreviewProvider: QLPreviewProvider, QLPreviewingController {
    func providePreview(for request: QLFilePreviewRequest,
                        completionHandler handler: @escaping @Sendable (QLPreviewReply?, Error?) -> Void) {
        let url = request.fileURL
        handler(QLPreviewReply(dataOfContentType: .pdf, contentSize: .zero) { _ in
            try DocumentPreview.pdf(at: url, firstPageOnly: false)
        }, nil)
    }
}
