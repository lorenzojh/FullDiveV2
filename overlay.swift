import Cocoa

class Overlay: NSObject, NSApplicationDelegate {
    var panel: NSPanel!
    var status: NSTextField!
    var mic: NSButton!
    var stop: NSButton!
    var feed: NSTextField!
    var active = false

    let directory = FileManager.default.homeDirectoryForCurrentUser
        .appendingPathComponent("Documents/FullDiveV2")

    func applicationDidFinishLaunching(_ notification: Notification) {
        panel = NSPanel(
            contentRect: NSRect(x: 0, y: 0, width: 310, height: 130),
            styleMask: [.borderless, .nonactivatingPanel],
            backing: .buffered,
            defer: false
        )

        panel.level = .floating
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.hasShadow = true
        panel.isMovableByWindowBackground = true
        panel.hidesOnDeactivate = false
        panel.collectionBehavior = [
            .canJoinAllSpaces,
            .fullScreenAuxiliary,
            .stationary
        ]

        let view = NSView(frame: panel.frame)
        view.wantsLayer = true
        view.layer?.backgroundColor = NSColor(
            calibratedWhite: 0.09, alpha: 0.88
        ).cgColor
        view.layer?.cornerRadius = 12

        mic = NSButton(
            frame: NSRect(x: 8, y: 94, width: 30, height: 30)
        )
        mic.isBordered = false
        mic.target = self
        mic.action = #selector(toggle)
        mic.image = NSImage(
            systemSymbolName: "mic.slash.fill",
            accessibilityDescription: "Microphone"
        )
        mic.contentTintColor = .white
        mic.wantsLayer = true
        mic.layer?.cornerRadius = 15
        mic.layer?.backgroundColor = NSColor.darkGray.cgColor

        let title = NSTextField(labelWithString: "FullDive")
        title.frame = NSRect(x: 45, y: 110, width: 160, height: 16)
        title.font = .systemFont(ofSize: 14, weight: .semibold)
        title.textColor = .white

        status = NSTextField(labelWithString: "Idle")
        status.frame = NSRect(x: 45, y: 92, width: 160, height: 16)
        status.font = .systemFont(ofSize: 11)
        status.textColor = .lightGray

        let close = NSButton(
            frame: NSRect(x: 280, y: 99, width: 24, height: 24)
        )
        close.isBordered = false
        close.image = NSImage(
            systemSymbolName: "xmark",
            accessibilityDescription: "Close"
        )
        close.contentTintColor = .lightGray
        close.target = self
        close.action = #selector(quit)

        stop = NSButton(frame: NSRect(x: 211, y: 98, width: 64, height: 26))
        stop.isBordered = false
        stop.title = "Stop"
        stop.contentTintColor = .white
        stop.wantsLayer = true
        stop.layer?.backgroundColor = NSColor.systemBlue.cgColor
        stop.layer?.cornerRadius = 6
        stop.target = self
        stop.action = #selector(toggle)
        feed = NSTextField(wrappingLabelWithString: "Ready")
        feed.frame = NSRect(x: 9, y: 5, width: 292, height: 80)
        feed.font = .systemFont(ofSize: 11)
        feed.textColor = .white
        feed.maximumNumberOfLines = 4
        feed.lineBreakMode = .byTruncatingTail
        view.addSubview(feed)
        view.addSubview(stop)
        view.addSubview(mic)
        view.addSubview(title)
        view.addSubview(status)
        view.addSubview(close)

        panel.contentView = view

        if let screen = NSScreen.main {
            let frame = screen.visibleFrame
            panel.setFrameOrigin(NSPoint(
                x: frame.maxX - 330,
                y: frame.minY + 25
            ))
        }

        panel.orderFrontRegardless()

        Timer.scheduledTimer(
            withTimeInterval: 0.3,
            repeats: true
        ) { [weak self] _ in
            self?.refresh()
        }
    }

    @objc func toggle() {
        active.toggle()

        mic.image = NSImage(
            systemSymbolName: active ? "mic.fill" : "mic.slash.fill",
            accessibilityDescription: "Microphone"
        )

        mic.layer?.backgroundColor = (
            active ? NSColor.systemGreen : NSColor.darkGray
        ).cgColor

        status.stringValue = active ? "Starting..." : "Idle"

        let state = active ? "active" : "idle"
        try? state.write(
            to: directory.appendingPathComponent("overlay_state.txt"),
            atomically: true,
            encoding: .utf8
        )
    }

    func refresh() {
        let state = try? String(
            contentsOf: directory.appendingPathComponent("overlay_state.txt"),
            encoding: .utf8
        )

        active = state == "active"

        let runtime = try? String(
            contentsOf: directory.appendingPathComponent("runtime_status.txt"),
            encoding: .utf8
        )

        let next = active ? (runtime ?? "Starting") : "Idle"
        if status.stringValue != next { status.stringValue = next }
        stop.title = active ? "Stop" : "Start"
        if let data = try? Data(contentsOf: directory.appendingPathComponent("activity.json")),
           let lines = try? JSONDecoder().decode([String].self, from: data) {
            let text = lines.suffix(4).map { String($0.prefix(65)) }.joined(separator: "\n")
            if feed.stringValue != text { feed.stringValue = text }
        }

        mic.image = NSImage(
            systemSymbolName: active ? "mic.fill" : "mic.slash.fill",
            accessibilityDescription: "Microphone"
        )

        mic.layer?.backgroundColor = (
            active ? NSColor.systemGreen : NSColor.darkGray
        ).cgColor
    }

    @objc func quit() {
        try? "idle".write(
            to: directory.appendingPathComponent("overlay_state.txt"),
            atomically: true,
            encoding: .utf8
        )
        NSApplication.shared.terminate(nil)
    }
}

let app = NSApplication.shared
let delegate = Overlay()
app.delegate = delegate
app.setActivationPolicy(.accessory)
app.run()
