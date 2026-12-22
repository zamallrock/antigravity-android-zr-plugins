---
name: zr-video-studio
description: Universal native Android ARM64 2D video editing and 3D animation studio with Headless Blender 5.0 (v3.0): 3D voxel characters, Backrooms scenes, and custom bpy with Cycles + OpenImageDenoise, animated code/chat screens, 16:9 YouTube, Vlogs, Podcasts, 2:3/9:16 Reels/TikToks, and 60 FPS Keynote trailers with GPU h264_mediacodec and character voices + SFX.
---

# ZR Video Studio 3D v3.0 - Universal 2D & Headless Blender 5.0 3D Studio for Android ARM64

This plugin turns **Antigravity ZR for Android (ARM64 Bionic + Bare-Metal `ld-musl`)** into a full **2D video editing and procedural 3D animation studio powered by Headless Blender 5.0 (`Cycles` + `OpenImageDenoise`)** with GPU `h264_mediacodec` acceleration.

## 12 MCP Tools Map by Video Type

### 1. Headless Blender 5.0 3D Engine & Visual Verification Loop (`blender_status`, `blender_setup`, `blender_render_scene`)
Runs **Blender 5.0.0 (`aarch64`)** at native speed via `ld-musl-aarch64.so.1` without root, X11, or `proot`:
- **Built-in 3D Presets (`preset`):**
  - `"voxel_coder_laptop"`: Dark studio desk with star particles, beveled 3D laptop with individual keys, emissive screen synced to code/chat video, and articulated 3D voxel mascot with glowing eyes (`eye_expression`: `"normal"`, `"confident"`, `"squint"`, `"wide_shock"` and actions `"typing_bounce"`, `"retry_panic"`, `"look_screen_then_camera"`, plus `glitch_dissolve_end`).
  - `"voxel_backrooms_loop"`: Yellow 3D Backrooms maze with `retry()` wallpaper, overhead fluorescent lights, extruded 3D wall text (`wall_text`: `"ATTEMPT 44"`), red `"CONTEXT"` bar, gray ghost clones (`ghost_clones`), and glowing `"break;"` portal (`break_door: true`).
  - `"studio_pedestal_3d"`: 3-point lit studio showcase with extruded 3D text and `.glb` import.
  - `"custom_bpy"`: Runs arbitrary Python `import bpy, bmesh` scripts with `.blend` saving and `.glb` export (`export_glb_path`).
- **Mandatory Visual Self-Verification Workflow:**
  1. Call `blender_render_scene` with `render_mode: "preview_stills"` first (~3-6 seconds).
  2. Inspect every returned `.png` keyframe with `read_file` to verify framing, lighting, grounding, and text legibility.
  3. Launch the final render with `render_mode: "animation"` (uses `use_persistent_data` + `OPENIMAGEDENOISE` and encodes `.mp4` with GPU `h264_mediacodec`).

### 2. Crisp Code, Terminal & AI Chat Screens (`video_render_code_screen`)
- Modes: `"code_typing"` (syntax-highlighted editor with character typing and test banners), `"test_attempts"` (`$ run tests`, failed attempts, and `Thinking...` storm), and `"chat_dialogue"` (animated AI assistant bubbles).
- Use as a standalone 2D clip or pass via `screen_media_path` to project directly onto the 3D laptop screen inside Blender.

### 3. Character Voices, Timed Dialogue, SFX & Music (`audio_studio_generate`)
- **Character DSP Effects (`voice_effect`):** `"cute_voxel_bot"` (playful robotic formant/pitch shift), `"backrooms_echo"`, `"deep_ai"`, `"radio_glitch"`, or `"natural"`.
- **Multi-Track Script (`dialogue_lines`) & Procedural SFX (`sfx_events`):** `"mech_typing"`, `"error_buzz"`, `"white_glitch"`, `"portal_flash"`, `"success_chime"`, and `"footsteps"`.
- **6 Royalty-Free Music Genres:** `"dark_synth_slowed"`, `"gemini_keynote"`, `"lofi_vlog"`, `"cinematic_epic"`, `"deep_tech_pulse"`, and `"minimal_pad"`.

### 4. Universal Multi-Track Editing, Auto-Cut & Keynote (`video_universal_edit`, `video_smart_autocut`, `video_keynote_trailer`, `video_render_viral_tiktok`, `video_utility_ops`)
- Combines multi-shot Blender 3D renders and 2D screen clips with transitions (`"fade"`, `"fadeblack"`, `"zoomin"`), synced captions (`"glass_pill"`, `"cinema_yellow"`, `"viral_pop"`), and `master_audio.wav`.
