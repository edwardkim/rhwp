import Foundation

struct MetalTileGeometry {
    let x: Int
    let y: Int
    let width: Int
    let height: Int
    let stamp: [String: NSNumber]
    let target: [String: NSNumber]

    init(_ request: RasterRequest, view: UInt64, backingScale: Double) {
        let rect = request.rect, scale = request.scale, doc = request.page.document
        x = Int(floor(rect.minX * scale))
        y = Int(floor(rect.minY * scale))
        width = Int(ceil(rect.maxX * scale)) - x
        height = Int(ceil(rect.maxY * scale)) - y
        stamp = ["documentId": NSNumber(value: doc.id), "revision": NSNumber(value: doc.revision),
                 "fontGeneration": NSNumber(value: doc.fontGeneration), "viewGeneration": NSNumber(value: view),
                 "deviceGeneration": 1, "deviceScale": NSNumber(value: backingScale)]
        target = ["width": NSNumber(value: width), "height": NSNumber(value: height), "deviceGeneration": 1]
    }

    func accepts(_ frame: [String: Any]) -> Bool {
        guard frame["backend"] as? String == "metalGanesh",
              frame["producerGpuComplete"] as? Bool == true,
              frame["wholeFrameReadbacks"] as? Int == 0,
              frame["origin"] as? String == "topLeft", frame["colorSpace"] as? String == "srgb",
              frame["pixelFormat"] as? String == "bgra8UnormPremultiplied",
              frame["alpha"] as? String == "premultiplied",
              let submission = frame["submission"] as? UInt64, submission > 0,
              let actualStamp = frame["stamp"] as? [String: NSNumber], actualStamp == stamp,
              let actualTarget = frame["target"] as? [String: NSNumber], actualTarget == target
        else { return false }
        return true
    }
}

#if canImport(Metal) && canImport(AppKit)
import CoreGraphics
import CoreVideo
import CRhwpNative
import Darwin
import IOSurface
import Metal

struct DisplayRaster {
    let contents: AnyObject
    let bounds: CGRect
    let bytes: Int
    let status: String
}

private final class MetalSymbols {
    typealias Reply = UnsafeMutablePointer<CChar>?
    typealias Probe = @convention(c) () -> Reply
    typealias Create = @convention(c) (UnsafeRawPointer, UnsafeRawPointer, UInt64, UnsafePointer<UInt8>?, Int) -> Reply
    typealias Render = @convention(c) (UInt64, UnsafeRawPointer, UnsafePointer<UInt8>?, Int) -> Reply
    typealias Request = @convention(c) (UInt64, UnsafePointer<UInt8>?, Int) -> Reply
    typealias Global = @convention(c) (UnsafePointer<UInt8>?, Int) -> Reply

    let probe: Probe
    let create: Create
    let render: Render
    let request: Request
    let presentation: Global
    let frameCheck: Global
    private let library: UnsafeMutableRawPointer

    init?() {
        var info = Dl_info()
        // dladdr needs the C entry point, not a Swift closure with a context.
        let freeString: @convention(c) (UnsafeMutablePointer<CChar>?) -> Void = rhwp_string_free
        guard dladdr(unsafeBitCast(freeString, to: UnsafeRawPointer.self), &info) != 0,
              let path = info.dli_fname, let library = dlopen(path, RTLD_LAZY | RTLD_LOCAL) else { return nil }
        func symbol<T>(_ name: String, _: T.Type) -> T? {
            dlsym(library, name).map { unsafeBitCast($0, to: T.self) }
        }
        guard let probe = symbol("rhwp_metal_capabilities", Probe.self),
              let create = symbol("rhwp_metal_presenter_create", Create.self),
              let render = symbol("rhwp_metal_presenter_render", Render.self),
              let request = symbol("rhwp_metal_presenter_request", Request.self),
              let presentation = symbol("rhwp_presentation_request", Global.self),
              let frameCheck = symbol("rhwp_metal_frame_check", Global.self) else {
            dlclose(library)
            return nil
        }
        self.library = library
        self.probe = probe
        self.create = create
        self.render = render
        self.request = request
        self.presentation = presentation
        self.frameCheck = frameCheck
    }

    deinit { dlclose(library) }

    func read(_ raw: Reply) throws -> [String: Any] {
        guard let raw else { throw ViewerError.invalidReply }
        defer { rhwp_string_free(raw) }
        let length = strnlen(raw, 65_537)
        guard length <= 65_536,
              let value = try JSONSerialization.jsonObject(with: Data(bytes: raw, count: length)) as? [String: Any]
        else { throw ViewerError.invalidReply }
        return value
    }

    func call(_ json: [String: Any], _ body: (UnsafePointer<UInt8>?, Int) -> Reply) throws -> [String: Any] {
        let bytes = try JSONSerialization.data(withJSONObject: json)
        return try bytes.withUnsafeBytes { try read(body($0.bindMemory(to: UInt8.self).baseAddress, $0.count)) }
    }
}

// Only the ViewerThread owner uses the Native presenter or changes its leases.
final class DocumentMetalRenderer {
    private var api: MetalSymbols?
    private var device: MTLDevice?
    private var queue: MTLCommandQueue?
    private var textures: CVMetalTextureCache?
    private var presenter: UInt64 = 0
    private var unavailable: String?
    private enum Failure: Error { case stale }
    private var source: ViewerDocument?
    private var renderScale: Double = 0
    private var pixelRatio: Double = 0
    private var generation: UInt64 = 0
    private var snapshots = [Int: UInt64]()
    private var snapshotOrder: [Int] = []
    private var quarantined: [AnyObject] = []

    private func open() throws {
        if presenter != 0 { return }
        guard let api = MetalSymbols(), try api.read(api.probe())["available"] as? Bool == true else {
            throw ViewerError.native("이 Native 라이브러리는 Metal을 지원하지 않습니다.")
        }
        guard let device = MTLCreateSystemDefaultDevice(), let queue = device.makeCommandQueue() else {
            throw ViewerError.native("사용 가능한 Metal 기기가 없습니다.")
        }
        var cache: CVMetalTextureCache?
        guard CVMetalTextureCacheCreate(nil, nil, device, nil, &cache) == kCVReturnSuccess, let cache else {
            throw ViewerError.native("Metal 텍스처 캐시를 만들 수 없습니다.")
        }
        let created = try api.read(api.create(Unmanaged.passUnretained(device as AnyObject).toOpaque(),
                                              Unmanaged.passUnretained(queue as AnyObject).toOpaque(), 1, nil, 0))
        guard created["ok"] as? Bool == true, let id = created["presenter"] as? UInt64, id > 0 else {
            throw ViewerError.native(created["error"] as? String ?? "Metal presenter를 만들 수 없습니다.")
        }
        self.api = api
        self.device = device
        self.queue = queue
        self.textures = cache
        presenter = id
    }

    func resetDocument() {
        if let api, quarantined.isEmpty {
            for id in snapshots.values {
                _ = try? api.call(["op": "snapshotRelease", "snapshot": id], api.presentation)
            }
        }
        snapshots.removeAll()
        snapshotOrder.removeAll()
        source = nil
        if quarantined.isEmpty { unavailable = nil }
    }

    func close() {
        resetDocument()
        if let api, presenter != 0 {
            let released = try? api.call(["op": "release"]) { api.request(presenter, $0, $1) }
            if released?["ok"] as? Bool != true {
                _ = try? api.call(["op": "abandon"]) { api.request(presenter, $0, $1) }
            }
        }
        presenter = 0
    }

    func render(_ request: RasterRequest, backingScale: Double, viewer: NativeViewer) throws -> DisplayRaster {
        var reason = unavailable
        if unavailable == nil {
            do {
                try open()
                return try renderMetal(request, backingScale: backingScale, viewer: viewer)
            } catch Failure.stale {
                reason = "문서 상태가 변경되었습니다."
            } catch {
                reason = error.localizedDescription
                unavailable = reason
            }
        }
        let cpu = try viewer.render(request)
        let scale = request.scale
        return DisplayRaster(contents: try cpu.image(), bounds: CGRect(x: Double(cpu.originX) / scale,
                             y: Double(cpu.originY) / scale, width: Double(cpu.width) / scale,
                             height: Double(cpu.height) / scale), bytes: cpu.bytes.count,
                             status: "CPU 타일 · " + (reason ?? ""))
    }

    private func renderMetal(_ request: RasterRequest, backingScale: Double, viewer: NativeViewer) throws -> DisplayRaster {
        guard let api, let device, let textures else { throw ViewerError.invalidReply }
        let page = request.page
        let contextChanged = source?.matchesEditingContext(page.document) != true
        if contextChanged { resetDocument() }
        let changed = contextChanged || renderScale != request.scale || pixelRatio != backingScale
        if changed { generation += 1 }
        let geometry = MetalTileGeometry(request, view: generation, backingScale: backingScale)
        if changed {
            try viewer.configurePresentation(geometry.stamp)
            source = page.document
            renderScale = request.scale
            pixelRatio = backingScale
        }
        let id: UInt64
        if let cached = snapshots[page.index] {
            id = cached
        } else {
            if snapshots.count >= 3 {
                let oldest = snapshotOrder.removeFirst()
                if let old = snapshots.removeValue(forKey: oldest) {
                    _ = try api.call(["op": "snapshotRelease", "snapshot": old], api.presentation)
                }
            }
            id = try viewer.exportSnapshot(page)
            snapshots[page.index] = id
            snapshotOrder.append(page.index)
        }
        let width = geometry.width, height = geometry.height
        let attributes: [String: Any] = [kCVPixelBufferIOSurfacePropertiesKey as String: [:] as [String: Any],
                                         kCVPixelBufferMetalCompatibilityKey as String: true]
        var pixels: CVPixelBuffer?
        guard CVPixelBufferCreate(nil, width, height, kCVPixelFormatType_32BGRA, attributes as CFDictionary,
                                  &pixels) == kCVReturnSuccess, let pixels,
              let surface = CVPixelBufferGetIOSurface(pixels)?.takeUnretainedValue()
        else { throw ViewerError.native("Metal 출력 버퍼를 할당할 수 없습니다.") }
        if let color = CGColorSpace(name: CGColorSpace.sRGB) {
            CVBufferSetAttachment(pixels, kCVImageBufferCGColorSpaceKey, color, .shouldPropagate)
        }
        let usage: MTLTextureUsage = [.shaderRead, .renderTarget]
        let options = [kCVMetalTextureUsage as String: usage.rawValue] as CFDictionary
        var cvTexture: CVMetalTexture?
        guard CVMetalTextureCacheCreateTextureFromImage(nil, textures, pixels, options, .bgra8Unorm,
                                                        width, height, 0, &cvTexture) == kCVReturnSuccess,
              let cvTexture, let texture = CVMetalTextureGetTexture(cvTexture), texture.usage.contains(usage),
              texture.device.registryID == device.registryID else { throw ViewerError.native("Metal 타일을 만들 수 없습니다.") }
        let placement: [String: Any] = ["snapshot": id, "scale": request.scale,
                                        "originX": -geometry.x, "originY": -geometry.y, "backgroundColor": UInt32.max]
        let job: [String: Any] = ["stamp": geometry.stamp, "target": geometry.target,
                                  "placements": [placement], "clearColor": UInt32.max]
        let reply = try? api.call(job) {
            api.render(presenter, Unmanaged.passUnretained(texture as AnyObject).toOpaque(), $0, $1)
        }
        if reply?["code"] as? String == "staleFrame", reply?["unpublishedTargetSafeToDiscard"] as? Bool == true {
            throw Failure.stale
        }
        guard reply?["ok"] as? Bool == true, let frame = reply?["frame"] as? [String: Any], geometry.accepts(frame) else {
            // Nobody may recycle a target with unproven GPU completion. Keep
            // this one allocation and abandon its owner for the process lifetime.
            quarantined = [pixels, cvTexture, texture as AnyObject, device as AnyObject]
            if let queue { quarantined.append(queue as AnyObject) }
            _ = try? api.call(["op": "abandon"]) { api.request(presenter, $0, $1) }
            presenter = 0
            throw ViewerError.native(reply?["error"] as? String ?? "Metal 완료 상태를 확인할 수 없습니다.")
        }
        let check = try api.call(["stamp": geometry.stamp, "snapshots": [id]], api.frameCheck)
        guard check["ok"] as? Bool == true, check["current"] as? Bool == true else { throw Failure.stale }
        let scale = request.scale
        // This surface is never pooled or re-written. The raster and later CALayer
        // both retain it after the temporary Core Video buffer is released.
        return DisplayRaster(contents: surface, bounds: CGRect(x: Double(geometry.x) / scale, y: Double(geometry.y) / scale,
                             width: Double(width) / scale, height: Double(height) / scale),
                             bytes: CVPixelBufferGetBytesPerRow(pixels) * height,
                             status: "Metal/Ganesh · \(device.name) · 제출 \(frame["submission"]!) · Native 읽기 0회")
    }
}
#endif
