import Foundation
import XCTest
@testable import RhwpAppKit

final class DocumentViewportTests: XCTestCase {
    private func document(_ count: Int, revision: UInt64 = 1) throws -> ViewerDocument {
        try ViewerDocument(info: ["documentId": UInt64(4), "fontGeneration": UInt64(1),
                                  "revision": revision, "pageCount": count, "isDirty": false])
    }

    func testLivePageAndHitDuringScrollAndStripRebalancing() throws {
        let doc = try document(24)
        let pages = (4...10).map { ViewerPage(document: doc, index: $0, width: 650, height: 810) }
        let size = CGSize(width: 800, height: 640)
        let strip = DocumentPageStrip(pages: pages, viewport: size, zoom: 1.5, padding: 20)
        let old = try XCTUnwrap(strip.pageFrames[6])
        let clip = CGRect(x: 68, y: old.midY, width: size.width, height: size.height)
        let active = strip.visiblePage(in: clip, current: 5)
        XCTAssertEqual(active, 6)
        let hit = try XCTUnwrap(strip.hit(at: CGPoint(x: old.midX, y: old.midY),
                                          pages: Dictionary(uniqueKeysWithValues: pages.map { ($0.index, $0) })))
        XCTAssertEqual(hit.page.index, 6)
        XCTAssertEqual(hit.location, CGPoint(x: 325, y: 405))
        let next = DocumentPageStrip(pages: Array(pages.dropFirst()), viewport: size, zoom: 1.5, padding: 20)
        let origin = try XCTUnwrap(next.originKeepingPage(6, from: old, viewport: clip))
        XCTAssertEqual(origin.y - (try XCTUnwrap(next.pageFrames[6])).minY, clip.minY - old.minY)
    }

    func testRetinaTilesRetainScaleAndIdentityDuringSmallScrollAndFocusResize() throws {
        let page = ViewerPage(document: try document(4), index: 1, width: 1600, height: 2100)
        let wide = CGRect(x: 30, y: 0, width: 1400, height: 780)
        let tiles = PageTileRequest.visible(on: page, in: wide, zoom: 1.5, backingScale: 2)
        XCTAssertGreaterThan(tiles.count, 4)
        XCTAssertTrue(tiles.allSatisfy { $0.raster.scale == 3 && $0.raster.rect.width * 3 <= 1024.001 })
        let ids = Set(tiles.map(\.id))
        let scrolled = wide.offsetBy(dx: 0, dy: 8)
        XCTAssertEqual(ids, Set(PageTileRequest.visible(on: page, in: scrolled, zoom: 1.5, backingScale: 2).map(\.id)))
        let inset = wide.insetBy(dx: 0, dy: 120)
        XCTAssertTrue(Set(PageTileRequest.visible(on: page, in: inset, zoom: 1.5, backingScale: 2).map(\.id)).isSubset(of: ids))
        let edited = ViewerPage(document: try document(4, revision: 2), index: 1, width: 1600, height: 2100)
        XCTAssertTrue(Set(PageTileRequest.visible(on: edited, in: wide, zoom: 1.5, backingScale: 2).map(\.id)).isDisjoint(with: ids))
    }

    func testToolbarFollowsAccumulatedDirectionAndCanAlwaysBeRevealed() {
        var toolbar = ScrollToolbar()
        toolbar.userScrolled(by: 30)
        toolbar.userScrolled(by: -2)
        toolbar.userScrolled(by: 30)
        XCTAssertFalse(toolbar.hidden)
        toolbar.userScrolled(by: 14)
        XCTAssertTrue(toolbar.hidden)
        toolbar.userScrolled(by: 100)
        toolbar.userScrolled(by: -19)
        XCTAssertTrue(toolbar.hidden)
        toolbar.userScrolled(by: -1)
        XCTAssertFalse(toolbar.hidden)
        toolbar.userScrolled(by: 44)
        toolbar.show()
        XCTAssertFalse(toolbar.hidden)
        toolbar.userScrolled(by: 5)
        XCTAssertFalse(toolbar.hidden)
    }

    func testNeighboringPagesMatchNativeAtPhysicalResolution() throws {
        guard let path = ProcessInfo.processInfo.environment["RHWP_QUICKLOOK_HWP"] else {
            throw XCTSkip("Set RHWP_QUICKLOOK_HWP to a multipage HWP fixture")
        }
        let viewer = NativeViewer()
        defer { try? viewer.shutdown() }
        let doc = try viewer.open(URL(fileURLWithPath: path))
        XCTAssertGreaterThan(doc.pageCount, 1)
        for index in 0...1 {
            let page = try viewer.page(index, document: doc)
            let visible = CGRect(x: 112, y: 114, width: 210, height: 110)
            let request = try XCTUnwrap(RasterRequest(page: page, visible: visible, zoom: 1, backingScale: 2))
            let direct = try viewer.render(request)
            let tiles = PageTileRequest.visible(on: page, in: visible, zoom: 1, backingScale: 2)
            XCTAssertEqual(tiles.count, 1)
            let tiled = try viewer.render(try XCTUnwrap(tiles.first).raster)
            for row in 0..<direct.height {
                let start = (direct.originY - tiled.originY + row) * tiled.stride + (direct.originX - tiled.originX) * 4
                let ref = row * direct.stride
                XCTAssertEqual(tiled.bytes[start..<(start + direct.width * 4)], direct.bytes[ref..<(ref + direct.width * 4)])
            }
        }
    }
}
