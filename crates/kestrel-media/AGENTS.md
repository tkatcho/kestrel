# crates/kestrel-media — Capture, Codecs & Audio Pipeline Rules

`kestrel-media` owns Windows-first DXGI/WGC screen capture, hardware/software video codecs (NVENC/AMF/QSV + fallback), and WASAPI + Opus FEC/PLC + AEC + denoise audio.

## Hard Rules
1. **Probe-first workflow:** Before wiring any new OS capture, GPU codec, or WASAPI pipeline into the app, build a standalone `<150`-line binary under `crates/kestrel-media/examples/` so hardware behavior can be verified in isolation.
2. **CI-safe by default:** GitHub Actions runners have no GPU, display, or microphone. Every pipeline MUST provide a deterministic software/synthetic test implementation (e.g., synthetic BGRA bars / sine-wave PCM) so `cargo test -p kestrel-media` passes headless on Windows and Linux.
3. **Isolate `unsafe` FFI:** Workspace sets `unsafe_code = "deny"`. Only isolate COM/DXGI/WASAPI/FFI inside narrow internal wrapper modules (`src/win_ffi/...`) with `#[allow(unsafe_code)]`, a `// SAFETY:` comment on every `unsafe` block, and a safe Rust API exposed to the rest of the crate.
4. **Never run capture/encode/decode on Tokio workers:** Spawn dedicated OS threads (`std::thread::Builder`) with bounded channels so dropped frames degrade gracefully instead of building latency.
5. **Always respect `negotiate_video_codec`:** Hardware AV1 -> HEVC -> H.264 -> software H.264 fallback.
