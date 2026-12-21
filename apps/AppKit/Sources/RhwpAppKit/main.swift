import Foundation

#if canImport(AppKit)
import AppKit
#endif

let mode = CommandLine.arguments.dropFirst().first
if mode == "--smoke" || mode == "--editor-smoke" {
    let paths = Array(CommandLine.arguments.dropFirst(2))
    guard !paths.isEmpty else {
        FileHandle.standardError.write(Data("사용법: RhwpAppKit --smoke <경로> ... 또는 --editor-smoke <공개 신청서 경로>\n".utf8))
        exit(2)
    }
    let owner = ViewerThread()
    owner.perform({ viewer in
        if mode == "--editor-smoke" {
            for path in paths {
                try runEditorSmoke(viewer, fixture: URL(fileURLWithPath: path))
            }
            try viewer.closeDocument()
            try viewer.shutdown()
            return
        }
        for path in paths {
            let url = URL(fileURLWithPath: path)
            let document = try viewer.open(url)
            let page = try viewer.page(0, document: document)
            let visible = CGRect(x: 0, y: 0, width: page.width, height: page.height)
            guard let request = RasterRequest(page: page, visible: visible, zoom: 1.13, backingScale: 2) else {
                throw ViewerError.invalidReply
            }
            let frame = try viewer.render(request)
            guard frame.bytes.contains(where: { $0 < 220 }) else {
                throw ViewerError.native("첫 쪽에 문서 픽셀이 없습니다.")
            }
            let scrolled = CGRect(x: page.width / 4, y: page.height / 3,
                                  width: page.width / 2, height: page.height / 2)
            guard let zoomed = RasterRequest(page: page, visible: scrolled, zoom: 2.4, backingScale: 2) else {
                throw ViewerError.invalidReply
            }
            let scrolledFrame = try viewer.render(zoomed)
            guard scrolledFrame.originX > 0, scrolledFrame.originY > 0 else { throw ViewerError.invalidReply }
            _ = try viewer.page(document.pageCount - 1, document: document)
            print("\(url.lastPathComponent) \(document.pageCount)쪽 첫 쪽 \(frame.width)×\(frame.height)")
        }
        try viewer.closeDocument()
        try viewer.shutdown()
    }, completion: { result in
        owner.stop {
            if case .failure(let error) = result {
                FileHandle.standardError.write(Data("\(error.localizedDescription)\n".utf8))
                exit(1)
            }
            exit(0)
        }
    })
    dispatchMain()
}

#if canImport(AppKit)
let application = NSApplication.shared
let viewerWindow = ViewerWindow()
application.setActivationPolicy(.regular)
application.delegate = viewerWindow
application.run()
#else
FileHandle.standardError.write(Data("문서 창을 실행하려면 macOS가 필요합니다.\n".utf8))
exit(2)
#endif
