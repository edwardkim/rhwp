import CoreGraphics
import Foundation
import QuickLookThumbnailing

final class ThumbnailProvider: QLThumbnailProvider {
    override func provideThumbnail(for request: QLFileThumbnailRequest,
                                   _ handler: @escaping (QLThumbnailReply?, Error?) -> Void) {
        do {
            let thumbnail = try QuickLookRenderer.thumbnail(request.fileURL, maximumSize: request.maximumSize,
                                                            minimumSize: request.minimumSize, backingScale: request.scale)
            let image = try thumbnail.raster.image()
            let rect = thumbnail.pageRect
            handler(QLThumbnailReply(contextSize: thumbnail.contentSize, drawing: { context in
                context.draw(image, in: rect)
                return true
            }), nil)
        } catch {
            handler(nil, error)
        }
    }
}
