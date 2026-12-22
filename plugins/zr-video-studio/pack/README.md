# ZR Video 3D (`v3.0.3-zr`) - Native Rust ARM64 + Headless Blender 5.0

**`zr-video-studio` (`v3.0.3-zr`)** is a native **ARM64 Rust (`-O3`, `LTO`, `LSE`)** MCP server and CLI for **Antigravity ZR for Android**. It combines GPU-accelerated 2D video editing (`h264_mediacodec`), native **48 kHz stereo Rust music and SFX synthesis**, and real 3D animation with **Headless Blender 5.0.0 (`Cycles` + `OpenImageDenoise`)** via `ld-musl-aarch64.so.1` without root, X11, or `proot`.

## Key Highlights in v3.0 (Rust + Blender 3D Edition)

1. **100% Native ARM64 Rust MCP & CLI Binary (`mcp/bin/zr-video-mcp`):**
   - Instant startup (`<1 ms`, `<4 MB` RAM), zero external crate dependencies, compiled with hardware `+lse` atomics.
2. **Real 3D Engine with Headless Blender 5.0.0 (`blender_status`, `blender_setup`, `blender_render_scene`):**
   - Runs real `import bpy, bmesh` with **Cycles** raytracing and **Intel OpenImageDenoise (`2.3.3`)** directly on ARM64 CPU cores.
   - **Built-in 3D Presets:**
     - `"voxel_coder_laptop"`: Beveled 3D studio laptop with individual keys, emissive screen synced to code/chat video, and articulated 3D voxel mascot with glowing eyes and glitch dissolve.
     - `"voxel_backrooms_loop"`: Yellow 3D Backrooms maze with `retry()` wallpaper, overhead fluorescent lights, extruded 3D text (`ATTEMPT 44`), `CONTEXT` bar, ghost clones, and glowing `break;` portal.
     - `"studio_pedestal_3d"` and `"custom_bpy"` (arbitrary Python `bpy` scripts plus `.glb` / `.blend` export).
3. **Animated Code, Terminal & AI Chat Screens (`video_render_code_screen`):**
   - Renders syntax-highlighted editor windows, `$ run tests -> Attempt 31 -> Thinking...` loops, and animated chat bubbles for standalone clips or projection onto the 3D laptop screen in Blender.
4. **Native Rust Audio & SFX Studio (`audio_studio_generate`):**
   - Synthesizes 6 royalty-free music styles (including `"dark_synth_slowed"`) and 6 procedural stereo SFX (`"mech_typing"`, `"error_buzz"`, `"white_glitch"`, `"portal_flash"`, `"success_chime"`, `"footsteps"`), plus character voice effects (`"cute_voxel_bot"`, `"backrooms_echo"`, `"deep_ai"`).

## 12 Included MCP Tools

1. `video_environment_status`: Rust diagnostics for ARM64, GPU `h264_mediacodec`, Blender 5.0, fonts, and media tools.
2. `blender_status`: Checks Headless Blender 5.0, OpenImageDenoise, free RAM, and available 3D presets.
3. `blender_setup`: On-demand installer for Blender 5.0 ARM64 into `$PREFIX/opt/blender-rootfs`.
4. `blender_render_scene`: 3D scene builder and renderer (`preview_stills` for visual self-verification, GPU `animation` MP4, and `model_only` `.glb`/`.blend`).
5. `video_render_code_screen`: Animated syntax-highlighted code, terminal retry loops, and AI chat dialogue screens.
6. `audio_studio_generate`: Rust music and SFX synthesis plus timed character dialogue with DSP and captions.
7. `video_probe_and_scenes`: Fast scene detection (`scdet`), silence detection, and freeze-frame inspection.
8. `video_smart_autocut`: Automatic dead-air and silence removal.
9. `video_universal_edit`: Multi-format editor (`16:9`, `9:16`, `2:3`, `1:1`, `4:5`, `source`) with `xfade` transitions, color grading, split-screen, facecam PiP, and subtitles.
10. `video_utility_ops`: Mic cleanup to `-16 LUFS`, WhatsApp compression, thumbnails, audio extraction, and GIFs.
11. `video_keynote_trailer`: 60 FPS Keynote trailers with titanium device frames and optical gradients.
12. `video_render_viral_tiktok`: Fast short-form renderer with zoom punches and `.ass` subtitles.
