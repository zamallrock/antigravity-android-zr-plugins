"""Environment, FFmpeg hardware acceleration, and bundled fonts helpers."""

from __future__ import annotations

import importlib.util
import os
import platform
import re
import shutil
import subprocess
from pathlib import Path

PLUGIN_ROOT = Path(__file__).resolve().parent.parent.parent
FONTS_DIR = PLUGIN_ROOT / "assets" / "fonts"

_ENCODER_CACHE: dict[str, set[str]] = {}


def is_android() -> bool:
    return (
        os.path.exists("/system/build.prop")
        or os.path.exists("/system/bin/linker64")
        or "ANDROID_ROOT" in os.environ
        or str(PLUGIN_ROOT).startswith("/data/")
    )


def find_ffmpeg() -> str | None:
    env_ff = os.environ.get("ZR_FFMPEG_BIN")
    if env_ff and os.path.isfile(env_ff):
        return env_ff
    found = shutil.which("ffmpeg")
    if found:
        return found
    try:
        import imageio_ffmpeg  # type: ignore

        return imageio_ffmpeg.get_ffmpeg_exe()
    except Exception:
        return None


def get_ffmpeg_encoders(ffmpeg_bin: str | None) -> set[str]:
    if not ffmpeg_bin:
        return set()
    if ffmpeg_bin in _ENCODER_CACHE:
        return _ENCODER_CACHE[ffmpeg_bin]
    try:
        proc = subprocess.run(
            [ffmpeg_bin, "-hide_banner", "-encoders"],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            timeout=8,
        )
        encs: set[str] = set()
        for line in proc.stdout.splitlines():
            m = re.match(r"^\s*[A-Z\.]{6}\s+([a-zA-Z0-9_]+)\s+", line)
            if m:
                encs.add(m.group(1))
        _ENCODER_CACHE[ffmpeg_bin] = encs
        return encs
    except Exception:
        return set()


def select_video_encoder_args(
    ffmpeg_bin: str,
    use_hw_accel: bool = True,
    bitrate_mbps: float = 10.0,
    crf: int = 18,
    preset: str = "veryfast",
) -> tuple[list[str], str]:
    """Return FFmpeg video codec CLI flags and selected encoder name, preferring Android h264_mediacodec when requested."""
    encs = get_ffmpeg_encoders(ffmpeg_bin)
    if use_hw_accel and is_android() and "h264_mediacodec" in encs:
        br = f"{max(2.0, min(35.0, bitrate_mbps)):.1f}M"
        return ["-c:v", "h264_mediacodec", "-b:v", br, "-g", "120", "-pix_fmt", "nv12"], "h264_mediacodec"
    return ["-c:v", "libx264", "-preset", preset, "-crf", str(crf), "-pix_fmt", "yuv420p"], "libx264"


def check_python_capabilities() -> dict[str, bool]:
    return {
        "pillow": importlib.util.find_spec("PIL") is not None,
        "numpy": importlib.util.find_spec("numpy") is not None,
        "edge_tts": importlib.util.find_spec("edge_tts") is not None or shutil.which("edge-tts") is not None,
    }


def resolve_font_path(role: str = "display_bold") -> Path | None:
    mapping = {
        "display_bold": "Outfit-Bold.ttf",
        "display_regular": "Outfit-Regular.ttf",
        "sans_semibold": "PlusJakartaSans-SemiBold.ttf",
        "mono_semibold": "JetBrainsMono-SemiBold.ttf",
    }
    fname = mapping.get(role, role)
    candidate = FONTS_DIR / fname
    if candidate.is_file():
        return candidate
    for fallback in (
        "/system/fonts/Roboto-Bold.ttf",
        "/system/fonts/Roboto-Regular.ttf",
        r"C:\Windows\Fonts\segoeuib.ttf",
        r"C:\Windows\Fonts\arialbd.ttf",
    ):
        if os.path.isfile(fallback):
            return Path(fallback)
    return None


def get_full_environment_status() -> dict:
    ff = find_ffmpeg()
    encs = get_ffmpeg_encoders(ff)
    py_caps = check_python_capabilities()
    bundled_fonts = sorted(p.name for p in FONTS_DIR.glob("*.ttf")) if FONTS_DIR.is_dir() else []

    missing_hints = []
    if not ff:
        missing_hints.append("Run 'zr-video-setup' to install native ARM64 ffmpeg.")
    if not py_caps["pillow"]:
        missing_hints.append("Run 'zr-video-setup' to install Pillow for Keynote & Code Screen rendering.")
    if not py_caps["edge_tts"]:
        missing_hints.append("Run 'zr-video-setup' to install edge-tts for neural voiceovers.")

    prefix = os.environ.get("PREFIX", "/data/user/0/com.agy.zr/files/usr")
    blender_bin = os.path.join(prefix, "bin", "blender-headless")
    if not os.path.isfile(blender_bin):
        blender_bin = shutil.which("blender-headless") or shutil.which("blender")

    return {
        "server_version": "3.0.3",
        "platform": "android-arm64" if is_android() else platform.system().lower(),
        "machine": platform.machine(),
        "ffmpeg_available": bool(ff),
        "ffmpeg_path": ff,
        "hardware_encoders": {
            "h264_mediacodec": "h264_mediacodec" in encs,
            "hevc_mediacodec": "hevc_mediacodec" in encs,
        },
        "blender_3d_ready": bool(blender_bin),
        "blender_bin": blender_bin,
        "python_modules": py_caps,
        "bundled_google_fonts": bundled_fonts,
        "setup_hint": " ".join(missing_hints) if missing_hints else None,
    }
