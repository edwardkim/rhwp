#if canImport(AppKit)
import AppKit
import UniformTypeIdentifiers

final class ViewerWindow: NSObject, NSApplicationDelegate, NSWindowDelegate, NSMenuDelegate, NSMenuItemValidation {
    let owner = ViewerThread()
    let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 950, height: 760),
                                  styleMask: [.titled, .closable, .miniaturizable, .resizable],
                                  backing: .buffered, defer: false)
    private let recentMenu = NSMenu(title: "최근 문서")
    private let scroll = NSScrollView()
    private let pageView = PageView()
    private let pageLabel = NSTextField(labelWithString: "문서를 열어 주세요.")
    private let zoomLabel = NSTextField(labelWithString: "100%")
    private var previousButton: NSButton!
    private var nextButton: NSButton!
    private var zoomOutButton: NSButton!
    private var zoomInButton: NSButton!

    private(set) var document: ViewerDocument?
    private(set) var page: ViewerPage?
    private(set) var editor: ViewerEditorState?
    var visiblePageIndex: Int? { page?.index }
    private var zoom = 1.0
    private var pendingURL: URL?
    private var launched = false
    private var busy = false
    private var terminating = false
    private var rendering = false
    private var requested: RasterRequest?
    private var rasterGeneration = 0
    private var closingWindow = false
    private var accessibilityPage: AccessibilityPageID?
    private var accessibilityRequested: AccessibilityPageID?
    private var accessibilityPending = false
    private var accessibilityTimer: DispatchWorkItem?
    private var recoveryLease: RecoveryLease?
    private var recoveryTimer: DispatchWorkItem?
    private var checkpointedRevision: UInt64?
    private var recoveredName: String?

    func applicationDidFinishLaunching(_ notification: Notification) {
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
        owner.stop { sender.reply(toApplicationShouldTerminate: true) }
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

    func windowDidBecomeKey(_ notification: Notification) { pageView.needsDisplay = true }

    func windowDidResignKey(_ notification: Notification) {
        settleComposition()
        pageView.needsDisplay = true
    }

    func windowDidResize(_ notification: Notification) {
        arrangePage()
        requestRaster()
    }

    func windowDidMove(_ notification: Notification) {
        pageView.updateAccessibilityFrames()
    }

    func windowDidChangeBackingProperties(_ notification: Notification) {
        clearRaster()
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

        let openButton = NSButton(title: "열기…", target: self, action: #selector(openDocument(_:)))
        previousButton = NSButton(title: "이전 쪽", target: self, action: #selector(previousPage(_:)))
        nextButton = NSButton(title: "다음 쪽", target: self, action: #selector(nextPage(_:)))
        zoomOutButton = NSButton(title: "축소", target: self, action: #selector(zoomOut(_:)))
        zoomInButton = NSButton(title: "확대", target: self, action: #selector(zoomIn(_:)))
        pageLabel.lineBreakMode = .byTruncatingTail
        pageLabel.setContentHuggingPriority(.fittingSizeCompression, for: .horizontal)
        pageLabel.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        let controls = NSStackView(views: [openButton, previousButton, nextButton, pageLabel,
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
        NSLayoutConstraint.activate([
            controls.leadingAnchor.constraint(equalTo: content.leadingAnchor),
            controls.trailingAnchor.constraint(equalTo: content.trailingAnchor),
            controls.topAnchor.constraint(equalTo: content.topAnchor),
            scroll.topAnchor.constraint(equalTo: controls.bottomAnchor),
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
        let view = addMenu("보기")
        addItem("이전 쪽", #selector(previousPage(_:)), "[", to: view)
        addItem("다음 쪽", #selector(nextPage(_:)), "]", to: view)
        view.addItem(.separator())
        addItem("확대", #selector(zoomIn(_:)), "=", to: view)
        addItem("축소", #selector(zoomOut(_:)), "-", to: view)
        addItem("실제 크기", #selector(resetZoom(_:)), "0", to: view)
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
        case #selector(previousPage(_:)): return previousButton.isEnabled
        case #selector(nextPage(_:)): return nextButton.isEnabled
        case #selector(zoomIn(_:)): return zoomInButton.isEnabled
        case #selector(zoomOut(_:)): return zoomOutButton.isEnabled
        case #selector(resetZoom(_:)): return page != nil && !busy && zoom != 1
        case #selector(closeDocument(_:)), #selector(saveDocument(_:)), #selector(saveDocumentAs(_:)):
            return document != nil && !busy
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
                self.page = page
                self.clearRaster()
                self.arrangePage()
                self.scroll.contentView.scroll(to: .zero)
                self.scroll.reflectScrolledClipView(self.scroll.contentView)
                self.finishOperation()
                self.refreshAccessibility()
            case .failure(let error):
                self.finishOperation(error)
            }
        }
    }

    private func clearPage() {
        page = nil
        clearRaster()
        refreshAccessibility()
        arrangePage()
    }

    func viewRect(_ rect: CGRect) -> NSRect {
        NSRect(x: pageView.pageRect.minX + rect.minX * zoom,
               y: pageView.pageRect.minY + rect.minY * zoom,
               width: rect.width * zoom, height: rect.height * zoom)
    }

    func textPosition(at point: CGPoint) -> TextPosition? {
        guard !busy, let index = visiblePageIndex else { return nil }
        let rect = pageView.pageRect
        let logical = CGPoint(x: (point.x - rect.minX) / zoom, y: (point.y - rect.minY) / zoom)
        return try? owner.performAndWait { try $0.hitPosition(page: index, point: logical) }
    }

    func selectText(at point: CGPoint, extending: Bool) {
        guard settleComposition(), let focus = textPosition(at: point) else { return }
        let anchor = extending ? editor?.selection?.anchor ?? focus : focus
        performEdit { try $0.select(TextSelection(anchor: anchor, focus: focus)) }
    }

    func editorCaret(at position: TextPosition?) -> EditorCaret? {
        guard let position, let focus = editor?.selection?.focus, position != focus, !busy else {
            return editor?.caret
        }
        return (try? owner.performAndWait { try $0.caret(at: position) }) ?? editor?.caret
    }

    @discardableResult
    func performEdit(_ operation: @escaping (NativeViewer) throws -> ViewerEditorState) -> Bool {
        guard document != nil, !busy, !terminating else { return false }
        do {
            let state = try owner.performAndWait(operation)
            adoptEditor(state)
            return true
        } catch {
            showEditorError(error)
            return false
        }
    }

    func adoptEditor(_ state: ViewerEditorState, followCaret: Bool = true) {
        let old = document
        document = state.document
        editor = state
        window.isDocumentEdited = state.document.isDirty
        let index = followCaret ? state.caret?.page ?? visiblePageIndex ?? 0 : visiblePageIndex ?? 0
        let boundedPage = min(index, state.document.pageCount - 1)
        if old?.revision != state.document.revision || old?.id != state.document.id || visiblePageIndex != boundedPage {
            if let newPage = try? owner.performAndWait({ try $0.page(boundedPage, document: state.document) }) {
                if visiblePageIndex != boundedPage {
                    clearRaster()
                } else {
                    // Keep the preceding pixels on this page until the new revision arrives.
                    rasterGeneration += 1
                    requested = nil
                }
                page = newPage
                arrangePage()
            }
        }
        if followCaret, let caret = state.caret, caret.page == visiblePageIndex {
            pageView.scrollToVisible(viewRect(caret.rect).insetBy(dx: -16, dy: -16))
        }
        pageView.needsDisplay = true
        pageView.inputContext?.invalidateCharacterCoordinates()
        updateControls()
        requestRaster()
        refreshAccessibility()
        if state.document.isDirty, !state.composing,
           state.committedEdit ?? (old?.revision != state.document.revision) {
            scheduleRecovery()
        }
    }

    func showEditorError(_ error: Error) {
        pageLabel.stringValue = error.localizedDescription
        NSBeep()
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

    private func scheduleRecovery() {
        recoveryTimer?.cancel()
        let task = DispatchWorkItem { [weak self] in self?.checkpointRecovery() }
        recoveryTimer = task
        DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(650), execute: task)
    }

    private func checkpointRecovery() {
        recoveryTimer = nil
        guard !terminating, let expected = document, expected.isDirty,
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
        if busy {
            pageLabel.stringValue = "문서를 불러오는 중…"
        } else {
            pageLabel.stringValue = count > 0 ? "\(index + 1) / \(count)쪽" : "문서를 열어 주세요."
        }
    }

    @objc private func zoomOut(_ sender: Any?) { setZoom(max(zoom / 1.25, 0.5)) }
    @objc private func zoomIn(_ sender: Any?) { setZoom(min(zoom * 1.25, 4)) }
    @objc private func resetZoom(_ sender: Any?) { setZoom(1) }

    private func setZoom(_ next: Double) {
        guard page != nil, !busy, next != zoom else { return }
        let clip = scroll.contentView
        let centerX = (clip.bounds.midX - pageView.pageRect.minX) / zoom
        let centerY = (clip.bounds.midY - pageView.pageRect.minY) / zoom
        zoom = next
        clearRaster()
        arrangePage()
        clip.scroll(to: NSPoint(x: pageView.pageRect.minX + centerX * zoom - clip.bounds.width / 2,
                                y: pageView.pageRect.minY + centerY * zoom - clip.bounds.height / 2))
        scroll.reflectScrolledClipView(clip)
        updateControls()
        requestRaster()
    }

    private func arrangePage() {
        let clipSize = scroll.contentView.bounds.size
        let size = NSSize(width: (page?.width ?? 0) * zoom, height: (page?.height ?? 0) * zoom)
        let pad: CGFloat = page == nil ? 0 : 20
        let viewSize = NSSize(width: max(clipSize.width, size.width + pad * 2),
                              height: max(clipSize.height, size.height + pad * 2))
        pageView.pageRect = NSRect(x: (viewSize.width - size.width) / 2, y: pad,
                                   width: size.width, height: size.height)
        pageView.setFrameSize(viewSize)
        placeImage()
        pageView.inputContext?.invalidateCharacterCoordinates()
        pageView.updateAccessibilityFrames()
    }

    @objc private func scrollChanged(_ notification: Notification) {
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

    private var raster: ViewerRaster?

    private func clearRaster() {
        rasterGeneration += 1
        raster = nil
        requested = nil
        pageView.image = nil
        pageView.needsDisplay = true
    }

    private func placeImage() {
        defer { pageView.needsDisplay = true }
        guard let raster else { return }
        let pixelsToView = zoom / raster.request.scale
        pageView.imageRect = NSRect(x: pageView.pageRect.minX + Double(raster.originX) * pixelsToView,
                                    y: pageView.pageRect.minY + Double(raster.originY) * pixelsToView,
                                    width: Double(raster.width) * pixelsToView,
                                    height: Double(raster.height) * pixelsToView)
    }

    private func requestRaster() {
        guard !terminating, !busy, !rendering, let page else { return }
        let visible = pageView.visibleRect
        let inPage = CGRect(x: (visible.minX - pageView.pageRect.minX) / zoom,
                            y: (visible.minY - pageView.pageRect.minY) / zoom,
                            width: visible.width / zoom, height: visible.height / zoom)
        guard let request = RasterRequest(page: page, visible: inPage, zoom: zoom,
                                          backingScale: window.backingScaleFactor),
              request != requested else { return }
        requested = request
        rendering = true
        let generation = rasterGeneration
        owner.perform({ try $0.render(request) }) { [weak self] result in
            guard let self, !self.terminating else { return }
            self.rendering = false
            if self.rasterGeneration == generation {
                do {
                    let raster = try result.get()
                    let bitmapInfo = CGBitmapInfo.byteOrder32Big.union(
                        CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue))
                    guard let provider = CGDataProvider(data: raster.bytes as CFData),
                          let colorSpace = CGColorSpace(name: CGColorSpace.sRGB),
                          let image = CGImage(width: raster.width, height: raster.height, bitsPerComponent: 8,
                                              bitsPerPixel: 32, bytesPerRow: raster.stride, space: colorSpace,
                                              bitmapInfo: bitmapInfo,
                                              provider: provider, decode: nil, shouldInterpolate: true,
                                              intent: .defaultIntent) else { throw ViewerError.invalidReply }
                    self.raster = raster
                    self.pageView.image = NSImage(cgImage: image, size: .zero)
                    self.placeImage()
                } catch {
                    if !self.busy { self.pageLabel.stringValue = "쪽 표시 실패. \(error.localizedDescription)" }
                }
            }
            self.requestRaster()
        }
    }
}
#endif
