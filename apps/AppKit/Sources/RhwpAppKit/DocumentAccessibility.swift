import Foundation

struct AccessibilityPageID: Equatable {
    let document: UInt64
    let revision: UInt64
    let fontGeneration: UInt64
    let page: Int

    init(_ page: ViewerPage) {
        document = page.document.id
        revision = page.document.revision
        fontGeneration = page.document.fontGeneration
        self.page = page.index
    }
}

struct AccessibilityCell: Decodable {
    let row: Int
    let column: Int
    let rowCount: Int
    let columnCount: Int
    let rowSpan: Int
    let columnSpan: Int

    var valid: Bool {
        row >= 0 && column >= 0 && row < rowCount && column < columnCount &&
            rowSpan > 0 && rowSpan <= rowCount - row && columnSpan > 0 && columnSpan <= columnCount - column
    }
}

struct AccessibleParagraph: Decodable {
    let key: String
    let role: String
    let text: String
    let start: TextPosition
    let textComplete: Bool
    let pageBounds: [PageBounds]?
    let cellLayout: AccessibilityCell?

    func nativeSelection(_ range: NSRange) -> TextSelection? {
        let count = text.utf16.count
        guard range.location != NSNotFound, range.location >= 0, range.length >= 0,
              range.location <= count, range.length <= count - range.location else { return nil }
        func position(_ utf16: Int) -> TextPosition? {
            let index = String.Index(utf16Offset: utf16, in: text)
            guard let scalar = index.samePosition(in: text.unicodeScalars),
                  let delta = UInt32(exactly: text.unicodeScalars.distance(from: text.unicodeScalars.startIndex, to: scalar))
            else { return nil }
            var pos = start
            let (offset, overflow) = start.scalarOffset.addingReportingOverflow(delta)
            guard !overflow else { return nil }
            pos.scalarOffset = offset
            return pos
        }
        guard let anchor = position(range.location), let focus = position(NSMaxRange(range)) else { return nil }
        return TextSelection(anchor: anchor, focus: focus)
    }

    func selectedRange(_ selection: TextSelection?) -> NSRange? {
        guard let selection, start.sharesParagraph(with: selection.anchor),
              start.sharesParagraph(with: selection.focus) else { return nil }
        let low = min(selection.anchor.scalarOffset, selection.focus.scalarOffset)
        let high = max(selection.anchor.scalarOffset, selection.focus.scalarOffset)
        guard low >= start.scalarOffset, high - start.scalarOffset <= text.unicodeScalars.count else { return nil }
        let scalars = text.unicodeScalars
        let first = scalars.index(scalars.startIndex, offsetBy: Int(low - start.scalarOffset))
        let last = scalars.index(first, offsetBy: Int(high - low))
        return NSRange(first..<last, in: text)
    }

    var bounds: CGRect {
        (pageBounds ?? []).reduce(.null) { $0.union($1.rect) }
    }
}

struct PageAccessibilitySnapshot: Decodable {
    let revision: UInt64
    let fontGeneration: UInt64
    let scope: String
    let page: Int
    let nodes: [AccessibleParagraph]
    let complete: Bool
    let truncated: Bool
}

extension NativeViewer {
    func accessibilitySnapshot(for page: ViewerPage) throws -> PageAccessibilitySnapshot {
        let identity = AccessibilityPageID(page)
        let nodeLimit = 512
        let textLimit = 512 * 1024
        let depthLimit = 8
        let boundsLimit = 10_000
        guard document?.id == identity.document, document?.revision == identity.revision,
              document?.fontGeneration == identity.fontGeneration else { throw ViewerError.invalidReply }
        let reply = try editorRequest("accessibility", ["request": [
            "page": identity.page, "includeCellLayout": true,
            "maxNodes": nodeLimit, "maxTextBytes": textLimit, "maxDepth": depthLimit,
        ]])
        guard reply["kind"] as? String == "accessibility",
              let target = reply["target"] as? [String: Any],
              target["documentId"] as? UInt64 == identity.document,
              target["revision"] as? UInt64 == identity.revision else { throw ViewerError.invalidReply }
        let snapshot: PageAccessibilitySnapshot = try decodeReply(reply["snapshot"])
        guard snapshot.revision == identity.revision, snapshot.fontGeneration == identity.fontGeneration,
              snapshot.page == identity.page, snapshot.scope == "bodyAndTableCellText",
              snapshot.nodes.count <= nodeLimit else { throw ViewerError.invalidReply }
        var keys = Set<String>()
        var textBytes = 0
        var boundsCount = 0
        for node in snapshot.nodes {
            let depth = node.start.cellPath.count
            guard !node.key.isEmpty, keys.insert(node.key).inserted, depth <= depthLimit,
                  node.role == (depth == 0 ? "bodyParagraph" : "tableCellParagraph"),
                  node.cellLayout.map({ $0.valid && depth > 0 }) ?? true else { throw ViewerError.invalidReply }
            textBytes += node.text.utf8.count
            let bounds = node.pageBounds ?? []
            boundsCount += bounds.count
            guard textBytes <= textLimit, boundsCount <= boundsLimit,
                  bounds.allSatisfy({ bound in
                      bound.x.isFinite && bound.y.isFinite && bound.width.isFinite && bound.height.isFinite &&
                          bound.width > 0 && bound.height > 0 && (bound.x + bound.width).isFinite &&
                          (bound.y + bound.height).isFinite
                  }) else { throw ViewerError.invalidReply }
        }
        return snapshot
    }
}

func runAccessibilitySmoke(_ viewer: NativeViewer, fixture: URL) throws {
    let document = try viewer.open(fixture)
    let page = try viewer.page(0, document: document)
    let snapshot = try viewer.accessibilitySnapshot(for: page)
    guard let first = snapshot.nodes.first, first.role == "bodyParagraph", !first.bounds.isEmpty,
          first.text.contains("제9호"),
          let name = snapshot.nodes.first(where: { $0.text.replacingOccurrences(of: " ", with: "") == "성명" }),
          name.role == "tableCellParagraph", name.start.cellPath.count == 2,
          let layout = name.cellLayout, layout.row == 1, layout.column == 0,
          !name.bounds.isEmpty, document.revision == snapshot.revision else { throw ViewerError.invalidReply }
    _ = try viewer.select(TextSelection(anchor: first.start, focus: first.start))
    let edited = try viewer.replaceText("접근성")
    do {
        _ = try viewer.accessibilitySnapshot(for: page)
        throw ViewerError.native("이전 revision의 접근성 요청을 거절하지 않았습니다.")
    } catch ViewerError.invalidReply { }
    let newPage = try viewer.page(0, document: edited.document)
    let refreshed = try viewer.accessibilitySnapshot(for: newPage)
    guard refreshed.revision == edited.document.revision,
          refreshed.nodes.first?.text.hasPrefix("접근성") == true else { throw ViewerError.invalidReply }
    print("AppKit accessibility passed: page reading order, nested table cell layout and bounds, stale revision rejection")
}

#if canImport(AppKit)
import AppKit

final class ParagraphAccessibilityText: NSAccessibilityElement {
    weak var pageView: PageView?
    var paragraph: AccessibleParagraph?
    var pageIdentity: AccessibilityPageID?

    private var controller: ViewerWindow? {
        guard let controller = pageView?.controller, let page = controller.page,
              AccessibilityPageID(page) == pageIdentity else { return nil }
        return controller
    }

    override func accessibilityNumberOfCharacters() -> Int { paragraph?.text.utf16.count ?? 0 }

    override func accessibilitySelectedTextRange() -> NSRange {
        paragraph?.selectedRange(controller?.editor?.selection) ?? NSRange(location: NSNotFound, length: 0)
    }

    override func accessibilitySelectedText() -> String? {
        let range = accessibilitySelectedTextRange()
        guard range.location != NSNotFound else { return nil }
        return paragraph.map { ($0.text as NSString).substring(with: range) }
    }

    override func setAccessibilitySelectedTextRange(_ range: NSRange) {
        guard let controller, let selection = paragraph?.nativeSelection(range),
              controller.settleComposition(), let page = controller.page,
              AccessibilityPageID(page) == pageIdentity else { return }
        pageView?.window?.makeFirstResponder(pageView)
        controller.performEdit { try $0.select(selection) }
    }

    override func isAccessibilitySelectorAllowed(_ selector: Selector) -> Bool {
        switch NSStringFromSelector(selector) {
        case "setAccessibilitySelectedTextRange:": return controller != nil
        case "accessibilitySelectedText", "accessibilitySelectedTextRange", "accessibilityNumberOfCharacters": return true
        case "setAccessibilitySelectedText:", "setAccessibilityValue:": return false
        default: return super.isAccessibilitySelectorAllowed(selector)
        }
    }
}

struct AccessiblePageElement {
    let element: ParagraphAccessibilityText
    let bounds: CGRect

    init(paragraph: AccessibleParagraph, parent: PageView, identity: AccessibilityPageID) {
        let cell = paragraph.role == "tableCellParagraph"
        let label = paragraph.cellLayout.map { "표 \($0.row + 1)행 \($0.column + 1)열" } ?? (cell ? "표 셀" : nil)
        let element = ParagraphAccessibilityText()
        element.pageView = parent
        element.pageIdentity = identity
        element.paragraph = paragraph
        element.setAccessibilityRole(.staticText)
        element.setAccessibilityParent(parent)
        element.setAccessibilityLabel(label)
        element.setAccessibilityValue(paragraph.text)
        if paragraph.text.isEmpty { element.setAccessibilityPlaceholderValue(cell ? "빈 셀" : "빈 문단") }
        var metadata: [String] = []
        if let layout = paragraph.cellLayout, layout.rowSpan > 1 || layout.columnSpan > 1 {
            metadata.append("\(layout.rowSpan)행 \(layout.columnSpan)열 병합")
        }
        if !paragraph.textComplete { metadata.append("텍스트 일부") }
        let bounds = paragraph.bounds
        if bounds.isEmpty { metadata.append("화면 위치 정보 없음") }
        if !metadata.isEmpty { element.setAccessibilityHelp(metadata.joined(separator: ", ")) }
        self.element = element
        self.bounds = bounds
    }
}
#endif
