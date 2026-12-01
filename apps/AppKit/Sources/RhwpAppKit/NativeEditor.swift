import Foundation
import Rhwp
#if canImport(NaturalLanguage)
import NaturalLanguage
#endif

struct TextPosition: Codable, Equatable {
    struct CellPath: Codable, Equatable {
        let control: UInt32
        let cell: UInt32
        let paragraph: UInt32
    }

    let section: UInt32
    let paragraph: UInt32
    var scalarOffset: UInt32
    let cellPath: [CellPath]

    func sharesParagraph(with other: TextPosition) -> Bool {
        section == other.section && paragraph == other.paragraph && cellPath == other.cellPath
    }
}

enum TextSelectionUnit: String {
    case word, sentence
}

struct TextSelection: Codable, Equatable {
    let anchor: TextPosition
    let focus: TextPosition

    func extendingUnit(to position: TextPosition) -> Self {
        if (position.section, position.paragraph) < (anchor.section, anchor.paragraph) {
            return Self(anchor: focus, focus: position)
        }
        if position.sharesParagraph(with: anchor) {
            if position.scalarOffset < anchor.scalarOffset { return Self(anchor: focus, focus: position) }
            if position.scalarOffset <= focus.scalarOffset { return self }
        }
        return Self(anchor: anchor, focus: position)
    }
}

struct PageBounds: Decodable {
    let x: Double
    let y: Double
    let width: Double
    let height: Double

    var rect: CGRect { CGRect(x: x, y: y, width: width, height: height) }
}

struct EditorCaret: Decodable {
    let page: Int
    let x: Double
    let y: Double
    let height: Double

    var rect: CGRect { CGRect(x: x, y: y, width: 0, height: height) }
}

struct EditorArea: Decodable {
    let page: Int
    let bounds: PageBounds
}

struct EditorInputContext {
    let text: String
    let position: TextPosition
    let startScalar: UInt32
    let selected: NSRange
    let marked: NSRange?
    let expected: [String: Any]

    init(expected: [String: Any]) throws {
        guard let context = expected["context"] as? [String: Any],
              let text = context["text"] as? String,
              let anchor = context["anchorScalar"] as? Int, anchor >= 0,
              let cursor = context["cursorScalar"] as? Int, cursor >= 0,
              let start = context["absoluteStartScalar"] as? UInt32,
              anchor <= text.unicodeScalars.count, cursor <= text.unicodeScalars.count else {
            throw ViewerError.invalidReply
        }
        self.text = text
        position = try decodeReply(context["position"])
        startScalar = start
        self.expected = expected
        let lower = String(text.unicodeScalars.prefix(min(anchor, cursor))).utf16.count
        let upper = String(text.unicodeScalars.prefix(max(anchor, cursor))).utf16.count
        selected = NSRange(location: lower, length: upper - lower)
        if let preedit = expected["preedit"] as? [String: Any] {
            guard let start = preedit["start"] as? Int, start >= 0,
                  let end = preedit["end"] as? Int, end >= start, end <= text.utf16.count else {
                throw ViewerError.invalidReply
            }
            marked = NSRange(location: start, length: end - start)
        } else {
            marked = nil
        }
    }

    func offset(of position: TextPosition) -> Int? {
        guard position.sharesParagraph(with: self.position), position.scalarOffset >= startScalar else { return nil }
        let delta = Int(position.scalarOffset - startScalar)
        guard delta <= text.unicodeScalars.count else { return nil }
        return String(text.unicodeScalars.prefix(delta)).utf16.count
    }

    func position(at offset: Int) -> TextPosition? {
        guard offset >= 0, offset <= text.utf16.count else { return nil }
        var position = position
        var consumed = 0
        var index = startScalar
        for scalar in text.unicodeScalars {
            if offset == consumed { break }
            consumed += scalar.value > 0xffff ? 2 : 1
            index += 1
        }
        guard offset == consumed else { return nil }
        position.scalarOffset = index
        return position
    }

    func isValid(_ range: NSRange) -> Bool {
        guard range.location >= 0, range.length >= 0, range.location <= text.utf16.count,
              range.length <= text.utf16.count - range.location else { return false }
        return position(at: range.location) != nil && position(at: NSMaxRange(range)) != nil
    }

    func commit(_ text: String, replacementRange: NSRange) -> [String: Any]? {
        let range = replacementRange.location == NSNotFound ? (marked ?? selected) : replacementRange
        guard isValid(range) else { return nil }
        return ["kind": "commit", "replacement": Self.replacement(text, range)]
    }

    func mark(_ text: String, selectedRange: NSRange, replacementRange: NSRange) -> [String: Any]? {
        let length = text.utf16.count
        guard selectedRange.location >= 0, selectedRange.location <= length,
              selectedRange.length >= 0, selectedRange.length <= length - selectedRange.location else { return nil }
        let target: NSRange
        if let marked {
            if replacementRange.location == NSNotFound {
                target = marked
            } else {
                guard replacementRange.location >= 0, replacementRange.location <= marked.length,
                      replacementRange.length >= 0,
                      replacementRange.length <= marked.length - replacementRange.location else { return nil }
                target = NSRange(location: marked.location + replacementRange.location, length: replacementRange.length)
            }
        } else {
            target = selected
        }
        guard isValid(target) else { return nil }
        let selection = ["anchor": target.location + selectedRange.location,
                         "focus": target.location + NSMaxRange(selectedRange)]
        let replacement = Self.replacement(text, target)
        if marked != nil { return ["kind": "continue", "replacement": replacement, "selection": selection] }
        let empty = NSRange(location: target.location, length: 0)
        return ["kind": "commit", "replacement": Self.replacement("", empty),
                "preedit": ["replacement": replacement, "selection": selection]]
    }

    private static func replacement(_ text: String, _ range: NSRange) -> [String: Any] {
        ["range": ["start": range.location, "end": NSMaxRange(range)], "text": text]
    }
}

struct ViewerEditorState {
    let document: ViewerDocument
    let selection: TextSelection?
    let caret: EditorCaret?
    let selectionAreas: [EditorArea]
    let markedAreas: [EditorArea]
    let input: EditorInputContext?
    let canUndo: Bool
    let canRedo: Bool
    let composing: Bool
    let committedEdit: Bool?
}

private struct Hit: Decodable {
    let position: TextPosition
}

func encodeRequest<T: Encodable>(_ value: T) throws -> Any {
    try JSONSerialization.jsonObject(with: JSONEncoder().encode(value))
}

func decodeReply<T: Decodable>(_ value: Any?) throws -> T {
    guard let value, JSONSerialization.isValidJSONObject(value) else { throw ViewerError.invalidReply }
    return try JSONDecoder().decode(T.self, from: JSONSerialization.data(withJSONObject: value))
}

extension NativeViewer {
    func currentInfo() throws -> [String: Any] {
        let reply = try submit(["op": "info"])
        guard let info = reply["info"] as? [String: Any] else { throw ViewerError.invalidReply }
        document = try ViewerDocument(info: info)
        return info
    }

    func hitPosition(page: Int, point: CGPoint) throws -> TextPosition {
        let reply = try editorRequest("hitTest", ["page": page, "x": Double(point.x), "y": Double(point.y)])
        let hit: Hit = try decodeReply(reply["hit"])
        return hit.position
    }

    func caret(at position: TextPosition) throws -> EditorCaret? {
        let reply = try editorRequest("caretRect", ["position": encodeRequest(position)])
        if reply["caret"] is NSNull { return nil }
        return try decodeReply(reply["caret"])
    }

    func editorState(committedEdit: Bool? = nil) throws -> ViewerEditorState {
        let info = try currentInfo()
        guard let document else { throw ViewerError.invalidReply }
        let selection: TextSelection? = try? decodeReply(info["selection"])
        let caret = selection.flatMap { try? self.caret(at: $0.focus) }
        let areas = selection.map { selection in
            selection.anchor == selection.focus ? [] : (try? selectionAreas(selection)) ?? []
        } ?? []
        let input = selection.flatMap { _ in try? inputContext() }
        var markedAreas: [EditorArea] = []
        if let input, let marked = input.marked, let anchor = input.position(at: marked.location),
           let focus = input.position(at: NSMaxRange(marked)), anchor != focus {
            markedAreas = (try? selectionAreas(TextSelection(anchor: anchor, focus: focus))) ?? []
        }
        return ViewerEditorState(document: document, selection: selection, caret: caret,
                                 selectionAreas: areas, markedAreas: markedAreas, input: input,
                                 canUndo: info["canUndo"] as? Bool == true, canRedo: info["canRedo"] as? Bool == true,
                                 composing: info["compositionId"] as? UInt64 != nil, committedEdit: committedEdit)
    }

    func select(_ selection: TextSelection) throws -> ViewerEditorState {
        let info = try currentInfo()
        let op = info["editing"] as? Bool == true ? "setSelection" : "beginEdit"
        _ = try editorRequest(op, ["selection": encodeRequest(selection)])
        preferredColumn = nil
        return try editorState(committedEdit: false)
    }

    func selectTextUnit(_ unit: TextSelectionUnit, at position: TextPosition) throws -> ViewerEditorState {
        let info = try currentInfo()
        if try Rhwp.sessionCapabilities()["textUnitSelection"] as? Bool == true {
            if info["editing"] as? Bool != true {
                _ = try select(TextSelection(anchor: position, focus: position))
            }
            return try execute("selectTextUnit", fields: ["unit": unit.rawValue, "position": encodeRequest(position)])
        }
        let state = try select(TextSelection(anchor: position, focus: position))
        #if canImport(NaturalLanguage)
        if let input = state.input, let offset = input.offset(of: position), !input.text.isEmpty {
            let tokenizer = NLTokenizer(unit: unit == .word ? .word : .sentence)
            tokenizer.string = input.text
            let end = input.text.endIndex
            let hit = String.Index(utf16Offset: offset, in: input.text)
            let span = tokenizer.tokenRange(at: hit == end ? input.text.index(before: end) : hit)
            let range = NSRange(span, in: input.text)
            if let anchor = input.position(at: range.location), let focus = input.position(at: NSMaxRange(range)) {
                return try select(TextSelection(anchor: anchor, focus: focus))
            }
        }
        #endif
        return state
    }

    func execute(_ command: String, fields: [String: Any] = [:]) throws -> ViewerEditorState {
        var request = fields
        request["command"] = command
        if command == "moveUp" || command == "moveDown" { request["preferredX"] = preferredColumn }
        let reply = try editorRequest("executeCommand", ["command": request])
        preferredColumn = reply["preferredX"] as? Double
        return try editorState(committedEdit: historyChanged(reply))
    }

    func history(_ redo: Bool) throws -> ViewerEditorState {
        let reply = try editorRequest(redo ? "redo" : "undo")
        preferredColumn = nil
        return try editorState(committedEdit: historyChanged(reply))
    }

    func replaceText(_ text: String) throws -> ViewerEditorState {
        let reply = try editorRequest("replace", ["text": text])
        preferredColumn = nil
        return try editorState(committedEdit: historyChanged(reply))
    }

    func inputContext() throws -> EditorInputContext {
        let response = try editorRequest("imeEditContext")
        guard let fields = response["context"] as? [String: Any] else { throw ViewerError.invalidReply }
        return try EditorInputContext(expected: fields)
    }

    func applyInput(_ input: EditorInputContext, edit: [String: Any]) throws -> ViewerEditorState {
        let reply = try editorRequest("applyImeEdit", ["expected": input.expected, "edit": edit])
        preferredColumn = nil
        return try editorState(committedEdit: historyChanged(reply))
    }

    func endComposition(cancel: Bool) throws -> ViewerEditorState {
        let info = try currentInfo()
        if let id = info["compositionId"] as? UInt64 {
            let reply = try editorRequest(cancel ? "cancelComposition" : "commitComposition", ["compositionId": id])
            return try editorState(committedEdit: historyChanged(reply))
        }
        return try editorState(committedEdit: false)
    }

    func save(to destination: URL, allowingLoss: Bool = false) throws -> ViewerEditorState {
        guard let document else { throw ViewerError.invalidReply }
        let format = destination.pathExtension.lowercased()
        guard format == "hwp" || format == "hwpx" else { throw ViewerError.invalidSaveFormat }
        let output = try editorRequest("prepareSave", ["format": format])
        let buffer = output["buffer"] as? UInt64
        defer { if let buffer { try? Rhwp.sessionBufferRelease(buffer: buffer) } }
        guard let token = output["token"] as? UInt64 else { throw ViewerError.invalidReply }
        let checkpoint: [String: Any] = ["documentId": document.id, "token": token]
        var acknowledged = false
        defer {
            if !acknowledged {
                _ = try? submit(checkpoint.merging(["op": "cancelSave"]) { _, right in right })
            }
        }
        guard let buffer, let length = output["byteLength"] as? Int,
              output["documentId"] as? UInt64 == document.id,
              output["revision"] as? UInt64 == document.revision,
              let report = output["report"] as? [String: Any],
              let losses = report["count"] as? Int, losses >= 0 else { throw ViewerError.invalidReply }
        guard losses == 0 || allowingLoss else { throw ViewerError.contentLoss(losses) }
        let bytes = try Rhwp.sessionBufferCopy(buffer: buffer, byteLength: length)
        let destination = destination.standardizedFileURL
        source = try DocumentFile.publish(bytes, to: destination, replacing: source?.url == destination ? source : nil)
        do {
            let result = try submit(checkpoint.merging(["op": "acknowledgeSave"]) { _, right in right })
            guard result["kind"] as? String == "saveStatus" else { throw ViewerError.invalidReply }
            acknowledged = true
        } catch {
            throw ViewerError.publicationUnconfirmed(destination, nil)
        }
        return try editorState()
    }

    func editorRequest(_ operation: String, _ fields: [String: Any] = [:]) throws -> [String: Any] {
        guard let document else { throw ViewerError.invalidReply }
        var request = fields
        request["target"] = document.target
        request["op"] = operation
        return try submit(request)
    }

    private func selectionAreas(_ selection: TextSelection) throws -> [EditorArea] {
        let reply = try editorRequest("selectionRects", ["selection": encodeRequest(selection)])
        return try decodeReply(reply["rects"])
    }

    private func historyChanged(_ reply: [String: Any]) -> Bool {
        let outcome = reply["outcome"] as? [String: Any]
        return outcome?["historyChanged"] as? Bool == true
    }
}
