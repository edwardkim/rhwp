import Foundation
import Rhwp
import XCTest
@testable import RhwpAppKit

final class InsertPaletteTests: XCTestCase {
    func testSymbolsByGroupAndScalar() throws {
        let palette = try InsertPalette.shared.get()
        let jamo = try XCTUnwrap(palette.groups(.symbols).firstIndex(of: "한글 자모"))
        XCTAssertTrue(palette.entries(.symbols, group: jamo, query: "").contains { $0.value == "ㄱ" })
        for query in ["😀", "U+1F600", "0x1f600", "1F600"] {
            let entries = palette.entries(.symbols, group: jamo, query: query)
            XCTAssertEqual(entries, [.init(label: "😀", detail: "U+1F600", value: "😀")])
        }
        XCTAssertEqual(palette.entries(.symbols, group: 0, query: "U+0301").first?.label, "◌\u{301}")
        XCTAssertEqual(palette.entries(.symbols, group: 0, query: "0x20").first?.value, " ")
        for invalid in ["U+110000", "U+D800", "U+003", "U+200D", "U+0378", "U+2028", "hello", "0x"] {
            XCTAssertTrue(palette.entries(.symbols, group: 0, query: invalid).isEmpty, invalid)
        }
    }

    func testEquationQueriesAndFirstTemplateSlot() throws {
        let palette = try InsertPalette.shared.get()
        let last = palette.groups(.equations).count - 1
        XCTAssertEqual(palette.entries(.equations, group: last, query: "분수").first?.value, "{} over {}")
        XCTAssertEqual(palette.entries(.equations, group: last, query: "MATRIX").first?.label, "행렬")
        XCTAssertTrue(palette.entries(.equations, group: last, query: "U+03A3").contains { $0.value == "Sigma" })
        XCTAssertEqual(InsertPalette.templateCursor(in: "😀 + sqrt {}"), 11)
        XCTAssertEqual(InsertPalette.templateCursor(in: "😀"), 2)
    }

    func testSelectedTextReplacementHistoryAndFileRoundTrips() throws {
        let palette = try InsertPalette.shared.get()
        let symbol = try XCTUnwrap(palette.entries(.symbols, group: 0, query: "U+1F600").first?.value)
        let viewer = NativeViewer()
        defer { try? viewer.shutdown() }
        _ = try viewer.newDocument()
        func point(_ n: UInt32) -> TextPosition { .init(section: 0, paragraph: 0, scalarOffset: n, cellPath: []) }
        let start = TextSelection(anchor: point(0), focus: point(0))
        _ = try viewer.select(start)
        _ = try viewer.replaceText("앞교체뒤")
        let selected = try viewer.select(.init(anchor: point(1), focus: point(3)))
        // Browsing and cancelling a picker never send a document request.
        _ = palette.entries(.symbols, group: 0, query: "U+20AC")
        XCTAssertEqual(try viewer.editorState().selection, selected.selection)
        let inserted = try viewer.insertPaletteValue(symbol, kind: .symbols, at: selected.document)
        XCTAssertEqual(inserted.document.revision, selected.document.revision + 1)
        XCTAssertEqual(try viewer.inputContext().text, "앞😀뒤")
        XCTAssertThrowsError(try viewer.insertPaletteValue("※", kind: .symbols, at: selected.document))
        _ = try viewer.history(false)
        XCTAssertEqual(try viewer.inputContext().text, "앞교체뒤")
        _ = try viewer.history(true)
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        for ext in ["hwp", "hwpx"] {
            let url = dir.appendingPathComponent("symbols.\(ext)")
            _ = try viewer.save(to: url)
            _ = try viewer.open(url)
            _ = try viewer.select(start)
            XCTAssertEqual(try viewer.inputContext().text, "앞😀뒤", ext)
        }
    }

    func testEquationInsertAndEditUndoAndReopen() throws {
        let palette = try InsertPalette.shared.get()
        guard try Rhwp.sessionCapabilities()["editableObjectAt"] as? Bool == true else {
            throw XCTSkip("The loaded Native library does not advertise editableObjectAt.")
        }
        let fraction = try XCTUnwrap(palette.entries(.equations, group: 0, query: "분수").first?.value)
        let matrix = try XCTUnwrap(palette.entries(.equations, group: 0, query: "행렬").first?.value)
        let viewer = NativeViewer()
        defer { try? viewer.shutdown() }
        _ = try viewer.newDocument()
        let position = TextPosition(section: 0, paragraph: 0, scalarOffset: 0, cellPath: [])
        _ = try viewer.select(.init(anchor: position, focus: position))
        _ = try viewer.replaceText("앞뒤")
        var mid = position
        mid.scalarOffset = 1
        let selection = try viewer.select(.init(anchor: mid, focus: mid))
        let caret = try XCTUnwrap(selection.caret)
        let created = try viewer.insertPaletteValue(fraction, kind: .equations, at: selection.document)
        XCTAssertEqual(created.document.revision, selection.document.revision + 1)
        _ = try viewer.history(false)
        let restored = try viewer.history(true)

        var hit: CGPoint?
        func equation() throws -> ViewerEditableObject {
            let document = try XCTUnwrap(viewer.document)
            let page = try viewer.page(caret.page, document: document)
            if let hit, case .editable(let found)? = try viewer.contextObject(at: hit, on: page) { return found }
            for dy in stride(from: -8, through: 120, by: 4) {
                for dx in stride(from: -20, through: 48, by: 8) {
                    let at = CGPoint(x: caret.x + Double(dx), y: caret.y + Double(dy))
                    if case .editable(let found)? = try viewer.contextObject(at: at, on: page) {
                        hit = at
                        return found
                    }
                }
            }
            throw ViewerError.invalidReply
        }
        func values() throws -> (String?, Int) {
            guard case let .equation(script, fontSize, _, _) = try equation().properties else { throw ViewerError.invalidReply }
            return (script, fontSize)
        }
        XCTAssertEqual(try values().0, fraction)
        let font = try values().1
        let edited = try viewer.editEquation(equation(), script: matrix, fontSize: font + 100)
        XCTAssertEqual(edited.document.revision, restored.document.revision + 1)
        _ = try viewer.history(false)
        XCTAssertEqual(try values().0, fraction)
        XCTAssertEqual(try values().1, font)
        _ = try viewer.history(true)
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        for ext in ["hwp", "hwpx"] {
            let file = dir.appendingPathComponent("equation.\(ext)")
            _ = try viewer.save(to: file)
            _ = try viewer.open(file)
            XCTAssertEqual(try values().0, matrix)
            XCTAssertEqual(try values().1, font + 100)
        }
    }
}

