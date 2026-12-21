#if canImport(AppKit)
import AppKit
import UniformTypeIdentifiers

final class ViewerWindow: NSObject, NSApplicationDelegate, NSWindowDelegate, NSMenuDelegate, NSMenuItemValidation {
    let owner = ViewerThread()
    let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 950, height: 760),
                                  styleMask: [.titled, .closable, .miniaturizable, .resizable],
                                  backing: .buffered, defer: false)
    private let recentMenu = NSMenu(title: "최근 문서")
    private let metalRenderer = DocumentMetalRenderer()
    private let scroll = NSScrollView()
    private let pageView = PageView()
    private let pageLabel = NSTextField(labelWithString: "문서를 열어 주세요.")
    private let zoomLabel = NSTextField(labelWithString: "100%")
    private var controls: NSStackView!
    private var scrollBelowControls: NSLayoutConstraint!
    private var scrollAtTop: NSLayoutConstraint!
    private lazy var revealTools = NSButton(title: "도구 막대 표시", target: self, action: #selector(showTools(_:)))
    private var toolbar = ScrollToolbar()
    private var lastScrollY: CGFloat = 0
    private var zoomWork: DispatchWorkItem?
    private var previousButton: NSButton!
    private var nextButton: NSButton!
    private var zoomOutButton: NSButton!
    private var zoomInButton: NSButton!

    private(set) var document: ViewerDocument?
    private(set) var page: ViewerPage?
    private(set) var editor: ViewerEditorState?
    var cellFormattingPreview: ViewerCellBlock? {
        didSet { pageView.redrawOverlay() }
    }
    var visiblePageIndex: Int? { page?.index }
    private let pagePadding: CGFloat = 20
    private var zoom = 1.0
    private var pendingURL: URL?
    private var launched = false
    private var busy = false
    private var terminating = false
    private var rendering = false
    private var neighboringPages = [Int: ViewerPage]()
    private var pageStrip: DocumentPageStrip?
    private var adjustingPageStrip = false
    private var loadingNeighbors = false
    private var unavailableNeighbors = Set<Int>()
    private var closingWindow = false
    private var accessibilityPage: AccessibilityPageID?
    private var accessibilityRequested: AccessibilityPageID?
    private var accessibilityPending = false
    private var accessibilityTimer: DispatchWorkItem?
    private var recoveryLease: RecoveryLease?
    private var recoveryTimer: DispatchWorkItem?
    private let preferences = ReaderPreferences()
    private lazy var settingsWindow = ReaderSettingsWindow(preferences: preferences) { [weak self] in
        self?.scheduleRecovery()
    }

    private var checkpointedRevision: UInt64?
    private var recoveredName: String?

    func applicationDidFinishLaunching(_ notification: Notification) {
        preferences.applyAppearance()
        buildWindow()
        buildMenu()
        window.center()
        window.makeKeyAndOrderFront(nil)
        launched = true
        NSApp.activate(ignoringOtherApps: true)
        offerRecoveryAtLaunch()
    }

    func application(_ application: NSApplication, open urls: [URL]) {
        guard let url = urls.first, url.isFileURL, !terminating else { return }
        if !launched || busy || window.attachedSheet != nil {
            pendingURL = url
            return
        }
        open(url)
    }

    func application(_ sender: NSApplication, openFile filename: String) -> Bool {
        guard !filename.isEmpty, !terminating else { return false }
        application(sender, open: [URL(fileURLWithPath: filename)])
        return true
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        guard closingWindow || (!busy && window.attachedSheet == nil && confirmClosingDocument()) else {
            return .terminateCancel
        }
        clearRecovery()
        terminating = true
        let renderer = metalRenderer
        owner.perform({ _ in renderer.close() }) { [self] _ in
            owner.stop { sender.reply(toApplicationShouldTerminate: true) }
        }
        return .terminateLater
    }

    func windowShouldClose(_ sender: NSWindow) -> Bool {
        guard !busy, window.attachedSheet == nil, confirmClosingDocument() else { return false }
        closingWindow = true
        return true
    }

    func windowDidEndSheet(_ notification: Notification) {
        DispatchQueue.main.async { [weak self] in _ = self?.openPendingDocument() }
    }

    func windowDidBecomeKey(_ notification: Notification) { pageView.redraw() }

    func windowDidResignKey(_ notification: Notification) {
        settleComposition()
        pageView.redraw()
    }

    func windowDidResize(_ notification: Notification) {
        arrangePage(retainingPositionOn: visiblePageIndex)
        requestRaster()
        fillPageNeighbors()
    }

    func windowDidMove(_ notification: Notification) {
        pageView.updateAccessibilityFrames()
    }

    func windowDidChangeBackingProperties(_ notification: Notification) {
        pageView.updateAccessibilityFrames()
        requestRaster()
    }

    private func buildWindow() {
        window.title = "RHWP"
        window.minSize = NSSize(width: 560, height: 380)
        window.isReleasedWhenClosed = false
        window.delegate = self

        scroll.hasVerticalScroller = true
        scroll.hasHorizontalScroller = true
        scroll.autohidesScrollers = true
        scroll.drawsBackground = false
        scroll.documentView = pageView
        pageView.controller = self
        pageView.setAccessibilityElement(false)
        scroll.contentView.postsBoundsChangedNotifications = true
        NotificationCenter.default.addObserver(self, selector: #selector(scrollChanged(_:)),
                                               name: NSView.boundsDidChangeNotification, object: scroll.contentView)

        NotificationCenter.default.addObserver(self, selector: #selector(userDidScroll(_:)),
                                               name: NSScrollView.didLiveScrollNotification, object: scroll)
        NSWorkspace.shared.notificationCenter.addObserver(
            self, selector: #selector(accessibilityOptionsChanged(_:)),
            name: NSWorkspace.accessibilityDisplayOptionsDidChangeNotification, object: nil)
        let openButton = NSButton(title: "열기…", target: self, action: #selector(openDocument(_:)))
        previousButton = NSButton(title: "이전 쪽", target: self, action: #selector(previousPage(_:)))
        nextButton = NSButton(title: "다음 쪽", target: self, action: #selector(nextPage(_:)))
        zoomOutButton = NSButton(title: "축소", target: self, action: #selector(zoomOut(_:)))
        zoomInButton = NSButton(title: "확대", target: self, action: #selector(zoomIn(_:)))
        pageLabel.lineBreakMode = .byTruncatingTail
        pageLabel.setContentHuggingPriority(.fittingSizeCompression, for: .horizontal)
        pageLabel.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        controls = NSStackView(views: [openButton, previousButton, nextButton, pageLabel,
                                          zoomOutButton, zoomLabel, zoomInButton])
        controls.orientation = .horizontal
        controls.alignment = .centerY
        controls.spacing = 8
        controls.edgeInsets = NSEdgeInsets(top: 7, left: 12, bottom: 7, right: 12)
        controls.translatesAutoresizingMaskIntoConstraints = false
        scroll.translatesAutoresizingMaskIntoConstraints = false
        let content = NSView()
        content.addSubview(controls)
        content.addSubview(scroll)
        revealTools.translatesAutoresizingMaskIntoConstraints = false
        revealTools.isHidden = true
        revealTools.toolTip = "문서 도구 막대를 다시 표시합니다."
        content.addSubview(revealTools)
        scrollBelowControls = scroll.topAnchor.constraint(equalTo: controls.bottomAnchor)
        scrollAtTop = scroll.topAnchor.constraint(equalTo: content.topAnchor)
        NSLayoutConstraint.activate([
            controls.leadingAnchor.constraint(equalTo: content.leadingAnchor),
            controls.trailingAnchor.constraint(equalTo: content.trailingAnchor),
            controls.topAnchor.constraint(equalTo: content.topAnchor),
            scrollBelowControls,
            revealTools.topAnchor.constraint(equalTo: content.topAnchor, constant: 4),
            revealTools.trailingAnchor.constraint(equalTo: content.trailingAnchor, constant: -16),
            scroll.bottomAnchor.constraint(equalTo: content.bottomAnchor),
            scroll.leadingAnchor.constraint(equalTo: content.leadingAnchor),
            scroll.trailingAnchor.constraint(equalTo: content.trailingAnchor),
        ])
        window.contentView = content
        updateControls()
    }

    private func buildMenu() {
        let menu = NSMenu()
        func addMenu(_ title: String) -> NSMenu {
            let item = NSMenuItem()
            let submenu = NSMenu(title: title)
            item.submenu = submenu
            menu.addItem(item)
            return submenu
        }
        func addItem(_ title: String, _ action: Selector, _ key: String, to submenu: NSMenu) {
            let item = NSMenuItem(title: title, action: action, keyEquivalent: key)
            item.target = self
            submenu.addItem(item)
        }
        let application = addMenu("RHWP")
        let about = NSMenuItem(title: "RHWP 정보",
                               action: #selector(NSApplication.orderFrontStandardAboutPanel(_:)),
                               keyEquivalent: "")
        about.target = NSApp
        application.addItem(about)
        application.addItem(.separator())
        addItem("설정…", #selector(showSettings(_:)), ",", to: application)
        application.addItem(.separator())
        application.addItem(withTitle: "RHWP 종료", action: #selector(NSApplication.terminate(_:)),
                            keyEquivalent: "q")
        let file = addMenu("파일")
        addItem("새 문서", #selector(newDocument(_:)), "n", to: file)
        addItem("열기…", #selector(openDocument(_:)), "o", to: file)
        recentMenu.delegate = self
        menuNeedsUpdate(recentMenu)
        let recent = NSMenuItem(title: recentMenu.title, action: nil, keyEquivalent: "")
        recent.submenu = recentMenu
        file.addItem(recent)
        addItem("저장", #selector(saveDocument(_:)), "s", to: file)
        addItem("다른 이름으로 저장…", #selector(saveDocumentAs(_:)), "S", to: file)
        addItem("문서 닫기", #selector(closeDocument(_:)), "w", to: file)
        let edit = addMenu("편집")
        addItem("실행 취소", #selector(undoEdit(_:)), "z", to: edit)
        addItem("다시 실행", #selector(redoEdit(_:)), "Z", to: edit)
        edit.addItem(.separator())
        addItem("잘라내기", #selector(cutText(_:)), "x", to: edit)
        addItem("복사", #selector(copyText(_:)), "c", to: edit)
        addItem("붙여넣기", #selector(pasteText(_:)), "v", to: edit)
        addItem("모두 선택", #selector(selectAllText(_:)), "a", to: edit)
        installEditingTools(in: edit, fileMenu: file)
        let insert = addMenu("삽입")
        addItem("문자표…", #selector(insertDocumentSymbol(_:)), "", to: insert)
        addItem("수식 삽입…", #selector(insertDocumentEquation(_:)), "", to: insert)
        let view = addMenu("보기")
        addItem("이전 쪽", #selector(previousPage(_:)), "[", to: view)
        addItem("다음 쪽", #selector(nextPage(_:)), "]", to: view)
        view.addItem(.separator())
        addItem("확대", #selector(zoomIn(_:)), "=", to: view)
        addItem("축소", #selector(zoomOut(_:)), "-", to: view)
        addItem("실제 크기", #selector(resetZoom(_:)), "0", to: view)
        view.addItem(.separator())
        let show = NSMenuItem(title: "문서 도구 막대 표시", action: #selector(showTools(_:)), keyEquivalent: "t")
        show.target = self
        show.keyEquivalentModifierMask = [.option, .command]
        view.addItem(show)
        NSApp.mainMenu = menu
    }

    func menuNeedsUpdate(_ menu: NSMenu) {
        guard menu === recentMenu else { return }
        menu.removeAllItems()
        let documents = RecentDocument.menuItems(for: NSDocumentController.shared.recentDocumentURLs)
        guard !documents.isEmpty else {
            let empty = menu.addItem(withTitle: "최근 문서 없음", action: nil, keyEquivalent: "")
            empty.isEnabled = false
            return
        }
        let remove = NSMenu(title: "목록에서 제거")
        for document in documents {
            for (submenu, action) in [(menu, #selector(openRecentDocument(_:))),
                                      (remove, #selector(removeRecentDocument(_:)))] {
                let item = submenu.addItem(withTitle: document.title, action: action, keyEquivalent: "")
                item.representedObject = document.url
                item.toolTip = document.url.path
                item.target = self
            }
        }
        menu.addItem(.separator())
        let removeItem = menu.addItem(withTitle: remove.title, action: nil, keyEquivalent: "")
        removeItem.submenu = remove
        let clear = menu.addItem(withTitle: "목록 비우기", action: #selector(clearRecentDocuments(_:)), keyEquivalent: "")
        clear.target = self
    }

    @objc private func openRecentDocument(_ item: NSMenuItem) {
        if let url = item.representedObject as? URL { open(url) }
    }

    @objc private func removeRecentDocument(_ item: NSMenuItem) {
        guard let url = item.representedObject as? URL else { return }
        let controller = NSDocumentController.shared
        RecentDocument.remove(url, from: controller.recentDocumentURLs,
                              clear: { controller.clearRecentDocuments(nil) }, note: controller.noteNewRecentDocumentURL)
    }

    @objc private func clearRecentDocuments(_ sender: Any?) {
        NSDocumentController.shared.clearRecentDocuments(sender)
    }

    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        switch item.action {
        case #selector(newDocument(_:)), #selector(openDocument(_:)), #selector(openRecentDocument(_:)):
            return !busy && window.attachedSheet == nil && !terminating
        case #selector(showTools(_:)): return toolbar.hidden
        case #selector(previousPage(_:)): return previousButton.isEnabled
        case #selector(nextPage(_:)): return nextButton.isEnabled
        case #selector(zoomIn(_:)): return zoomInButton.isEnabled
        case #selector(zoomOut(_:)): return zoomOutButton.isEnabled
        case #selector(resetZoom(_:)): return page != nil && !busy && zoom != 1
        case #selector(closeDocument(_:)), #selector(saveDocument(_:)), #selector(saveDocumentAs(_:)):
            return document != nil && !busy
        case #selector(showTableProperties(_:)), #selector(deleteSelectedTable(_:)):
            return !busy && window.attachedSheet == nil && editor?.selection?.focus.cellPath.count == 1
        case #selector(insertDocumentEquation(_:)):
            guard let selection = editor?.selection else { return false }
            return !terminating && !busy && window.attachedSheet == nil &&
                selection.anchor == selection.focus && selection.focus.cellPath.isEmpty
        case #selector(insertDocumentSymbol(_:)):
            return !terminating && !busy && window.attachedSheet == nil && editor?.selection != nil
        case #selector(undoEdit(_:)): return !busy && editor?.canUndo == true
        case #selector(redoEdit(_:)): return !busy && editor?.canRedo == true
        case #selector(cutText(_:)), #selector(copyText(_:)):
            guard let range = editor?.selection else { return false }
            return !busy && range.anchor != range.focus
        case #selector(pasteText(_:)), #selector(selectAllText(_:)):
            return !busy && editor?.selection != nil
        default: return !terminating
        }
    }

    @objc private func openDocument(_ sender: Any?) {
        guard window.attachedSheet == nil, !busy else { return }
        let panel = NSOpenPanel()
        panel.allowedContentTypes = ["hwp", "hwpx"].compactMap { UTType(filenameExtension: $0) }
        window.makeKeyAndOrderFront(nil)
        panel.beginSheetModal(for: window) { [weak self] response in
            if response == .OK, let url = panel.url { self?.open(url) }
        }
    }

    @objc private func newDocument(_ sender: Any?) {
        guard !busy, !terminating, window.attachedSheet == nil, confirmClosingDocument() else { return }
        busy = true
        updateControls()
        owner.perform({ viewer in
            let created = try viewer.newDocument()
            let point = TextPosition(section: 0, paragraph: 0, scalarOffset: 0, cellPath: [])
            return (created, try? viewer.select(TextSelection(anchor: point, focus: point)))
        }) { [weak self] result in
            guard let self, !self.terminating else { return }
            switch result {
            case .success(let (created, editor)):
                self.clearRecovery()
                self.document = editor?.document ?? created
                self.editor = editor
                self.clearPage()
                self.zoom = 1
                self.window.representedURL = nil
                self.window.title = "제목 없음"
                self.window.isDocumentEdited = true
                self.window.makeFirstResponder(self.pageView)
                self.readPage(0, in: created)
            case .failure(let error): self.finishOperation(error)
            }
        }
    }

    private func open(_ url: URL) {
        guard !terminating else { return }
        guard !busy, window.attachedSheet == nil else {
            pendingURL = url
            return
        }
        guard confirmClosingDocument() else { return }
        busy = true
        updateControls()
        owner.perform({ try $0.open(url) }) { [weak self] result in
            guard let self, !self.terminating else { return }
            switch result {
            case .success(let document):
                self.clearRecovery()
                self.document = document
                self.editor = nil
                self.window.isDocumentEdited = false
                self.clearPage()
                NSDocumentController.shared.noteNewRecentDocumentURL(url)
                self.window.representedURL = url
                self.window.title = url.lastPathComponent
                self.zoom = 1
                self.readPage(0, in: document)
            case .failure(let error):
                self.finishOperation(error)
            }
        }
    }

    @objc private func closeDocument(_ sender: Any?) {
        guard !busy, window.attachedSheet == nil, document != nil, !terminating,
              confirmClosingDocument() else { return }
        busy = true
        updateControls()
        owner.perform({ try $0.closeDocument() }) { [weak self] result in
            guard let self, !self.terminating else { return }
            switch result {
            case .success:
                self.clearRecovery()
                self.document = nil
                self.editor = nil
                self.window.isDocumentEdited = false
                self.clearPage()
                self.window.representedURL = nil
                self.window.title = "RHWP"
                self.zoom = 1
                self.finishOperation()
            case .failure(let error):
                self.finishOperation(error)
            }
        }
    }

    @objc private func previousPage(_ sender: Any?) {
        guard !busy, settleComposition(), let page, page.index > 0 else { return }
        readPage(page.index - 1, in: page.document)
    }

    @objc private func nextPage(_ sender: Any?) {
        if !busy, settleComposition(), let page, page.index + 1 < page.document.pageCount {
            readPage(page.index + 1, in: page.document)
        }
    }

    private func readPage(_ index: Int, in document: ViewerDocument) {
        busy = true
        updateControls()
        owner.perform({ try $0.page(index, document: document) }) { [weak self] result in
            guard let self, !self.terminating else { return }
            switch result {
            case .success(let page):
                self.updatePageNeighbors(around: page)
                self.page = page
                self.arrangePage()
                self.scrollToPageStart()
                self.finishOperation()
                self.refreshAccessibility()
            case .failure(let error):
                self.finishOperation(error)
            }
        }
    }

    private func clearPage() {
        let renderer = metalRenderer
        owner.perform({ _ in renderer.resetDocument() }) { _ in }
        pageLabel.toolTip = nil
        page = nil
        zoomWork?.cancel()
        zoomWork = nil
        showTools(nil)
        neighboringPages.removeAll()
        unavailableNeighbors.removeAll()
        clearRaster()
        refreshAccessibility()
        arrangePage()
    }

    func viewRect(_ rect: CGRect, on index: Int? = nil) -> NSRect {
        let sheet = index.flatMap { pageView.pageFrames[$0] } ?? pageView.pageRect
        return NSRect(x: sheet.minX + rect.minX * zoom, y: sheet.minY + rect.minY * zoom,
                      width: rect.width * zoom, height: rect.height * zoom)
    }

    func documentHit(at point: CGPoint, settlingComposition: Bool = false) -> DocumentSheetHit? {
        guard !busy, let hit = pageStrip?.hit(at: point, pages: stackPages),
              document?.matchesEditingContext(hit.page.document) == true else { return nil }
        guard settlingComposition else { return hit }
        // Committing marked text can reflow the document and rebalance the page strip.
        guard settleComposition(), let document, hit.canResolve(in: document) else { return nil }
        if document.matchesEditingContext(hit.page.document) { return hit }
        guard let current = try? owner.performAndWait({ try $0.page(hit.page.index, document: document) }) else {
            return nil
        }
        return DocumentSheetHit(page: current, location: hit.location)
    }

    func textPosition(at point: CGPoint, settlingComposition: Bool = false) -> TextPosition? {
        guard let hit = documentHit(at: point, settlingComposition: settlingComposition) else { return nil }
        return try? owner.performAndWait { try $0.hitPosition(page: hit.page.index, point: hit.location) }
    }

    func selectText(at point: CGPoint, extending: Bool, unit: TextSelection? = nil) {
        guard let focus = textPosition(at: point, settlingComposition: true) else { return }
        let anchor = extending ? editor?.selection?.anchor ?? focus : focus
        let selection = unit?.extendingUnit(to: focus) ?? TextSelection(anchor: anchor, focus: focus)
        guard editor?.selection != selection else { return }
        performEdit { try $0.select(selection) }
    }

    func selectTextUnit(_ unit: TextSelectionUnit, at point: CGPoint) -> TextSelection? {
        guard let focus = textPosition(at: point, settlingComposition: true),
              performEdit({ try $0.selectTextUnit(unit, at: focus) }) else { return nil }
        return editor?.selection
    }

    func textMenu(at point: CGPoint) -> NSMenu? {
        guard let hit = documentHit(at: point, settlingComposition: true) else { return nil }
        let editing = editor?.selection != nil
        if let object = try? owner.performAndWait({ try $0.contextObject(at: hit.location, on: hit.page, editing: editing) }) {
            let menu = NSMenu()
            let item: NSMenuItem
            switch object {
            case .editable(let editable):
                item = menu.addItem(withTitle: editable.title + "…", action: #selector(showEditableObjectProperties(_:)), keyEquivalent: "")
                item.representedObject = editable
            case .picture(let picture):
                item = menu.addItem(withTitle: "그림 속성…", action: #selector(showPictureProperties(_:)), keyEquivalent: "")
                item.representedObject = picture
                for (title, action, available) in [
                    ("그림 원본 저장…", #selector(savePictureOriginal(_:)), picture.canExportOriginal),
                    ("그림 삭제", #selector(deletePictureObject(_:)), picture.supportsDeletion && picture.picture.canDelete == true),
                ] where available {
                    let command = menu.addItem(withTitle: title, action: action, keyEquivalent: "")
                    command.target = self
                    command.representedObject = picture
                }
            }
            item.target = self
            return menu
        }
        let inSelection = editor?.selectionAreas.contains { area in
            pageView.pageFrames[area.page] != nil && viewRect(area.bounds.rect, on: area.page).contains(point)
        } == true
        if !inSelection { _ = selectTextUnit(.word, at: point) }
        let menu = NSMenu()
        for (title, action) in [("잘라내기", #selector(cutText(_:))), ("복사", #selector(copyText(_:))),
                                ("붙여넣기", #selector(pasteText(_:))), ("모두 선택", #selector(selectAllText(_:)))] {
            menu.addItem(withTitle: title, action: action, keyEquivalent: "").target = self
        }
        return menu
    }

    func editorCaret(at position: TextPosition?) -> EditorCaret? {
        guard let position, let focus = editor?.selection?.focus, position != focus, !busy else {
            return editor?.caret
        }
        return (try? owner.performAndWait { try $0.caret(at: position) }) ?? editor?.caret
    }

    @discardableResult
    func performEdit(followCaret: Bool = true, _ operation: @escaping (NativeViewer) throws -> ViewerEditorState) -> Bool {
        guard document != nil, !busy, !terminating else { return false }
        do {
            let state = try owner.performAndWait(operation)
            adoptEditor(state, followCaret: followCaret)
            return true
        } catch {
            showEditorError(error)
            return false
        }
    }

    func adoptEditor(_ state: ViewerEditorState, followCaret: Bool = true) {
        let old = document
        let previousSelection = editor?.selection
        document = state.document
        editor = state
        window.isDocumentEdited = state.document.isDirty
        let index = followCaret ? state.caret?.page ?? visiblePageIndex ?? 0 : visiblePageIndex ?? 0
        let boundedPage = min(index, state.document.pageCount - 1)
        if old?.matchesEditingContext(state.document) != true || visiblePageIndex != boundedPage {
            if let newPage = try? owner.performAndWait({ try $0.page(boundedPage, document: state.document) }) {
                if page?.document.id != newPage.document.id { clearRaster() }
                updatePageNeighbors(around: newPage)
                page = newPage
                arrangePage(retainingPositionOn: boundedPage)
            }
        }
        if followCaret, let caret = state.caret, caret.page == visiblePageIndex {
            var line = viewRect(caret.rect)
            line.size.width = max(1, line.width)
            if !pageView.visibleRect.contains(line) {
                adjustingPageStrip = true
                pageView.scrollToVisible(line.insetBy(dx: -12, dy: -12))
                adjustingPageStrip = false
                lastScrollY = clampedScrollY
            }
        }
        if old?.revision != state.document.revision {
            editedLine = nil
            if old?.id == state.document.id, old?.fontGeneration == state.document.fontGeneration,
               !rasters.isEmpty, let page, page.document.matchesEditingContext(state.document),
               let caret = state.caret, let frame = pageView.pageFrames[caret.page] {
                editedLine = PageTileRequest.editedLine(on: page, caret: caret, in: visiblePageRect(frame),
                                                        zoom: zoom, backingScale: window.backingScaleFactor)
            }
        }
        pageView.redraw()
        pageView.inputContext?.invalidateCharacterCoordinates()
        updateControls()
        requestRaster()
        fillPageNeighbors()
        refreshAccessibility()
        pageView.selectionChanged(from: previousSelection, to: state.selection)
        if state.document.isDirty, !state.composing,
           state.committedEdit ?? (old?.revision != state.document.revision) {
            scheduleRecovery()
        }
    }

    func showEditorError(_ error: Error) {
        pageLabel.stringValue = error.localizedDescription
        NSSound.beep()
    }

    @discardableResult
    func settleComposition(cancel: Bool = false, clearInputContext: Bool = true) -> Bool {
        guard pageView.hasMarkedText() else { return true }
        let settled = performEdit { try $0.endComposition(cancel: cancel) }
        if settled, clearInputContext { pageView.inputContext?.discardMarkedText() }
        return settled
    }

    func executeEdit(_ command: String, fields: [String: Any] = [:]) {
        guard settleComposition() else { return }
        performEdit { try $0.execute(command, fields: fields) }
    }

    @objc private func undoEdit(_ sender: Any?) {
        if pageView.hasMarkedText() {
            settleComposition(cancel: true)
        } else {
            performEdit { try $0.history(false) }
        }
    }

    @objc private func redoEdit(_ sender: Any?) {
        guard settleComposition() else { return }
        performEdit { try $0.history(true) }
    }

    @objc private func selectAllText(_ sender: Any?) { executeEdit("selectAll") }

    @objc private func copyText(_ sender: Any?) { copySelectedText(cut: false) }

    @objc private func cutText(_ sender: Any?) { copySelectedText(cut: true) }

    private func copySelectedText(cut: Bool) {
        guard !busy, settleComposition(), let selection = editor?.selection,
              selection.anchor != selection.focus else { return }
        do {
            let reply = try owner.performAndWait { try $0.editorRequest("copySelection") }
            guard let payload = reply["payload"] as? [String: Any],
                  let text = payload["plainText"] as? String else { throw ViewerError.invalidReply }
            NSPasteboard.general.clearContents()
            guard NSPasteboard.general.setString(text, forType: .string) else {
                throw ViewerError.native("클립보드에 복사하지 못했습니다.")
            }
            if let html = payload["html"] as? String { NSPasteboard.general.setString(html, forType: .html) }
            if cut {
                performEdit { viewer in
                    _ = try viewer.editorRequest("replaceRange", ["selection": encodeRequest(selection), "text": ""])
                    return try viewer.editorState()
                }
            }
        } catch {
            showEditorError(error)
        }
    }

    @objc private func pasteText(_ sender: Any?) {
        guard settleComposition(), let text = NSPasteboard.general.string(forType: .string) else { return }
        guard text.utf8.count <= 1024 * 1024 else {
            showEditorError(ViewerError.native("클립보드 내용은 1 MiB까지 붙여넣을 수 있습니다."))
            return
        }
        performEdit { viewer in
            _ = try viewer.editorRequest("pasteText", ["text": text])
            return try viewer.editorState()
        }
    }

    private func confirmClosingDocument() -> Bool {
        guard settleComposition() else { return false }
        guard document?.isDirty == true else { return true }
        let alert = NSAlert()
        alert.messageText = "저장하지 않은 변경 사항이 있습니다."
        alert.informativeText = "계속 편집하거나 변경 사항을 버리고 문서를 닫을 수 있습니다."
        alert.addButton(withTitle: "계속 편집")
        alert.addButton(withTitle: "변경 사항 버리기")
        return alert.runModal() == .alertSecondButtonReturn
    }

    @objc private func saveDocument(_ sender: Any?) {
        guard document != nil else { return }
        guard let url = window.representedURL else {
            saveDocumentAs(sender)
            return
        }
        save(to: url)
    }

    @objc private func saveDocumentAs(_ sender: Any?) {
        guard document != nil, !busy, window.attachedSheet == nil,
              settleComposition() else { return }
        let panel = NSSavePanel()
        panel.allowedContentTypes = ["hwpx", "hwp"].compactMap { UTType(filenameExtension: $0) }
        if let source = window.representedURL {
            panel.nameFieldStringValue = source.deletingPathExtension().lastPathComponent + " 복사본." + source.pathExtension
            panel.directoryURL = source.deletingLastPathComponent()
        } else if let recoveredName {
            let original = URL(fileURLWithPath: recoveredName)
            panel.nameFieldStringValue = original.deletingPathExtension().lastPathComponent + " 복구본." + original.pathExtension
        } else {
            panel.nameFieldStringValue = "제목 없음.hwpx"
        }
        panel.beginSheetModal(for: window) { [weak self] response in
            if response == .OK, let url = panel.url { self?.save(to: url) }
        }
    }

    private func save(to url: URL, allowingLoss: Bool = false) {
        guard document != nil, !busy, settleComposition() else { return }
        busy = true
        pageLabel.stringValue = "저장 중…"
        owner.perform({ try $0.save(to: url, allowingLoss: allowingLoss) }) { [weak self] result in
            guard let self, !self.terminating else { return }
            switch result {
            case .success(let state):
                self.clearRecovery()
                NSDocumentController.shared.noteNewRecentDocumentURL(url)
                self.window.representedURL = url
                self.window.title = url.lastPathComponent
                self.adoptEditor(state, followCaret: false)
                self.finishOperation()
            case .failure(ViewerError.contentLoss(let count)):
                // Loss acceptance is tied to this blocked editor revision.
                let confirmation = NSAlert()
                confirmation.messageText = ViewerError.contentLoss(count).localizedDescription
                confirmation.addButton(withTitle: "취소")
                confirmation.addButton(withTitle: "그래도 저장")
                confirmation.beginSheetModal(for: self.window) { response in
                    self.busy = false
                    if response == .alertSecondButtonReturn {
                        self.save(to: url, allowingLoss: true)
                    } else {
                        self.finishOperation()
                    }
                }
            case .failure(let error):
                self.finishOperation(error)
            }
        }
    }

    @objc private func showSettings(_ sender: Any?) { settingsWindow.show() }

    private func scheduleRecovery() {
        recoveryTimer?.cancel()
        recoveryTimer = nil
        guard preferences.savesRecovery, document?.isDirty == true else { return }
        let task = DispatchWorkItem { [weak self] in self?.checkpointRecovery() }
        recoveryTimer = task
        DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(preferences.recoveryDelay), execute: task)
    }

    private func checkpointRecovery() {
        recoveryTimer = nil
        guard preferences.savesRecovery, !terminating, let expected = document, expected.isDirty,
              checkpointedRevision != expected.revision else { return }
        if busy || editor?.composing == true || window.attachedSheet != nil {
            scheduleRecovery()
            return
        }
        do {
            if recoveryLease == nil { recoveryLease = try RecoveryStore.applicationStore().newLease() }
        } catch {
            pageLabel.stringValue = "복구 사본을 준비할 수 없습니다. \(error.localizedDescription)"
            return
        }
        guard let lease = recoveryLease else { return }
        let name = window.representedURL?.lastPathComponent ?? recoveredName ?? "문서.hwpx"
        owner.perform({ viewer in
            guard let image = try viewer.recoveryImage(for: expected) else { return false }
            try lease.write(image, name: name)
            return true
        }) { [weak self] result in
            guard let self, self.recoveryLease === lease, self.document?.id == expected.id else { return }
            switch result {
            case .success(true): self.checkpointedRevision = expected.revision
            case .success(false):
                if self.document?.revision != expected.revision { self.scheduleRecovery() }
            case .failure(let error):
                self.pageLabel.stringValue = "복구 사본을 저장할 수 없습니다. \(error.localizedDescription)"
            }
        }
    }

    private func clearRecovery() {
        recoveryTimer?.cancel()
        recoveryTimer = nil
        checkpointedRevision = nil
        recoveredName = nil
        guard let lease = recoveryLease else { return }
        recoveryLease = nil
        // The owner may already be publishing this same lease.
        try? owner.performAndWait { _ in lease.remove() }
    }

    private func offerRecoveryAtLaunch() {
        busy = true
        owner.perform({ _ in try RecoveryStore.applicationStore().latest() }) { [weak self] result in
            guard let self, !self.terminating else { return }
            switch result {
            case .success(let candidate):
                guard let candidate else { self.finishOperation(); return }
                self.confirmRecovery(candidate)
            case .failure(let error): self.finishOperation(error)
            }
        }
    }

    private func confirmRecovery(_ candidate: RecoveryCandidate) {
        let alert = NSAlert()
        alert.messageText = "저장하지 않은 문서를 복구할까요?"
        let time = DateFormatter.localizedString(from: candidate.info.savedAt, dateStyle: .medium, timeStyle: .short)
        alert.informativeText = "\(candidate.info.name) · \(time)"
        alert.addButton(withTitle: "복구")
        alert.addButton(withTitle: "나중에")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard let self, !self.terminating else { return }
            if response != .alertFirstButtonReturn {
                self.finishOperation()
                return
            }
            self.pendingURL = nil
            self.restoreRecovery(candidate)
        }
    }

    private func restoreRecovery(_ candidate: RecoveryCandidate) {
        owner.perform({ try $0.openRecovery(candidate.bytes) }) { [weak self] result in
            guard let self, !self.terminating else { return }
            switch result {
            case .success(let document):
                self.recoveryLease = candidate.lease
                self.checkpointedRevision = document.revision
                self.recoveredName = candidate.info.name
                self.document = document
                self.window.representedURL = nil
                self.window.title = candidate.info.name + " (복구본)"
                self.window.isDocumentEdited = true
                self.readPage(0, in: document)
            case .failure(let error): self.finishOperation(error)
            }
        }
    }

    private func finishOperation(_ error: Error? = nil) {
        busy = false
        updateControls()
        if openPendingDocument() { return }
        if let error {
            let alert = NSAlert(error: error)
            alert.beginSheetModal(for: window, completionHandler: nil)
        }
        requestRaster()
        fillPageNeighbors()
    }

    private func openPendingDocument() -> Bool {
        guard launched, !busy, !terminating, window.attachedSheet == nil, let url = pendingURL else {
            return false
        }
        pendingURL = nil
        open(url)
        return true
    }

    private func updateControls() {
        let index = page?.index ?? 0
        let count = page?.document.pageCount ?? 0
        previousButton.isEnabled = !busy && index > 0
        nextButton.isEnabled = !busy && index + 1 < count
        zoomOutButton.isEnabled = !busy && page != nil && zoom > 0.5
        zoomInButton.isEnabled = !busy && page != nil && zoom < 4
        zoomLabel.stringValue = "\(Int((zoom * 100).rounded()))%"
        if count > 0 {
            revealTools.title = "\(index + 1) / \(count)쪽 · 도구 표시"
            revealTools.setAccessibilityLabel("\(count)쪽 중 \(index + 1)쪽, 문서 도구 막대 표시")
        }
        if busy && page == nil {
            pageLabel.stringValue = "문서를 불러오는 중…"
        } else {
            pageLabel.stringValue = count > 0 ? "\(index + 1) / \(count)쪽" : "문서를 열어 주세요."
        }
    }

    @objc private func zoomOut(_ sender: Any?) { setZoom(max(zoom / 1.25, 0.5)) }
    @objc private func zoomIn(_ sender: Any?) { setZoom(min(zoom * 1.25, 4)) }
    @objc private func resetZoom(_ sender: Any?) { setZoom(1) }

    func magnify(by delta: CGFloat, at point: CGPoint) {
        guard delta.isFinite, delta != 0 else { return }
        setZoom(min(4, max(0.5, zoom * (1 + delta))), anchor: point, gesture: true)
    }

    private func setZoom(_ next: Double, anchor: CGPoint? = nil, gesture: Bool = false) {
        guard let page, !busy, next != zoom else { return }
        let clip = scroll.contentView
        let point = anchor ?? CGPoint(x: clip.bounds.midX, y: clip.bounds.midY)
        let index = pageStrip?.page(at: point) ?? page.index
        guard let original = pageView.pageFrames[index] else { return }
        let relative = CGPoint(x: (point.x - original.minX) / zoom, y: (point.y - original.minY) / zoom)
        let offset = CGPoint(x: point.x - clip.bounds.minX, y: point.y - clip.bounds.minY)
        zoomWork?.cancel()
        zoomWork = nil
        zoom = next
        arrangePage()
        if let frame = pageView.pageFrames[index] {
            adjustingPageStrip = true
            let origin = CGPoint(x: frame.minX + relative.x * next - offset.x,
                                 y: frame.minY + relative.y * next - offset.y)
            clip.scroll(to: pageStrip?.scrollOrigin(origin) ?? origin)
            scroll.reflectScrolledClipView(clip)
            adjustingPageStrip = false
            lastScrollY = clampedScrollY
        }
        updateControls()
        if gesture {
            let work = DispatchWorkItem { [weak self] in
                self?.zoomWork = nil
                self?.requestRaster()
                self?.fillPageNeighbors()
            }
            zoomWork = work
            DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(75), execute: work)
        } else {
            requestRaster()
            fillPageNeighbors()
        }
    }

    private var stackPages: [Int: ViewerPage] {
        guard let page else { return [:] }
        return neighboringPages.merging([page.index: page]) { _, active in active }
    }

    private func pageNeighborIndices(around page: ViewerPage) -> ClosedRange<Int> {
        let viewportHeight = scroll.contentView.bounds.height
        let pagesInView = max(1, viewportHeight / max(page.height * zoom + pagePadding, 1))
        let radius = min(12, max(2, Int(pagesInView.rounded(.up)) + 1))
        let lower = max(0, page.index - radius)
        let upper = page.index + min(radius, page.document.pageCount - 1 - page.index)
        return lower...upper
    }

    private func updatePageNeighbors(around next: ViewerPage) {
        let indices = pageNeighborIndices(around: next)
        let oldPages = stackPages
        if page?.document.matchesEditingContext(next.document) != true {
            unavailableNeighbors.removeAll()
        }
        unavailableNeighbors.formIntersection(indices)
        unavailableNeighbors.remove(next.index)
        neighboringPages = oldPages.filter { index, page in
            index != next.index && indices.contains(index) && page.document.id == next.document.id
        }
        let retained = Set(neighboringPages.keys).union([next.index])
        rasters = rasters.filter { $0.key.document == next.document.id && retained.contains($0.key.page) }
    }

    private func fillPageNeighbors() {
        guard !busy, !terminating, !loadingNeighbors, let page else { return }
        let wanted = pageNeighborIndices(around: page)
        let missing = wanted.filter {
            $0 != page.index && neighboringPages[$0]?.document.matchesEditingContext(page.document) != true &&
                !unavailableNeighbors.contains($0)
        }
        guard let index = missing.min(by: {
            (abs($0 - page.index), $0) < (abs($1 - page.index), $1)
        }) else { return }
        loadingNeighbors = true
        // Submit one lookup so raster work and direct input can run before the next neighbor.
        owner.perform({ try $0.page(index, document: page.document) }) { [weak self] result in
            guard let self, !self.terminating else { return }
            self.loadingNeighbors = false
            if !self.busy, let current = self.page,
               current.document.matchesEditingContext(page.document),
               index != current.index, self.pageNeighborIndices(around: current).contains(index) {
                switch result {
                case .success(let neighbor):
                    self.neighboringPages[index] = neighbor
                    self.arrangePage(retainingPositionOn: current.index)
                    self.requestRaster()
                case .failure:
                    self.unavailableNeighbors.insert(index)
                }
            }
            self.fillPageNeighbors()
        }
    }

    private func arrangePage(retainingPositionOn index: Int? = nil) {
        let clip = scroll.contentView
        let oldViewport = clip.bounds
        let oldY = clampedScrollY
        let previous = index.flatMap { pageView.pageFrames[$0] }
        adjustingPageStrip = true
        defer { adjustingPageStrip = false }
        let strip = DocumentPageStrip(pages: Array(stackPages.values), viewport: oldViewport.size,
                                      zoom: zoom, padding: page == nil ? 0 : pagePadding)
        pageStrip = strip
        pageView.pageFrames = strip.pageFrames
        pageView.pageRect = visiblePageIndex.flatMap { strip.pageFrames[$0] } ?? .zero
        pageView.setFrameSize(strip.size)
        if let previous, let index, let origin = strip.originKeepingPage(index, from: previous, viewport: oldViewport) {
            clip.scroll(to: origin)
            scroll.reflectScrolledClipView(clip)
        }
        lastScrollY += clampedScrollY - oldY
        placeImages()
        pageView.inputContext?.invalidateCharacterCoordinates()
        pageView.updateAccessibilityFrames()
    }

    private func scrollToPageStart() {
        adjustingPageStrip = true
        defer { adjustingPageStrip = false }
        let clip = scroll.contentView
        let top = max(0, pageView.pageRect.minY - pagePadding)
        let origin = NSPoint(x: 0, y: top)
        clip.scroll(to: pageStrip?.scrollOrigin(origin) ?? origin)
        scroll.reflectScrolledClipView(clip)
        lastScrollY = clampedScrollY
    }

    func activateVisibleSheet(_ requestedPage: ViewerPage) {
        guard !busy, !adjustingPageStrip, requestedPage.index != visiblePageIndex,
              document?.matchesEditingContext(requestedPage.document) == true else { return }
        updatePageNeighbors(around: requestedPage)
        page = requestedPage
        arrangePage(retainingPositionOn: requestedPage.index)
        updateControls()
        refreshAccessibility()
        fillPageNeighbors()
    }

    private var clampedScrollY: CGFloat {
        let bounds = scroll.contentView.bounds
        return max(0, min(bounds.minY, max(0, pageView.bounds.height - bounds.height)))
    }

    @objc private func userDidScroll(_ notification: Notification) {
        let y = clampedScrollY
        let delta = y - lastScrollY
        lastScrollY = y
        guard !adjustingPageStrip, page != nil, !busy, window.attachedSheet == nil else { return }
        guard !NSWorkspace.shared.isVoiceOverEnabled else { showTools(nil); return }
        let wasHidden = toolbar.hidden
        toolbar.userScrolled(by: delta)
        if toolbar.hidden != wasHidden { applyToolbarVisibility() }
    }

    @objc private func accessibilityOptionsChanged(_ notification: Notification) {
        if NSWorkspace.shared.isVoiceOverEnabled { showTools(nil) }
    }

    @objc private func showTools(_ sender: Any?) {
        let wasHidden = toolbar.hidden
        toolbar.show()
        if wasHidden { applyToolbarVisibility() }
    }

    private func applyToolbarVisibility() {
        guard let content = window.contentView else { return }
        let clip = scroll.contentView
        // Keep a point in the document fixed in window coordinates as the scroll
        // view grows upwards or shrinks. This also keeps the pointer over its text.
        let point = CGPoint(x: clip.bounds.midX, y: clip.bounds.midY)
        let windowPoint = pageView.convert(point, to: nil)
        adjustingPageStrip = true
        if toolbar.hidden {
            scrollBelowControls.isActive = false
            scrollAtTop.isActive = true
        } else {
            scrollAtTop.isActive = false
            scrollBelowControls.isActive = true
        }
        controls.isHidden = toolbar.hidden
        revealTools.isHidden = !toolbar.hidden
        content.layoutSubtreeIfNeeded()
        arrangePage(retainingPositionOn: visiblePageIndex)
        adjustingPageStrip = true
        let after = pageView.convert(windowPoint, from: nil)
        clip.scroll(to: CGPoint(x: clip.bounds.minX + point.x - after.x,
                                y: clip.bounds.minY + point.y - after.y))
        scroll.reflectScrolledClipView(clip)
        adjustingPageStrip = false
        lastScrollY = clampedScrollY
        requestRaster()
        fillPageNeighbors()
    }

    @objc private func scrollChanged(_ notification: Notification) {
        guard !adjustingPageStrip else { return }
        if let active = visiblePageIndex,
           let index = pageStrip?.visiblePage(in: scroll.contentView.bounds, current: active),
           let neighbor = neighboringPages[index] {
            activateVisibleSheet(neighbor)
        }
        placeImages()
        pageView.inputContext?.invalidateCharacterCoordinates()
        pageView.updateAccessibilityFrames()
        requestRaster()
    }

    private func refreshAccessibility() {
        let identity = currentAccessibilityPage
        if accessibilityPage != identity {
            let pageChanged = accessibilityPage?.document != identity?.document ||
                              accessibilityPage?.page != identity?.page
            accessibilityPage = identity
            accessibilityRequested = nil
            accessibilityTimer?.cancel()
            accessibilityTimer = nil
            pageView.exposeAccessibility(nil, page: identity?.page, announce: pageChanged)
        }
        guard !terminating, let identity, accessibilityRequested != identity, !accessibilityPending else { return }
        accessibilityTimer?.cancel()
        let task = DispatchWorkItem { [weak self] in self?.loadAccessibility() }
        accessibilityTimer = task
        DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(140), execute: task)
    }

    private var currentAccessibilityPage: AccessibilityPageID? {
        guard let page, let document, page.document.id == document.id, page.document.revision == document.revision,
              page.document.fontGeneration == document.fontGeneration else { return nil }
        return AccessibilityPageID(page)
    }

    private func loadAccessibility() {
        accessibilityTimer = nil
        guard !terminating, !accessibilityPending, let page, let identity = currentAccessibilityPage,
              accessibilityRequested != identity else { return }
        accessibilityRequested = identity
        accessibilityPending = true
        owner.perform({ try $0.accessibilitySnapshot(for: page) }) { [weak self] result in
            guard let self, !self.terminating else { return }
            self.accessibilityPending = false
            if self.currentAccessibilityPage == identity, case .success(let snapshot) = result {
                self.accessibilityRequested = identity
                self.pageView.exposeAccessibility(snapshot, page: identity.page)
            }
            self.refreshAccessibility()
        }
    }

    private struct CachedTile {
        let contents: AnyObject
        let pageBounds: CGRect
        let bytes: Int
        let generation: UInt64
    }

    private var rasters = [PageTileID: CachedTile]()
    private var editedLine: PageTileRequest?
    private var resumeGridWork: DispatchWorkItem?
    private var failedTiles = Set<PageTileID>()
    private var tileGeneration: UInt64 = 0

    private func clearRaster() {
        rasters.removeAll()
        editedLine = nil
        resumeGridWork?.cancel()
        resumeGridWork = nil
        failedTiles.removeAll()
        pageView.tiles = []
        pageView.redraw()
    }

    private func placeImages() {
        var tiles = [DocumentPageTile]()
        // Keep the prior scale/revision underneath replacements until every
        // visible tile is ready. New document identities are cleared on open.
        for (id, entry) in rasters.sorted(by: { $0.value.generation < $1.value.generation }) {
            guard pageView.pageFrames[id.page] != nil else { continue }
            let bounds = viewRect(entry.pageBounds, on: id.page)
            guard bounds.intersects(pageView.visibleRect) else { continue }
            tiles.append(DocumentPageTile(generation: entry.generation, contents: entry.contents, bounds: bounds))
        }
        pageView.tiles = tiles
        pageView.redraw()
    }

    private func visiblePageRect(_ frame: CGRect) -> CGRect {
        let visible = pageView.visibleRect
        return CGRect(x: (visible.minX - frame.minX) / zoom, y: (visible.minY - frame.minY) / zoom,
                      width: visible.width / zoom, height: visible.height / zoom)
    }

    private func rasterRequirements() -> [PageTileRequest] {
        guard let page else { return [] }
        let visible = pageView.visibleRect
        let indices = [page.index] + neighboringPages.keys.sorted()
        let grid = indices.flatMap { index -> [PageTileRequest] in
            guard let target = index == page.index ? page : neighboringPages[index],
                  target.document.matchesEditingContext(page.document),
                  let frame = pageView.pageFrames[index], frame.intersects(visible) else { return [] }
            return PageTileRequest.visible(on: target, in: visiblePageRect(frame),
                                           zoom: zoom, backingScale: window.backingScaleFactor)
        }
        guard let line = editedLine, line.raster.page.document.matchesEditingContext(page.document),
              line.id.scale == zoom * window.backingScaleFactor,
              let frame = pageView.pageFrames[line.id.page],
              line.raster.rect.intersects(visiblePageRect(frame)) else { return grid }
        return [line] + grid
    }

    private func trimRasterCache(_ visible: Set<PageTileID>) {
        var total = rasters.values.reduce(0) { $0 + $1.bytes }
        let budget = 96 * 1024 * 1024
        guard total > budget else { return }
        let unused = rasters.filter { !visible.contains($0.key) }.sorted { $0.value.generation < $1.value.generation }
        for (id, tile) in unused {
            guard total > budget else { break }
            rasters.removeValue(forKey: id)
            total -= tile.bytes
        }
    }

    private func resumeGridAfterTyping() {
        resumeGridWork?.cancel()
        let work = DispatchWorkItem { [weak self] in
            self?.resumeGridWork = nil
            self?.requestRaster()
        }
        resumeGridWork = work
        DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(60), execute: work)
    }

    private func requestRaster() {
        guard !terminating, !busy, !rendering, zoomWork == nil else { return }
        let required = rasterRequirements()
        let visible = Set(required.map(\.id))
        failedTiles.formIntersection(visible)
        guard let next = required.first(where: { rasters[$0.id] == nil && !failedTiles.contains($0.id) }) else {
            // Drop stale representations once a complete new visible set can be drawn.
            if let doc = document, !visible.isEmpty, failedTiles.isEmpty {
                let count = rasters.count
                let drawnPages = Set(visible.map(\.page))
                let scale = zoom * window.backingScaleFactor
                editedLine = nil
                rasters = rasters.filter { id, _ in
                    !drawnPages.contains(id.page) ||
                    (!id.isEditedLine && id.revision == doc.revision && id.fontGeneration == doc.fontGeneration && id.scale == scale)
                }
                if rasters.count != count { placeImages() }
            }
            return
        }
        // Give the next keystroke a chance to use the Native owner before another full tile.
        guard next.id.isEditedLine || resumeGridWork == nil else { return }
        rendering = true
        let renderer = metalRenderer
        let backingScale = window.backingScaleFactor
        owner.perform({ try renderer.render(next.raster, backingScale: backingScale, viewer: $0) }) { [weak self] result in
            guard let self, !self.terminating else { return }
            self.rendering = false
            defer { self.requestRaster() }
            let visible = Set(self.rasterRequirements().map(\.id))
            guard visible.contains(next.id) else { return }
            do {
                let raster = try result.get()
                self.tileGeneration += 1
                self.rasters[next.id] = CachedTile(contents: raster.contents, pageBounds: raster.bounds,
                                                   bytes: raster.bytes, generation: self.tileGeneration)
                self.pageLabel.toolTip = raster.status
                self.revealTools.toolTip = raster.status
                self.trimRasterCache(visible)
                self.placeImages()
                if next.id.isEditedLine { self.resumeGridAfterTyping() }
            } catch {
                if next.id.isEditedLine {
                    self.editedLine = nil
                    return
                }
                self.failedTiles.insert(next.id)
                self.showEditorError(error)
            }
        }
    }
}
#endif
