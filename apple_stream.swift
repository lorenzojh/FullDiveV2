import Foundation
import Speech
import AVFoundation

func emit(_ kind: String, _ text: String = "") {
    if let data = try? JSONSerialization.data(withJSONObject: ["kind":kind,"text":text]), let line = String(data:data,encoding:.utf8) { print(line); fflush(stdout) }
}
let engine = AVAudioEngine()
var request: SFSpeechAudioBufferRecognitionRequest?
var task: SFSpeechRecognitionTask?
var generation = 0
var lastVoice = Date.distantPast
var lastChange = Date.distantPast
var started = Date()
var transcript = ""
var restarting = false
let recognizer = SFSpeechRecognizer(locale: Locale(identifier:"en-US"))
func start() {
    generation += 1
    let g = generation
    task?.cancel()
    let r = SFSpeechAudioBufferRecognitionRequest()
    r.requiresOnDeviceRecognition = true
    r.shouldReportPartialResults = true
    request = r
    transcript = ""; started = Date(); lastVoice = Date(); lastChange = Date()
    task = recognizer?.recognitionTask(with:r) { result,error in
        DispatchQueue.main.async {
            guard g == generation else { return }
            if let result = result {
                let text = result.bestTranscription.formattedString
                if text != transcript { transcript = text; lastChange = Date(); emit("partial",text) }
                if result.isFinal { finish() ; return }
            }
            if let error = error { emit("error",error.localizedDescription); generation += 1; request = nil; restarting = true; DispatchQueue.main.asyncAfter(deadline:.now()+1) { restarting = false; start() } }
        }
    }
}
func silenceTolerance(_ text: String) -> Double {
    let t = text.lowercased().trimmingCharacters(in: .punctuationCharacters.union(.whitespacesAndNewlines))
    if t.range(of: "(^| )(and|then|for|to|the|a|in|on)$", options: .regularExpression) != nil || ["open", "open up", "type", "search", "click", "press", "switch", "enter"].contains(t) { return 1.8 }
    if t.range(of: "^(type|enter|search|look up|find) ", options: .regularExpression) != nil { return 1.2 }
    if ["scroll down", "scroll up", "close this tab", "next tab", "previous tab", "hit return", "reload", "zoom in", "zoom out", "cancel", "stop listening"].contains(t) { return 0.55 }
    return 0.85
}
func finish() {
    if !transcript.isEmpty { emit("final",transcript) }
    start()
}
func run() {
    guard let rec = recognizer, rec.supportsOnDeviceRecognition else { emit("fatal","On-device recognition unavailable"); exit(4) }
    let input = engine.inputNode
    let format = input.outputFormat(forBus:0)
    guard format.sampleRate > 0, format.channelCount > 0 else { emit("fatal","No microphone input"); exit(5) }
    input.installTap(onBus:0,bufferSize:1024,format:format) { buffer,_ in
        // Copy the buffer before crossing queues; the audio engine owns its original memory.
        guard let copy = AVAudioPCMBuffer(pcmFormat:buffer.format,frameCapacity:buffer.frameLength) else { return }
        copy.frameLength = buffer.frameLength
        let src = UnsafeMutableAudioBufferListPointer(buffer.mutableAudioBufferList)
        let dst = UnsafeMutableAudioBufferListPointer(copy.mutableAudioBufferList)
        for i in 0..<min(src.count,dst.count) { if let a=src[i].mData, let b=dst[i].mData { memcpy(b,a,Int(src[i].mDataByteSize)) } }
        var rms: Float = 0
        if let samples = buffer.floatChannelData?[0], buffer.frameLength > 0 { for i in 0..<Int(buffer.frameLength) { rms += samples[i]*samples[i] }; rms = sqrt(rms/Float(buffer.frameLength)) }
        let voiced = rms > 0.008
        DispatchQueue.main.async { if voiced { lastVoice = Date() }; request?.append(copy) }
    }
    do { try engine.start() } catch { emit("fatal",error.localizedDescription); exit(6) }
    start(); emit("ready")
    Timer.scheduledTimer(withTimeInterval:0.05,repeats:true) { _ in
        guard !restarting else { return }
        let now = Date()
        if !transcript.isEmpty && now.timeIntervalSince(lastVoice)>silenceTolerance(transcript) && now.timeIntervalSince(lastChange)>0.35 { finish() }
        else if now.timeIntervalSince(started)>45 && now.timeIntervalSince(lastVoice)>0.6 { finish() }
    }
}
SFSpeechRecognizer.requestAuthorization { state in
    DispatchQueue.main.async {
        guard state == .authorized else { emit("fatal","Speech permission denied"); exit(3) }
        AVCaptureDevice.requestAccess(for:.audio) { granted in DispatchQueue.main.async { if granted { run() } else { emit("fatal","Microphone permission denied"); exit(3) } } }
    }
}
RunLoop.main.run()
