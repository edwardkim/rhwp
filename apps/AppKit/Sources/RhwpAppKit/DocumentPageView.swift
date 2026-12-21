#if canImport(AppKit)
import AppKit
import QuartzCore

struct DocumentPageTile {
    let generation: UInt64
    let contents: AnyObject
    let bounds: NSRect
}

private final class TileView: NSView {
    init(tile: DocumentPageTile) {
        super.init(frame: tile.bounds)
        let content = CALayer()
        content.contents = tile.contents
        content.contentsGravity = .resize
        layer = content
        wantsLayer = true
        setAccessibilityElement(false)
    }
    required init?(coder: NSCoder) { nil }
    override func hitTest(_ point: NSPoint) -> NSView? { nil }
}

private final class EditingOverlay: NSView {
    override var isFlipped: Bool { true }
    override var isOpaque: Bool { false }
    override func hitTest(_ point: NSPoint) -> NSView? { nil }
    override func draw(_ dirtyRect: NSRect) {
        (superview as? PageView)?.drawOverlay(in: dirtyRect)
    }
}

final class PageView: NSView, NSTextInputClient {
    override var isFlipped: Bool { true }
    override var acceptsFirstResponder: Bool { true }
    weak var controller: ViewerWindow?
    var pageRect: NSRect = .zero
    var pageFrames: [Int: NSRect] = [:]
    private var tileViews = [UInt64: TileView]()
    private lazy var overlay: EditingOverlay = {
        let view = EditingOverlay(frame: bounds)
        view.autoresizingMask = [.width, .height]
        view.wantsLayer = true
        view.setAccessibilityElement(false)
        addSubview(view)
        return view
    }()
    var tiles: [DocumentPageTile] = [] {
        didSet {
            CATransaction.begin()
            CATransaction.setDisableActions(true)
            let current = Set(tiles.map(\.generation))
            for id in tileViews.keys.filter({ !current.contains($0) }) {
                tileViews.removeValue(forKey: id)?.removeFromSuperview()
            }
            let top = overlay
            for tile in tiles {
                if let view = tileViews[tile.generation] {
                    view.frame = tile.bounds
                } else {
                    let view = TileView(tile: tile)
                    tileViews[tile.generation] = view
                    addSubview(view, positioned: .below, relativeTo: top)
                }
                tileViews[tile.generation]?.layer?.zPosition = CGFloat(tile.generation)
            }
            top.layer?.zPosition = CGFloat(tiles.last?.generation ?? 0) + 1
            CATransaction.commit()
        }
    }

    func redraw() {
        needsDisplay = true
        redrawOverlay()
    }

    func redrawOverlay() {
        overlay.needsDisplay = true
    }
    private var dragUnitSelection: TextSelection?
    private var accessibleContent: [AccessiblePageElement] = []

    private var input: EditorInputContext? { controller?.editor?.input }
    private var isActive: Bool { window?.isKeyWindow == true && window?.firstResponder === self }

    func exposeAccessibility(_ snapshot: PageAccessibilitySnapshot?, page: Int?, announce: Bool = true) {
        if let snapshot, let active = controller?.page {
            let identity = AccessibilityPageID(active)
            accessibleContent = snapshot.nodes.map { AccessiblePageElement(paragraph: $0, parent: self, identity: identity) }
        } else {
            accessibleContent = []
        }
        setAccessibilityElement(page != nil)
        setAccessibilityRole(.group)
        setAccessibilityLabel(page.map { "\($0 + 1)쪽" })
        setAccessibilityHelp((snapshot.map { $0.truncated || !$0.complete } == true) ? "읽을 수 있는 일부 내용" : nil)
        setAccessibilityChildren(accessibleContent.map(\.element))
        setAccessibilityVisibleChildren([])
        updateAccessibilityFrames()
        if announce { NSAccessibility.post(element: self, notification: .layoutChanged) }
    }

    func selectionChanged(from previous: TextSelection?, to next: TextSelection?) {
        guard previous != next else { return }
        for node in accessibleContent {
            guard let paragraph = node.element.paragraph,
                  paragraph.selectedRange(previous) != paragraph.selectedRange(next) else { continue }
            NSAccessibility.post(element: node.element, notification: .selectedTextChanged)
        }
    }

    func updateAccessibilityFrames() {
        guard !accessibleContent.isEmpty, let window, let controller else { return }
        let viewport = visibleRect.intersection(pageRect)
        let parentFrame = window.convertToScreen(convert(bounds, to: nil))
        var shown: [NSAccessibilityElement] = []
        for paragraph in accessibleContent {
            let local = paragraph.bounds.isEmpty ? .zero : controller.viewRect(paragraph.bounds).intersection(viewport)
            if local.isEmpty {
                paragraph.element.setAccessibilityFrame(.zero)
                paragraph.element.setAccessibilityFrameInParentSpace(.zero)
            } else {
                let screen = window.convertToScreen(convert(local, to: nil))
                paragraph.element.setAccessibilityFrame(screen)
                paragraph.element.setAccessibilityFrameInParentSpace(
                    NSRect(x: screen.minX - parentFrame.minX, y: screen.minY - parentFrame.minY,
                           width: screen.width, height: screen.height)
                )
                shown.append(paragraph.element)
            }
        }
        setAccessibilityVisibleChildren(shown)
    }

    override func draw(_ dirtyRect: NSRect) {
        NSColor.windowBackgroundColor.setFill()
        dirtyRect.fill()
        for sheet in pageFrames.values where sheet.intersects(dirtyRect) {
            NSColor.white.setFill()
            sheet.fill()
        }
    }

    fileprivate func drawOverlay(in dirtyRect: NSRect) {
        for (index, sheet) in pageFrames where sheet.intersects(dirtyRect) {
            NSGraphicsContext.saveGraphicsState()
            NSBezierPath(rect: sheet).addClip()
            drawEditingOverlay(on: index, in: dirtyRect)
            NSGraphicsContext.restoreGraphicsState()
        }
    }

    private func drawEditingOverlay(on index: Int, in dirtyRect: NSRect) {
        guard let controller, let editor = controller.editor else { return }
        if let preview = controller.cellFormattingPreview, preview.page == index,
           editor.document.matchesEditingContext(preview.document) {
            NSColor.controlAccentColor.withAlphaComponent(0.24).setFill()
            for bounds in preview.selection.bounds {
                let rect = controller.viewRect(bounds.rect, on: index)
                if rect.intersects(dirtyRect) { rect.fill(using: .sourceOver) }
            }
            return
        }
        let selectionColor = isActive ? NSColor.selectedTextBackgroundColor : .unemphasizedSelectedTextBackgroundColor
        selectionColor.withAlphaComponent(0.42).setFill()
        for area in editor.selectionAreas where area.page == index {
            controller.viewRect(area.bounds.rect, on: index).fill(using: .sourceOver)
        }
        NSColor.controlAccentColor.setFill()
        for area in editor.markedAreas where area.page == index {
            let line = controller.viewRect(area.bounds.rect, on: index)
            NSRect(x: line.minX, y: line.maxY - 1, width: line.width, height: 1).fill()
        }
        if isActive, let caret = editor.caret, caret.page == index,
           editor.selection?.anchor == editor.selection?.focus {
            let line = controller.viewRect(caret.rect, on: index)
            NSRect(x: line.minX, y: line.minY, width: 1.5, height: line.height).fill()
        }
    }

    override func becomeFirstResponder() -> Bool {
        redraw()
        return super.becomeFirstResponder()
    }

    override func resignFirstResponder() -> Bool {
        if hasMarkedText(), controller?.settleComposition() == false { return false }
        redraw()
        return super.resignFirstResponder()
    }

    override func magnify(with event: NSEvent) {
        controller?.magnify(by: event.magnification, at: convert(event.locationInWindow, from: nil))
    }

    override func menu(for event: NSEvent) -> NSMenu? {
        let point = convert(event.locationInWindow, from: nil)
        return controller?.textMenu(at: point) ?? super.menu(for: event)
    }

    override func mouseDown(with event: NSEvent) {
        dragUnitSelection = nil
        let point = convert(event.locationInWindow, from: nil)
        guard controller?.documentHit(at: point) != nil else {
            super.mouseDown(with: event)
            return
        }
        window?.makeFirstResponder(self)
        let modified = !event.modifierFlags.intersection([.shift, .option, .command, .control]).isEmpty
        if !modified, event.clickCount >= 2,
           let selected = controller?.selectTextUnit(event.clickCount == 2 ? .word : .sentence, at: point) {
            dragUnitSelection = selected
            return
        }
        controller?.selectText(at: point, extending: event.modifierFlags.contains(.shift))
    }

    override func mouseDragged(with event: NSEvent) {
        _ = autoscroll(with: event)
        controller?.selectText(at: convert(event.locationInWindow, from: nil), extending: true, unit: dragUnitSelection)
    }

    override func mouseUp(with event: NSEvent) {
        dragUnitSelection = nil
        super.mouseUp(with: event)
    }

    override func keyDown(with event: NSEvent) {
        guard controller?.editor?.selection != nil else {
            super.keyDown(with: event)
            return
        }
        interpretKeyEvents([event])
    }

    override func doCommand(by selector: Selector) {
        guard let controller else { return }
        let movement: (command: String, extend: Bool)
        switch NSStringFromSelector(selector) {
        case "moveLeft:", "moveBackward:": movement = ("moveLeft", false)
        case "moveRight:", "moveForward:": movement = ("moveRight", false)
        case "moveUp:": movement = ("moveUp", false)
        case "moveDown:": movement = ("moveDown", false)
        case "moveLeftAndModifySelection:", "moveBackwardAndModifySelection:":
            movement = ("moveLeft", true)
        case "moveRightAndModifySelection:", "moveForwardAndModifySelection:":
            movement = ("moveRight", true)
        case "moveUpAndModifySelection:": movement = ("moveUp", true)
        case "moveDownAndModifySelection:": movement = ("moveDown", true)
        case "moveToBeginningOfLine:", "moveToBeginningOfParagraph:": movement = ("home", false)
        case "moveToEndOfLine:", "moveToEndOfParagraph:": movement = ("end", false)
        case "moveToBeginningOfLineAndModifySelection:", "moveToBeginningOfParagraphAndModifySelection:":
            movement = ("home", true)
        case "moveToEndOfLineAndModifySelection:", "moveToEndOfParagraphAndModifySelection:":
            movement = ("end", true)
        case "deleteBackward:":
            controller.executeEdit("deleteBackward")
            return
        case "deleteForward:":
            controller.executeEdit("deleteForward")
            return
        case "insertNewline:":
            controller.executeEdit("splitParagraph")
            return
        case "insertTab:", "insertBacktab:":
            let previous = NSStringFromSelector(selector) == "insertBacktab:"
            if controller.editor?.selection?.focus.cellPath.isEmpty == false {
                controller.executeEdit("navigateTableCell", fields: ["direction": previous ? "previous" : "next"])
            } else if previous {
                window?.selectPreviousKeyView(self)
            } else {
                window?.selectNextKeyView(self)
            }
            return
        case "cancelOperation:":
            controller.settleComposition(cancel: true)
            return
        default:
            super.doCommand(by: selector)
            return
        }
        controller.executeEdit(movement.command, fields: ["extendSelection": movement.extend])
    }

    func hasMarkedText() -> Bool { input?.marked != nil }

    func markedRange() -> NSRange { input?.marked ?? Self.unavailableRange }

    func selectedRange() -> NSRange { input?.selected ?? Self.unavailableRange }

    private static var unavailableRange: NSRange { NSRange(location: NSNotFound, length: 0) }

    func validAttributesForMarkedText() -> [NSAttributedString.Key] { [.underlineStyle] }

    func attributedSubstring(forProposedRange range: NSRange,
                             actualRange: NSRangePointer?) -> NSAttributedString? {
        guard let input, input.isValid(range) else {
            actualRange?.pointee = Self.unavailableRange
            return nil
        }
        actualRange?.pointee = range
        return NSAttributedString(string: (input.text as NSString).substring(with: range))
    }

    func insertText(_ value: Any, replacementRange: NSRange) {
        guard let text = plainText(value), let controller else { return }
        guard let input else {
            if replacementRange.location == NSNotFound {
                controller.performEdit { try $0.replaceText(text) }
            }
            return
        }
        guard let edit = input.commit(text, replacementRange: replacementRange) else { NSSound.beep(); return }
        controller.performEdit { try $0.applyInput(input, edit: edit) }
    }

    func setMarkedText(_ value: Any, selectedRange: NSRange, replacementRange: NSRange) {
        guard let text = plainText(value), let input, let controller else { return }
        guard let edit = input.mark(text, selectedRange: selectedRange, replacementRange: replacementRange) else {
            NSSound.beep()
            return
        }
        controller.performEdit { try $0.applyInput(input, edit: edit) }
    }

    func unmarkText() {
        guard hasMarkedText() else { return }
        controller?.settleComposition(clearInputContext: false)
    }

    func firstRect(forCharacterRange range: NSRange, actualRange: NSRangePointer?) -> NSRect {
        guard let controller, let window else { return .zero }
        let position = input?.position(at: range.location)
        guard let caret = controller.editorCaret(at: position), pageFrames[caret.page] != nil else {
            actualRange?.pointee = Self.unavailableRange
            return .zero
        }
        if let position, let offset = input?.offset(of: position) {
            actualRange?.pointee = NSRange(location: offset, length: 0)
        } else {
            actualRange?.pointee = NSRange(location: input?.selected.location ?? NSNotFound, length: 0)
        }
        return window.convertToScreen(convert(controller.viewRect(caret.rect, on: caret.page), to: nil))
    }

    func characterIndex(for point: NSPoint) -> Int {
        guard let window, let input, let controller else { return NSNotFound }
        let local = convert(window.convertPoint(fromScreen: point), from: nil)
        guard pageRect.contains(local), let position = controller.textPosition(at: local) else { return NSNotFound }
        return input.offset(of: position) ?? NSNotFound
    }

    private func plainText(_ value: Any) -> String? {
        if let value = value as? NSAttributedString { return value.string }
        return value as? String
    }
}
#endif
