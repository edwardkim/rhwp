import Foundation
import XCTest
@testable import RhwpAppKit

final class ReaderPreferencesTests: XCTestCase {
    func testRecoveryAndThemePersistAndUnknownValuesUseExistingDefaults() throws {
        let name = "rhwp-test-" + UUID().uuidString
        let store = try XCTUnwrap(UserDefaults(suiteName: name))
        defer { store.removePersistentDomain(forName: name) }
        let settings = ReaderPreferences(defaults: store)
        XCTAssertEqual(settings.theme, .system)
        XCTAssertTrue(settings.savesRecovery)
        XCTAssertEqual(settings.recoveryDelay, 650)
        settings.theme = .dark
        settings.savesRecovery = false
        settings.recoveryDelay = 5_000
        let reopened = ReaderPreferences(defaults: store)
        XCTAssertEqual(reopened.theme, .dark)
        XCTAssertFalse(reopened.savesRecovery)
        XCTAssertEqual(reopened.recoveryDelay, 5_000)
        reopened.recoveryDelay = -1
        XCTAssertEqual(reopened.recoveryDelay, 5_000)
        store.set("obsolete", forKey: "readerTheme")
        store.set(-1, forKey: "recoveryIdleMilliseconds")
        XCTAssertEqual(reopened.theme, .system)
        XCTAssertEqual(reopened.recoveryDelay, 650)
    }
}
