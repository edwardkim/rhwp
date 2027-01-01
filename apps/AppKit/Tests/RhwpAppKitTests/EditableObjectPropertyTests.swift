import Foundation
import Rhwp
import XCTest
@testable import RhwpAppKit

final class EditableObjectPropertyTests: XCTestCase {
    func testInlinePictureHasAnEditStartAndKeepsInspectionAndOriginalExport() throws {
        let viewer = NativeViewer()
        defer { try? viewer.shutdown() }
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Fixtures/picture-without-editable-body.hwpx")
        let document = try viewer.open(url)
        let page = try viewer.page(0, document: document)
        let capabilities = try Rhwp.sessionCapabilities()
        guard capabilities["pictureObjectProperties"] as? Bool == true else { throw XCTSkip("Requires picture properties") }
        let address = DocumentObjectAddress(section: 0, paragraph: 0, control: 2)
        let object = try XCTUnwrap(viewer.pictureProperties(on: page, lookup: .address(address), capabilities: capabilities, editing: false))
        XCTAssertGreaterThan(object.picture.properties.width, 0)
        // Inline affinity now makes the leading edge of this picture a valid body position.
        XCTAssertTrue(object.picture.canResize)
        XCTAssertEqual(object.picture.canDelete, true)
        let start = try XCTUnwrap(object.editStart)
        XCTAssertEqual(start, TextPosition(section: 0, paragraph: 0, scalarOffset: 0, cellPath: []))

        // Inspection must still be possible when the section supplies no editing position.
        var readOnly = object.picture
        readOnly.requireEditStart(nil)
        XCTAssertFalse(readOnly.canResize)
        XCTAssertEqual(readOnly.canDelete, false)
        XCTAssertEqual(readOnly.properties.width, object.picture.properties.width)
        XCTAssertEqual(readOnly.properties.height, object.picture.properties.height)
        if capabilities["exportPictureOriginal"] as? Bool == true {
            let original = try viewer.originalPicture(object)
            XCTAssertEqual(original.fileExtension, "png")
            XCTAssertEqual(original.bytes.count, 211)
            XCTAssertTrue(original.bytes.starts(with: [0x89, 0x50, 0x4e, 0x47]))
        }
        XCTAssertEqual(try viewer.currentInfo()["editing"] as? Bool, false)
        let size = object.picture.properties
        let changed = try viewer.resizePicture(object, width: Int(size.width) + 1, height: Int(size.height))
        XCTAssertEqual(changed.document.revision, document.revision + 1)
    }

    func testResizingOneAxisPreservesHorizontalAndVerticalLines() throws {
        let range = 200...200_000
        let zero = try XCTUnwrap(DocumentMeasurement.read("0", original: 0, range: range))
        XCTAssertNil(DocumentMeasurement.read("0", original: 300, range: range))
        let horizontal = ViewerEditableObject.Properties.shape(type: "line", width: 500, height: zero, range: range)
        XCTAssertEqual(try horizontal.shapeSizeChanges(width: 800, height: 0), ["width": 800])
        let vertical = ViewerEditableObject.Properties.shape(type: "line", width: zero, height: 500, range: range)
        XCTAssertEqual(try vertical.shapeSizeChanges(width: 0, height: 800), ["height": 800])
        XCTAssertThrowsError(try horizontal.shapeSizeChanges(width: 0, height: 0))
    }

    func testShapeEquationAndPictureEditsSurviveHwpAndHwpx() throws {
        let capabilities = try Rhwp.sessionCapabilities()
        guard capabilities["editableObjectAt"] as? Bool == true else {
            throw XCTSkip("The loaded Native library does not advertise editableObjectAt.")
        }
        let viewer = NativeViewer(requiresTiledRendering: false)
        defer { try? viewer.shutdown() }
        guard let fixture = ProcessInfo.processInfo.environment["RHWP_QUICKLOOK_HWPX"] else {
            throw XCTSkip("Set RHWP_QUICKLOOK_HWPX to a document fixture.")
        }
        _ = try viewer.open(URL(fileURLWithPath: fixture))
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        func startBlankDocument() throws {
            let previous = try XCTUnwrap(viewer.document)
            _ = try viewer.submit(["op": "new", "replace": previous.target])
            let start = TextPosition(section: 0, paragraph: 0, scalarOffset: 0, cellPath: [])
            _ = try viewer.select(TextSelection(anchor: start, focus: start))
        }
        for kind in ["shape", "equation"] {
            try startBlankDocument()
            _ = try viewer.replaceText("앞뒤")
            let insertion = TextPosition(section: 0, paragraph: 0, scalarOffset: 1, cellPath: [])
            let before = try viewer.select(TextSelection(anchor: insertion, focus: insertion))
            guard let caret = before.caret else { throw ViewerError.invalidReply }
            if kind == "shape" {
                _ = try viewer.advancedCommand("insertShape", "insertShape", fields: ["shape": "rectangle", "width": 4800, "height": 3200])
            } else {
                _ = try viewer.advancedCommand("insertEquation", "insertEquation", fields: ["script": "x^2", "fontSize": 1200])
            }
            let baseline = directory.appendingPathComponent("\(kind)-original.hwpx")
            _ = try viewer.save(to: baseline)
            _ = try viewer.open(baseline)
            var hit: CGPoint?
            func findObject() throws -> ViewerEditableObject {
                guard let document = viewer.document else { throw ViewerError.invalidReply }
                let page = try viewer.page(0, document: document)
                if let hit, case let .editable(object)? = try viewer.contextObject(at: hit, on: page) { return object }
                // The inserted inline control owns the paragraph between “앞” and
                // “뒤”. Find its paint near the preceding line, including after reflow.
                for dy in stride(from: -8, through: 120, by: 4) {
                    for dx in stride(from: -20, through: 48, by: 8) {
                        let point = CGPoint(x: caret.x + Double(dx), y: caret.y + Double(dy))
                        if case let .editable(value)? = try viewer.contextObject(at: point, on: page) {
                            hit = point
                            return value
                        }
                    }
                }
                throw ViewerError.native("스모크 문서에서 \(kind) 개체를 찾을 수 없습니다.")
            }
            let original = try findObject()
            let changed: ViewerEditorState
            if kind == "shape" {
                changed = try viewer.resizeShape(original, width: 5800, height: 4200)
            } else {
                changed = try viewer.editEquation(original, script: "a+b", fontSize: 1800)
            }
            XCTAssertEqual(changed.document.revision, original.page.document.revision + 1)
            if kind == "shape" {
                XCTAssertThrowsError(try viewer.resizeShape(original, width: 6000, height: 1000))
            } else {
                XCTAssertThrowsError(try viewer.editEquation(original, script: "b", fontSize: 1000))
            }
            for ext in ["hwp", "hwpx"] {
                let path = directory.appendingPathComponent("\(kind)-properties.\(ext)")
                _ = try viewer.save(to: path)
                _ = try viewer.open(path)
                let object = try findObject()
                switch object.properties {
                case let .shape(type, width, height, _):
                    XCTAssertEqual(kind, "shape")
                    XCTAssertEqual(type, "rectangle")
                    XCTAssertEqual(width, 5800, ext)
                    XCTAssertEqual(height, 4200, ext)
                case let .equation(script, size, _, _):
                    XCTAssertEqual(kind, "equation")
                    XCTAssertEqual(script, "a+b", ext)
                    XCTAssertEqual(size, 1800, ext)
                }
            }
        }
        try startBlankDocument()
        try runPicturePropertySmoke(viewer, directory: directory)
    }
}
