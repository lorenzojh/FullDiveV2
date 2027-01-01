import Foundation
import Speech

guard CommandLine.arguments.count == 2 else {
    fputs("Usage: apple_speech file.wav\n", stderr)
    exit(2)
}

let file = URL(fileURLWithPath: CommandLine.arguments[1])
let output = CommandLine.arguments.count > 2 ? URL(fileURLWithPath: CommandLine.arguments[2]) : nil
func report(_ message: String) {
    if let output { try? message.write(to: output, atomically: true, encoding: .utf8) }
    else { print(message) }
}

func waitForCallback(_ signal: DispatchSemaphore, seconds: TimeInterval) -> DispatchTimeoutResult {
    let deadline = Date().addingTimeInterval(seconds)
    while signal.wait(timeout: .now()) == .timedOut {
        if Date() >= deadline { return .timedOut }
        RunLoop.current.run(until: Date().addingTimeInterval(0.01))
    }
    return .success
}
let authorization = DispatchSemaphore(value: 0)
var authorized = false
SFSpeechRecognizer.requestAuthorization { status in
    authorized = status == .authorized
    authorization.signal()
}
let authorizationResult = waitForCallback(authorization, seconds: 20)
guard authorizationResult == .success, authorized else {
    report("Authorization failed: \(SFSpeechRecognizer.authorizationStatus().rawValue)")
    fputs("Speech recognition access was not granted.\n", stderr)
    exit(3)
}

guard let recognizer = SFSpeechRecognizer(locale: Locale(identifier: "en-US")),
      recognizer.isAvailable else {
    fputs("Local speech recognition is unavailable.\n", stderr)
    exit(4)
}
let request = SFSpeechURLRecognitionRequest(url: file)
request.requiresOnDeviceRecognition = true
let finished = DispatchSemaphore(value: 0)
var transcript: String?
var recognitionError: Error?
let task = recognizer.recognitionTask(with: request) { result, error in
    if let result {
        transcript = result.bestTranscription.formattedString
        if result.isFinal { finished.signal() }
    }
    if let error {
        recognitionError = error
        finished.signal()
    }
}
if waitForCallback(finished, seconds: 30) == .timedOut {
    task.cancel()
    fputs("Speech recognition timed out.\n", stderr)
    exit(5)
}
if let recognitionError {
    fputs("Speech recognition failed: \(recognitionError)\n", stderr)
    exit(6)
}
report(transcript ?? "")
