# ZR Remotion (`v4.0.550-zr`) - Native ARM64 Remotion 4.0 Studio

**Ported Remotion 4.0 ARM64 engine for Android Bionic, native Rust MCP server (`<5 MB` RAM), and official Remotion skills** to build, preview live, and render programmatic **React & TypeScript videos at 60 FPS** directly on Android.

## Android ARM64 Architecture

On Android (`com.agy.zr`), installing desktop Remotion packages directly fails because:
1. Node reports `process.platform === "android"`, which blocks `@remotion/renderer` and `@remotion/cli`.
2. The native Rust compositor (`@remotion/compositor-linux-arm64-musl`) requires `/lib/ld-linux-aarch64.so.1` along with `libc.musl`, `libstdc++`, and `libz`.
3. Remotion attempts to download desktop Linux glibc Chrome Headless Shell, which crashes under Android SELinux.
4. Shared storage paths such as `/sdcard/Video` are mounted `noexec`, preventing binaries inside `node_modules` from executing.

**`zr-remotion` solves all four barriers automatically:**
- **Shared Engine at `$PREFIX/opt/remotion-engine`:** Avoids downloading `400 MB` per project and lets lightweight `<50 KB` projects live directly in `/sdcard/Video`.
- **Isolated `musl` ARM64 Micro-Runtime (`~2 MB`):** Runs Remotion 4.0's official Rust compositor and FFmpeg 7.1 (`remotionshm`) at native ARMv8.1-A speed.
- **Preload Bridge (`android-preload.cjs`):** Maps `android -> linux-arm64`, keeps `@esbuild/android-arm64`, and routes headless rendering to native ARM64 Chromium (`--no-sandbox --disable-gpu --disable-dev-shm-usage`).
- **Hardware MediaCodec:** Optionally encodes the final `.mp4` with `h264_mediacodec`.

## 10 Native Rust MCP Tools (`zr-remotion`)

| Tool | Function |
| :--- | :--- |
| `remotion_status` | Checks ARM64 engine health, Chromium, FFmpeg (`h264_mediacodec`), `musl` compositor, and active studio servers. |
| `remotion_setup` | One-step installer for `chromium`, `ffmpeg`, `remotion-engine`, and the `musl` ARM64 runtime. |
| `remotion_project_create` | Scaffolds lightweight React/TS projects (`saas_launch`, `apple_keynote`, `viral_reels_9_16`, `code_walkthrough`, `data_charts`). |
| `remotion_composition_write` | Writes `.tsx` scenes and registers `<Composition>` entries in `src/Root.tsx`. |
| `remotion_compositions_list` | Bundles and lists all registered compositions, dimensions, FPS, and `defaultProps`. |
| `remotion_still_render` | Renders an exact keyframe to `.png`/`.jpeg` in `<2 s` for fast visual QA. |
| `remotion_render_video` | Exports `.mp4`/`.webm`/`.gif` at 30/60 FPS with optional `gpu_mediacodec` acceleration. |
| `remotion_studio_server` | Starts, inspects, or stops **Remotion Studio** on `127.0.0.1:3100` and opens it in Android browser via `xdg-open`. |
| `remotion_captions_generate` | Generates word-by-word `@remotion/captions` data (plus optional TTS narration). |
| `remotion_cli_exec` | Runs any official `@remotion/cli` command through the Android ARM64 bridge. |
