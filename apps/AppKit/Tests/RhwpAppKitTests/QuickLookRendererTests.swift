import Foundation
import XCTest
@testable import RhwpAppKit

final class QuickLookRendererTests: XCTestCase {
    func testRejectsUnsupportedURLsAndInvalidThumbnailGeometry() throws {
        XCTAssertThrowsError(try QuickLookRenderer.preview(URL(string: "https://example.com/document.hwp")!))
        XCTAssertThrowsError(try QuickLookRenderer.preview(URL(fileURLWithPath: "/invalid/document.txt")))
        let file = URL(fileURLWithPath: "/invalid/document.hwp")
        XCTAssertThrowsError(try QuickLookRenderer.thumbnail(file, maximumSize: CGSize(width: 64, height: 64),
                                                            minimumSize: .zero, backingScale: .nan))
        XCTAssertThrowsError(try QuickLookRenderer.thumbnail(file, maximumSize: CGSize(width: 64, height: 64),
                                                            minimumSize: CGSize(width: 65, height: 65), backingScale: 1))
    }

    func testNativePreviewAndRetinaThumbnailPreserveEachDocument() throws {
        let environment = ProcessInfo.processInfo.environment
        guard let hwp = environment["RHWP_QUICKLOOK_HWP"], let hwpx = environment["RHWP_QUICKLOOK_HWPX"] else {
            throw XCTSkip("Set RHWP_QUICKLOOK_HWP and RHWP_QUICKLOOK_HWPX to run the Native preview checks.")
        }
        for path in [hwp, hwpx] {
            let file = URL(fileURLWithPath: path)
            let original = try Data(contentsOf: file)
            let pdf = try QuickLookRenderer.preview(file)
            XCTAssertTrue(pdf.starts(with: Data("%PDF-".utf8)))
            XCTAssertLessThanOrEqual(pdf.count, QuickLookRenderer.maximumPDFBytes)
            XCTAssertNotNil(pdf.suffix(32).range(of: Data("%%EOF".utf8)))
            let thumbnail = try QuickLookRenderer.thumbnail(file, maximumSize: CGSize(width: 256, height: 256),
                                                            minimumSize: CGSize(width: 32, height: 32), backingScale: 2)
            let raster = thumbnail.raster
            XCTAssertGreaterThan(raster.width, 0)
            XCTAssertGreaterThan(raster.height, 0)
            XCTAssertLessThanOrEqual(raster.width, 512)
            XCTAssertLessThanOrEqual(raster.height, 512)
            XCTAssertTrue(raster.bytes.contains(where: { $0 < 220 }))
            XCTAssertEqual(raster.bytes.count, raster.stride * raster.height)
            XCTAssertGreaterThanOrEqual(thumbnail.contentSize.width, 32)
            XCTAssertGreaterThanOrEqual(thumbnail.contentSize.height, 32)
            XCTAssertLessThanOrEqual(thumbnail.contentSize.width * 2, 512)
            XCTAssertLessThanOrEqual(thumbnail.contentSize.height * 2, 512)
            XCTAssertEqual(try Data(contentsOf: file), original)
        }
    }

    func testMalformedInputReleasesThePreviewSlot() throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let invalid = directory.appendingPathComponent("invalid.hwpx")
        try Data("invalid document".utf8).write(to: invalid)
        XCTAssertThrowsError(try QuickLookRenderer.preview(invalid))
        // A completed failure must release the one-worker slot for another request.
        XCTAssertThrowsError(try QuickLookRenderer.preview(invalid))
        XCTAssertEqual(try Data(contentsOf: invalid), Data("invalid document".utf8))
    }
}
