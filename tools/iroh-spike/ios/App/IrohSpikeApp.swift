// The iroh spike on the iPhone: dial the Mac's table by its endpoint id, time the connection,
// 50 tool-call-sized round trips and a picture fetch, then reconnect after the app returns from
// the background, and log Wi-Fi/cellular changes. "Copy log" puts every line on the clipboard.
import Network
import SwiftUI
import UIKit

@main
struct IrohSpikeApp: App {
  var body: some Scene { WindowGroup { SpikeView() } }
}

/// Calls into the Rust static library (blocking), off the main thread, and decodes its JSON.
enum Spike {
  static func call(_ job: @escaping () -> UnsafeMutablePointer<CChar>?) async -> String {
    await Task.detached {
      guard let raw = job() else { return "null" }
      defer { spike_free(raw) }
      return String(cString: raw)
    }.value
  }
}

@MainActor
final class SpikeModel: ObservableObject {
  @Published var endpointId = ""
  @Published var artName = "pic.png"
  @Published var relayOnly = false
  @Published var log: [String] = []
  @Published var busy = false
  private var connected = false
  private var wentBackground = false
  private let monitor = NWPathMonitor()

  init() {
    monitor.pathUpdateHandler = { [weak self] path in
      let kind =
        path.usesInterfaceType(.wifi)
        ? "wifi" : path.usesInterfaceType(.cellular) ? "cellular" : "other"
      Task { @MainActor in
        self?.note("network: \(kind) \(path.status == .satisfied ? "up" : "down")")
        if self?.connected == true { await self?.path() }
      }
    }
    monitor.start(queue: DispatchQueue(label: "net"))
  }

  func note(_ line: String) {
    let stamp = Date().formatted(date: .omitted, time: .standard)
    log.append("\(stamp) \(line)")
  }

  func connect(_ why: String) async {
    busy = true
    defer { busy = false }
    let id = endpointId
    let relay = relayOnly
    let out = await Spike.call { spike_connect(id, 10, relay) }
    connected = !out.contains("\"error\"")
    note("connect (\(why)) \(out)")
  }

  func ping() async {
    busy = true
    defer { busy = false }
    note("ping \(await Spike.call { spike_ping(50) })")
  }

  func fetch() async {
    busy = true
    defer { busy = false }
    let name = artName
    note("fetch \(await Spike.call { spike_fetch(name) })")
  }

  func path() async { note("path \(await Spike.call { spike_path() })") }

  func runAll() async {
    await connect("run")
    guard connected else { return }
    await ping()
    await fetch()
  }

  func phase(_ phase: ScenePhase) async {
    switch phase {
    case .background:
      wentBackground = true
      note("app: background")
    case .active where wentBackground:
      wentBackground = false
      note("app: active again")
      if connected {
        await path()
        await connect("return from background")
        await ping()
      }
    default: break
    }
  }
}

struct SpikeView: View {
  @StateObject private var model = SpikeModel()
  @Environment(\.scenePhase) private var scenePhase

  var body: some View {
    NavigationStack {
      Form {
        Section("Table") {
          TextField("Endpoint id", text: $model.endpointId, axis: .vertical)
            .font(.caption.monospaced())
            .textInputAutocapitalization(.never)
            .autocorrectionDisabled()
          Button("Paste id") { model.endpointId = UIPasteboard.general.string ?? "" }
          TextField("Picture file", text: $model.artName)
            .textInputAutocapitalization(.never)
          Toggle("Relay only (as a cloud table)", isOn: $model.relayOnly)
        }
        Section("Run") {
          Button("Connect, ping 50, fetch") { Task { await model.runAll() } }
          Button("Ping 50") { Task { await model.ping() } }
          Button("Fetch picture") { Task { await model.fetch() } }
          Button("Path now") { Task { await model.path() } }
          Button("Copy log") { UIPasteboard.general.string = model.log.joined(separator: "\n") }
        }
        .disabled(model.busy)
        Section("Log") {
          ForEach(Array(model.log.enumerated().reversed()), id: \.offset) { _, line in
            Text(line).font(.caption2.monospaced()).textSelection(.enabled)
          }
        }
      }
      .navigationTitle("iroh spike")
    }
    .onChange(of: scenePhase) { _, phase in Task { await model.phase(phase) } }
  }
}
