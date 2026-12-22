# ZR PeakCut (`v1.0.1-zr`) - Live & Vertical Shorts Clipper in Rust ARM64

Native **ARM64 (`aarch64` + `LSE`)** plugin for **Antigravity ZR for Android** porting and extending [`haziqahmedqasmi/PeakCut`](https://github.com/haziqahmedqasmi/PeakCut) (`MIT`) with a **pure Rust MCP server (`509 KB`, `<10 MB` RAM, zero external crates)**, hardware **GPU `h264_mediacodec`** encoding, active-speaker tracking (**`auto_face`**), offline multilingual speech recognition, and **Hot Live Clipping** on active streams.

## 5 Pro Enhancements Over Upstream PeakCut

1. **Real-Time Hot Live Clipping (`YouTube Live`, `Twitch`, and `Kick`):**
   - Records active streams into a continuous rolling buffer, tracks audio loudness peaks (`LOUD`), live chat bursts (`CHAT`), and spoken cue phrases (`"clip that"`), or cuts the last `N` seconds immediately via `peakcut_live_clip_now`.
2. **Smart Active-Speaker Framing (`auto_face`) + `gameplay` PiP + `split`:**
   - Single-pass `ffmpeg` horizontal speaker tracking using EMA smoothing and deadband stabilization so faces stay centered in podcasts and reactions without jitter.
3. **Offline Bionic ASR + Instant Cloud Whisper:**
   - Bundles native Android ARM64 Bionic **`sherpa-onnx v2.0.2`** (`$PREFIX/opt/sherpa-onnx`, zero `glibc` or `libsndfile` issues) with compact `int8` models (English Parakeet `103 MB`, Spanish FastConformer `102 MB`, 25-language Parakeet v3 `464 MB`), plus optional **Groq / OpenAI Whisper (`<2 s`, `0 MB` local storage)**.
4. **GPU Hardware Encoding (`h264_mediacodec`) + Android Gallery Export:**
   - Renders `1080x1920` Shorts with `libass` karaoke captions (`bounce`, `hype`, `clean`) and `-14 LUFS` loudness normalization on Android GPU, indexing `.mp4` outputs directly in `/storage/emulated/0/Movies/PeakCut/`.
5. **Whop Content Rewards Campaign Prep:**
   - Includes `peakcut_whop_campaign_prep` to validate campaign requirements (vertical aspect ratio, zero watermarks, duration, required hashtags) and estimate CPM earnings.

## 12 Native Rust MCP Tools

| Tool | Category | Native ARM64 Function |
| :--- | :--- | :--- |
| `peakcut_status` | Diagnostics | Checks `:8765` studio server, GPU `h264_mediacodec`, Bionic `sherpa-onnx`, `yt-dlp` + `node`, AI provider, and installed speech models. |
| `peakcut_setup` | 1-Click Bootstrap | Installs `FastAPI`/`Uvicorn`/`SQLAlchemy`, configures Android ARM64 `sherpa-onnx`, and starts the Web Studio. |
| `peakcut_studio_server` | Web Console | Starts, stops, or opens (`xdg-open`) the full Dashboard at `http://127.0.0.1:8765/app`. |
| `peakcut_ai_configure` | AI Brain | Configures and tests `gemini`, `groq`, `openai`, `openrouter`, `anthropic`, `xai`, or `ollama`. |
| `peakcut_speech_models` | Offline ASR | Lists, downloads, or removes local `int8` speech models (`en` 103 MB, `es` 102 MB, `multi` 464 MB, `ar` 107 MB). |
| `peakcut_clip_vod` | VODs / Podcasts | Clips `YouTube`, `Twitch`, `Kick` URLs or local Android video files using `auto_face`, `split`, or `gameplay`. |
| `peakcut_live_monitor` | Hot Live Clipping | Starts, lists, or stops real-time monitoring and highlight clipping while a stream is live. |
| `peakcut_live_clip_now` | Instant Clip | Cuts, captions, and renders the last `5-180 s` of an active live stream on demand. |
| `peakcut_jobs_list` | Queue & Scores | Inspects clipping jobs, virality scores (`0-100`), hooks, and `.mp4` paths on disk. |
| `peakcut_clip_rerender` | Re-Edit | Re-renders any clip with updated layout (`auto_face`, `split`), caption style (`hype`, `bounce`, `clean`), hook, or trim points. |
| `peakcut_export_gallery` | Android Gallery | Copies finished clips to `/storage/emulated/0/Movies/PeakCut/`. |
| `peakcut_whop_campaign_prep` | Monetization | Generates campaign copy, validates anti-rejection rules, and projects CPM payouts for **Whop Content Rewards**. |

## Terminal CLI (`$PREFIX/bin/peakcut`)

```bash
peakcut status
peakcut setup
peakcut studio open                         # Open http://127.0.0.1:8765/app in Android browser
peakcut live start https://kick.com/channel # Monitor live stream for automatic highlights
peakcut live clip-now 45                    # Grab an instant clip of the last 45 seconds
peakcut clip /sdcard/Download/podcast.mp4 en
peakcut export <job_id>
```
