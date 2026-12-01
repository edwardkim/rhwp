import Foundation

struct DocumentSheetHit {
    let page: ViewerPage
    let location: CGPoint

    func canResolve(in document: ViewerDocument) -> Bool {
        page.document.id == document.id && (0..<document.pageCount).contains(page.index)
    }
}

struct DocumentPageStrip {
    let pageFrames: [Int: CGRect]
    let size: CGSize
    private let zoom: Double
    private let edgeScrollRoom: CGFloat

    init(pages: [ViewerPage], viewport: CGSize, zoom: Double, padding: Double) {
        self.zoom = zoom
        let width = max(viewport.width, (pages.map(\.width).max() ?? 0) * zoom + padding * 2)
        var nextTop = padding
        var frames: [Int: CGRect] = [:]
        let ordered = pages.sorted { $0.index < $1.index }
        for page in ordered {
            let pageWidth = page.width * zoom
            let pageHeight = page.height * zoom
            frames[page.index] = CGRect(x: (width - pageWidth) / 2, y: nextTop, width: pageWidth, height: pageHeight)
            nextTop += pageHeight + padding
        }
        // A strip of very short sheets can fit even when more pages remain.
        // Leave both scroll directions available without loading a larger strip.
        if nextTop <= viewport.height + 1, let first = ordered.first, let last = ordered.last,
           first.index > 0 || last.index + 1 < last.document.pageCount {
            edgeScrollRoom = 8
        } else {
            edgeScrollRoom = 0
        }
        pageFrames = frames
        size = CGSize(width: width, height: max(viewport.height + edgeScrollRoom, nextTop))
    }

    func visiblePage(in viewport: CGRect, current: Int) -> Int? {
        let visible = pageFrames.filter { !$0.value.intersection(viewport).isEmpty }
        if size.height > viewport.height + 1 {
            if viewport.maxY >= size.height - 1, let bottom = visible.keys.max(), bottom > current { return bottom }
            if viewport.minY <= 1, let top = visible.keys.min(), top < current { return top }
        }
        if edgeScrollRoom > 0, visible[current] != nil { return current }
        return visible.min { a, b in
            let distanceA = distance(to: viewport.midY, page: a.value)
            let distanceB = distance(to: viewport.midY, page: b.value)
            if distanceA == distanceB { return a.key == current || (b.key != current && a.key < b.key) }
            return distanceA < distanceB
        }?.key
    }

    func page(at point: CGPoint) -> Int? {
        pageFrames.first { $0.value.contains(point) }?.key
    }

    func hit(at point: CGPoint, pages: [Int: ViewerPage]) -> DocumentSheetHit? {
        guard let index = page(at: point), let frame = pageFrames[index], let page = pages[index] else { return nil }
        let location = CGPoint(x: (point.x - frame.minX) / zoom, y: (point.y - frame.minY) / zoom)
        return DocumentSheetHit(page: page, location: location)
    }

    func scrollOrigin(_ proposed: CGPoint) -> CGPoint {
        guard edgeScrollRoom > 0 else { return proposed }
        return CGPoint(x: proposed.x, y: edgeScrollRoom / 2)
    }

    func originKeepingPage(_ index: Int, from previous: CGRect, viewport: CGRect) -> CGPoint? {
        guard let replacement = pageFrames[index] else { return nil }
        return scrollOrigin(CGPoint(x: viewport.minX + replacement.minX - previous.minX,
                                    y: viewport.minY + replacement.minY - previous.minY))
    }

    private func distance(to y: Double, page: CGRect) -> Double {
        max(page.minY - y, y - page.maxY, 0)
    }
}

struct PageTileID: Hashable {
    let document: UInt64
    let revision: UInt64
    let fontGeneration: UInt64
    let page: Int
    let scale: Double
    let column: Int
    let row: Int
    var isEditedLine = false
}

struct PageTileRequest {
    let id: PageTileID
    let raster: RasterRequest

    static func editedLine(on page: ViewerPage, caret: EditorCaret, in viewport: CGRect,
                           zoom: Double, backingScale: Double) -> Self? {
        let scale = zoom * backingScale
        let visible = viewport.intersection(CGRect(x: 0, y: 0, width: page.width, height: page.height))
        guard scale.isFinite, scale > 0, caret.page == page.index, caret.height > 0,
              caret.x >= visible.minX, caret.x <= visible.maxX,
              caret.y + caret.height > visible.minY, caret.y < visible.maxY else { return nil }
        // Keep the native raster at screen resolution even on wide Retina displays.
        let width = min(visible.width, 2044 / scale)
        let x = max(visible.minX, min(caret.x - width / 2, visible.maxX - width))
        let margin = max(2 / scale, caret.height / 2)
        let bounds = CGRect(x: x, y: caret.y - margin, width: width, height: caret.height + 2 * margin)
        guard let raster = RasterRequest(page: page, visible: bounds.intersection(visible),
                                         zoom: zoom, backingScale: backingScale),
              raster.scale == scale else { return nil }
        let id = PageTileID(document: page.document.id, revision: page.document.revision,
                            fontGeneration: page.document.fontGeneration, page: page.index,
                            scale: scale, column: 0, row: 0, isEditedLine: true)
        return Self(id: id, raster: raster)
    }

    static func visible(on page: ViewerPage, in viewport: CGRect, zoom: Double,
                        backingScale: Double) -> [Self] {
        let scale = zoom * backingScale
        guard scale.isFinite, scale > 0 else { return [] }
        let paper = CGRect(x: 0, y: 0, width: page.width, height: page.height)
        let visible = viewport.intersection(paper)
        guard !visible.isEmpty else { return [] }
        // Native accepts regions up to 2048 physical pixels per axis. Keep a
        // stable pixel-aligned grid while the viewport moves or the IME opens.
        let side = 1024 / scale
        let columns = Int(floor(visible.minX / side))..<Int(ceil(visible.maxX / side))
        let rows = Int(floor(visible.minY / side))..<Int(ceil(visible.maxY / side))
        var tiles = [Self]()
        for row in rows {
            for column in columns {
                let tile = CGRect(x: Double(column) * side, y: Double(row) * side,
                                  width: side, height: side)
                guard let request = RasterRequest(page: page, visible: tile,
                                                  zoom: zoom, backingScale: backingScale) else { continue }
                let id = PageTileID(document: page.document.id, revision: page.document.revision,
                                    fontGeneration: page.document.fontGeneration, page: page.index,
                                    scale: scale, column: column, row: row)
                tiles.append(Self(id: id, raster: request))
            }
        }
        return tiles
    }
}

struct ScrollToolbar {
    private(set) var hidden = false
    private var distance: CGFloat = 0

    mutating func show() {
        hidden = false
        distance = 0
    }

    mutating func userScrolled(by delta: CGFloat) {
        guard delta.isFinite, delta != 0 else { return }
        if hidden ? delta >= 0 : delta <= 0 {
            distance = 0
            return
        }
        distance += abs(delta)
        if distance >= (hidden ? 20 : 44) {
            hidden.toggle()
            distance = 0
        }
    }
}
