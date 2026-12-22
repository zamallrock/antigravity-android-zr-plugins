# ZR Craft Anything (`v0.7.0-zr`) - Native Rust ARM64 + Optional Ghidra 12.1.4

Native plugin for **Antigravity ZR for Android (`aarch64-linux-android`)** combining upstream **Craft Anything `v0.7.0`** (`334` pure-Rust tools) with **`craft-zr-plus`** (`12` specialized ARM64 tools) for **346 unified Rust MCP tools**, plus native **ARM64 Ghidra 12.1.4** binaries (`decompile` and `sleigh`).

> [!TIP]
> **Two-Tier Architecture (Low RAM & Zero Bloat):**
> 1. **Tier 1 - Instant 100% Rust Engine (Ready immediately, 0 extra downloads, `<50 MB` RAM):** All **346 MCP tools** work out of the box with zero Java, Python, or Node.js overhead: Rust disassembler and pseudo-C decompiler, DEX/APK, Electron/JS, `.NET` and **NativeAOT**, **WASM**, **CUDA/PTX**, **ESP32/UF2/DeviceTree**, **Godot `.pck`**, **Unity `IL2CPP`**, **`.dol`/retro/firmware -> ELF** converter, and deterministic **RL `.har` mock server**.
> 2. **Tier 2 - Native ARM64 Ghidra 12.1.4 Power-Up (On demand):** When you need deep C++ struct/vtable recovery, SLEIGH analysis, or batch headless decompilation with `ghidra_headless_run`, simply say **"Install Ghidra"** (or run `craft-ghidra-setup`).

## What Is Included in `v0.7.0-zr`

| Component | Description |
| :--- | :--- |
| **`craft-anything-cli` `v0.7.0` + `craft-zr-plus`** | Pure-Rust ARM64 `stdio` multiplexer and binary engine (`PIE`, linked only to Bionic `libc.so`/`libdl.so`) exposing **346 unified MCP tools** (`100% <= 64` prefixed characters; automatically maps `native_fn_references_list`, `native_fn_instructions_list`, and `native_rizin_session_cmd_run`, and fills missing `prompts/get` defaults). |
| **`retro_to_elf_convert` Synthesizer (0 Java)** | Converts **GameCube/Wii (`.dol`)**, **16-bit DOS (`.com`)**, **ESP32 (`0xE9`)**, **UF2**, and **raw ROMs** into mapped standard **ELF** executables with virtual addresses and symbols ready for immediate Rust or Ghidra decompilation. |
| **Specialized IoT, GPU & Game Parsers** | `firmware_esp_uf2_show`, `firmware_dtb_fit_show` (`.dtb` and U-Boot `FIT`), `gpu_cuda_ptx_show` (LZ4 `nvcc` fatbin + `PTX` kernels), `game_godot_pck_extract`, `game_il2cpp_meta_show` (`v24-v39`), `nativeaot_metadata_show`, `formats_beam_show`, and `js_release_audit`. |
| **Docker-Free RL Mock Environments (`rl_har_env_*`)** | `rl_har_env_build` turns `.har` captures into OpenAPI + `reward_checks.json` packages, and `rl_har_env_serve` launches an in-memory deterministic Rust HTTP mock server (`127.0.0.1`, `<2 MB` RAM) with `/__rl/reset`, `/__rl/trace`, and `/__rl/evaluate`. |
| **Ghidra 12.1.4 ARM64 + `ghidra_headless_run`** | Native ARM64 C++ `decompile` and `sleigh` binaries, `craft-ghidra-setup` installer, and mobile-safe `ghidra_headless_run` runner (`512M` default RAM cap with `-XX:+UseSerialGC` and dot-free `$PREFIX/tmp` scratch paths). |
