import Foundation

@main
enum QuickLookDeadlineTest {
    static func main() throws {
        let nativeStarted = DispatchSemaphore(value: 0)
        let allowClose = DispatchSemaphore(value: 0)
        let released = DispatchSemaphore(value: 0)
        let began = DispatchTime.now()
        defer { allowClose.signal() }

        do {
            _ = try DocumentPreview.onOwner(before: began + .milliseconds(250)) {
                let created = try Rhwp.hostRequest(request: ["op": "workerCreate"])
                guard let id = created["worker"] as? UInt64 else { throw RhwpNativeHostError.invalidResponse }
                nativeStarted.signal()
                // Model a claimed Native request that cannot be interrupted. A
                // bounded wait also makes a synchronous cleanup regression fail.
                _ = allowClose.wait(timeout: .now() + .seconds(4))
                _ = try Rhwp.hostRequest(request: ["op": "workerClose", "worker": id])
                while try Rhwp.hostRequest(request: ["op": "workerStatus", "worker": id])["isFinished"] as? Bool == false {
                    Thread.sleep(forTimeInterval: 0.005)
                }
                _ = try Rhwp.hostRequest(request: ["op": "workerRelease", "worker": id])
                released.signal()
                return Data()
            }
            fatalError("Files waited for the blocked owner")
        } catch let error as CocoaError where error.code == .userCancelled {}
        precondition(nativeStarted.wait(timeout: .now()) == .success)
        precondition(DispatchTime.now() < began + .seconds(2))
        do {
            _ = try DocumentPreview.onOwner(before: .now() + .milliseconds(25)) {
                fatalError("A second request entered during cleanup")
            }
            fatalError("A competing request succeeded during cleanup")
        } catch let error as CocoaError where error.code == .userCancelled {}
        allowClose.signal()
        precondition(released.wait(timeout: .now() + .seconds(2)) == .success)
        let next = try DocumentPreview.onOwner(before: .now() + .seconds(2)) { Data([42]) }
        precondition(next == Data([42]))
        print("Quick Look returned before cleanup and reused its slot after Native release.")
    }
}
