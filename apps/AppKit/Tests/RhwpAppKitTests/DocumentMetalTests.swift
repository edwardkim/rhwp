import Foundation
import XCTest
import CRhwpNative
@testable import RhwpAppKit

#if canImport(AppKit)
import IOSurface
import Metal
#endif

final class DocumentMetalTests: XCTestCase {
    private func nativePresentation(_ request: [String: Any]) throws -> [String: Any] {
        let data = try JSONSerialization.data(withJSONObject: request)
        let raw = data.withUnsafeBytes { buffer in
            rhwp_presentation_request(buffer.bindMemory(to: UInt8.self).baseAddress, buffer.count)
        }
        let response = try XCTUnwrap(raw)
        defer { rhwp_string_free(response) }
        return try XCTUnwrap(JSONSerialization.jsonObject(with: Data(String(cString: response).utf8)) as? [String: Any])
    }

    func testDrawableRequiresCurrentSnapshotAndCompletedGaneshSubmission() throws {
        let viewer = NativeViewer()
        defer { try? viewer.shutdown() }
        let file = try viewer.newDocument()
        let page = try viewer.page(0, document: file)
        let rect = CGRect(x: 21.5, y: 18.5, width: 180, height: 105)
        let job = try XCTUnwrap(RasterRequest(page: page, visible: rect, zoom: 1.25, backingScale: 2))
        let geometry = MetalTileGeometry(job, view: 2, backingScale: 2)
        XCTAssertEqual(geometry.x, 53)
        XCTAssertEqual(geometry.width, 451)
        try viewer.configurePresentation(geometry.stamp)
        let snapshot = try viewer.exportSnapshot(page)
        defer { _ = try? nativePresentation(["op": "snapshotRelease", "snapshot": snapshot]) }
        let valid = try nativePresentation(["op": "snapshotCheck", "snapshot": snapshot, "stamp": geometry.stamp])
        XCTAssertEqual(valid["current"] as? Bool, true)
        var frame: [String: Any] = ["backend": "metalGanesh", "submission": UInt64(12),
                                    "target": geometry.target, "stamp": geometry.stamp, "producerGpuComplete": true,
                                    "origin": "topLeft", "alpha": "premultiplied", "wholeFrameReadbacks": 0,
                                    "colorSpace": "srgb", "pixelFormat": "bgra8UnormPremultiplied"]
        let encoded = try JSONSerialization.data(withJSONObject: frame)
        frame = try XCTUnwrap(JSONSerialization.jsonObject(with: encoded) as? [String: Any])
        XCTAssertTrue(geometry.accepts(frame))
        frame["producerGpuComplete"] = false
        XCTAssertFalse(geometry.accepts(frame))
        frame["producerGpuComplete"] = true
        frame["target"] = ["width": 1, "height": 1, "deviceGeneration": 1]
        XCTAssertFalse(geometry.accepts(frame))
        let next = MetalTileGeometry(job, view: 3, backingScale: 2)
        try viewer.configurePresentation(next.stamp)
        let stale = try nativePresentation(["op": "snapshotCheck", "snapshot": snapshot, "stamp": geometry.stamp])
        XCTAssertEqual(stale["current"] as? Bool, false)
    }

    #if canImport(AppKit)
    func testCompletedMetalTileContainsNativeDocumentInk() throws {
        guard let path = ProcessInfo.processInfo.environment["RHWP_QUICKLOOK_HWPX"] else {
            throw XCTSkip("Set RHWP_QUICKLOOK_HWPX to the populated HWPX fixture")
        }
        let viewer = NativeViewer()
        let renderer = DocumentMetalRenderer()
        defer { renderer.close(); try? viewer.shutdown() }
        let doc = try viewer.open(URL(fileURLWithPath: path))
        let page = try viewer.page(0, document: doc)
        let area = CGRect(x: 0, y: 0, width: page.width, height: page.height)
        let request = try XCTUnwrap(RasterRequest(page: page, visible: area, zoom: 0.8, backingScale: 1))
        let shown = try renderer.render(request, backingScale: 1, viewer: viewer)
        guard shown.status.hasPrefix("Metal/Ganesh") else {
            if ProcessInfo.processInfo.environment["RHWP_REQUIRE_APPKIT_METAL"] == "1" {
                return XCTFail("The product used fallback: " + shown.status)
            }
            throw XCTSkip(shown.status)
        }
        guard CFGetTypeID(shown.contents) == IOSurfaceGetTypeID() else {
            return XCTFail("The layer contents must be the completed IOSurface")
        }
        let surface = shown.contents as! IOSurfaceRef
        guard IOSurfaceLock(surface, .readOnly, nil) == 0 else { return XCTFail("IOSurfaceLock failed") }
        defer { IOSurfaceUnlock(surface, .readOnly, nil) }
        let ptr = IOSurfaceGetBaseAddress(surface).assumingMemoryBound(to: UInt8.self)
        let cpu = try viewer.render(request)
        XCTAssertEqual(IOSurfaceGetWidth(surface), cpu.width)
        XCTAssertEqual(IOSurfaceGetHeight(surface), cpu.height)
        let rowBytes = IOSurfaceGetBytesPerRow(surface)
        var referenceInk = 0, matchingInk = 0
        for y in 0..<cpu.height {
            for x in 0..<cpu.width where cpu.bytes[y * cpu.stride + x * 4] < 128 {
                referenceInk += 1
                if ptr[y * rowBytes + x * 4 + 2] < 192 { matchingInk += 1 }
            }
        }
        XCTAssertGreaterThan(referenceInk, 100)
        XCTAssertGreaterThan(Double(matchingInk) / Double(max(1, referenceInk)), 0.85)
    }
    #endif
}
