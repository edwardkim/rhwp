import Foundation

final class ReaderPreferences {
    enum Theme: String, CaseIterable {
        case system, light, dark
    }

    static let idleIntervals = [650, 1_000, 5_000, 15_000, 30_000, 60_000]
    private let defaults: UserDefaults

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
    }

    var theme: Theme {
        get { Theme(rawValue: defaults.string(forKey: "readerTheme") ?? "") ?? .system }
        set { defaults.set(newValue.rawValue, forKey: "readerTheme") }
    }

    var savesRecovery: Bool {
        get { defaults.object(forKey: "saveRecovery") as? Bool ?? true }
        set { defaults.set(newValue, forKey: "saveRecovery") }
    }

    var recoveryDelay: Int {
        get {
            let delay = defaults.integer(forKey: "recoveryIdleMilliseconds")
            return Self.idleIntervals.contains(delay) ? delay : Self.idleIntervals[0]
        }
        set {
            guard Self.idleIntervals.contains(newValue) else { return }
            defaults.set(newValue, forKey: "recoveryIdleMilliseconds")
        }
    }
}

#if canImport(AppKit)
import AppKit

extension ReaderPreferences {
    func applyAppearance() {
        switch theme {
        case .system: NSApp.appearance = nil
        case .light: NSApp.appearance = NSAppearance(named: .aqua)
        case .dark: NSApp.appearance = NSAppearance(named: .darkAqua)
        }
    }
}

final class ReaderSettingsWindow: NSObject {
    private let preferences: ReaderPreferences
    private let onRecoveryChange: () -> Void
    private let window = NSWindow(contentRect: .zero, styleMask: [.titled, .closable],
                                  backing: .buffered, defer: false)
    private let themes = NSPopUpButton(frame: .zero, pullsDown: false)
    private let recovery = NSButton(checkboxWithTitle: "편집 중 복구 사본 저장", target: nil, action: nil)
    private let delay = NSPopUpButton(frame: .zero, pullsDown: false)

    init(preferences: ReaderPreferences, onRecoveryChange: @escaping () -> Void) {
        self.preferences = preferences
        self.onRecoveryChange = onRecoveryChange
        super.init()
        window.title = "RHWP 설정"
        window.isReleasedWhenClosed = false
        for theme in ReaderPreferences.Theme.allCases {
            switch theme {
            case .system: themes.addItem(withTitle: "시스템 설정 따르기")
            case .light: themes.addItem(withTitle: "밝게")
            case .dark: themes.addItem(withTitle: "어둡게")
            }
            themes.lastItem?.representedObject = theme.rawValue
        }
        for ms in ReaderPreferences.idleIntervals {
            delay.addItem(withTitle: ms < 1_000 ? "0.65초 (기본값)" : "\(ms / 1_000)초")
            delay.lastItem?.tag = ms
        }
        themes.setAccessibilityLabel("모양")
        delay.setAccessibilityLabel("입력 후 복구 저장 대기 시간")
        themes.target = self
        themes.action = #selector(changeTheme(_:))
        recovery.target = self
        recovery.action = #selector(changeRecovery(_:))
        delay.target = self
        delay.action = #selector(changeDelay(_:))

        let grid = NSGridView(views: [
            [NSTextField(labelWithString: "모양"), themes],
            [NSTextField(labelWithString: "자동 복구"), recovery],
            [NSTextField(labelWithString: "입력 후 대기"), delay]
        ])
        grid.column(at: 0).xPlacement = .trailing
        grid.column(at: 1).xPlacement = .leading
        grid.rowSpacing = 12
        grid.columnSpacing = 16
        let content = NSView()
        window.contentView = content
        grid.translatesAutoresizingMaskIntoConstraints = false
        content.addSubview(grid)
        NSLayoutConstraint.activate([
            grid.leadingAnchor.constraint(equalTo: content.leadingAnchor, constant: 24),
            grid.trailingAnchor.constraint(equalTo: content.trailingAnchor, constant: -24),
            grid.topAnchor.constraint(equalTo: content.topAnchor, constant: 20),
            grid.bottomAnchor.constraint(equalTo: content.bottomAnchor, constant: -20)
        ])
        window.setContentSize(content.fittingSize)
        window.center()
    }

    func show() {
        themes.selectItem(at: themes.indexOfItem(withRepresentedObject: preferences.theme.rawValue))
        recovery.state = preferences.savesRecovery ? .on : .off
        delay.selectItem(withTag: preferences.recoveryDelay)
        delay.isEnabled = preferences.savesRecovery
        window.makeKeyAndOrderFront(nil)
    }

    @objc private func changeTheme(_ sender: NSPopUpButton) {
        guard let value = sender.selectedItem?.representedObject as? String,
              let theme = ReaderPreferences.Theme(rawValue: value) else { return }
        preferences.theme = theme
        preferences.applyAppearance()
    }

    @objc private func changeRecovery(_ sender: NSButton) {
        preferences.savesRecovery = sender.state == .on
        delay.isEnabled = preferences.savesRecovery
        onRecoveryChange()
    }

    @objc private func changeDelay(_ sender: NSPopUpButton) {
        guard let selected = sender.selectedItem else { return }
        preferences.recoveryDelay = selected.tag
        onRecoveryChange()
    }
}
#endif
