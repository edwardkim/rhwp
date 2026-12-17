import Flutter
import UIKit
import UniformTypeIdentifiers

@main
@objc class AppDelegate: FlutterAppDelegate, FlutterImplicitEngineDelegate {
  private let documents = DocumentPicker()
  private var documentChannel: FlutterMethodChannel?

  override func application(
    _ application: UIApplication,
    didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?
  ) -> Bool {
    return super.application(application, didFinishLaunchingWithOptions: launchOptions)
  }

  func didInitializeImplicitFlutterEngine(_ engineBridge: FlutterImplicitEngineBridge) {
    GeneratedPluginRegistrant.register(with: engineBridge.pluginRegistry)
    if let registrar = engineBridge.pluginRegistry.registrar(forPlugin: "RhwpUIKitMetal") {
      RhwpMetalPlugin.register(with: registrar)
    }
    let channel = FlutterMethodChannel(
      name: "kr.rhwp.mobile/documents",
      binaryMessenger: engineBridge.applicationRegistrar.messenger()
    )
    documentChannel = channel
    documents.documentAvailable = { [weak self] in
      self?.documentChannel?.invokeMethod("documentAvailable", arguments: nil)
    }
    engineBridge.pluginRegistry.registrar(forPlugin: "RhwpMobileDocumentFiles")?.addSceneDelegate(documents)
    channel.setMethodCallHandler { [weak self] call, result in
      guard let self else {
        result(FlutterError(code: "document", message: "앱의 파일 처리가 종료됐습니다.", details: nil))
        return
      }
      self.documents.handle(call, result: result)
    }
  }
}

@MainActor
private final class DocumentPicker: NSObject, UIDocumentPickerDelegate, FlutterSceneLifeCycleDelegate {
  private enum Operation { case open, image, export }

  private struct Selection {
    let picker: UIDocumentPickerViewController
    let operation: Operation
    let reply: FlutterResult
    let stagingDirectory: URL?
  }

  private var pending: Selection?
  private var incomingDocument: ScopedDocument?
  private var importingIncoming = false
  private var printing = false
  var documentAvailable: (() -> Void)?

  func scene(_ scene: UIScene, willConnectTo session: UISceneSession,
             options connectionOptions: UIScene.ConnectionOptions?) -> Bool {
    receive(connectionOptions?.urlContexts ?? [])
  }

  func scene(_ scene: UIScene, openURLContexts contexts: Set<UIOpenURLContext>) -> Bool {
    receive(contexts)
  }

  private func receive(_ contexts: Set<UIOpenURLContext>) -> Bool {
    guard let url = contexts.map(\.url).first(where: DocumentFiles.isDocumentURL) else { return false }
    incomingDocument = ScopedDocument(url)
    notifyIncomingDocument()
    return true
  }

  private func notifyIncomingDocument() {
    if pending == nil, !importingIncoming, !printing, incomingDocument != nil { documentAvailable?() }
  }

  func handle(_ call: FlutterMethodCall, result: @escaping FlutterResult) {
    do {
      switch call.method {
      case "appVersion":
        let bundle = Bundle.main
        result([
          "version": bundle.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "",
          "build": bundle.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? "",
        ])
      case "dataDirectory":
        result(try DocumentFiles.dataDirectory().path)
      case "openDocument":
        let presenter = try presenterForSelection()
        let picker = UIDocumentPickerViewController(forOpeningContentTypes: [.data], asCopy: false)
        present(picker, from: presenter, operation: .open, reply: result)
      case "openImage":
        let presenter = try presenterForSelection()
        let picker = UIDocumentPickerViewController(forOpeningContentTypes: [.png, .jpeg], asCopy: false)
        present(picker, from: presenter, operation: .image, reply: result)
      case "takePendingDocument":
        takePendingDocument(result)
      case "exportDocument":
        let presenter = try presenterForSelection()
        guard let args = call.arguments as? [String: String], let path = args["path"], let name = args["name"] else {
          throw DocumentPickerError("내보낼 문서 경로와 이름이 필요합니다.")
        }
        let (source, staging) = try DocumentFiles.exportSource(path: path, name: name)
        let picker = UIDocumentPickerViewController(forExporting: [source], asCopy: true)
        present(picker, from: presenter, operation: .export, staging: staging, reply: result)
      case "printPdf":
        try printPdf(call, result: result)
      case "setClipboard":
        guard let args = call.arguments as? [String: Any], let plain = args["plain"] as? String else {
          throw DocumentPickerError("복사할 텍스트를 읽을 수 없습니다.")
        }
        var item: [String: Any] = [UTType.utf8PlainText.identifier: plain]
        if let html = args["html"] as? String {
          item[UTType.html.identifier] = Data(html.utf8)
        }
        UIPasteboard.general.setItems([item])
        result(nil)
      case "getClipboard":
        let pasteboard = UIPasteboard.general
        let plain = pasteboard.string
        let html = pasteboard.data(forPasteboardType: UTType.html.identifier)
          .flatMap { String(data: $0, encoding: .utf8) }
        if plain != nil || html != nil {
          var item = ["plain": plain ?? ""]
          item["html"] = html
          result(item)
        } else {
          result(nil)
        }
      default:
        result(FlutterMethodNotImplemented)
      }
    } catch {
      result(flutterError(error))
    }
  }

  private func takePendingDocument(_ result: @escaping FlutterResult) {
    guard pending == nil, !importingIncoming, !printing, let document = incomingDocument else {
      result(nil)
      return
    }
    incomingDocument = nil
    importingIncoming = true
    DispatchQueue.global(qos: .userInitiated).async {
      let opened = Result { try DocumentFiles.importFile(document.url) }
      DispatchQueue.main.async {
        self.importingIncoming = false
        switch opened {
        case .success(let staged): result(staged)
        case .failure(let error): result(self.flutterError(error))
        }
        self.notifyIncomingDocument()
      }
    }
  }

  private func presenterForSelection() throws -> UIViewController {
    guard pending == nil, !importingIncoming, !printing else {
      throw DocumentPickerError("다른 파일 작업이 진행 중입니다.")
    }
    let windows = UIApplication.shared.connectedScenes
      .compactMap { $0 as? UIWindowScene }
      .filter { $0.activationState == .foregroundActive }
      .flatMap(\.windows)
    guard var presenter = windows.first(where: \.isKeyWindow)?.rootViewController else {
      throw DocumentPickerError("파일 선택 창을 표시할 수 없습니다.")
    }
    while let presented = presenter.presentedViewController { presenter = presented }
    return presenter
  }

  private func printPdf(_ call: FlutterMethodCall, result: @escaping FlutterResult) throws {
    let presenter = try presenterForSelection()
    guard let view = presenter.viewIfLoaded, view.window != nil else {
      throw DocumentPickerError("인쇄 창을 표시할 수 없습니다.")
    }
    guard let args = call.arguments as? [String: Any], let path = args["path"] as? String,
          let name = args["name"] as? String, let pageCount = args["pageCount"] as? Int, pageCount > 0 else {
      throw DocumentPickerError("인쇄할 PDF와 쪽 수가 필요합니다.")
    }
    let source = try DocumentFiles.privateFile(path)
    guard source.pathExtension.lowercased() == "pdf", UIPrintInteractionController.isPrintingAvailable,
          UIPrintInteractionController.canPrint(source) else {
      throw DocumentPickerError("이 기기에서 PDF를 인쇄할 수 없습니다.")
    }
    let printer = UIPrintInteractionController.shared
    let info = UIPrintInfo(dictionary: nil)
    info.outputType = .general
    info.jobName = name
    printer.printInfo = info
    printer.printingItem = source
    printer.showsPageRange = pageCount > 1
    printing = true
    let completion: UIPrintInteractionController.CompletionHandler = { [weak self] _, finished, error in
      printer.printingItem = nil
      self?.printing = false
      if let error {
        result(FlutterError(code: "print", message: error.localizedDescription, details: nil))
      } else {
        result(finished)
      }
      self?.notifyIncomingDocument()
    }
    let anchor = CGRect(x: view.bounds.midX, y: view.bounds.midY, width: 1, height: 1)
    let shown = UIDevice.current.userInterfaceIdiom == .pad
      ? printer.present(from: anchor, in: view, animated: true, completionHandler: completion)
      : printer.present(animated: true, completionHandler: completion)
    if !shown, printing {
      printer.printingItem = nil
      printing = false
      throw DocumentPickerError("인쇄 창을 표시할 수 없습니다.")
    }
  }

  private func present(_ picker: UIDocumentPickerViewController, from presenter: UIViewController,
                       operation: Operation, staging: URL? = nil, reply: @escaping FlutterResult) {
    pending = Selection(picker: picker, operation: operation, reply: reply, stagingDirectory: staging)
    picker.delegate = self
    picker.allowsMultipleSelection = false
    presenter.present(picker, animated: true)
  }

  func documentPickerWasCancelled(_ controller: UIDocumentPickerViewController) {
    guard let selection = pending, selection.picker === controller else { return }
    complete(selection, value: selection.operation == .export ? false : nil)
  }

  func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
    guard let selection = pending, selection.picker === controller else { return }
    guard let url = urls.first else {
      complete(selection, value: flutterError(DocumentPickerError("선택한 파일 경로를 읽을 수 없습니다.")))
      return
    }
    if selection.operation == .export {
      complete(selection, value: true)
      return
    }
    let isImage = selection.operation == .image
    DispatchQueue.global(qos: .userInitiated).async {
      let opened = Result { try DocumentFiles.importFile(url, image: isImage) }
      DispatchQueue.main.async {
        switch opened {
        case .success(let document): self.complete(selection, value: document)
        case .failure(let error): self.complete(selection, value: self.flutterError(error))
        }
      }
    }
  }

  private func complete(_ selection: Selection, value: Any?) {
    guard pending?.picker === selection.picker else { return }
    pending = nil
    if let staging = selection.stagingDirectory { try? FileManager.default.removeItem(at: staging) }
    selection.reply(value)
    notifyIncomingDocument()
  }

  private func flutterError(_ error: Error) -> FlutterError {
    FlutterError(code: "document", message: error.localizedDescription, details: nil)
  }
}

private final class ScopedDocument {
  let url: URL
  private let accessed: Bool

  init(_ url: URL) {
    self.url = url
    self.accessed = url.startAccessingSecurityScopedResource()
  }

  deinit { if accessed { url.stopAccessingSecurityScopedResource() } }
}

private struct DocumentPickerError: LocalizedError {
  let errorDescription: String?

  init(_ message: String) { errorDescription = message }
}

private enum DocumentFiles {
  static let maxImportBytes = 16 * 1024 * 1024

  static func isDocumentURL(_ url: URL) -> Bool {
    url.isFileURL && ["hwp", "hwpx"].contains(url.pathExtension.lowercased())
  }

  static func dataDirectory() throws -> URL {
    let directory = try FileManager.default.url(for: .applicationSupportDirectory, in: .userDomainMask,
                                                appropriateFor: nil, create: true)
      .appendingPathComponent("RHWP", isDirectory: true)
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    return directory
  }

  static func importFile(_ url: URL, image: Bool = false) throws -> [String: String] {
    let format = url.pathExtension.lowercased()
    if image {
      guard url.isFileURL, ["png", "jpg", "jpeg"].contains(format) else {
        throw DocumentPickerError("PNG 또는 JPEG 그림을 선택하세요.")
      }
    } else if !isDocumentURL(url) {
      throw DocumentPickerError("HWP 또는 HWPX 문서를 선택하세요.")
    }
    let accessed = url.startAccessingSecurityScopedResource()
    defer { if accessed { url.stopAccessingSecurityScopedResource() } }
    let destination = FileManager.default.temporaryDirectory
      .appendingPathComponent("rhwp-import-" + UUID().uuidString)
      .appendingPathExtension(format)
    var coordinationError: NSError?
    var copied: Result<Void, Error>?
    NSFileCoordinator(filePresenter: nil).coordinate(readingItemAt: url, options: .withoutChanges, error: &coordinationError) {
      readable in copied = Result { try copyImport(readable, to: destination) }
    }
    do {
      if let coordinationError { throw coordinationError }
      guard let copied else { throw DocumentPickerError("선택한 파일을 읽을 수 없습니다.") }
      try copied.get()
      return ["name": url.lastPathComponent, "path": destination.path]
    } catch {
      try? FileManager.default.removeItem(at: destination)
      throw error
    }
  }

  private static func copyImport(_ input: URL, to destination: URL) throws {
    let source = try FileHandle(forReadingFrom: input)
    defer { try? source.close() }
    guard FileManager.default.createFile(atPath: destination.path, contents: nil) else {
      throw DocumentPickerError("가져올 파일의 사본을 만들 수 없습니다.")
    }
    let output = try FileHandle(forWritingTo: destination)
    defer { try? output.close() }
    var remaining = maxImportBytes
    while let data = try source.read(upToCount: 64 * 1024), !data.isEmpty {
      remaining -= data.count
      guard remaining >= 0 else { throw DocumentPickerError("파일은 최대 16 MiB까지 열 수 있습니다.") }
      try output.write(contentsOf: data)
    }
    try output.close()
  }

  static func privateFile(_ path: String) throws -> URL {
    let source = URL(fileURLWithPath: path).resolvingSymlinksInPath().standardizedFileURL
    let directory = try dataDirectory().resolvingSymlinksInPath().standardizedFileURL
    guard source.path.hasPrefix(directory.path + "/"),
          try source.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile == true else {
      throw DocumentPickerError("앱 내부의 문서 사본만 내보낼 수 있습니다.")
    }
    return source
  }

  static func exportSource(path: String, name: String) throws -> (URL, URL?) {
    let source = try privateFile(path)
    guard !name.contains("/"), !name.contains("\\"), !name.utf8.contains(0),
          ["hwp", "hwpx", "pdf", "png", "jpg", "jpeg", "gif", "webp", "bmp", "tif", "tiff",
           "svg", "wmf", "emf", "pcx", "eps", "ai", "bin"].contains((name as NSString).pathExtension.lowercased()) else {
      throw DocumentPickerError("지원되는 내보내기 파일 이름을 입력하세요.")
    }
    if source.lastPathComponent == name { return (source, nil) }
    let temporary = FileManager.default.temporaryDirectory
      .appendingPathComponent("rhwp-export-" + UUID().uuidString, isDirectory: true)
    try FileManager.default.createDirectory(at: temporary, withIntermediateDirectories: false)
    let output = temporary.appendingPathComponent(name)
    do {
      try FileManager.default.copyItem(at: source, to: output)
      return (output, temporary)
    } catch {
      try? FileManager.default.removeItem(at: temporary)
      throw error
    }
  }
}
