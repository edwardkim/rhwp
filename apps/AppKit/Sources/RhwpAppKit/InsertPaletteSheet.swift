#if canImport(AppKit)
import AppKit

@MainActor
extension ViewerWindow {
    @objc func insertDocumentSymbol(_ sender: Any?) { showInsertPalette(.symbols) }
    @objc func insertDocumentEquation(_ sender: Any?) { showInsertPalette(.equations) }

    private func showInsertPalette(_ kind: InsertPaletteKind) {
        guard window.attachedSheet == nil, settleComposition(), let document, let selection = editor?.selection else { return }
        do {
            if kind == .equations {
                guard selection.anchor == selection.focus && selection.focus.cellPath.isEmpty else { return }
                _ = try owner.performAndWait { try $0.requireCapability("insertEquation") }
            }
            let sheet = try InsertPaletteSheet(kind: kind, palette: InsertPalette.shared.get())
            sheet.present(on: window) { [weak self] value in
                guard let self, let current = self.document, current.matchesEditingContext(document),
                      self.editor?.selection == selection else { return }
                self.performEdit { try $0.insertPaletteValue(value, kind: kind, at: document) }
            }
        } catch { showEditorError(error) }
    }
}

@MainActor
final class InsertPaletteSheet: NSObject, NSTableViewDataSource, NSTableViewDelegate, NSSearchFieldDelegate, NSTextViewDelegate {
    private let kind: InsertPaletteKind
    private let palette: InsertPalette
    private var selectionChanged: (() -> Void)?
    private var confirmSymbol: (() -> Void)?
    private let filter = NSSearchField()
    private let group = NSPopUpButton()
    private let table = NSTableView()
    let script = NSTextView()
    private let useTemplate = NSButton()
    private let empty = NSTextField(labelWithString: "검색 결과가 없습니다.")
    private var entries: [InsertPalette.Entry] = []

    init(kind: InsertPaletteKind, palette: InsertPalette) {
        self.kind = kind
        self.palette = palette
        super.init()
    }

    func present(on window: NSWindow, completion: @escaping (String) -> Void) {
        let alert = NSAlert()
        alert.messageText = kind == .equations ? "수식 삽입" : "문자표"
        let insert = alert.addButton(withTitle: "삽입")
        alert.addButton(withTitle: "취소")
        selectionChanged = { [weak self, weak insert] in insert?.isEnabled = self?.insertion != nil }
        confirmSymbol = { [weak insert] in insert?.performClick(nil) }
        alert.accessoryView = controls()
        alert.window.initialFirstResponder = kind == .equations ? script : filter
        alert.beginSheetModal(for: window) { [self] response in
            guard response == .alertFirstButtonReturn, let value = insertion else { return }
            completion(value)
        }
    }

    func controls(initialScript: String = "", editable: Bool = true) -> NSView {
        let equations = kind == .equations
        group.addItems(withTitles: palette.groups(kind))
        group.setAccessibilityLabel("분류")
        group.target = self
        group.action = #selector(groupChanged)
        filter.placeholderString = equations ? "이름, 명령 또는 U+ 코드" : "문자 또는 U+ 코드"
        filter.setAccessibilityLabel(filter.placeholderString)
        filter.delegate = self
        let search = NSStackView(views: [group, filter])
        search.orientation = .horizontal
        filter.setContentHuggingPriority(.defaultLow, for: .horizontal)

        for (id, title, width) in [("label", equations ? "서식" : "문자", 155), ("detail", equations ? "명령" : "유니코드", 245)] {
            let column = NSTableColumn(identifier: NSUserInterfaceItemIdentifier(id))
            column.title = title
            column.width = CGFloat(width)
            table.addTableColumn(column)
        }
        table.usesAlternatingRowBackgroundColors = true
        table.allowsMultipleSelection = false
        table.dataSource = self
        table.delegate = self
        table.setAccessibilityLabel(equations ? "수식 서식" : "문자 검색 결과")
        table.target = self
        table.doubleAction = #selector(activateRow)
        let results = NSScrollView()
        results.hasVerticalScroller = true
        results.borderType = .bezelBorder
        results.documentView = table
        results.heightAnchor.constraint(equalToConstant: 166).isActive = true

        let stack = NSStackView(views: editable ? [search, results, empty] : [])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 6
        if editable {
            for view in [search, results] { view.widthAnchor.constraint(equalTo: stack.widthAnchor).isActive = true }
        }
        if equations {
            useTemplate.title = "스크립트에 서식 넣기"
            useTemplate.bezelStyle = .rounded
            useTemplate.target = self
            useTemplate.action = #selector(activateRow)
            if editable { stack.addArrangedSubview(useTemplate) }
            stack.addArrangedSubview(NSTextField(labelWithString: "수식 스크립트"))
            let editor = NSScrollView()
            editor.borderType = .bezelBorder
            editor.hasVerticalScroller = true
            script.string = initialScript
            script.setSelectedRange(NSRange(location: initialScript.utf16.count, length: 0))
            script.isEditable = editable
            script.isRichText = false
            script.allowsUndo = true
            script.isAutomaticSpellingCorrectionEnabled = false
            script.isContinuousSpellCheckingEnabled = false
            script.isAutomaticQuoteSubstitutionEnabled = false
            script.isAutomaticDashSubstitutionEnabled = false
            script.isAutomaticTextReplacementEnabled = false
            script.delegate = self
            script.setAccessibilityLabel("수식 스크립트")
            script.isVerticallyResizable = true
            script.autoresizingMask = [.width]
            script.textContainer?.widthTracksTextView = true
            editor.documentView = script
            stack.addArrangedSubview(editor)
            editor.widthAnchor.constraint(equalTo: stack.widthAnchor).isActive = true
            editor.heightAnchor.constraint(equalToConstant: 68).isActive = true
        }
        stack.widthAnchor.constraint(equalToConstant: 440).isActive = true
        updateResults()
        stack.frame.size = stack.fittingSize
        return stack
    }

    private var selected: InsertPalette.Entry? {
        entries.indices.contains(table.selectedRow) ? entries[table.selectedRow] : nil
    }

    private var insertion: String? {
        guard kind == .equations else { return selected?.value }
        let value = script.string.trimmingCharacters(in: .whitespacesAndNewlines)
        return value.isEmpty ? nil : value
    }

    @objc private func groupChanged() {
        filter.stringValue = ""
        updateResults()
    }

    func controlTextDidChange(_ obj: Notification) { updateResults() }
    func textDidChange(_ notification: Notification) { updateButtons() }
    func tableViewSelectionDidChange(_ notification: Notification) { updateButtons() }

    private func updateResults() {
        entries = palette.entries(kind, group: group.indexOfSelectedItem, query: filter.stringValue)
        table.reloadData()
        if !entries.isEmpty { table.selectRowIndexes(IndexSet(integer: 0), byExtendingSelection: false) }
        empty.isHidden = !entries.isEmpty
        updateButtons()
    }

    private func updateButtons() {
        useTemplate.isEnabled = selected != nil
        selectionChanged?()
    }

    @objc private func activateRow() {
        guard let selected else { return }
        if kind == .equations {
            let range = script.selectedRange()
            script.insertText(selected.value, replacementRange: range)
            let cursor = range.location + InsertPalette.templateCursor(in: selected.value)
            script.setSelectedRange(NSRange(location: cursor, length: 0))
            script.window?.makeFirstResponder(script)
            updateButtons()
        } else { confirmSymbol?() }
    }

    func numberOfRows(in tableView: NSTableView) -> Int { entries.count }

    func tableView(_ tableView: NSTableView, objectValueFor tableColumn: NSTableColumn?, row: Int) -> Any? {
        guard entries.indices.contains(row) else { return nil }
        let entry = entries[row]
        return tableColumn?.identifier.rawValue == "detail" ? entry.detail : entry.label
    }
}
#endif
