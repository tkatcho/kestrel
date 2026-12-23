# crates/kestrel-transport — QUIC, MoQ & P2P Transport Rules

`kestrel-transport` owns `quinn` QUIC control/voice networking, `moq-net` / `moq-transport` isolated per-stream media tracks, WebTransport guest voice (M4), optional `iroh` P2P DMs (M4), and `InMemoryClientTransport`.

## Hard Rules
1. **Always keep `InMemoryClientTransport` green:** Headless unit tests in `kestrel-client-core` and `kestrel-server` rely on socket-free deterministic transport.
2. **Frame size caps are mandatory:** Length-prefixed QUIC control streams must enforce a strict maximum frame size (e.g., 1 MiB for JSON control frames) before allocating buffers to prevent OOM DoS.
3. **Never mix media and control head-of-line:** Control messages use bidirectional QUIC streams; voice packets use QUIC datagrams (M2); screen-share video streams use isolated per-stream `moq-net` / `moq-transport` tracks (M3).
4. **Cross-platform:** Must compile and pass loopback integration tests (`127.0.0.1:0`) on both Windows and Linux CI without requiring external network access or manual certs.
5. **No UI or SQLite dependencies:** Transport only moves frames, streams, and opaque bytes.
