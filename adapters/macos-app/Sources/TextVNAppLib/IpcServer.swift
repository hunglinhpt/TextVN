// SPDX-License-Identifier: GPL-3.0-or-later
// IpcServer.swift — Unix domain socket IPC server for TextVN macOS (P2-4 §2, schemas/ipc.v1.md)

import Foundation

public protocol IpcServerDelegate: AnyObject {
    func ipcServer(_ server: IpcServer, didToggleViEn appID: String, enabled: Bool)
    func ipcServer(_ server: IpcServer, didReceiveCrashReport code: UInt32, count: UInt32)
    func ipcServerDidToggleMath(_ server: IpcServer)
    func ipcServerDidCycleMathMode(_ server: IpcServer)
}

public extension IpcServerDelegate {
    func ipcServerDidToggleMath(_ server: IpcServer) {}
    func ipcServerDidCycleMathMode(_ server: IpcServer) {}
}

public final class IpcServer {
    public static let shared = IpcServer()
    public static let maxFrameLength: Int = 65_536
    /// `app_id` toàn cục — cùng quy ước với IMK (`IpcMessage.globalAppID`) và
    /// Windows TSF (`GLOBAL_KEY`) (review R3 F3-1).
    public static let globalAppID = "*"
    /// Khoá kill-switch Trợ lý ngữ pháp trong map `state` (D20) — CÙNG khoá
    /// với Windows TSF (`states["assist"]`) và Linux (`state.json` →
    /// `assist_enabled`). Adapter đọc khoá này để tắt assist trong 1 bước.
    public static let assistAppID = "assist"
    /// Version gửi trong `Hello`/`Snapshot` — đọc từ Info.plist của TextVN.app,
    /// fallback hằng khi chạy trong swift test (R2 finding 2).
    public static let serverVersion: String =
        Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String
        ?? "0.2.130"

    public weak var delegate: IpcServerDelegate?

    public private(set) var isRunning: Bool = false
    public private(set) var connectedClientsCount: Int = 0

    private let socketURL: URL
    private var listenFd: Int32 = -1
    private let queue = DispatchQueue(label: "vn.textvn.ipc.server", qos: .userInitiated)
    private var listenSource: DispatchSourceRead?
    private var clientSources: [Int32: DispatchSourceRead] = [:]
    private var clientBuffers: [Int32: Data] = [:]
    private var subscribers: Set<Int32> = []

    private let startTime: Date = Date()
    private var configVersion: UInt64 = 1
    private var appStates: [String: Bool] = [:]
    /// Kill-switch Trợ lý ngữ pháp (D20) — nguồn sự thật RIÊNG, KHÔNG nhét vào
    /// `appStates` (đó là map `app_id → bật/tắt tiếng Việt`).
    ///
    /// Mặc định **BẬT** ở tầng protocol: macOS CHƯA có menu kill-switch
    /// (ui-spec §8: tray kill-switch chỉ Windows/Linux) nên không có nơi lưu
    /// trạng thái tắt; assist thật vẫn do `config.assist.mode` quyết định
    /// (mặc định `"off"` — D20). Server có thể tắt bằng `ToggleAssist`
    /// (client→server) hoặc `setAssistEnabled` (app UI) → mọi IMK nhận
    /// `StateUpdate { app_id: "assist" }` và ngừng kiểm tra ngay.
    private var assistEnabled: Bool = true

    public init(socketURL: URL? = nil) {
        if let custom = socketURL {
            self.socketURL = custom
        } else {
            let appSupport = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first!
            let textvnDir = appSupport.appendingPathComponent("TextVN", isDirectory: true)
            self.socketURL = textvnDir.appendingPathComponent("ipc.sock")
        }
    }

    public static func defaultSocketURL() -> URL {
        let appSupport = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first!
        return appSupport.appendingPathComponent("TextVN", isDirectory: true).appendingPathComponent("ipc.sock")
    }

    // MARK: - Frame Encoding & Decoding Helpers

    public static func encodeFrame(_ json: [String: Any]) -> Data? {
        guard let data = try? JSONSerialization.data(withJSONObject: json) else { return nil }
        guard data.count <= maxFrameLength else { return nil }

        var frame = Data()
        var len = UInt32(data.count).littleEndian
        frame.append(Data(bytes: &len, count: MemoryLayout<UInt32>.size))
        frame.append(data)
        return frame
    }

    public static func parseFrames(from buffer: inout Data) -> [[String: Any]] {
        parseFramesChecked(from: &buffer).messages
    }

    /// Tách frame + báo protocol violation (length sai, JSON không phải object,
    /// thiếu `type`). `violation == true` → caller PHẢI đóng kết nối, mirror
    /// `IpcClient` (ipc.v1.md; review R3 F3-3). Các message hợp lệ đứng trước
    /// frame lỗi vẫn được trả về theo thứ tự.
    public static func parseFramesChecked(from buffer: inout Data)
        -> (messages: [[String: Any]], violation: Bool)
    {
        var messages: [[String: Any]] = []

        while buffer.count >= 4 {
            let length = buffer.prefix(4).withUnsafeBytes { $0.loadUnaligned(fromByteOffset: 0, as: UInt32.self) }.littleEndian
            let totalLength = 4 + Int(length)

            if length == 0 || length > UInt32(maxFrameLength) {
                buffer.removeAll()
                return (messages, true)
            }

            guard buffer.count >= totalLength else { break }
            let payload = buffer.subdata(in: 4..<totalLength)
            buffer.removeSubrange(0..<totalLength)

            guard let json = (try? JSONSerialization.jsonObject(with: payload)) as? [String: Any],
                  json["type"] is String else {
                buffer.removeAll()
                return (messages, true)
            }
            messages.append(json)
        }

        return (messages, false)
    }

    // MARK: - Server Lifecycle

    public func start() throws {
        try queue.sync {
            guard !isRunning else { return }

            let dir = socketURL.deletingLastPathComponent()
            try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true, attributes: [
                .posixPermissions: 0o700
            ])
            // `attributes` chỉ áp khi TẠO MỚI — dir có sẵn với quyền rộng hơn cũng
            // phải về 0700 (review R3 F3-17).
            chmod(dir.path, 0o700)
            let pathBytes = Array(socketURL.path.utf8)
            guard pathBytes.count < MemoryLayout.size(ofValue: sockaddr_un().sun_path) else {
                throw NSError(domain: "TextVN", code: -1,
                              userInfo: [NSLocalizedDescriptionKey: "Socket path too long"])
            }

            // A second app instance must not unlink the live server's socket.
            // Never remove a regular file or symlink at this path either.
            if FileManager.default.fileExists(atPath: socketURL.path) {
                var info = stat()
                guard lstat(socketURL.path, &info) == 0,
                      (info.st_mode & mode_t(S_IFMT)) == mode_t(S_IFSOCK) else {
                    throw NSError(domain: "TextVN", code: -2,
                                  userInfo: [NSLocalizedDescriptionKey: "IPC path is not a socket"])
                }
                let probe = socket(AF_UNIX, SOCK_STREAM, 0)
                guard probe >= 0 else {
                    throw NSError(domain: NSPOSIXErrorDomain, code: Int(errno),
                                  userInfo: [NSLocalizedDescriptionKey: "Cannot inspect IPC socket"])
                }
                do {
                    var probeAddr = sockaddr_un()
                    probeAddr.sun_family = sa_family_t(AF_UNIX)
                    withUnsafeMutableBytes(of: &probeAddr.sun_path) { dst in
                        dst.copyBytes(from: pathBytes)
                    }
                    let connected = withUnsafePointer(to: &probeAddr) { ptr in
                        ptr.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                            connect(probe, sa, socklen_t(MemoryLayout<sockaddr_un>.size)) == 0
                        }
                    }
                    let probeError = errno
                    close(probe)
                    if connected {
                        throw NSError(domain: "TextVN", code: -3,
                                      userInfo: [NSLocalizedDescriptionKey: "IPC server already running"])
                    }
                    guard probeError == ECONNREFUSED || probeError == ENOENT else {
                        throw NSError(domain: NSPOSIXErrorDomain, code: Int(probeError),
                                      userInfo: [NSLocalizedDescriptionKey: "Cannot verify stale IPC socket"])
                    }
                }
                try? FileManager.default.removeItem(at: socketURL)
            }

            let fd = socket(AF_UNIX, SOCK_STREAM, 0)
            guard fd >= 0 else {
                throw NSError(domain: NSPOSIXErrorDomain, code: Int(errno), userInfo: [NSLocalizedDescriptionKey: "Failed to create socket"])
            }

            // Set non-blocking
            let flags = fcntl(fd, F_GETFL, 0)
            _ = fcntl(fd, F_SETFL, flags | O_NONBLOCK)

            var addr = sockaddr_un()
            addr.sun_family = sa_family_t(AF_UNIX)
            withUnsafeMutableBytes(of: &addr.sun_path) { dst in
                dst.copyBytes(from: pathBytes)
            }

            let len = socklen_t(MemoryLayout<sockaddr_un>.size)
            let bindResult = withUnsafePointer(to: &addr) { ptr in
                ptr.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                    bind(fd, sa, len)
                }
            }

            guard bindResult == 0 else {
                close(fd)
                throw NSError(domain: NSPOSIXErrorDomain, code: Int(errno), userInfo: [NSLocalizedDescriptionKey: "Failed to bind socket"])
            }

            chmod(socketURL.path, 0o600)

            guard listen(fd, 16) == 0 else {
                close(fd)
                throw NSError(domain: NSPOSIXErrorDomain, code: Int(errno), userInfo: [NSLocalizedDescriptionKey: "Failed to listen on socket"])
            }

            listenFd = fd
            isRunning = true

            let source = DispatchSource.makeReadSource(fileDescriptor: fd, queue: queue)
            source.setEventHandler { [weak self] in
                self?.acceptIncomingConnections()
            }
            source.setCancelHandler {
                close(fd)
            }
            source.resume()
            listenSource = source
        }
    }

    public func stop() {
        queue.sync {
            guard isRunning else { return }
            isRunning = false

            listenSource?.cancel()
            listenSource = nil
            listenFd = -1

            for (_, source) in clientSources {
                source.cancel()
            }
            clientSources.removeAll()
            clientBuffers.removeAll()
            subscribers.removeAll()
            connectedClientsCount = 0

            try? FileManager.default.removeItem(at: socketURL)
        }
    }

    // MARK: - Connection Handling

    private func acceptIncomingConnections() {
        while true {
            var clientAddr = sockaddr_un()
            var clientLen = socklen_t(MemoryLayout<sockaddr_un>.size)
            let clientFd = withUnsafeMutablePointer(to: &clientAddr) { ptr in
                ptr.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                    accept(listenFd, sa, &clientLen)
                }
            }

            guard clientFd >= 0 else { break }

            // Transport auth (ipc.v1.md, P2-4 §2): chỉ nhận peer cùng uid. Socket
            // 0600 đã chặn cross-user; getpeereid là lớp thứ hai (review R3 F3-9).
            var peerUID: uid_t = 0
            var peerGID: gid_t = 0
            guard getpeereid(clientFd, &peerUID, &peerGID) == 0, peerUID == getuid() else {
                NSLog("[TextVN] IPC: từ chối peer khác uid user hiện tại")
                close(clientFd)
                continue
            }

            var noSigPipe: Int32 = 1
            guard setsockopt(clientFd, SOL_SOCKET, SO_NOSIGPIPE, &noSigPipe,
                             socklen_t(MemoryLayout<Int32>.size)) == 0 else {
                close(clientFd)
                continue
            }

            let flags = fcntl(clientFd, F_GETFL, 0)
            _ = fcntl(clientFd, F_SETFL, flags | O_NONBLOCK)

            let clientSource = DispatchSource.makeReadSource(fileDescriptor: clientFd, queue: queue)
            clientBuffers[clientFd] = Data()

            clientSource.setEventHandler { [weak self] in
                self?.readClientData(clientFd)
            }
            clientSource.setCancelHandler { [weak self] in
                close(clientFd)
                self?.clientBuffers.removeValue(forKey: clientFd)
                self?.subscribers.remove(clientFd)
                self?.connectedClientsCount = self?.clientSources.count ?? 0
            }

            clientSources[clientFd] = clientSource
            connectedClientsCount = clientSources.count
            clientSource.resume()
        }
    }

    private func readClientData(_ cfd: Int32) {
        var buf = [UInt8](repeating: 0, count: 4096)
        let bytesRead = read(cfd, &buf, buf.count)

        if bytesRead > 0 {
            clientBuffers[cfd]?.append(buf, count: bytesRead)
            if var clientBuffer = clientBuffers[cfd] {
                let (msgs, violation) = Self.parseFramesChecked(from: &clientBuffer)
                clientBuffers[cfd] = clientBuffer
                for msg in msgs {
                    // Message trước có thể đã làm đóng client (violation/short write).
                    guard clientSources[cfd] != nil else { return }
                    handleClientMessage(msg, from: cfd)
                }
                if violation, clientSources[cfd] != nil {
                    protocolViolation(cfd, "frame")
                }
            }
        } else if bytesRead < 0 && errno == EINTR {
            // Vòng 40 (audit macOS LOW-1): đọc bị ngắt bởi signal — client
            // còn sống, đợi lần poll sau, KHÔNG ngắt kết nối oan (khớp nhánh
            // EINTR của IpcClient.swift).
            return
        } else if bytesRead == 0 || (bytesRead < 0 && errno != EAGAIN && errno != EWOULDBLOCK) {
            closeClient(cfd)
        }
    }

    private func closeClient(_ cfd: Int32) {
        if let source = clientSources.removeValue(forKey: cfd) {
            source.cancel()
        }
        clientBuffers.removeValue(forKey: cfd)
        subscribers.remove(cfd)
        connectedClientsCount = clientSources.count
    }

    // MARK: - Protocol Message Handling

    /// Chuẩn hoá `app_id` toàn cục: IMK bản cũ (còn chạy tới khi logout sau khi
    /// nâng cấp) gửi `""` — quy về `"*"` để chỉ còn MỘT quy ước (review R3 F3-1).
    static func normalizedAppID(_ appID: String) -> String {
        appID.isEmpty ? globalAppID : appID
    }

    /// B8: app_id hợp lệ để lưu `appStates` — chặn flood cùng-uid làm phình RAM
    /// (và Snapshot vượt 64KB → encodeFrame nil → client thật không nhận Snapshot).
    /// Chấp nhận bundle-id/lowercase/dot/dash/gạch dưới; cap 256 ký tự (giống
    /// giới hạn app_id phía FFI), cap tổng số mục.
    /// Vòng 40 (audit macOS LOW-6): 256 mục × app_id 256 byte ≈ 70KB VƯỢT
    /// maxFrameLength 65536 → encodeFrame trả nil → Snapshot bị drop IM
    /// LẶNG. Hạ cap còn 200 mục (200×256 = 51.2KB + khung header < 64KB).
    static let maxAppIDLength = 256
    static let maxAppStateEntries = 200

    static func isValidAppID(_ appID: String) -> Bool {
        guard appID.count <= maxAppIDLength, !appID.isEmpty else { return false }
        return appID.allSatisfy { ch in
            ch.isLetter || ch.isNumber || ch == "." || ch == "-" || ch == "_" || ch == "*"
        }
    }

    /// Trạng thái per-app đã biết (menu bar đọc để hiển thị check — F3-8).
    public func appState(for appID: String) -> Bool? {
        queue.sync { appStates[Self.normalizedAppID(appID)] }
    }

    /// Ảnh chụp toàn bộ state per-app (test + chẩn đoán).
    public func appStatesSnapshot() -> [String: Bool] {
        queue.sync { appStates }
    }

    // MARK: - Kill-switch Trợ lý ngữ pháp (D20)

    /// State gửi trong `Snapshot` — map `app_id → enabled` **+ khoá
    /// `assist`** (kill-switch D20). Windows luôn có khoá `assist` trong
    /// Snapshot ⇒ adapter macOS đọc được kill-switch ngay từ snapshot đầu.
    /// Hàm thuần (test được không cần socket).
    public static func snapshotState(
        appStates: [String: Bool],
        assistEnabled: Bool
    ) -> [String: Bool] {
        var state = appStates
        state[assistAppID] = assistEnabled
        return state
    }

    /// Trạng thái kill-switch hiện tại (đọc từ main thread — KHÔNG gọi từ
    /// queue của server).
    public func isAssistEnabled() -> Bool {
        queue.sync { assistEnabled }
    }

    /// Bật/tắt kill-switch Trợ lý ngữ pháp (D20) + broadcast
    /// `StateUpdate { app_id: "assist" }` cho mọi client đã Subscribe.
    /// Đây là nguồn sự thật duy nhất trên macOS (chưa có `state.json` như
    /// Windows/Linux) — dùng bởi app UI hoặc `ToggleAssist` từ client.
    public func setAssistEnabled(_ enabled: Bool) {
        queue.async { [weak self] in
            self?.applyAssistEnabled(enabled, version: nil)
        }
    }

    /// Đổi kill-switch (chạy trên queue của server) + broadcast cho client.
    private func applyAssistEnabled(_ enabled: Bool, version: UInt64?) {
        guard assistEnabled != enabled else { return }
        assistEnabled = enabled
        let msg: [String: Any] = [
            "type": "StateUpdate",
            "app_id": Self.assistAppID,
            "enabled": enabled,
            "version": version ?? configVersion,
        ]
        for subFd in Array(subscribers) {
            sendFrame(msg, to: subFd)
        }
    }

    // MARK: - Parse message assist (client→server)

    /// Kết quả parse message assist — CHỈ chứa SỐ, **không** chứa nội dung
    /// `message`/`suggestions` (có thể chứa từ của câu người dùng — S2/D8,
    /// `schemas/ipc.v1.md` §Privacy). Kiểu enum ⇒ không thể rò text ra log.
    public enum AssistMessageOutcome: Equatable {
        /// `AssistReport` hợp lệ — server trả `Ack` (KHÔNG đóng kết nối).
        case assistReport(issueCount: Int, autoFixed: UInt32)
        /// `ToggleAssist` hợp lệ — server áp kill-switch + trả `Ack`.
        case toggleAssist(enabled: Bool)
        /// Sai kiểu field ⇒ protocol violation (đóng kết nối, ipc.v1.md).
        case violation(reason: String)
    }

    /// Parse `AssistReport` / `ToggleAssist` — hàm thuần, test được không cần
    /// socket. TUYỆT ĐỐI không trả về nội dung issue (chỉ số lỗi + số tự sửa).
    public static func parseAssistMessage(
        type: String,
        msg: [String: Any]
    ) -> AssistMessageOutcome {
        switch type {
        case "AssistReport":
            var issueCount = 0
            if let raw = msg["issues"] {
                guard let arr = raw as? [[String: Any]] else {
                    return .violation(reason: "AssistReport issues sai kiểu")
                }
                issueCount = arr.count
            }
            var autoFixed: UInt32 = 0
            if let raw = msg["auto_fixed"] {
                guard let v = uint32Value(raw) else {
                    return .violation(reason: "AssistReport auto_fixed sai kiểu")
                }
                autoFixed = v
            }
            return .assistReport(issueCount: issueCount, autoFixed: autoFixed)
        case "ToggleAssist":
            guard let enabled = msg["enabled"] as? Bool else {
                return .violation(reason: "ToggleAssist thiếu/sai field enabled")
            }
            return .toggleAssist(enabled: enabled)
        default:
            return .violation(reason: "type lạ \(type)")
        }
    }

    /// Đọc số nguyên không dương từ JSON (`NSNumber`) — chỉ nhận giá trị NGUYÊN
    /// trong `[0, UInt32.max]`; sai kiểu ⇒ `nil` ⇒ protocol violation.
    public static func uint32Value(_ any: Any) -> UInt32? {
        guard let n = any as? NSNumber else { return nil }
        let d = n.doubleValue
        guard d >= 0, d <= Double(UInt32.max), d.rounded(.towardZero) == d else { return nil }
        return UInt32(d)
    }

    /// Payload `Snapshot` đúng bảng v1 đóng — không field thừa (review R3 F3-12).
    static func snapshotMessage(configVersion: UInt64, state: [String: Bool]) -> [String: Any] {
        [
            "type": "Snapshot",
            "config_version": configVersion,
            "state": state.filter { !$0.key.isEmpty },
            // CR-34: số như `textvn-ipc` (u32) — chuỗi "1.0" làm client Rust từ chối frame.
            "appdb_version": 1,
            "channel": "stable",
        ]
    }

    /// ipc.v1.md: violation → đóng kết nối, không retry (review R3 F3-3).
    private func protocolViolation(_ cfd: Int32, _ reason: String) {
        NSLog("[TextVN] IPC protocol violation (%@) — đóng kết nối", reason)
        closeClient(cfd)
    }

    private func handleClientMessage(_ msg: [String: Any], from cfd: Int32) {
        guard let type = msg["type"] as? String else {
            protocolViolation(cfd, "thiếu type")
            return
        }

        switch type {
        case "Hello":
            sendFrame(["type": "Ack"], to: cfd)
        case "GetSnapshot":
            sendFrame(
                Self.snapshotMessage(
                    configVersion: configVersion,
                    state: Self.snapshotState(
                        appStates: appStates, assistEnabled: assistEnabled)
                ),
                to: cfd
            )
        case "Subscribe":
            subscribers.insert(cfd)
            sendFrame(["type": "Ack"], to: cfd)
        case "ToggleViEn":
            guard let rawAppID = msg["app_id"] as? String, let enabled = msg["enabled"] as? Bool else {
                protocolViolation(cfd, "ToggleViEn sai field")
                return
            }
            let appID = Self.normalizedAppID(rawAppID)
            // B8: từ chối app_id quá dài/ký tự lạ, và cap tổng số mục — flood
            // cùng-uid không làm appStates tăng vô hạn (Snapshot vượt 64KB).
            guard Self.isValidAppID(appID) else {
                protocolViolation(cfd, "ToggleViEn app_id không hợp lệ")
                return
            }
            if appStates[appID] == nil {
                guard appStates.count < Self.maxAppStateEntries else {
                    protocolViolation(cfd, "appStates đầy (\(Self.maxAppStateEntries))")
                    return
                }
            }
            appStates[appID] = enabled
            DispatchQueue.main.async { [weak self] in
                guard let self = self else { return }
                self.delegate?.ipcServer(self, didToggleViEn: appID, enabled: enabled)
            }
            broadcastStateUpdate(appID: appID, enabled: enabled, version: configVersion)
        case "Ping":
            let uptime = UInt64(Date().timeIntervalSince(startTime) * 1000)
            sendFrame(["type": "Pong", "uptime_ms": uptime], to: cfd)
        case "CrashReport":
            let code = (msg["code"] as? UInt32) ?? 0
            let count = (msg["count"] as? UInt32) ?? 0
            DispatchQueue.main.async { [weak self] in
                guard let self = self else { return }
                self.delegate?.ipcServer(self, didReceiveCrashReport: code, count: count)
            }
            sendFrame(["type": "Ack"], to: cfd)
        case "ToggleMath":
            DispatchQueue.main.async { [weak self] in
                guard let self = self else { return }
                self.delegate?.ipcServerDidToggleMath(self)
            }
            sendFrame(["type": "Ack"], to: cfd)
        case "CycleMathMode":
            DispatchQueue.main.async { [weak self] in
                guard let self = self else { return }
                self.delegate?.ipcServerDidCycleMathMode(self)
            }
            sendFrame(["type": "Ack"], to: cfd)
        case "AssistReport", "ToggleAssist":
            // Q-4: IMK gửi `AssistReport` khi assist hiện gợi ý/tự sửa. Trước
            // đây không có case ⇒ rơi vào `default:` ⇒ protocolViolation ⇒ ĐÓNG
            // kết nối IPC mỗi lần assist báo (mất toggle V/E + kill-switch).
            // Nay: parse + `Ack` ⇒ kênh IPC giữ nguyên.
            switch Self.parseAssistMessage(type: type, msg: msg) {
            case let .assistReport(issueCount, autoFixed):
                // S2/D8: chỉ log SỐ lỗi — TUYỆT ĐỐI KHÔNG log nội dung
                // `message`/`suggestions` (có thể chứa từ của câu người dùng).
                NSLog("[TextVN] IPC assist report: %ld issue(s), %u auto-fixed",
                      issueCount, autoFixed)
                sendFrame(["type": "Ack"], to: cfd)
            case let .toggleAssist(enabled):
                // Kill-switch D20 — áp + broadcast cho mọi client đã Subscribe.
                applyAssistEnabled(enabled, version: configVersion)
                sendFrame(["type": "Ack"], to: cfd)
            case let .violation(reason):
                protocolViolation(cfd, reason)
            }
        default:
            // Danh sách v1 đóng: type lạ = violation (review R3 F3-3).
            protocolViolation(cfd, "type lạ \(type)")
        }
    }

    private func sendFrame(_ json: [String: Any], to cfd: Int32) {
        guard let frame = Self.encodeFrame(json) else { return }
        let written = frame.withUnsafeBytes { ptr -> Int in
            guard let base = ptr.baseAddress else { return -1 }
            return write(cfd, base, ptr.count)
        }
        // A short write leaves a truncated frame. Drop this client instead of
        // sending another frame on a corrupted stream; it will reconnect.
        if written != frame.count {
            closeClient(cfd)
        }
    }

    // MARK: - Outgoing Broadcasts

    public func broadcastConfigReload(version: UInt64) {
        queue.async { [weak self] in
            guard let self = self else { return }
            self.configVersion = version
            let msg: [String: Any] = [
                "type": "ConfigReload",
                "version": version
            ]
            for subFd in Array(self.subscribers) {
                self.sendFrame(msg, to: subFd)
            }
        }
    }

    public func broadcastStateUpdate(appID: String, enabled: Bool, version: UInt64) {
        queue.async { [weak self] in
            guard let self = self else { return }
            let key = Self.normalizedAppID(appID)
            // "assist" là kill-switch (D20) — nguồn sự thật RIÊNG, KHÔNG nhét
            // vào `appStates` (map `app_id → bật/tắt tiếng Việt`).
            if key == Self.assistAppID {
                self.applyAssistEnabled(enabled, version: version)
                return
            }
            self.appStates[key] = enabled
            let msg: [String: Any] = [
                "type": "StateUpdate",
                "app_id": key,
                "enabled": enabled,
                "version": version
            ]
            for subFd in Array(self.subscribers) {
                self.sendFrame(msg, to: subFd)
            }
        }
    }
}
