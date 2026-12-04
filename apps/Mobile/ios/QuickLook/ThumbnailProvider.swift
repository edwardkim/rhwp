import CoreGraphics
import Foundation
import QuickLookThumbnailing

final class ThumbnailProvider: QLThumbnailProvider {
    override func provideThumbnail(for request: QLFileThumbnailRequest,
                                   _ handler: @escaping (QLThumbnailReply?, Error?) -> Void) {
        do {
            let data = try DocumentPreview.pdf(at: request.fileURL, firstPageOnly: true)
            guard let provider = CGDataProvider(data: data as CFData), let pdf = CGPDFDocument(provider),
                  let page = pdf.page(at: 1) else { throw CocoaError(.fileReadCorruptFile) }
            let media = page.getBoxRect(.mediaBox)
            let rotated = page.rotationAngle % 180 != 0
            let width = rotated ? media.height : media.width
            let height = rotated ? media.width : media.height
            let limit = request.maximumSize
            guard width > 0, height > 0, limit.width > 0, limit.height > 0 else {
                throw CocoaError(.fileReadCorruptFile)
            }
            let fit = min(limit.width / width, limit.height / height)
            let size = CGSize(width: max(request.minimumSize.width, width * fit),
                              height: max(request.minimumSize.height, height * fit))
            handler(QLThumbnailReply(contextSize: size, drawing: { context in
                let rect = CGRect(origin: .zero, size: size)
                context.saveGState()
                defer { context.restoreGState() }
                context.concatenate(page.getDrawingTransform(.mediaBox, rect: rect, rotate: 0, preserveAspectRatio: true))
                context.setFillColor(gray: 1, alpha: 1)
                context.fill(media)
                withExtendedLifetime(pdf) { context.drawPDFPage(page) }
                return true
            }), nil)
        } catch {
            handler(nil, error)
        }
    }
}
