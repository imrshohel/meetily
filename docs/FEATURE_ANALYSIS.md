# Meetily — Feature & Codebase Reference Guide

> **Purpose.** This is a feature-to-code map + gap analysis + roadmap for the Meetily desktop app.
> It is written to be **fed back to an AI assistant (or a new engineer)** so they can locate the
> right file/function for any feature *without re-scanning the codebase*.
>
> **How to use it.**
> - Every feature section lists **exact file paths** (relative to the repo root `D:\meetily`), how the
>   feature works today, its gaps, and concrete recommendations.
> - **Implemented / partial features** have a *“Where it lives — file reference”* list — start there.
> - **Missing features** (`chat`, `calendar`, most of `exports`, `auto-detect`) have **no current code
>   reference**; for those, the *Recommendations* point to **where new code should be added**.
> - Jump via the **Quick file-locator index** below, then read the matching *Detailed feature reference*.

**Last analyzed:** 2026-07-16 · **Stack:** Tauri 2 + Next.js 14 + Rust (whisper-rs / Parakeet ONNX) ·
**Method:** 24-agent verified deep analysis (12 feature areas, each analyzed then adversarially
verified against the code — every current-state claim confirmed, 0 corrections).

---

## ⚠️ Read this first — orientation facts that reframe the app

These are non-obvious truths verified in code. Knowing them prevents wrong assumptions:

1. **The default transcription engine is Parakeet, NOT Whisper.** `onboarding.rs::complete_onboarding`
   and the engine fallback (`audio/transcription/engine.rs`) default to `parakeet-tdt-0.6b-v3-int8`
   (CPU-only ONNX via the `ort` crate). Whisper (`localWhisper`) is opt-in.
2. **Parakeet supports only ~25 European languages and ignores the language hint.** For **Bangla,
   Arabic, Hindi**, you MUST switch to **Whisper**. (`parakeet_engine/parakeet_provider.rs` discards the
   language; `LanguageSelection.tsx` restricts Parakeet to auto-detect.)
3. **A quantized large Whisper model that fits an 8GB GPU already ships in the catalog.**
   `config.rs::WHISPER_MODEL_CATALOG` includes `large-v3-q5_0` (~1.0 GB) and `large-v3-turbo-q5_0`
   (~0.5 GB) vs the 2.95 GB f16 `large-v3`. The default is `large-v3-turbo` (`DEFAULT_WHISPER_MODEL`).
4. **GPU acceleration is a COMPILE-TIME decision, not runtime.** `frontend/scripts/auto-detect-gpu.js`
   picks a cargo feature (`cuda`/`vulkan`) at build time; at runtime `use_gpu` comes only from
   `cfg!(feature=…)` (`whisper_engine/acceleration.rs`). **Shipped releases build Vulkan.** There is no
   runtime GPU verification or CPU fallback.
5. **The mic and system audio are captured separately, then MIXED before transcription**
   (`audio/pipeline.rs` ~L826). mic = the local user (“You”), system = everyone remote. This is a free,
   near-perfect 2-party diarization signal that is currently **discarded** — the biggest quick win for
   speaker labels.
6. **Windows CUDA build toolchain is fragile & undocumented.** Requires: copy CUDA’s VS MSBuild
   integration files into VS BuildTools; pin **LLVM 18.1.8** for libclang/bindgen (LLVM 20+ makes
   bindgen emit an opaque `whisper_full_params` → 71 `E0609` errors); and **do NOT** set
   `WHISPER_DONT_GENERATE_BINDINGS` (its shipped bindings are Linux-ABI → `E0080`). See CLAUDE.md /
   auto-memory `windows-build-prereqs`.

**Key entry points:** Tauri commands are registered in `frontend/src-tauri/src/lib.rs` ·
DB schema in `frontend/src-tauri/migrations/` · UI routes in `frontend/src/app/` (`page.tsx` = live
recording, `settings/`, `meeting-details/`) · global state in `frontend/src/components/Sidebar/`.

**Maturity legend:** `complete` = production-ready · `functional` = works, rough edges ·
`partial` = core exists, key pieces missing · `stub` = scaffolding only · `missing` = not implemented.

---

## Quick file-locator index

| Feature | Maturity | Primary files (start here) |
|---|---|---|
| Windows GPU acceleration | `partial` | `frontend/scripts/auto-detect-gpu.js`<br>`frontend/scripts/tauri-auto.js`<br>`frontend/src-tauri/Cargo.toml`<br>`frontend/src-tauri/src/whisper_engine/acceleration.rs` |
| Whisper transcription & VRAM (8GB GPU) | `partial` | `frontend/src-tauri/src/config.rs`<br>`frontend/src-tauri/src/whisper_engine/whisper_engine.rs`<br>`frontend/src-tauri/src/whisper_engine/acceleration.rs`<br>`frontend/src-tauri/src/audio/hardware_detector.rs` |
| Whisper language handling / mis-detection | `partial` | `frontend/src-tauri/src/lib.rs`<br>`frontend/src-tauri/src/whisper_engine/whisper_engine.rs`<br>`frontend/src-tauri/src/audio/transcription/worker.rs`<br>`frontend/src-tauri/src/audio/vad.rs` |
| Speaker identification / diarization | `stub` | `frontend/src-tauri/src/audio/stt.rs (dead, unregistered pyannote/embedding diarization code; speaker_embedding field)`<br>`frontend/src-tauri/src/audio/mod.rs (module registry — proves stt.rs is not compiled)`<br>`frontend/src-tauri/src/audio/transcription/worker.rs (real path; TranscriptUpdate.source hardcoded 'Audio' at line 211)`<br>`frontend/src-tauri/src/audio/pipeline.rs (mic+system mixed at mix_window() line 826; chunk tagged DeviceType::Microphone // Mixed audio line 849; separate mic_buffer/system_buffer in AudioMixerRingBuffer)` |
| Parakeet ASR engine | `functional` | `frontend/src-tauri/src/parakeet_engine/model.rs`<br>`frontend/src-tauri/src/parakeet_engine/parakeet_engine.rs`<br>`frontend/src-tauri/src/parakeet_engine/commands.rs`<br>`frontend/src-tauri/src/parakeet_engine/mod.rs` |
| Custom AI model connector | `functional` | `frontend/src-tauri/src/summary/llm_client.rs`<br>`frontend/src-tauri/src/summary/processor.rs`<br>`frontend/src-tauri/src/summary/service.rs`<br>`frontend/src-tauri/src/summary/mod.rs` |
| Custom summary templates | `partial` | `frontend/src-tauri/src/summary/templates/types.rs`<br>`frontend/src-tauri/src/summary/templates/loader.rs`<br>`frontend/src-tauri/src/summary/templates/defaults.rs`<br>`frontend/src-tauri/src/summary/templates/mod.rs` |
| Chat with your meetings | `missing` | `frontend/src-tauri/src/api/api.rs`<br>`frontend/src-tauri/src/database/repositories/transcript.rs`<br>`frontend/src-tauri/src/summary/llm_client.rs`<br>`frontend/src-tauri/src/summary/processor.rs` |
| Meeting lifecycle & auto-detect meetings | `partial` | `frontend/src-tauri/migrations/20250916100000_initial_schema.sql`<br>`frontend/src-tauri/migrations/20251006000000_add_audio_sync_fields.sql`<br>`frontend/src-tauri/src/database/models.rs`<br>`frontend/src-tauri/src/database/repositories/transcript.rs` |
| Advanced exports (PDF/DOCX/Markdown/Google Docs) | `partial` | `frontend/src/hooks/meeting-details/useCopyOperations.ts`<br>`frontend/src/components/AISummary/BlockNoteSummaryView.tsx`<br>`frontend/src/lib/blocknote-markdown.ts`<br>`frontend/src/components/AISummary/index.tsx` |
| Calendar integration | `missing` | `frontend/src-tauri/src/notifications/settings.rs`<br>`frontend/src-tauri/src/notifications/manager.rs`<br>`frontend/src-tauri/src/notifications/types.rs`<br>`frontend/src-tauri/src/database/models.rs` |
| Product/UX surface inventory | `functional` | `frontend/src/app/page.tsx`<br>`frontend/src/app/settings/page.tsx`<br>`frontend/src/app/meeting-details/page.tsx`<br>`frontend/src/app/meeting-details/page-content.tsx` |

---

## Immediate fixes for the two known pain points

**Pain 1 — Whisper large (3 GB) saturates the 8 GB GPU**
- **Today, no code change:** switch the model to `large-v3-q5_0` (~1 GB) or `large-v3-turbo-q5_0`
  (~0.5 GB) in Settings — both already in `config.rs::WHISPER_MODEL_CATALOG` and downloadable.
- **Ship (P0):** GPU→CPU fallback on model-load failure in `whisper_engine/whisper_engine.rs::load_model()`
  (today it hard-errors, ~L313) + real VRAM detection to auto-pick a fitting model
  (`audio/hardware_detector.rs::detect_memory_gb()` is a hardcoded `8` stub).

**Pain 2 — Language flips (Bangla/English → Arabic/Hindi)**
- **Root cause:** default preference is `"auto-translate"` and in auto mode whisper.cpp re-detects the
  language on **every 1–5 s VAD segment** (`audio/transcription/worker.rs`), far below the ~30 s it needs.
- **Today:** set a **fixed language** in Settings instead of `auto`/`auto-translate`.
- **Ship (P0):** per-session **language lock** (detect once, reuse) in `lib.rs` (`LANGUAGE_PREFERENCE`) +
  the transcribe params in `whisper_engine.rs`; **add Bengali `bn` + all Whisper languages** to the
  shared list (`frontend/src/constants/languages.ts` omits `bn`, so it’s unselectable on import/re-transcribe).
- **Note:** if you’re on the default **Parakeet** engine, Bangla/Arabic/Hindi are unsupported entirely —
  switch to Whisper for those languages.

---

## Prioritized roadmap

**Phase 0 — Quick wins (days, mostly P0):**
- VRAM-fitting default model + **GPU→CPU fallback** (`whisper_engine.rs`, `hardware_detector.rs`)
- **Language lock** + add Bengali to `constants/languages.ts` (`lib.rs`, `whisper_engine.rs`, UI lists)
- **mic/system → “You”/“Others”** speaker labels (`audio/pipeline.rs`, `audio/transcription/worker.rs`, `speaker` DB column)
- Fix Custom-OpenAI **empty-`Bearer`** bug (`summary/llm_client.rs` ~L204-211)
- Real **file export** (Save As `.md`) using the already-installed `tauri-plugin-dialog`/`plugin-fs`

**Phase 1 — Depth (weeks):**
- Neural **in-channel diarization** (ONNX speaker embeddings + clustering) + **enrollment naming**
- **Summary-template editor UI** + template CRUD Tauri commands (`summary/templates/*`, `summary/template_commands.rs`)
- **Stream LLM output** to the UI (`summary/llm_client.rs`, Tauri events)
- **DOCX + PDF** export (from BlockNote JSON, not lossy Markdown)
- Surface **true acceleration status** in the UI (`whisper_engine/acceleration.rs::status_label()`)

**Phase 2 — Big features (greenfield):**
- **Chat with your meetings** — local text embeddings + vector store (FTS5 + sqlite-vec) + RAG chat
- **Calendar integration** — OAuth2/PKCE + OS-keychain, Google Calendar then MS Graph
- **Auto-detect meetings** — mic-in-use + process/window detection (Zoom/Teams/Meet/web calls)
- **Direct Google Docs export** — Google Docs API (`documents.create` + `batchUpdate`)

---

# Detailed feature reference

Each section below is generated from the verified analysis: maturity, exact file references, how it
works today, gaps, prioritized recommendations (with technical approach), and risks.


---

## Windows GPU acceleration

**Maturity:** `partial`  ·  verified (high confidence)

**Where it lives — file reference**

- `frontend/scripts/auto-detect-gpu.js`
- `frontend/scripts/tauri-auto.js`
- `frontend/src-tauri/Cargo.toml`
- `frontend/src-tauri/src/whisper_engine/acceleration.rs`
- `frontend/src-tauri/src/whisper_engine/whisper_engine.rs`
- `frontend/src-tauri/src/audio/hardware_detector.rs`
- `frontend/src-tauri/src/whisper_engine/system_monitor.rs`
- `frontend/src-tauri/build.rs`
- `frontend/build-gpu.ps1`
- `frontend/src-tauri/tauri.conf.json`
- `.github/workflows/build-windows.yml`
- `docs/GPU_ACCELERATION.md`
- `docs/BUILDING.md`

**How it works today**

Windows GPU acceleration is entirely a COMPILE-TIME decision — there is no true runtime GPU selection. Two layers exist:

1) Build-time feature selection. `frontend/scripts/auto-detect-gpu.js` (`detectGPU()`) shells out to `nvidia-smi`/`vulkaninfo`/`where` and reads env vars to emit a cargo feature to stdout. On Windows it returns `cuda` only if `nvidia-smi` exists AND (`CUDA_PATH` or `nvcc`); returns `vulkan` only if `vulkaninfo` or `C:/VulkanSDK` exists AND both `VULKAN_SDK` and `BLAS_INCLUDE_DIRS` are set; else `openblas` (needs BLAS_INCLUDE_DIRS) or null (CPU). `frontend/scripts/tauri-auto.js` wraps this and runs `tauri dev/build -- --features <feature>` (invoked by package.json `tauri:dev`/`tauri:build`). Cargo features (`frontend/src-tauri/Cargo.toml` L38-53) map `cuda`->`whisper-rs/cuda`, `vulkan`->`whisper-rs/vulkan`; `default=["platform-default"]` and `platform-default=[]` (empty), and the Windows-target `whisper-rs` dep (L186-187) carries only `["raw-api"]`, so a plain build is pure CPU (no BLAS).

2) Runtime 'detection' that does NOT gate GPU use. `frontend/src-tauri/src/whisper_engine/acceleration.rs::WhisperCompiledBackend::current()` picks the backend purely from `cfg!(feature=...)`. `whisper_context_acceleration_for()` sets `use_gpu = !matches!(backend, Cpu)` — driven only by the compiled feature. In `whisper_engine.rs::load_model()` (L282-316) it detects a `HardwareProfile` (`audio/hardware_detector.rs`), builds `WhisperContextParameters{ use_gpu, gpu_device:0, flash_attn }`, and calls `WhisperContext::new_with_params()` ONCE. `hardware_detector.rs::detect_gpu()` (L84-201) only does env-var/file presence checks — `has_cuda_support()` reads `CUDA_PATH`/`CUDA_HOME`, `has_windows_vulkan_runtime()` looks for `System32/vulkan-1.dll`. That runtime result feeds only `performance_tier`/`flash_attn` and log strings — never `use_gpu`. `memory_gb` is hardcoded to 8 (L109-118). `flash_attn` (acceleration.rs L68-71) requires backend Cuda/Metal AND tier High/Ultra, and tier depends on runtime CUDA-toolkit detection, so it activates only on machines with the CUDA toolkit installed.

3) Shipping reality. The official Windows release (`.github/workflows/build-windows.yml` L683, also `release.yml`) always builds `--features vulkan` (installs Vulkan SDK at L509, copies `vulkan-1.dll` at L583-629). So end users get VULKAN, not CUDA; CUDA is a local dev/power-user path only. Vulkan is a reasonable default because ggml can fall back internally, but there is no Rust-side verification or fallback, and `status_label()` reports the compiled backend regardless of what ggml actually ran on.

**Gaps**

- No runtime GPU verification: use_gpu comes solely from the compile-time cargo feature (acceleration.rs WhisperCompiledBackend::current), never from whether a usable device exists. hardware_detector's runtime probes only affect performance_tier/flash_attn and logging.
- No explicit CPU fallback: whisper_engine.rs load_model() calls WhisperContext::new_with_params once; on GPU init failure it returns Err and transcription is dead. It relies entirely on ggml's undocumented internal fallback, which is neither guaranteed nor surfaced.
- Reported acceleration status can be wrong: status_label() reflects the compiled backend, so logs claim 'Vulkan/CUDA GPU acceleration' even if ggml silently executed on CPU. No way to confirm real device usage.
- flash_attn (the main CUDA speed win) is gated on CUDA_PATH/CUDA_HOME being present at runtime (has_cuda_support). End-user machines have GPU drivers, not the toolkit, so flash attention effectively never activates for shipped users; only on dev boxes.
- memory_gb is hardcoded to 8 in hardware_detector.rs (L109-118) despite sysinfo being a dependency, so PerformanceTier::Ultra is unreachable on Windows and tier-based tuning is inaccurate.
- No GPU status exposed to the frontend: grep of frontend/src finds zero references to gpu/cuda/vulkan/acceleration and there is no Tauri command returning acceleration info. Users cannot tell whether GPU is active.
- CUDA build fragility is undocumented: docs/BUILDING.md Windows section lists only Node/Rust/VS Build Tools/CMake and says GPU is CPU-only by default. It omits the real CUDA prerequisites captured in project memory: copying CUDA<->VS MSBuild integration files (else CMake 'No CUDA toolset found'), and pinning LLVM 18.1.8 for libclang/bindgen (LLVM 20+ makes bindgen emit whisper_full_params opaque -> 71 E0609 errors in whisper-rs 0.13.2), plus 'do NOT set WHISPER_DONT_GENERATE_BINDINGS'.
- CI has no LLVM install step in build-windows.yml (no LIBCLANG_PATH management) — it relies on the GitHub runner's preinstalled LLVM, a hidden, unpinned dependency that can break the Vulkan release build if the runner image bumps LLVM.
- Misleading config/docs: Cargo.toml comments say Windows default = 'CPU with OpenBLAS' and 'openblas Auto-enabled on Windows/Linux' (L26, L52), but platform-default=[] and the Windows whisper-rs dep is ['raw-api'] only -> plain CPU, no BLAS. README says GPU is 'Automatically enabled at build time - no configuration needed', false for Windows CUDA.
- Vulkan runtime bundling appears to be a no-op: build-windows.yml copies vulkan-1.dll into src-tauri/vulkan-runtime/, but tauri.conf.json 'resources' only bundles templates/*.json, so the loader is not packaged into the installer; the app depends on the driver-provided System32/vulkan-1.dll existing.
- Local dev vs shipped mismatch: auto-detect-gpu.js requires BOTH VULKAN_SDK and BLAS_INCLUDE_DIRS or it silently drops a Vulkan-capable Windows machine to CPU, while the release always builds Vulkan; and build-gpu.ps1 hardcodes tauri:build:vulkan regardless of detected hardware.

**Recommendations**

- **[P0 · effort M] Add runtime GPU init verification with explicit CPU fallback in load_model()**
    - *Approach:* In whisper_engine.rs::load_model(), attempt WhisperContext::new_with_params() with use_gpu=true; on Err, log a warning and retry once with a use_gpu=false parameter set so transcription always succeeds. Record the actually-used backend on the engine (Arc<RwLock<...>>) so the rest of the app knows GPU vs CPU. This closes the single biggest robustness hole: today a Vulkan/CUDA binary that fails GPU init on a given machine simply cannot transcribe.
    - *Why:* The current path calls new_with_params exactly once and propagates Err; there is no Rust-side fallback. A single GPU/driver mismatch turns the app from 'slower' into 'broken'.
- **[P1 · effort M] Surface real acceleration status to the UI and make status_label() truthful**
    - *Approach:* Add a Tauri command (e.g. get_acceleration_status) and/or emit an event returning the actually-loaded backend (from the P0 fallback result), plus whether fallback occurred. Change status_label() to reflect the runtime backend, not just WhisperCompiledBackend::current(). Show a small indicator in the recording UI (frontend/src has zero GPU references today).
    - *Why:* status_label() currently reports the compiled feature, so logs/UI can claim 'Vulkan GPU acceleration' while ggml silently ran on CPU. Users and support have no signal about real acceleration.
- **[P1 · effort S] Decouple flash_attn/perf-tier from CUDA-toolkit env vars and hardcoded RAM**
    - *Approach:* Use sysinfo (already a dependency, used in system_monitor.rs) to read real total memory instead of the hardcoded memory_gb=8 in hardware_detector.rs. Base flash_attn on the compiled backend plus the verified runtime backend from P0, not on CUDA_PATH/CUDA_HOME presence (end users lack the toolkit). This makes flash attention actually reachable for shipped users and unlocks the Ultra tier.
    - *Why:* flash_attn requires runtime CUDA_PATH detection, which only dev machines satisfy, so the primary CUDA speed feature never turns on for end users; memory_gb=8 also caps tiering incorrectly.
- **[P1 · effort S] Document the real Windows CUDA toolchain and pin LLVM in CI**
    - *Approach:* Expand docs/BUILDING.md and docs/GPU_ACCELERATION.md with the verified CUDA prerequisites from project memory: copy CUDA extras/visual_studio_integration MSBuildExtensions into the VS BuildCustomizations dir; install LLVM 18.1.8 and set LIBCLANG_PATH; do NOT set WHISPER_DONT_GENERATE_BINDINGS. Add an explicit LLVM 18.x install/pin step to build-windows.yml so the release Vulkan build does not depend on the runner's preinstalled (unpinned) LLVM.
    - *Why:* CUDA builds fail hard without these steps (No CUDA toolset found; 71 E0609 errors under LLVM 20+). CI silently relies on the runner image's LLVM, which can break bindgen on any image bump.
- **[P2 · effort S] Fix misleading feature/doc claims about OpenBLAS and 'auto' GPU**
    - *Approach:* Correct Cargo.toml comments (L26, L52) — platform-default=[] and the Windows whisper-rs dep is ['raw-api'] only, so the default Windows build is plain CPU, not 'CPU with OpenBLAS'. Update README's 'Automatically enabled at build time - no configuration needed' to state that Windows CUDA requires an explicit feature and toolchain, and Vulkan is the shipped default.
    - *Why:* The current comments/README actively mislead builders and users about what acceleration a default Windows build has.
- **[P2 · effort M] Repair/verify Vulkan runtime bundling and add an ICD probe at startup**
    - *Approach:* Either add the vulkan-runtime dir to the Windows bundle resources in tauri.conf.json (or a windows-specific resources block) so the copied vulkan-1.dll is actually packaged, or explicitly document reliance on the driver-provided System32 loader. Add a startup log line confirming whether a Vulkan ICD/device is loadable so silent CPU fallback is visible.
    - *Why:* build-windows.yml copies vulkan-1.dll to a dir that tauri.conf.json 'resources' does not bundle, so the step is likely dead; machines without a driver-provided loader would silently run on CPU with no signal.
- **[P3 · effort M] Align local dev auto-detection with the shipped Vulkan default**
    - *Approach:* Relax auto-detect-gpu.js so a Vulkan-capable Windows machine selects vulkan without requiring BLAS_INCLUDE_DIRS (the release build does not set it), and stop build-gpu.ps1 from hardcoding tauri:build:vulkan regardless of hardware. Optionally add a real device probe (ash/wgpu enumerate physical devices, or nvml for CUDA) so detection reflects actual hardware instead of env-var/file heuristics.
    - *Why:* Today local dev on a GPU machine can silently build CPU-only while the release ships Vulkan, producing 'works in prod, slow in dev' confusion and heuristic-based false negatives/positives.

**Risks:** Shipping a CUDA-compiled Windows binary to end users would dynamically require CUDA runtime redistributables (cudart) and an NVIDIA GPU; on machines lacking them the app can fail to launch — which is exactly why the release pins --features vulkan (safer, ggml can fall back). But the current design has no Rust-side verification/fallback, so any GPU init failure (missing/old Vulkan ICD, driver mismatch) turns transcription from 'slow' into 'broken', and status_label() will still claim GPU acceleration, masking silent CPU fallback and perf regressions from users and support. Build reproducibility is fragile: CUDA needs manual CUDA<->VS MSBuild integration plus an exact LLVM 18.1.8 (LLVM 20+ breaks whisper-rs 0.13.2 bindgen with 71 E0609 errors), and CI does not pin LLVM, so a GitHub runner image bump could break the Vulkan release build without any code change.


---

## Whisper transcription & VRAM (8GB GPU)

**Maturity:** `partial`  ·  verified (high confidence)

**Where it lives — file reference**

- `frontend/src-tauri/src/config.rs`
- `frontend/src-tauri/src/whisper_engine/whisper_engine.rs`
- `frontend/src-tauri/src/whisper_engine/acceleration.rs`
- `frontend/src-tauri/src/audio/hardware_detector.rs`
- `frontend/src-tauri/src/whisper_engine/system_monitor.rs`
- `frontend/src-tauri/src/whisper_engine/parallel_processor.rs`
- `frontend/src-tauri/src/whisper_engine/parallel_commands.rs`
- `frontend/src-tauri/src/whisper_engine/commands.rs`
- `frontend/src-tauri/src/audio/transcription/worker.rs`
- `frontend/src-tauri/src/parakeet_engine/model.rs`
- `frontend/src-tauri/src/hooks/../../src/hooks/useTranscriptionModels.ts`
- `frontend/src-tauri/Cargo.toml`

**How it works today**

Model catalog is centralized in `frontend/src-tauri/src/config.rs` as `WHISPER_MODEL_CATALOG` (lines 18-36): 12 ggml models are offered — full-precision f16 (tiny 74MB, base 142MB, small 466MB, medium 1463MB, large-v3-turbo 1549MB, large-v3 2951MB) AND quantized variants (tiny/base/small-q5_1, medium-q5_0 514MB, large-v3-turbo-q5_0 547MB, large-v3-q5_0 1031MB). So quantized large-v3 (q5_0) and turbo-q5_0 ALREADY exist. `DEFAULT_WHISPER_MODEL = "large-v3-turbo"` (config.rs:8). Downloads come from the ggerganov/whisper.cpp HF repo (whisper_engine.rs `download_model`, lines 922-942), with progress/cancel/resume tracking, GGML magic-byte validation (`validate_model_file`, lines 811-830) and corruption detection./n/nModel loading (`whisper_engine.rs` `load_model`, lines 261-343): a SINGLE global `WhisperContext` is held (`WHISPER_ENGINE: Mutex<Option<Arc<WhisperEngine>>>` in commands.rs:8). It unloads the previous model before loading a new one (lines 269-278), so the live path keeps only one model resident. GPU config is decided by `whisper_context_acceleration_for()` in `whisper_engine/acceleration.rs` using the compiled backend (Cuda/Vulkan/Metal/HipBlas/Cpu, chosen at build time via Cargo features) plus `HardwareProfile`. Only three knobs are set on `WhisperContextParameters`: `use_gpu` (all-or-nothing), `flash_attn` (enabled only for Metal/CUDA on High/Ultra tier), and `gpu_device: 0` (lines 291-296). I confirmed against the installed whisper-rs 0.13.2 source that `WhisperContextParameters` exposes ONLY {use_gpu, flash_attn, gpu_device, dtw_parameters} — there is NO `n_gpu_layers`; whisper.cpp loads the whole model to GPU or none of it, so partial GPU-layer offload is not available through this stack./n/nLive transcription (`audio/transcription/worker.rs`) hard-codes `NUM_WORKERS = 1` (line 67, serial) → exactly one whisper context in VRAM during recording. The separate `whisper_engine/parallel_processor.rs` worker pool instead has EACH worker construct its own `WhisperEngine` and call `load_model` (lines 224-228), i.e. N full model copies in VRAM; it is registered in lib.rs (parallel_commands, lines 586-594) but I found no frontend `invoke('start_parallel_processing')`, so that path is currently unreachable dead code (latent risk). `system_monitor.rs` only measures CPU% and system RAM% (no GPU/VRAM at all) and sizes workers via `worker_memory_budget_mb: 512` of system RAM, capped at 4. Parakeet (`parakeet_engine/model.rs`) runs on ONNX Runtime with `CPUExecutionProvider` only (model.rs:92) → 0 VRAM; it is the app's de-facto low-VRAM engine (parakeet-tdt-0.6b-v3-int8, ~670MB, multilingual). Auto model selection (`whisper_engine/commands.rs` `whisper_validate_model_ready*`) loads the user-configured model, else blindly picks `available_models[0]` (lines 267, 365-373) with no VRAM consideration.

**Gaps**

- No VRAM detection anywhere in the codebase (grep for vram/nvidia-smi/DedicatedVideoMemory finds only the build-time auto-detect-gpu.js). The app cannot know it is on an 8GB GPU or how much VRAM is free.
- `HardwareProfile::detect_memory_gb()` (hardware_detector.rs:109-118) is a stub: it returns the `MEMORY_GB` env var or a hardcoded `8`. It never queries real RAM even though `sysinfo` is already a dependency (Cargo.toml:128). This makes `performance_tier` (and thus beam_size/flash_attn) unreliable.
- No GPU-OOM fallback: `load_model` (whisper_engine.rs:313-314) calls `WhisperContext::new_with_params` and returns a hard error on failure. If VRAM is saturated (e.g. Ollama summary LLM resident), model load fails outright instead of retrying on CPU.
- No VRAM-aware auto model selection: auto-select uses `available_models[0]` (commands.rs:267,365) and the default is f16 large-v3-turbo regardless of GPU capacity; large-v3 f16 (2951MB) is freely selectable.
- The most likely real cause of 8GB saturation is uncoordinated VRAM contention between whisper and the local Ollama summary LLM (a 7B model is ~5GB); nothing unloads whisper before summarization or checks combined VRAM budget.
- `parallel_processor.rs` loads one full model copy PER worker (up to 4) → 4x VRAM; worker sizing counts system RAM only, never VRAM. Guaranteed OOM on 8GB if this path is ever wired up.
- distil-large-v3 / distil-large-v3.5 (near-large accuracy, ~2x smaller, much faster) is not in the catalog.
- whisper.cpp/whisper-rs 0.13.2 exposes no partial GPU-layer offload (no n_gpu_layers), so the requested 'GPU-layer offload' lever does not exist for whisper — only model size/quantization and the binary use_gpu flag.
- UI (`useTranscriptionModels.ts`) shows size_mb but gives no VRAM/'will this fit my GPU' guidance and does no hardware-based recommendation.

**Recommendations**

- **[P0 · effort S] Add GPU→CPU automatic fallback on model-load failure**
    - *Approach:* In `whisper_engine.rs::load_model`, when `WhisperContext::new_with_params` fails with `use_gpu=true`, log a warning and retry once with `WhisperContextParameters { use_gpu: false, ..}` before returning an error. This is the single highest-value safety net for the 8GB user: instead of a hard failure when VRAM is exhausted (Ollama loaded, browser, or large-v3 too big), transcription degrades to CPU and keeps working. Emit a Tauri event so the UI can surface 'running on CPU (low VRAM)'.
    - *Why:* Today an OOM at context creation is fatal; whisper.cpp offers no partial offload, so CPU fallback is the only graceful recovery. Small, localized change with no new deps.
- **[P1 · effort S] Guard the parallel processor against N model copies in VRAM**
    - *Approach:* In `parallel_processor.rs`, stop having each worker build its own `WhisperEngine`/context. Either (a) share a single `Arc<WhisperEngine>` (one GPU context) across workers and parallelize only chunk feeding, or (b) force `max_workers = 1` whenever the compiled backend is a GPU backend (Cuda/Vulkan/Metal/HipBlas), allowing multi-worker only on CPU. Also add a VRAM budget check to worker sizing rather than the current system-RAM-only `worker_memory_budget_mb`.
    - *Why:* The path currently loads up to 4 full model copies (e.g. 4x large-v3 ≈ 12GB) — a guaranteed OOM on 8GB the moment it is enabled. It is registered but not yet invoked, so fixing it now is cheap insurance.
- **[P1 · effort M] Real VRAM detection + VRAM-aware default/auto model selection**
    - *Approach:* Add a `detect_vram_mb()` to hardware detection: NVIDIA via `nvml-wrapper` (nvmlDeviceGetMemoryInfo), Windows any-vendor via DXGI `DXGI_ADAPTER_DESC::DedicatedVideoMemory` (windows crate), macOS via unified-memory heuristic. Feed a fit table into `whisper_validate_model_ready*` and the default: e.g. <=4GB free→turbo-q5_0/small; ~6GB→large-v3-turbo f16; ~8GB→large-v3-q5_0 (1031MB); >=10GB→large-v3 f16. Replace the blind `available_models[0]` pick with a priority-ordered, VRAM-filtered choice. Budget for the resident Ollama summary model when free VRAM is queried.
    - *Why:* The app can't currently make any VRAM-informed decision. Concrete auto-selection keeps accuracy as high as fits: on 8GB it would pick large-v3-q5_0 (near-large WER, ~1GB weights) instead of failing or defaulting blindly.
- **[P1 · effort S] Fix detect_memory_gb() to query real RAM via sysinfo**
    - *Approach:* Replace the hardcoded `8` in `hardware_detector.rs::detect_memory_gb()` with `sysinfo::System::new_with_specifics(...).total_memory()` (crate already at Cargo.toml:128), rounded to GB. Keep the `MEMORY_GB` env override for testing.
    - *Why:* `performance_tier` (which drives beam_size, flash_attn, chunk duration) is computed from a fake 8GB constant today, so tier logic is wrong on both low- and high-RAM machines. Trivial fix, already-present dependency.
- **[P2 · effort S] Coordinate whisper VRAM with the local summary LLM (Ollama)**
    - *Approach:* When the configured summary provider is local Ollama and free VRAM is tight, unload the whisper context (`unload_model()` already exists, whisper_engine.rs:345) before generating the summary, then lazy-reload on next transcription; alternatively detect a resident Ollama model (via its /api/ps) and subtract it from the VRAM budget used for whisper auto-selection. Optionally default summaries to a cloud provider when VRAM < threshold.
    - *Why:* This is the most probable root cause of 8GB 'saturation' — whisper (~3-5GB) plus a 7B Ollama model (~5GB) exceeds 8GB. Sequencing their VRAM use eliminates the OOM without downgrading either model.
- **[P2 · effort M] Add distil-large-v3 (and q5) to the model catalog**
    - *Approach:* Add `distil-large-v3` and a quantized `distil-large-v3-q5_0` entry to `WHISPER_MODEL_CATALOG` with download URLs (distil-whisper ggml on HF / whisper.cpp), plumb them through `download_model`'s match arm. Present as 'near-large accuracy, ~6x faster, ~2x less VRAM'. Flag the English-centric limitation (use distil-large-v3.5 if broader language support is needed).
    - *Why:* Gives 8GB users a high-accuracy option well under the VRAM ceiling and much faster than large-v3-turbo, filling the gap between turbo and full large.
- **[P2 · effort S] Surface per-model VRAM/'fits your GPU' guidance in the model manager UI**
    - *Approach:* Extend `useTranscriptionModels.ts` / the model-manager component to display an estimated VRAM footprint per model and a badge (fits / tight / won't fit) derived from the new `detect_vram_mb` command. Recommend Parakeet (CPU, 0 VRAM, multilingual v3) explicitly as the zero-VRAM fallback when GPU is constrained.
    - *Why:* Users currently choose blind on file size (disk, not VRAM). Clear guidance prevents them from selecting large-v3 f16 on an 8GB GPU that is already hosting the summary LLM.
- **[P3 · effort XL] Evaluate a CTranslate2/faster-whisper sidecar for int8 large-v3**
    - *Approach:* Prototype a bundled faster-whisper (CTranslate2) sidecar or Rust binding offering int8 large-v3 (~1.5GB VRAM, materially faster than ggml f16). Wire it behind the existing `TranscriptionEngine`/provider trait (audio/transcription/provider.rs) so it slots beside Whisper/Parakeet.
    - *Why:* Best accuracy-per-VRAM at large scale, but it is a large architectural addition (extra runtime, packaging, GPU builds). Lower priority because Parakeet (CPU, 0 VRAM) and ggml q5 already cover the immediate 8GB need.

**Risks:** whisper.cpp/whisper-rs 0.13.2 fundamentally cannot do partial GPU-layer offload (no n_gpu_layers; verified in the vendored WhisperContextParameters) — the only real VRAM levers are model size/quantization, the binary use_gpu flag, and flash_attn, so plans must be built around those, not layer counts. Real VRAM detection needs platform-specific dependencies (nvml-wrapper for NVIDIA, windows/DXGI on Windows, Metal heuristics on macOS), adding build/CI complexity across the CPU/CUDA/Vulkan/Metal feature matrix. Quantized q5 ggml carries a small WER penalty vs f16; distil models are English-centric (v3) which conflicts with the app's multilingual positioning. Changing DEFAULT_WHISPER_MODEL or auto-select behavior alters accuracy/perf expectations for existing users and should be gated behind detected hardware, not applied globally. GPU→CPU fallback trades a hard failure for a large latency increase, so it must be clearly surfaced in the UI to avoid 'why is it suddenly slow' confusion. The N-copy parallel path is currently unreachable, so its fix is preventative, not user-visible today.


---

## Whisper language handling / mis-detection

**Maturity:** `partial`  ·  verified (high confidence)

**Where it lives — file reference**

- `frontend/src-tauri/src/lib.rs`
- `frontend/src-tauri/src/whisper_engine/whisper_engine.rs`
- `frontend/src-tauri/src/audio/transcription/worker.rs`
- `frontend/src-tauri/src/audio/vad.rs`
- `frontend/src-tauri/src/audio/retranscription.rs`
- `frontend/src-tauri/src/whisper_engine/parallel_processor.rs`
- `frontend/src-tauri/src/summary/language_detection.rs`
- `frontend/src-tauri/src/summary/processor.rs`
- `frontend/src/constants/languages.ts`
- `frontend/src/components/LanguageSelection.tsx`
- `frontend/src/contexts/ConfigContext.tsx`
- `frontend/src/components/MeetingDetails/RetranscribeDialog.tsx`
- `frontend/src/components/ImportAudio/ImportAudioDialog.tsx`

**How it works today**

Transcription language is driven by ONE global in-memory setting, not the whisper model itself. `lib.rs:68-69` defines `static LANGUAGE_PREFERENCE: LazyLock<StdMutex<String>>` defaulting to `"auto-translate"`. `set_language_preference` (lib.rs:376-383) mutates it in memory only (NO Rust-side persistence); `get_language_preference_internal` (lib.rs:386-388) reads it.

Both whisper transcribe functions in `whisper_engine/whisper_engine.rs` — `transcribe_audio` (line 633) and `transcribe_audio_with_confidence` (line 516) — translate the preference to whisper-rs FullParams at lines 535-541 and 652-658 identically:
  `Some("auto") | None => (None, false)`  → whisper AUTO-DETECT, no translate
  `Some("auto-translate") => (None, true)` → whisper AUTO-DETECT + translate to English
  `Some(lang) => (Some(lang), false)`      → pinned language, transcribe
then `params.set_language(language_code); params.set_translate(should_translate);`. So "auto" and "auto-translate" both pass `None` to whisper.cpp, invoking whisper's built-in language auto-detection.

CRITICAL — detection is per-VAD-segment, not per-meeting. Live recording feeds each VAD speech segment separately: `audio/transcription/worker.rs:449-452` calls `transcribe_audio_with_confidence(speech_samples, language)` per chunk, and each call does an independent `ctx.create_state()` + `state.full(params, ...)` (whisper_engine.rs:584-585 and 739-740). whisper.cpp auto-detects language from the ~first 30s of the buffer it is given, but VAD segments (`audio/vad.rs:56` min_speech 250ms, bounded by ~2000ms redemption/silence) are only a few seconds long. Short, independent buffers → whisper re-guesses language every segment → the flip-flopping the user sees (a Bangla/English utterance intermittently labeled Hindi/Arabic — both classic Whisper confusions on short Indic/low-resource audio). The retranscription path (`audio/retranscription.rs:381`) and parallel path (`whisper_engine/parallel_processor.rs:344-347`) are also per-segment.

Users CAN pin a language, but only in one place: `components/LanguageSelection.tsx` (rendered by `app/_components/SettingsModal.tsx:225`) carries the full ~99-language Whisper list INCLUDING Bengali `{code:'bn'}` at line 59. However the SEPARATE list `constants/languages.ts` is truncated to 39 languages and OMITS Bengali entirely (stops at Lithuanian); that truncated list is what `components/MeetingDetails/RetranscribeDialog.tsx:23` and `components/ImportAudio/ImportAudioDialog.tsx:38` use — so import and re-transcribe cannot select Bangla at all. Frontend default is `selectedLanguage='auto'` (ConfigContext.tsx:143, persisted to localStorage `primaryLanguage`, synced to Rust on mount at ConfigContext.tsx:214-225), which mismatches the Rust default `"auto-translate"`.

`summary/language_detection.rs` is unrelated to transcription accuracy — it runs `whatlang::detect` on already-transcribed text to pick the SUMMARY output language; its `summary_code_from_whatlang` (line 121) has no `Lang::Ben` arm and `summary/processor.rs:83 language_name_from_code` has no `"bn"` arm, so Bengali is unsupported for summaries too. Default transcript provider is actually Parakeet (`parakeet-tdt-0.6b-v3-int8`, ConfigContext.tsx:202-203); `parakeet_engine/parakeet_engine.rs` has no language parameter and v3 is European-languages-only, so Bangla is unsupported on the default engine regardless.

**Gaps**

- Root cause of mislabeling: when preference is 'auto'/'auto-translate', whisper.cpp auto-detects language INDEPENDENTLY on every short VAD segment (worker.rs:449-452 -> each is a fresh create_state()+full()). Short 1-5s buffers give whisper too little context (it wants ~30s), so detection flip-flops per segment (Bangla/English -> occasional Hindi/Arabic).
- No 'language lock': there is no mechanism to detect the language once (from the first N seconds or a dedicated detection pass) and reuse that code for the rest of the session. Every segment is a clean re-guess.
- Bengali is unselectable on 2 of 3 transcription surfaces: constants/languages.ts (used by import + retranscribe) is a 39-language subset that omits 'bn'; only the inline list in LanguageSelection.tsx (Settings/live) includes it. Users literally cannot pin Bangla when importing a file or re-transcribing a meeting.
- Two divergent hard-coded language lists (constants/languages.ts vs the inline array in LanguageSelection.tsx) with no shared source of truth -> guaranteed drift and inconsistent availability.
- Transcription-language selection is buried in the Settings modal; there is no language pin on the main recording surface, and no way to set/lock language per-meeting before recording (the LanguagePickerPopover is summary-only).
- Rust default is 'auto-translate' (translate everything to English) while the frontend default is 'auto' (keep original). If a recording begins before ConfigContext's mount-sync runs, non-English speech is silently translated to English -> surprising, and inconsistent with UI.
- 'auto-translate' overloads two orthogonal concepts (language detection + translate task). There is no explicit transcribe-vs-translate task toggle, and translation is impossible for a user who pins a specific language (set_translate is hard-coded false for pinned languages, whisper_engine.rs:538/655).
- No initial_prompt / vocabulary biasing and no per-chunk context carryover to stabilize detection or spelling.
- Summary-side language support (whatlang mapping in language_detection.rs and language_name_from_code in processor.rs) also omits Bengali, so even after a correct Bangla transcript the summary language would be flagged Unsupported.
- The DEFAULT engine is Parakeet v3 (European-only, no language param), which cannot transcribe Bangla at all; nothing warns the user or routes Bangla to Whisper.

**Recommendations**

- **[P0 · effort M] Add a per-session language lock for 'auto' mode (fixes the flip-flopping root cause)**
    - *Approach:* Stop re-detecting per VAD segment. When preference is 'auto'/'auto-translate', run language detection ONCE and reuse the result for the whole recording: buffer the first ~20-30s of speech (or the first few VAD segments concatenated) and call whisper's language-detect (whisper-rs exposes state.full with detect, or run whisper_lang_auto_detect on the mel) to get a single lang code; cache it in RecordingState / a per-session field and pass Some(code) to transcribe_audio for all subsequent segments. Alternatively (cheaper) reuse the existing whatlang detector on the first accumulated transcript text and then pin. Persist the locked code and surface it in the UI so the user can override.
    - *Why:* Each segment currently does an independent whisper auto-detect on 1-5s of audio (worker.rs:449-452, whisper_engine.rs:584-585/739-740); short buffers make detection unreliable and it changes segment to segment. Detecting once over a longer window and pinning removes the flip-flop entirely and matches how a meeting is actually monolingual-dominant.
- **[P0 · effort S] Unify the language lists into one shared constant and include Bengali + all Whisper languages everywhere**
    - *Approach:* Delete the truncated constants/languages.ts array and the inline array in LanguageSelection.tsx; export a single WHISPER_LANGUAGES source (the full ~99-entry list, which already contains {code:'bn',name:'Bengali'}) and import it in LanguageSelection.tsx, RetranscribeDialog.tsx (line 23) and ImportAudioDialog.tsx (line 38). Add a small searchable combobox (the app already has LanguagePickerPopover for summaries) so a 99-item list stays usable.
    - *Why:* Today Bangla can be pinned during live recording but NOT for import or re-transcribe because those import the 39-language subset that omits 'bn' (constants/languages.ts). The user's exact scenario (a Bangla meeting) cannot be corrected via re-transcribe. One list removes drift and guarantees parity.
- **[P1 · effort M] Promote explicit language pinning in the recording UX and warn on auto**
    - *Approach:* Surface the transcription-language selector on the main recording screen / pre-record dialog (not only in SettingsModal), defaulting to the user's last pinned language, with the existing 'Auto Detect may produce incorrect results' warning (LanguageSelection.tsx:213-217) shown inline. Optionally remember language per meeting. Keep it changeable before the recording starts.
    - *Why:* Pinning a language (set_language(Some('bn'))) is the single most reliable fix and the code already supports it end-to-end; the problem is discoverability. Most users never open Settings, so they stay on auto-detect and hit mislabeling.
- **[P1 · effort S] Align the Rust default with the UI and stop silent translate-to-English**
    - *Approach:* Change LANGUAGE_PREFERENCE default in lib.rs:69 from 'auto-translate' to 'auto' so pre-sync recordings keep the original language; and/or persist the transcription language on the Rust side (settings DB / config.rs) and load it at startup instead of relying on the ConfigContext mount-sync (ConfigContext.tsx:214-225).
    - *Why:* The Rust default 'auto-translate' translates non-English speech to English if a recording starts before the frontend syncs 'auto'. For a Bangla user this yields unexpected English output. Matching defaults and persisting server-side removes the startup race.
- **[P2 · effort M] Separate the transcribe-vs-translate task from language selection**
    - *Approach:* Replace the overloaded 'auto-translate' pseudo-language with an explicit boolean 'Translate to English' task toggle that is independent of the chosen/detected language, wiring it to params.set_translate. Allow translate=true even with a pinned source language (currently hard-coded false at whisper_engine.rs:538/655).
    - *Why:* Task (transcribe vs translate) and language are orthogonal in whisper. Today a user who pins Bangla cannot also get an English translation, and 'auto-translate' hides the fact that detection is still auto. An explicit toggle is clearer and more capable.
- **[P2 · effort M] Recommend/default a strong multilingual model and add a dedicated detection pass**
    - *Approach:* For non-English/low-resource languages, recommend large-v3 (already downloadable, whisper_engine.rs:929) over tiny/base, since small models mislabel Bangla far more. When locking language (P0), run detection with the largest available loaded model or a >=15s window and log the confidence; if confidence is low, keep the user's pinned language rather than the guess.
    - *Why:* Detection and transcription accuracy for Bangla scale strongly with model size; tiny/base are the worst offenders for Arabic/Hindi confusion. A longer-context, larger-model detection pass makes the P0 lock trustworthy.
- **[P2 · effort S] Add Bengali (and remaining Whisper languages) to summary language mapping**
    - *Approach:* Add `Lang::Ben => Some("bn")` in summary/language_detection.rs:121 and `"bn" => Some("Bengali")` in summary/processor.rs:83, and audit both maps against the unified Whisper language list so a correct Bangla transcript is not flagged Unsupported for summarization.
    - *Why:* Even after transcription is fixed, whatlang->code and code->name maps omit Bengali, so summaries for Bangla meetings fall through to Unsupported. Closing this makes the fix end-to-end.
- **[P3 · effort M] Warn/route when the default Parakeet engine can't handle the selected language**
    - *Approach:* Parakeet v3 (default per ConfigContext.tsx:202-203) is European-only and has no language param (parakeet_engine.rs). When the user's pinned/locked language is outside Parakeet's supported set (e.g., bn), show a warning and suggest switching to Whisper with the language pinned, or auto-route those meetings to Whisper.
    - *Why:* A Bangla user on the out-of-the-box Parakeet engine gets garbage regardless of language settings, with no explanation. Detecting the mismatch prevents a confusing dead-end.

**Risks:** Pinning/locking a language is a hard trade-off: genuinely code-switched or multilingual meetings will transcribe the non-dominant language poorly once locked — mitigate by making the lock a per-session default the user can override and by only auto-locking when detection confidence is high (otherwise fall back to the user's pinned choice). whisper-rs API surface for a standalone language-detect call varies by version (Cargo.toml pins whisper-rs); the P0 lock may need to detect via a first full() pass and read the detected lang id rather than a dedicated helper — verify the bound API before implementing. Changing the Rust default from 'auto-translate' to 'auto' alters output for any existing user who relied on implicit English translation before the frontend sync; call it out in release notes. Expanding the transcribe dropdowns to ~99 languages needs a searchable control or it becomes unusable. None of these changes touch audio capture/mixing, so recording-path risk is low; the main regression surface is the transcription worker and the shared language-list refactor (three call sites).


---

## Speaker identification / diarization

**Maturity:** `stub`  ·  verified (high confidence)

**Where it lives — file reference**

- `frontend/src-tauri/src/audio/stt.rs (dead, unregistered pyannote/embedding diarization code; speaker_embedding field)`
- `frontend/src-tauri/src/audio/mod.rs (module registry — proves stt.rs is not compiled)`
- `frontend/src-tauri/src/audio/transcription/worker.rs (real path; TranscriptUpdate.source hardcoded 'Audio' at line 211)`
- `frontend/src-tauri/src/audio/pipeline.rs (mic+system mixed at mix_window() line 826; chunk tagged DeviceType::Microphone // Mixed audio line 849; separate mic_buffer/system_buffer in AudioMixerRingBuffer)`
- `frontend/src-tauri/src/audio/recording_state.rs (DeviceType::Microphone/System enum — the source labels available upstream of the mix)`
- `frontend/src-tauri/migrations/20251110000001_add_speaker_field.sql (unused speaker TEXT column)`
- `frontend/src-tauri/src/database/models.rs (Transcript struct, no speaker field, line 26)`
- `frontend/src-tauri/src/database/repositories/transcript.rs (INSERT omits speaker, line 50)`
- `frontend/src-tauri/src/database/manager.rs (runs migrations, line 35)`
- `frontend/src-tauri/src/audio/audio_processing.rs (write_audio_to_file, mono channels=1, line 657)`
- `frontend/src/types/index.ts (Transcript/TranscriptUpdate/TranscriptSegmentData types — source field, no speaker)`
- `frontend/src-tauri/Cargo.toml (ort ONNX Runtime + silero_rs already present — line 106)`
- `README.md (diarization 'Coming Soon'/PRO — lines 47, 223, 231)`

**How it works today**

See area summary.

**Gaps**

- No speaker/source label reaches any transcript: worker emits source='Audio' unconditionally (worker.rs:211).
- The strongest available signal — mic vs system channel separation — is thrown away by mixing before transcription (pipeline.rs:826). The mic stream is almost always exactly the local user ('You') and system is everyone remote, yet this free ~2-way ground truth never surfaces.
- No speaker embedding / clustering in the live build: the only embedding code (stt.rs + crate::pyannote) is unregistered and its dependency module is absent.
- DB persistence for speakers is half-built: speaker column exists but Transcript model, INSERT, retrieval, and frontend types don't include it — so even a computed label cannot be stored or displayed.
- No frontend UI for speaker labels/colors/renaming; transcript rendering (TranscriptSegmentData) has no speaker concept.
- No speaker enrollment / naming (no way to map a voice to 'Alice').
- Recordings are saved as mixed mono (channels=1), so there is no on-disk channel separation to support an accurate offline re-diarization or import-time diarization.
- No handling of acoustic echo/cross-talk: remote voices leaking into the mic (played through speakers) would create phantom local speakers once diarization is added.
- No overlapping-speech handling (mixing makes overlap unrecoverable in the current path).

**Recommendations**

- **[P0 · effort M] ✅ SHIPPED (feature 001) — channel-based source attribution: mic='Me' vs system='Guest' (no ML)**
    - *Approach:* Stop pre-mixing for the transcription branch. In pipeline.rs, keep the mixer ONLY for the saved WAV/playback (STEP 4), but run VAD + transcription per source: gate the mic stream and the system stream separately (two VAD instances or per-source ring windows) and tag each resulting AudioChunk with its true DeviceType instead of the bogus `DeviceType::Microphone // Mixed audio` (pipeline.rs:844-850). Carry that source through: add `speaker: Option<String>` to TranscriptUpdate (worker.rs:27) and set it from chunk.device_type ('mic'->'You', 'system'->'Others') rather than 'Audio' (worker.rs:211); add `speaker` to the Transcript model (models.rs:26) and to the INSERT (transcript.rs:50 — the DB column already exists); add `speaker` to src/types/index.ts and render a labeled/color-coded speaker chip in the transcript view. Handle mic/system echo by suppressing a system segment when a near-identical mic segment overlaps (or vice-versa) using existing timestamps.
    - *Why:* For the dominant Meetily use case (one local user on a video call), mic-vs-system already yields near-perfect 2-speaker who-said-what with essentially zero model risk and no latency cost. It reuses the DeviceType the pipeline already has and the speaker column already migrated. This is the highest value-to-effort move and unblocks the whole DB/UI plumbing that later neural diarization also needs.
    - **✅ Shipped as feature 001 (2026-07, spec `specs/001-speaker-labels/`).** Delivered as **Level-1 channel attribution ("Me" = mic / "Guest" = system)** with a **non-destructive** design that differs from the approach above: the mixed WAV/transcription output stays **byte-identical** (no per-source re-VAD). Instead the already-separated pre-mix mic/system windows from `AudioMixerRingBuffer::extract_window()` feed a `SourceAttributionTimeline` (energy-dominance + dB-margin classifier → 4-state `microphone`/`system`/`mixed`/`unknown` + confidence, with a conservative "never a false Me" cross-talk guard). New **`audio_source` + `source_confidence`** columns (not the legacy unused `speaker` column) persist it; the worker attaches it per VAD speech segment, gated by a **Settings → Transcription** toggle (default ON). Levels 2 (neural in-channel diarization) and 3 (enrollment naming) below remain future work.
- **[P1 · effort L] In-channel neural diarization via ONNX speaker embeddings + online clustering**
    - *Approach:* Add a speaker-embedding model exported to ONNX and run it through the already-present `ort` runtime (Cargo.toml:106) — no new runtime dependency. Options: pyannote/wespeaker or SpeechBrain ECAPA-TDNN (192-d) or NVIDIA TitaNet-Large (exported to ONNX). For each VAD speech segment (already produced in pipeline.rs), compute an L2-normalized embedding, then cluster online per channel with cosine-distance agglomerative clustering / centroid matching (revive the vendored `EmbeddingManager` logic from stt.rs, or reimplement). Crucially, FUSE with the channel prior: cluster the system channel into remote speakers User 2..N, keep the mic channel as a single 'You' unless embeddings clearly show multiple in-room voices, and NEVER merge a mic cluster with a system cluster (hard constraint). Persist a per-segment speaker id + embedding; map cluster->label. Compute fbank features with a small Rust crate (e.g. knf-rs, as screenpipe does) or in-graph.
    - *Why:* Splits the remote side of a call into distinct people and supports in-room multi-person meetings, delivering true User 1..N. Running per channel with the mic/system hard constraint is dramatically more accurate than single-stream diarization because half the assignment problem is already solved by physics. The ONNX runtime and VAD segmentation the design needs already exist in the app.
- **[P1 · effort M] Enrollment-based speaker naming (voice profiles -> real names)**
    - *Approach:* Add a 'voice profiles' table storing centroid embeddings per person. Let users enroll by recording a few seconds or by naming a cluster in a finished meeting ('User 2' -> 'Alice'); store the cluster centroid as that person's profile. At diarization time, match each segment/cluster centroid to enrolled profiles by cosine similarity above a threshold, falling back to 'User N' when unknown. Reuse the same embedding model from the P1 item. Surface rename + 'remember this voice' actions in the transcript UI.
    - *Why:* Turns anonymous User 1..N into persistent, human-meaningful names across meetings, which is the actual end-user goal. Low marginal cost once embeddings exist; a simple nearest-centroid match. Also improves accuracy by anchoring clusters to known references.
- **[P2 · effort M] Persist dual-channel (stereo: mic=L, system=R) recording**
    - *Approach:* Change the recording writer from mono (audio_processing.rs:657 channels=1) to interleaved stereo where left=mic, right=system, feeding un-mixed windows from AudioMixerRingBuffer into the recording branch. Keep a mixed-mono export option for compatibility/playback if needed. Update decoder/import to recognize the L/R convention.
    - *Why:* Preserves ground-truth source separation on disk, which enables perfect channel diarization during import and a high-accuracy offline re-diarization pass, and future-proofs recordings before the mix is irreversibly baked in. Small, isolated change with large downstream leverage.
- **[P2 · effort XL] Offline high-accuracy re-diarization pass (WhisperX / pyannote 3.x / NeMo Sortformer)**
    - *Approach:* Add an optional post-meeting job hung off the existing retranscription infra (audio/retranscription.rs, import.rs) that re-processes the saved recording where latency is irrelevant. Two implementation paths: (a) pure-Rust/ONNX using the same embedding model plus a stronger offline clustering (spectral clustering / VBx) and forced alignment for word-level speaker timing; or (b) a bundled Python sidecar shipping pyannote-audio 3.x (segmentation-3.0 + wespeaker embeddings) or NVIDIA NeMo Sortformer for end-to-end diarization, invoked as a child process. If dual-channel recordings (P2) are available, run diarization per channel for best accuracy. Store word/segment-level speaker labels back into the transcripts table and re-render.
    - *Why:* Gives best-in-class accuracy (overlap-aware, global clustering, forced alignment) for the who-said-what deliverable without hurting real-time UX, and matches the app's local-first constraint. A sidecar keeps the heavy ML out of the release binary while staying fully offline. Reuses existing retranscription plumbing.
- **[P3 · effort M] Acoustic echo cancellation / cross-talk guard before diarization**
    - *Approach:* Before per-channel embedding/clustering, suppress remote audio that bleeds into the mic (speaker playback picked up by the microphone) and vice-versa, using time-aligned energy/cross-correlation between the mic and system windows the ring buffer already holds, or an AEC (e.g. speexdsp/webrtc-audio-processing). Feed the channel identity as a hard prior so an echoed remote voice in the mic is not clustered as a new local speaker.
    - *Why:* Without this, echo/cross-talk is the main source of phantom/duplicate speakers once diarization is enabled, especially for laptop-speaker (non-headphone) users. Protects the accuracy gains from the P0/P1 work.

**Risks:** Refactoring the pipeline to transcribe per-source (P0) touches the hot audio path (pipeline.rs) and the worker's ordered-emission logic (NUM_WORKERS=1 for chronological order in worker.rs:67); interleaving two sources requires timestamp-ordered merge to avoid jumbled transcripts. Real-time online clustering can drift in speaker count (over/under-splitting) and is sensitive to short segments and VAD boundaries — mitigate with the channel hard-constraint and minimum-duration gating (segments already filtered to >=800 samples, pipeline.rs:840). Model licensing/distribution is a real constraint for a local-first app: pyannote weights are HF-gated (acceptance required), NeMo/TitaNet carry NVIDIA licenses, ECAPA via SpeechBrain is friendlier — pick weights redistributable in an offline installer and pin ONNX exports. Echo/cross-talk (laptop-speaker users) will create phantom speakers unless AEC (P3) lands alongside diarization. Overlapping speech is unrecoverable in the current mixed path — only channel separation (P0) or an overlap-aware offline model (P2) addresses it. The orphaned speaker column and dead stt.rs indicate a prior half-started attempt; reviving stt.rs's pyannote path requires porting the missing crate::pyannote module (fbank + ONNX), so budget for that rather than assuming it works. Finally, README markets diarization as a PRO/paid feature — confirm product intent before shipping it in Community to avoid channel conflict.


---

## Parakeet ASR engine

**Maturity:** `functional`  ·  verified (high confidence)

**Where it lives — file reference**

- `frontend/src-tauri/src/parakeet_engine/model.rs`
- `frontend/src-tauri/src/parakeet_engine/parakeet_engine.rs`
- `frontend/src-tauri/src/parakeet_engine/commands.rs`
- `frontend/src-tauri/src/parakeet_engine/mod.rs`
- `frontend/src-tauri/src/audio/transcription/engine.rs`
- `frontend/src-tauri/src/audio/transcription/parakeet_provider.rs`
- `frontend/src-tauri/src/audio/transcription/provider.rs`
- `frontend/src-tauri/src/audio/transcription/worker.rs`
- `frontend/src-tauri/src/audio/retranscription.rs`
- `frontend/src-tauri/src/audio/import.rs`
- `frontend/src-tauri/src/config.rs`
- `frontend/src-tauri/src/onboarding.rs`
- `frontend/src-tauri/Cargo.toml`
- `frontend/src/lib/parakeet.ts`
- `frontend/src/components/LanguageSelection.tsx`

**How it works today**

Parakeet is a fully-wired, production ASR engine and is in fact the DEFAULT transcription provider. `onboarding.rs::complete_onboarding` (lines 194-203) always saves `provider="parakeet", model=DEFAULT_PARAKEET_MODEL` ("parakeet-tdt-0.6b-v3-int8", config.rs:12). Both `audio/transcription/engine.rs::validate_transcription_model_ready` and `get_or_init_transcription_engine` fall back to "parakeet" whenever no transcript config is found (engine.rs:72-87, 167-183).

Architecture: `parakeet_engine/model.rs` (498 lines) is a real, non-trivial ONNX inference implementation over the `ort` 2.0.0-rc.10 crate + `ndarray` 0.16. It loads three ONNX sessions — encoder-model, decoder_joint-model (TDT joint), and nemo128 (preprocessor) — plus a vocab.txt with SentencePiece `▁`→space handling (model.rs:140-176). `recognize_batch`→`decode_sequence` implements greedy Token-and-Duration Transducer (TDT) decoding: it splits joint logits into vocab vs. duration heads, argmaxes tokens, and advances frames by the predicted duration (`TDT_DURATIONS=[0,1,2,3,4]`), with an RNN-T greedy fallback and a `MAX_TOKENS_PER_STEP=3` runaway guard (model.rs:344-432). `transcribe_samples` is hardcoded to batch_size=1 (model.rs:476-480).

`parakeet_engine.rs` (1088 lines) handles the model catalog (only two entries: v3-int8 default + v2-int8, lines 174-177), discovery/validation with file-size corruption checks, and a robust resumable HTTP downloader (Range requests, 416 handling, per-chunk 30s timeout, cancel flag, active-download dedup). Note the v3 weights download from a self-hosted host `meetily.towardsgeneralintelligence.com` while v2 comes from HuggingFace `istupakov/parakeet-tdt-0.6b-v2-onnx` (lines 594-599).

Integration is clean: a unified `TranscriptionProvider` async trait (provider.rs) with `ParakeetProvider` (parakeet_provider.rs), a `TranscriptionEngine` enum with Whisper/Parakeet/Provider variants (engine.rs:15-19), used by the live pipeline worker (worker.rs), plus batch `import.rs` and `retranscription.rs` (both branch on `use_parakeet = provider=="parakeet"`). 14 Tauri commands are registered in lib.rs (571-584) and the engine is initialized on startup (lib.rs:464-472). Frontend surface: `lib/parakeet.ts` (ParakeetAPI + MODEL_DISPLAY_CONFIG), `components/ParakeetModelManager.tsx`, and provider-aware `LanguageSelection.tsx`.

Critical characteristic: inference is CPU-ONLY. `model.rs::init_session` (line 92) builds sessions with only `CPUExecutionProvider::default()`, and `ort` is declared in Cargo.toml (line 106) with NO features, so it uses the default `download-binaries` CPU build with no CUDA/CoreML/DirectML/TensorRT EP. `intra_threads`/`inter_threads` are never set (always None, model.rs:120-124), so ORT uses its default thread pool. This contrasts sharply with Whisper, which enables Metal+CoreML on macOS and CUDA on Win/Linux (Cargo.toml:46-47, 178).

**Gaps**

- CPU-ONLY inference: model.rs:92 registers only CPUExecutionProvider; ort (Cargo.toml:106) has no GPU features. The default engine gets zero hardware acceleration on any platform, while Whisper gets Metal/CoreML/CUDA. The 600M-param encoder on CPU undermines the 'real-time' claims for long meetings, especially on Windows (the user's platform) where there is no DirectML/CUDA path at all.
- Language is hard-ignored: ParakeetProvider::transcribe (parakeet_provider.rs:29-34) discards the language hint and only logs a warning; LanguageSelection.tsx restricts Parakeet to auto-detect only (lines 133-137, 200-206). parakeet-tdt-0.6b-v3 is multilingual (~25 European languages) but users cannot pin a language or translate, and non-European languages are unsupported entirely — directly relevant to the user's language/accuracy issues.
- FP32 model is advertised but undeliverable: lib/parakeet.ts defines 'parakeet-tdt-0.6b-v3-fp32' (Precise tier, MODEL_DISPLAY_CONFIG lines 54-59, PARAKEET_MODEL_CONFIGS 80-86) but discover_models in parakeet_engine.rs (174-177) only lists the two int8 models. The higher-accuracy option is a dead UI entry — it can never reach Available.
- No diarization / no Sortformer anywhere. The `speaker` DB column (migration 20251110000001) only stores 'mic' vs 'system' audio source, not speaker identity. stt.rs has a `speaker_embedding: Vec<f32>` field but the module is orphaned (not declared in audio/mod.rs) and the value is always empty. Speaker attribution is limited to channel source.
- No confidence or partial results from Parakeet: TranscriptResult.confidence=None, is_partial=false (parakeet_provider.rs:39-40). worker.rs sets Parakeet's confidence threshold to 0.0 (line 158), so nothing can be filtered — low-quality/hallucinated segments pass through unchecked, unlike Whisper's 0.3 gate.
- Self-hosted single point of failure for the default model: v3 int8 weights come from meetily.towardsgeneralintelligence.com (parakeet_engine.rs:598), not a HuggingFace mirror. If that host is down, the default onboarding transcription engine cannot be installed.
- Duplicated/divergent models-dir logic: engine.new_with_models_dir (parakeet_engine.rs:126-146) has its own dev/prod fallback, but commands.set_models_directory (commands.rs:15-33) always injects app_data_dir/models; two code paths compute the same location differently.
- ORT threading untuned (intra/inter threads None) and batch decoding unused (batch_size hardcoded to 1), leaving CPU throughput on the table for batch import/retranscription.
- Model catalog is hardcoded to exactly two variants; no v3-fp32, no other Parakeet families (CTC/RNNT, dedicated English vs multilingual), limiting the accuracy/speed tradeoff space users can pick from.

**Recommendations**

- **[P0 · effort L] Enable hardware-accelerated ONNX execution providers for Parakeet**
    - *Approach:* Add ort GPU features and register EPs with graceful fallback in model.rs::init_session. Per-platform: CoreML on macOS (ort features=["coreml"]), CUDA and/or DirectML on Windows/Linux (features=["cuda","directml"]), always ending with CPUExecutionProvider as fallback via `.with_execution_providers([CoreML/CUDA/DirectML.build(), CPU.build()])`. Mirror the existing per-platform Cargo feature gating already used for whisper-rs (Cargo.toml:46-47,178). DirectML is the highest-leverage add because it covers all Windows GPUs (the user's platform) with no CUDA toolchain.
    - *Why:* This is the single biggest lever. Parakeet is the DEFAULT engine yet runs CPU-only everywhere, so it currently gets none of the acceleration Whisper enjoys. GPU EPs make the advertised real-time performance real, cut latency on long meetings, and reduce the CPU contention that competes with live audio mixing/VAD.
- **[P1 · effort S] Tune ORT session threading**
    - *Approach:* Pass intra_threads = physical core count (e.g. via num_cpus or sysinfo, already a dependency) into init_session (model.rs:120-124) instead of None; benchmark with_parallel_execution on/off for the encoder. Keep it modest to avoid starving the real-time audio pipeline.
    - *Why:* Quick, low-risk CPU throughput win that helps immediately on machines without a usable GPU EP and speeds batch import/retranscription.
- **[P1 · effort S] Reconcile the FP32 'Precise' model: ship it or remove it**
    - *Approach:* Either add 'parakeet-tdt-0.6b-v3-fp32' to discover_models' model_configs (parakeet_engine.rs:174-177) with correct file list/sizes and a real download URL, or delete the FP32 entries from lib/parakeet.ts (MODEL_DISPLAY_CONFIG/PARAKEET_MODEL_CONFIGS). If shipped, it directly gives accuracy-sensitive users a higher-quality option.
    - *Why:* Today the higher-accuracy tier is a phantom UI option that can never become Available, which both misleads users and blocks the obvious accuracy remedy.
- **[P1 · effort M] Make provider selection language-aware and expose v3 multilingual routing**
    - *Approach:* In LanguageSelection.tsx surface which languages Parakeet v3 actually supports, and when the user needs a language outside that set (or needs translation), auto-suggest/route to Whisper large-v3 (99 languages, already the DEFAULT_WHISPER_MODEL). In parakeet_provider.rs, stop silently discarding the language hint — validate it against v3's supported set and surface an actionable error/warning event rather than a log-only warning. Optionally investigate whether the v3 ONNX export accepts a language conditioning input.
    - *Why:* Directly targets the user's language/accuracy problems. Parakeet v3 is SOTA for English + European languages but useless outside them; giving users a clear, automatic Whisper fallback prevents silent mis-transcription of unsupported languages.
- **[P1 · effort S] Add a self-hosted download fallback / HuggingFace mirror for the v3 model**
    - *Approach:* In download_model_detailed (parakeet_engine.rs:594-599) add a HuggingFace mirror as primary or fallback for v3 int8 (as already done for v2), so a single self-hosted host outage doesn't block the default engine install.
    - *Why:* The default onboarding transcription path depends on one self-hosted domain; a HF fallback removes a single point of failure for first-run setup.
- **[P2 · effort XL] Add speaker diarization via NVIDIA Sortformer (ONNX) paired with Parakeet**
    - *Approach:* Export Sortformer (streaming diarizer) to ONNX and run it through the existing ort/ndarray stack as a new module (e.g. diarization_engine/) producing per-frame speaker IDs; align its segments with Parakeet's TDT timestamps (already computed in model.rs decode_tokens) and populate the existing transcripts.speaker column with real speaker labels instead of just mic/system. Gate behind a beta flag and CPU/GPU EP like Parakeet.
    - *Why:* Real multi-speaker attribution is a genuine missing capability (current 'speaker' = channel source only). Sortformer shares the ort runtime already in the tree, and pairing it with Parakeet's timestamps is the natural, infra-consistent way to add diarization to a meeting-notes product.
- **[P2 · effort M] Derive a confidence/quality signal for Parakeet segments**
    - *Approach:* Compute a per-segment score from the joint-network logits (e.g. mean softmax probability of emitted tokens) in decode_sequence (model.rs), plumb it through TranscriptResult.confidence, and apply a non-zero threshold in worker.rs (currently 0.0, line 158) to filter obvious garbage/hallucinations.
    - *Why:* Parakeet currently has no quality gate, so bad segments always pass while Whisper's do not. A cheap logit-derived score enables consistent filtering and improves perceived accuracy.
- **[P3 · effort S] Unify the Parakeet models-directory resolution**
    - *Approach:* Have commands.rs pass the resolved app_data_dir and let engine.new_with_models_dir own the single dev/prod + 'parakeet' subdir logic (or vice versa), removing the divergent computation between commands.rs:15-33 and parakeet_engine.rs:126-146.
    - *Why:* Two code paths computing the same model location invite subtle 'model not found after download' bugs; consolidating removes a class of path drift.

**Risks:** Dependency maturity: `ort` is pinned to 2.0.0-rc.10 (a release candidate) with API churn risk, and its default `download-binaries` feature fetches the ONNX Runtime binary from a CDN at build time — a reproducible-build/offline-build and supply-chain consideration, and the vehicle through which any GPU EP libraries would also be pulled. Enabling GPU EPs (P0) adds per-platform build complexity and larger binaries (CUDA/DirectML/CoreML), and CUDA specifically needs a matching runtime on the user's machine — mitigate with strict CPU fallback in with_execution_providers and feature-gated builds mirroring the existing whisper-rs pattern. Accuracy risk: the int8 default trades some WER for speed and there is currently no confidence gate, so hallucinated segments pass through silently. Language risk: v3 covers only ~25 European languages and the code ignores the language hint entirely, so users with other languages get silently degraded output unless routed to Whisper. Availability risk: the default v3 model downloads from a single self-hosted domain. Diarization is entirely absent (Sortformer work is greenfield and XL). The orphaned stt.rs with its unused speaker_embedding field is dead code that could mislead future contributors into thinking diarization exists.


---

## Custom AI model connector

**Maturity:** `functional`  ·  verified (high confidence)

**Where it lives — file reference**

- `frontend/src-tauri/src/summary/llm_client.rs`
- `frontend/src-tauri/src/summary/processor.rs`
- `frontend/src-tauri/src/summary/service.rs`
- `frontend/src-tauri/src/summary/mod.rs`
- `frontend/src-tauri/src/summary/commands.rs`
- `frontend/src-tauri/src/api/api.rs`
- `frontend/src-tauri/src/ollama/ollama.rs`
- `frontend/src-tauri/src/openai/openai.rs`
- `frontend/src-tauri/src/anthropic/anthropic.rs`
- `frontend/src-tauri/src/groq/groq.rs`
- `frontend/src-tauri/src/openrouter/openrouter.rs`
- `frontend/src-tauri/src/summary/summary_engine/client.rs`
- `frontend/src-tauri/src/summary/summary_engine/sidecar.rs`
- `frontend/src-tauri/src/summary/summary_engine/models.rs`
- `frontend/src-tauri/src/database/repositories/setting.rs`
- `frontend/src/components/ModelSettingsModal.tsx`
- `frontend/src/components/SummaryModelSettings.tsx`

**How it works today**

All LLM summary generation is routed through a single dispatcher in `summary/llm_client.rs::generate_summary`, which branches on the `LLMProvider` enum (`OpenAI | Claude | Groq | Ollama | OpenRouter | BuiltInAI | CustomOpenAI`). Non-Claude cloud/OpenAI-compat providers share one `ChatRequest`/`ChatResponse` shape hitting `/chat/completions`; Claude uses its own `/v1/messages` request/response (`x-api-key` + `anthropic-version: 2023-06-01`); BuiltInAI early-returns to a local sidecar. `summary/processor.rs::generate_meeting_summary` orchestrates chunk→combine→final-report→(translate|normalize) passes, all using the SAME model. `summary/service.rs::process_transcript_background` resolves provider, API key, ollama endpoint, and custom-openai config, computes a token threshold (dynamic Ollama context via `ollama/metadata.rs` cache; registry context for BuiltInAI; 100000 'unlimited' for cloud/custom), then persists via `summary_processes`. The frontend polls `api_get_summary` — there is NO streaming./n/nProvider wiring status (backend call + settings UI in `src/components/ModelSettingsModal.tsx`):/n- OLLAMA — fully wired. `ollama/ollama.rs` lists models (HTTP `/api/tags` with retry+backoff, CLI fallback for localhost, 5s timeout), `pull_ollama_model` streams NDJSON download progress via Tauri events, `delete_ollama_model`, `get_ollama_model_context`. Multi-level chunking for long transcripts. Best-supported provider./n- BUILT-IN AI — fully wired. Local `llama-helper` sidecar (`summary/summary_engine/{client,sidecar,model_manager,models}.rs`): registry of qwen3.5:2b/4b + gemma3:1b/4b, per-model sampling presets + chat templates, hardware-based recommended model, download/delete/is-ready commands, robust process lifecycle (health, keep-alive, idle timeout, graceful+force shutdown, RAII request counting). JSON request/response over stdin/stdout — no token streaming./n- OPENAI (`openai/openai.rs`), CLAUDE (`anthropic/anthropic.rs`), GROQ (`groq/groq.rs`) — fully wired: model listing with 5-min RwLock cache, hardcoded fallback lists, chat-model filtering, plaintext key storage; generation works. Frontend auto-fetches models when a key is present./n- OPENROUTER (`openrouter/openrouter.rs`) — partial. Listing works but uses `reqwest::blocking::Client` inside a SYNCHRONOUS `#[command]` (blocks the async runtime), NO cache, NO fallback, NO chat filtering (returns entire catalog), and passes no API key. Generation works but omits OpenRouter's `HTTP-Referer`/`X-Title` attribution headers./n- CUSTOM OPENAI — partial/works-with-caveats. `api/api.rs` provides `api_save_custom_openai_config`, `api_get_custom_openai_config`, `api_test_custom_openai_connection` (validates URL + probes `/chat/completions`, correctly omitting auth when no key). Config (`CustomOpenAIConfig` in `summary/mod.rs`: endpoint, apiKey?, model, maxTokens?, temperature?, topP?) is stored as a JSON blob in `settings.customOpenAIConfig` (`database/repositories/setting.rs`). It is the only provider whose max_tokens/temperature/top_p are actually applied to generation. Settings UI has endpoint/model/key fields, advanced params, and a Test Connection button./n/nPer-task model selection exists only at the coarse SUMMARY-vs-TRANSCRIPTION boundary (`api_get_model_config` vs `api_get_transcript_config`); within summarization one model does every pass. API keys are stored in plaintext columns of the SQLite `settings` table (`openaiApiKey`, `anthropicApiKey`, `groqApiKey`, `openRouterApiKey`, `ollamaApiKey`) with no OS-keychain layer.

**Gaps**

- Custom OpenAI generation path ALWAYS injects `Authorization: Bearer <key>` even when the user set no key — sending an empty `Bearer ` header (llm_client.rs lines 204-211, since custom api_key defaults to ""). This breaks no-auth local servers (llama.cpp server, vLLM, LM Studio without auth) that reject malformed bearer tokens — while `api_test_custom_openai_connection` correctly OMITS the header, so 'Test Connection' passes but real summarization fails. Directly undermines the headline 'truly generic endpoint' capability.
- No streaming of LLM output to the UI. `generate_summary` uses buffered `response.json::<ChatResponse>()`; the sidecar is request/response JSON. Frontend only polls `api_get_summary` for terminal status, so users see nothing until the full (multi-pass) summary completes — no token-by-token or per-section progress.
- Custom endpoint requires manual model-name entry; no attempt to list models from the endpoint's `/v1/models`, unlike every other provider. Poor UX and error-prone.
- 'Truly generic' is really 'Bearer-token OpenAI-compatible only'. Azure OpenAI (needs `api-key` header, `?api-version=`, deployment-based URLs), and gateways needing custom/extra headers are unsupported. No custom-header or alternate-auth support.
- Claude output is hardcoded to `max_tokens: 2048` (llm_client.rs line 248) — long structured reports can be silently truncated. Non-custom OpenAI-compat providers send no max_tokens at all.
- max_tokens / temperature / top_p are honored ONLY for CustomOpenAI; OpenAI, Groq, OpenRouter, Claude, and Ollama ignore them (provider defaults), so users cannot tune output for those providers.
- No retry/backoff on generation calls (only model listing and Ollama pull retry). A single transient 5xx/network blip fails the whole summary. Timeout is 300s (`REQUEST_TIMEOUT_DURATION`) but the error message says 'timed out after 60 seconds' in two places — misleading.
- OpenRouter listing uses a blocking HTTP client in a sync command (blocks the runtime), lacks caching, fallback, chat-filtering, and API-key auth; generation omits OpenRouter `HTTP-Referer`/`X-Title` attribution headers.
- API keys persisted in plaintext SQLite (`settings` columns; custom-openai key inside a JSON blob). No OS keychain / Stronghold / encryption at rest.
- Only one model is used for all summarization sub-tasks (chunk, combine, final report, translate, English-normalize). No per-sub-task model selection to trade cost vs. quality.
- Dead/mismatched field: the frontend reads `customConfig.displayName` / sets `data.customOpenAIDisplayName` (SummaryModelSettings.tsx, ModelSettingsModal), but `CustomOpenAIConfig` has no `displayName` field — it is never stored or returned.
- No token-usage / cost surfacing. OpenRouter pricing is fetched for the model list but never used for accounting or display; no usage tracking for any provider.
- Only Custom OpenAI has an explicit connection/health test; other providers infer reachability indirectly from model-listing success. Non-2xx error bodies are returned verbatim to the UI (potential provider-detail leakage).
- Provider logic is spread across many `match` arms (auth, URL, request body, response parsing, key resolution) rather than a `Provider` trait — adding a provider touches the enum plus several match sites and the frontend union type.

**Recommendations**

- **[P0 · effort S] Fix empty-Bearer header on the Custom OpenAI generation path**
    - *Approach:* In llm_client.rs, gate the `Authorization` header insertion on a non-empty, trimmed api_key (mirror `api_test_custom_openai_connection` and Ollama, which send no auth when unset). Add a regression test asserting no auth header is sent for a keyless CustomOpenAI request.
    - *Why:* This is the flagship 'generic local endpoint' feature and it currently fails for no-auth servers while the Test Connection button falsely reports success — a confusing, high-impact correctness bug.
- **[P1 · effort L] Stream LLM output to the UI**
    - *Approach:* Add `stream: true` SSE handling for OpenAI-compatible providers (OpenAI/Groq/OpenRouter/Ollama/CustomOpenAI) and stream sidecar tokens (already line-based on stdout). Emit incremental Tauri events (e.g. `summary-token`/`summary-progress`) consumed by the summary panel; keep the buffered path as fallback. Enables earlier, more responsive cancellation too.
    - *Why:* Biggest perceived-performance/UX win; local models especially feel slow when the whole multi-pass summary must finish before anything renders.
- **[P1 · effort M] Auto-list models for the Custom OpenAI endpoint**
    - *Approach:* Add a command that GETs `{endpoint}/models`, populates the model combobox, and gracefully falls back to manual entry (reuse the cache+fallback pattern from openai.rs). Wire into ModelSettingsModal's custom-openai section.
    - *Why:* Brings the generic endpoint to parity with other providers and removes a common source of typo-driven 404s.
- **[P1 · effort S] Expose generation params for all providers and raise/uncap Claude max_tokens**
    - *Approach:* Thread max_tokens/temperature/top_p (already in CustomOpenAIConfig) into the ChatRequest for OpenAI/Groq/OpenRouter/Ollama and into ClaudeRequest; default Claude to a higher, model-aware max_tokens (e.g. 8192) instead of 2048. Surface optional controls in settings.
    - *Why:* Silent 2048-token truncation corrupts long reports; users cannot currently tune quality/length for cloud providers.
- **[P2 · effort M] Harden OpenRouter listing + add attribution headers**
    - *Approach:* Convert `get_openrouter_models` to async `reqwest::Client`, add a 5-min cache, a fallback list, chat-model filtering, and pass the stored API key. In generation, add `HTTP-Referer` and `X-Title` headers per OpenRouter guidance.
    - *Why:* Blocking call can freeze the async runtime; the unfiltered, uncached full catalog is a poor, slow list; attribution headers are best practice and can affect rate limits.
- **[P2 · effort M] Encrypt API keys at rest**
    - *Approach:* Store secrets in the OS keychain via the `keyring` crate (or Tauri Stronghold), keeping only a reference in SQLite; migrate existing plaintext columns on first run.
    - *Why:* A privacy-first local app currently keeps OpenAI/Claude/Groq/OpenRouter keys in plaintext SQLite, readable by any process with disk access.
- **[P2 · effort S] Add generation retry/backoff and fix error messaging**
    - *Approach:* Wrap generate_summary HTTP calls in bounded retry with exponential backoff for transient 429/5xx/network errors; correct the two 'timed out after 60 seconds' strings to reflect the 300s timeout; return typed/categorized errors to the frontend instead of raw bodies.
    - *Why:* One transient blip currently fails an entire multi-pass summary; misleading timeout text hampers support/debugging.
- **[P3 · effort L] Support Azure OpenAI and arbitrary-header/auth endpoints**
    - *Approach:* Extend CustomOpenAIConfig with an auth-style selector (Bearer vs `api-key` header), optional api-version query param, deployment-aware URL templating, and a user-defined custom-headers map; apply them in both the test and generation paths.
    - *Why:* Makes the connector genuinely 'any OpenAI-compatible endpoint' (Azure, corporate gateways) rather than Bearer-only.
- **[P3 · effort M] Introduce a Provider trait and remove dead config fields**
    - *Approach:* Refactor per-provider concerns (endpoint, auth headers, request/response mapping, key resolution) behind a trait with one impl per provider; delete the unused `displayName`/`customOpenAIDisplayName` frontend/back mismatch. Optionally allow per-sub-task model overrides (chunk vs final).
    - *Why:* Reduces match-arm sprawl, makes adding providers safe and localized, and eliminates confusing dead code; opens the door to cost/quality per-task tuning.

**Risks:** Highest-severity issue is a correctness bug that defeats the connector's headline value: the Custom OpenAI generation path sends an empty `Authorization: Bearer ` header when no key is set, so keyless local servers can pass 'Test Connection' yet fail real summarization — a confusing, hard-to-diagnose failure. Secondary risks: plaintext API-key storage in SQLite (privacy exposure inconsistent with the app's local-first promise); Claude's hardcoded 2048-token cap silently truncating long reports; OpenRouter's blocking listing call able to stall the async runtime and returning an unbounded unfiltered catalog; no generation retry so transient network blips waste a full multi-pass run; and verbatim provider error bodies surfaced to the UI. None of these block core functionality for the well-trodden Ollama/Built-in/OpenAI/Claude/Groq paths, which are solid, but they concentrate on exactly the 'custom/generic endpoint' surface this review targets.


---

## Custom summary templates

**Maturity:** `partial`  ·  verified (high confidence)

**Where it lives — file reference**

- `frontend/src-tauri/src/summary/templates/types.rs`
- `frontend/src-tauri/src/summary/templates/loader.rs`
- `frontend/src-tauri/src/summary/templates/defaults.rs`
- `frontend/src-tauri/src/summary/templates/mod.rs`
- `frontend/src-tauri/src/summary/template_commands.rs`
- `frontend/src-tauri/src/summary/processor.rs`
- `frontend/src-tauri/src/summary/service.rs`
- `frontend/src-tauri/templates/*.json (6 bundled templates + README.md)`
- `frontend/src-tauri/src/lib.rs (command registration ~671-673; set_bundled_templates_dir ~504-507)`
- `frontend/src-tauri/tauri.conf.json (resources: templates/*.json)`
- `frontend/src/hooks/meeting-details/useTemplates.ts`
- `frontend/src/hooks/meeting-details/useSummaryGeneration.ts`
- `frontend/src/components/MeetingDetails/SummaryGeneratorButtonGroup.tsx`

**How it works today**

Meetily has a working but READ-ONLY template system. Schema is defined in `frontend/src-tauri/src/summary/templates/types.rs`: `Template { name, description, sections: Vec<TemplateSection> }` and `TemplateSection { title, instruction, format ("paragraph"|"list"|"string"), item_format?, example_item_format? }`, with `Template::validate()` enforcing non-empty name/description/sections and a valid format enum. Two render methods drive the LLM: `to_markdown_structure()` (produces the skeleton `# <Add Title here>` + bold section headers) and `to_section_instructions()` (per-section LLM guidance). These feed `build_final_report_system_prompt()` in `processor.rs::generate_meeting_summary()`, which injects the template into the final-report system prompt./n/nLoading is a 3-tier fallback in `templates/loader.rs::get_template()`: user custom dir (`%APPDATA%//Meetily//templates//` via `dirs::data_dir()`) → bundled resources dir → embedded built-ins, with custom overriding bundled overriding built-in by matching `{id}.json`. `list_template_ids()`/`list_templates()` union all three sources by scanning directories. Bundled templates are shipped as Tauri resources (`tauri.conf.json` → `"resources": ["templates/*.json"]`) and the dir is wired at startup in `lib.rs` (~line 504-507, `set_bundled_templates_dir`). There are 6 bundled JSON files in `frontend/src-tauri/templates/`: daily_standup, standard_meeting, project_sync, retrospective, sales_marketing_client_call, psychatric_session. `defaults.rs` embeds only 2 of these (daily_standup, standard_meeting) as compile-time `include_str!` fallbacks./n/nExactly THREE Tauri commands are registered (`lib.rs` ~671-673, defined in `template_commands.rs`): `api_list_templates` (id/name/description), `api_get_template_details` (id/name/description + section TITLES only), and `api_validate_template` (validates a JSON string, returns name). There is NO create/save/update/delete command./n/nFrontend: `useTemplates.ts` calls `api_list_templates` on mount and holds `selectedTemplate` in React state defaulting to `'standard_meeting'`. `SummaryGeneratorButtonGroup.tsx` renders a read-only dropdown (FileText icon) listing available templates with a check mark on the selected one. Selection flows into `useSummaryGeneration.ts::processSummary()` which passes `templateId: selectedTemplate` to `api_process_transcript`. `service.rs` uses `template_id` + a `template_cache_fingerprint()` (hash of rendered markdown+instructions) to invalidate the cached English summary when template content changes.

**Gaps**

- No in-app authoring: users CANNOT create/edit/save/delete custom templates through the app. There are zero write-path Tauri commands (no api_save_template/api_delete_template/api_create_template). `api_validate_template` exists and its doc comment even says 'Useful for template editor UI', but nothing writes to disk.
- No template editor UI anywhere in frontend/src (grep for editor/save/create/update template returns nothing). The only template UI is the read-only selector dropdown in SummaryGeneratorButtonGroup.tsx.
- Custom templates are only usable by manually hand-authoring a JSON file into the platform data dir (%APPDATA%/Meetily/templates/). This is a power-user/undocumented path with no in-app discovery.
- Per-meeting selection is NOT persisted. `selectedTemplate` resets to 'standard_meeting' on every mount/navigation; it is never read back from the meeting. The template used for a summary is not stored on the meeting record (only summary language is persisted in metadata.rs; no template column in the database module). Regeneration silently uses whatever is currently in memory.
- No round-trip: api_get_template_details returns section TITLES only (not instructions/format/item_format), so an editor could not load an existing template's full body via commands. There is no 'get full template JSON' command.
- No sharing/import/export: no export-to-file, import-from-file, clone/duplicate-from-bundled, or template-pack mechanism.
- Schema is static and limited: no variables/placeholders (e.g. {{date}}, {{attendees}}, {{meeting_name}}), no tone/length/detail controls, no per-template output language, no conditional/optional sections, only 3 format types, and the powerful `item_format`/`example_item_format` table hints are undocumented in-app.
- Embedded-fallback drift: defaults.rs embeds only 2 of 6 shipped templates. If resource_dir() fails to resolve at startup, project_sync/retrospective/sales_marketing_client_call/psychatric_session silently disappear. templates/README.md is also stale (documents only 2 templates).
- template_id is a free-form string from the frontend and is used in format!("{}.json", template_id) then dir.join(...) with no sanitization (loader.rs). Currently ids come from the app's own list so risk is low, but any future import/persistence path makes this a path-traversal concern.
- No categorization/tags, no search/filter in the selector (fine for 6 templates, breaks down as the library grows).

**Recommendations**

- **[P0 · effort M] Add write-path Tauri commands for template CRUD**
    - *Approach:* Add `api_save_template(id, template_json)`, `api_delete_template(id)`, and `api_get_template_full(id)` (returns the full Template struct, not just titles) in template_commands.rs. Reuse `validate_and_parse_template()` before writing. Write to the existing custom-templates dir (get_custom_templates_dir) using an atomic temp-file+rename pattern (mirror metadata.rs write_language_field_to_metadata). Guard against overwriting/deleting bundled/built-in ids (only allow writes under the user dir; return a distinct error for reserved ids) and sanitize `id` to a strict slug (alphanumeric + underscore/hyphen) to close the format!("{}.json") path-traversal gap. Register the new commands in lib.rs.
    - *Why:* This is the single missing primitive. Everything else (editor UI, clone, import) builds on a validated, safe save/delete. The schema, validation, loader override behavior, and cache-fingerprint invalidation already exist, so this is mostly plumbing.
- **[P0 · effort L] Build a template editor UI (create / edit / clone / delete)**
    - *Approach:* Add a template manager reachable from the existing Template dropdown in SummaryGeneratorButtonGroup.tsx (e.g. a 'Manage templates' item opening a dialog). Provide a form-based editor: name, description, and a repeatable section list (title, instruction, format select, optional item_format with a table-builder helper). Load existing content via the new api_get_template_full, validate live via api_validate_template (debounced), and persist via api_save_template. Support 'Duplicate' (clone a bundled template into an editable custom copy) and 'Delete' for custom templates only; render bundled/built-in as read-only. Add a live markdown-structure preview using the same to_markdown_structure output.
    - *Why:* Removes the hand-edit-JSON-in-AppData barrier and makes custom templates a real product feature. Clone-from-bundled is the fastest on-ramp because the 6 shipped templates become starting points.
- **[P1 · effort M] Persist per-meeting template selection**
    - *Approach:* Store the chosen template_id on the meeting (add a column in the database module, or reuse the per-meeting metadata.json pattern already used for summary language in metadata.rs). Have useTemplates.ts initialize selectedTemplate from the meeting's saved value (falling back to 'standard_meeting'), and persist on selection. Also record which template produced each summary so regeneration and history are consistent, and surface the template name in the summary panel.
    - *Why:* Today the selection is ephemeral and resets to standard_meeting on every navigation, so a user who picks 'Retrospective' then regenerates later silently gets a different template. Persistence is required for predictable, reproducible summaries.
- **[P2 · effort M] Template export / import / sharing with sanitization**
    - *Approach:* Add api_export_template (write a .json/.meetily-template to a user-chosen path via Tauri dialog/fs) and api_import_template (read a file, validate_and_parse_template, then save through the P0 save path). On import, treat the file as untrusted: enforce the slug rule for the derived id, cap section count / instruction length, and strip or neutralize any content that looks like prompt-injection directives before it reaches build_final_report_system_prompt. Optionally support a simple shareable bundle (zip of multiple templates).
    - *Why:* Sharing is the natural next step once authoring exists (teams standardizing on a 'Client Call' or 'Retro' format). Doing it after CRUD lets it reuse the validated write path, and the sanitization is essential because imported instructions are injected into the LLM system prompt.
- **[P2 · effort L] Extend the schema with variables, tone/length, and language controls**
    - *Approach:* Add optional fields to Template/TemplateSection (backward-compatible via serde defaults): template-level `variables` (name/label/default) resolvable from meeting metadata like {{meeting_name}}/{{date}}/{{attendees}}; per-template `output_language` and `detail_level`/`tone`; per-section `required` flag and explicit `order`. Resolve variables and fold the new controls into to_section_instructions()/build_final_report_system_prompt(). Keep the template_cache_fingerprint covering the new rendered output so cache invalidation stays correct.
    - *Why:* The current schema (title/instruction/3 formats) is expressive but flat; variables and tone/length are the most-requested customizations for meeting-note tooling and differentiate custom templates from a fixed section list.
- **[P3 · effort S] Fix embedded-fallback drift and stale docs**
    - *Approach:* Either embed all 6 shipped templates in defaults.rs (include_str! each + extend get_builtin_template/list_builtin_template_ids) or generate the built-in registry from the templates/ dir at build time so bundled and embedded lists cannot diverge. Update templates/README.md to list all current templates and document item_format/example_item_format.
    - *Why:* Low-effort correctness fix: today, if resource_dir() resolution fails at startup, 4 of 6 templates vanish because only 2 are embedded, and the README misrepresents what ships.

**Risks:** Security/robustness: `template_id` from the frontend flows unsanitized into `format!(/"{}.json/", template_id)` + `dir.join(...)` in loader.rs; harmless with today's app-controlled ids but becomes a path-traversal vector the moment ids are persisted per-meeting or imported, so a save/import feature MUST slug-validate ids. Template `instruction` text is injected verbatim into the LLM final-report system prompt (processor.rs build_final_report_system_prompt); self-authored templates are low risk, but any sharing/import feature turns untrusted templates into a prompt-injection / output-manipulation surface and needs sanitization and length caps. Correctness: embedded-fallback drift (defaults.rs has 2 of 6) can silently drop templates if resource resolution fails. Data model: because the template used is not persisted on the meeting, regeneration can silently change the output format vs. the original summary. Migration: adding schema fields is safe if done with serde defaults; changing to_markdown_structure/to_section_instructions output will change template_cache_fingerprint and invalidate cached English summaries (acceptable, but note the extra LLM pass on first regeneration).


---

## Chat with your meetings

**Maturity:** `missing`  ·  verified (high confidence)

**Where it lives — file reference**

- `frontend/src-tauri/src/api/api.rs`
- `frontend/src-tauri/src/database/repositories/transcript.rs`
- `frontend/src-tauri/src/summary/llm_client.rs`
- `frontend/src-tauri/src/summary/processor.rs`
- `frontend/src-tauri/src/audio/stt.rs`
- `frontend/src-tauri/migrations/20250916100000_initial_schema.sql`
- `frontend/src/components/Sidebar/SidebarProvider.tsx`
- `frontend/src/components/Sidebar/index.tsx`
- `frontend/src/components/About.tsx`
- `frontend/src-tauri/src/lib.rs`
- `frontend/src-tauri/Cargo.toml`

**How it works today**

There is NO chat-with-your-meetings / RAG feature in the codebase. Every occurrence of "chat" in the ~9 matching files is unrelated to a conversational transcript feature:

1) LLM chat-completion API plumbing only. `ChatMessage`/`ChatRequest`/`ChatResponse` structs and the `send_llm_request` function in `src-tauri/src/summary/llm_client.rs` (and the parallel path in `src-tauri/src/api/api.rs`, plus `openai/openai.rs`, `groq/groq.rs`, `anthropic/anthropic.rs`, `summary/summary_engine/client.rs`) are generic OpenAI-style `/chat/completions` payloads used to generate MEETING SUMMARIES, not to chat with a user. These are single-shot, non-streaming request/response calls (`response.json::<ChatResponse>()` — no SSE/token streaming anywhere).

2) "Chat with the Zackriya team" is a marketing contact button in `src/components/About.tsx:136` (links to the vendor), not a chatbot.

3) No conversational UI exists. The full component inventory (100 .tsx files under `src/components`) contains no ChatPanel/ChatView/ChatBox/MessageInput/useChat or any question-answer surface. Meeting detail views are `MeetingDetails/TranscriptPanel.tsx` and `MeetingDetails/SummaryPanel.tsx` only.

What DOES exist and is adjacent: a keyword cross-meeting search. Tauri command `api_search_transcripts` (`src-tauri/src/api/api.rs:356`) delegates to `TranscriptsRepository::search_transcripts` (`src-tauri/src/database/repositories/transcript.rs:87`), which runs `SELECT ... WHERE LOWER(t.transcript) LIKE '%query%'` — a case-insensitive substring scan with NO ranking, NO relevance scoring, NO index, and a ±100-char snippet via `get_match_context` (line 124). The UI wires this through `SidebarProvider.tsx` (`searchTranscripts`, line 166; `api_search_transcripts` invoke line 177) into the sidebar "Search meeting content..." box (`Sidebar/index.tsx:699`), which just highlights/filters matching meetings.

Embeddings exist ONLY for speaker diarization, not text semantics: `audio/stt.rs` uses pyannote `EmbeddingExtractor`/`EmbeddingManager` producing `speaker_embedding: Vec<f32>` (lines 119, 184-193) to identify speakers. There is no text-embedding model, no vector store, and no semantic retrieval.

Storage available for a future RAG build: SQLite (`migrations/20250916100000_initial_schema.sql`) has `transcripts(transcript, timestamp, summary, action_items, key_points)` stored per segment with timestamps, `transcript_chunks(transcript_text, chunk_size, overlap)`, `summary_processes(result)`, plus a speaker column (migration 20251110000001) and `meeting_notes` (migration 20251223000000). No FTS5 virtual table, no vector columns. A reusable word-boundary chunker with overlap already exists: `chunk_text()` in `src-tauri/src/summary/processor.rs:190`. A working multi-provider LLM abstraction (`LLMProvider`: Ollama/Claude/Groq/OpenAI/OpenRouter/Gemini) already exists in `api.rs`/`llm_client.rs`. Rust deps (`Cargo.toml`) include ONNX Runtime `ort` (for Parakeet) but no vector/embedding crate (no candle/fastembed/hnsw/sqlite-vec/tantivy).

**Gaps**

- No chat/Q&A feature of any kind: no conversational Tauri command, no chat UI component, no conversation persistence tables
- No text embeddings: the only embeddings are pyannote speaker vectors (audio/stt.rs); no sentence/text embedding model is bundled or invoked
- No vector store: no sqlite-vec/HNSW/usearch/faiss; SQLite schema has no vector columns and no FTS5 index
- No retrieval layer: nothing selects relevant transcript spans for a question; cross-meeting search is O(n) SQL LIKE substring with no ranking or relevance (transcript.rs:87)
- No streaming: llm_client.rs does blocking full-response JSON parsing; there is no SSE/token stream and no per-token Tauri event, so a chat UX would feel unresponsive
- No citations/grounding: nothing maps an answer back to (meeting_id, timestamp, speaker); the data exists (transcripts.timestamp, speaker column) but is unused for attribution
- No cross-meeting semantic recall: users can only substring-search; they cannot ask 'what did we decide about pricing across all meetings?'
- Keyword search does not scale: LIKE '%q%' cannot use an index and returns unranked full-transcript rows to the frontend

**Recommendations**

- **[P0 · effort L] Add a local text-embedding + vector index over transcript chunks and summaries**
    - *Approach:* Bundle a small quantized sentence-embedding model and run it on the ONNX Runtime already vendored (`ort` in Cargo.toml) — e.g. bge-small-en-v1.5 / all-MiniLM-L6-v2 (~384-dim, ~90MB), or a multilingual model (bge-m3 / EmbeddingGemma) to match Meetily's multi-language summaries; `fastembed-rs` is the fastest path. Store vectors in SQLite via the `sqlite-vec` extension (vec0 virtual table keyed by chunk id) to stay single-file and local-first, or a pure-Rust HNSW (`usearch`/`hnsw_rs`) persisted alongside the DB. Reuse `chunk_text()` (processor.rs:190) to segment transcripts + summaries, embed each chunk, and store chunk metadata (meeting_id, start/end timestamp, speaker). Embed on transcript finalize and on a one-time backfill migration.
    - *Why:* This is the missing foundation for both RAG chat and semantic cross-meeting search. Reusing the existing ONNX runtime and chunker minimizes new dependencies and keeps everything on-device, consistent with the privacy-first mandate.
- **[P0 · effort XL] Build the retrieval-augmented chat Tauri command + ChatPanel UI**
    - *Approach:* Add a `chat_with_meeting` (single-meeting) and `chat_across_meetings` (global) Tauri command in a new `chat` module registered in lib.rs. Pipeline: embed the user question -> top-k nearest chunks from the vector index (optionally filtered by meeting_id) -> assemble a grounded prompt (retrieved chunks with their timestamps/speakers + a system instruction to answer only from context and cite) -> call the existing `LLMProvider` abstraction (api.rs/llm_client.rs). Add a `ChatPanel.tsx` beside `TranscriptPanel`/`SummaryPanel` in `MeetingDetails`, plus a global 'Ask across all meetings' entry from the sidebar. Persist conversations in new `chat_sessions`/`chat_messages` tables (mirror the meeting_notes migration pattern).
    - *Why:* Delivers the actual 'chat with your meetings' feature on top of the P0 index, reusing the already-working multi-provider LLM layer so no new model integration is needed.
- **[P1 · effort M] Stream chat answers token-by-token via Tauri events**
    - *Approach:* Add a streaming variant to llm_client.rs using `reqwest` response `bytes_stream()` to parse SSE `data:` deltas from OpenAI/Groq/OpenRouter/Ollama/Anthropic, and emit a `chat-token` Tauri event per delta (same event pattern already used for transcript-update). The ChatPanel listens and appends tokens live; finalize with a `chat-complete` event carrying citations.
    - *Why:* Chat feels broken without streaming — current summary calls block until the full response returns. This is a self-contained addition to the existing LLM client and event system.
- **[P1 · effort M] Ground every answer with clickable citations to transcript timestamps**
    - *Approach:* Carry chunk metadata (meeting_id, start timestamp, speaker) through retrieval; instruct the model to reference chunks by index; parse the model output to attach a citations array to the `chat-complete` payload. In the UI, render citation chips that, on click, scroll `TranscriptPanel`/`VirtualizedTranscriptView` to the cited timestamp (and open the meeting for cross-meeting answers). The `transcripts.timestamp` and speaker columns already provide the needed anchors.
    - *Why:* Citations are the trust mechanism for a meeting assistant and differentiate real RAG from a hallucination-prone summarizer; the timestamp data already exists and is currently unused for attribution.
- **[P2 · effort M] Upgrade cross-meeting search to hybrid (FTS5 + vector) with rank fusion**
    - *Approach:* Add a SQLite FTS5 virtual table over transcripts (immediate ranked keyword win, replacing the unindexed `LIKE '%q%'` scan in transcript.rs:87), then combine FTS5 BM25 results with vector top-k via reciprocal rank fusion in `search_transcripts`. Return ranked results with scores to the sidebar. This also becomes the retriever for the chat command.
    - *Why:* Current search is O(n), unranked, and substring-only; FTS5 is a cheap standalone improvement, and hybrid retrieval materially improves both search and RAG answer quality.
- **[P2 · effort M] Index maintenance and privacy/consent handling for chat context**
    - *Approach:* Add a background re-embed hook on new/edited transcripts and on model-version change (store embedding model id + dim per row for migration). Add a settings toggle and clear disclosure that, when a cloud LLM provider is selected, retrieved transcript spans are sent to that provider (same trust boundary as existing cloud summaries); default the chat feature to the local Ollama path where available.
    - *Why:* Keeps the index correct over time and makes the privacy trade-off explicit — critical for a privacy-first product where RAG can send more raw transcript content off-device than a summary would.

**Risks:** Privacy/trust boundary: RAG stuffs raw transcript spans into the prompt, so with a cloud provider (Claude/Groq/OpenAI/OpenRouter/Gemini) more verbatim meeting content leaves the device than a summary would — must be disclosed and ideally default to local Ollama. Binary/memory footprint: a bundled embedding model adds ~90-250MB and RAM; mitigated by reusing the already-vendored `ort` ONNX runtime and a quantized small model. Correctness: without citations and 'answer only from context' guardrails, a chat feature risks confident hallucinations about what was said in a meeting. Scale: the current `LIKE '%q%'` search and any naive in-memory vector scan will degrade as meeting volume grows — needs FTS5 + an ANN index. Context-window limits: long meetings exceed model context, so retrieval + token budgeting is mandatory (the map-reduce chunker in processor.rs shows the team already hit this for summaries). Multilingual: summaries/transcripts can be non-English (language_detection.rs), so an English-only embedding model would retrieve poorly — pick a multilingual embedder. Migration/backfill: existing users have transcripts with no embeddings; a one-time backfill job is required and could be slow on large local histories.


---

## Meeting lifecycle & auto-detect meetings

**Maturity:** `partial`  ·  verified (high confidence)

**Where it lives — file reference**

- `frontend/src-tauri/migrations/20250916100000_initial_schema.sql`
- `frontend/src-tauri/migrations/20251006000000_add_audio_sync_fields.sql`
- `frontend/src-tauri/src/database/models.rs`
- `frontend/src-tauri/src/database/repositories/transcript.rs`
- `frontend/src-tauri/src/database/repositories/meeting.rs`
- `frontend/src-tauri/src/database/manager.rs`
- `frontend/src-tauri/src/audio/recording_manager.rs`
- `frontend/src-tauri/src/audio/recording_commands.rs`
- `frontend/src-tauri/src/audio/recording_saver.rs`
- `frontend/src-tauri/src/audio/device_monitor.rs`
- `frontend/src-tauri/src/audio/devices/platform/windows.rs`
- `frontend/src-tauri/src/tray.rs`
- `frontend/src-tauri/src/notifications/settings.rs`
- `frontend/src-tauri/src/notifications/manager.rs`
- `frontend/src/hooks/useRecordingStart.ts`
- `frontend/src/hooks/useRecordingStop.ts`
- `frontend/src/hooks/useTranscriptRecovery.ts`
- `frontend/src-tauri/Cargo.toml`

**How it works today**

MEETING LIFECYCLE (functional & fairly mature):

Schema (SQLite via sqlx, migrations in frontend/src-tauri/migrations/, run on startup at manager.rs:35). `meetings` table = id (TEXT PK, format `meeting-{uuid}`), title, created_at, updated_at, folder_path (added 20251006). `transcripts` = id, meeting_id (FK, ON DELETE CASCADE), transcript, timestamp, summary/action_items/key_points, audio_start_time/audio_end_time/duration (audio-sync, 20251006), speaker mic|system (20251110). Plus summary_processes, transcript_chunks, meeting_notes, settings, licensing. Models in database/models.rs (MeetingModel, Transcript). IMPORTANT: meetings has NO status/state, NO started_at/ended_at, NO participant/source-app columns — a meeting cannot represent an in-progress or auto-detected session.

Meeting creation & naming: a DB meeting row is NOT created at record-start; it is created only at SAVE time. TranscriptsRepository::save_transcript (repositories/transcript.rs:13-83) does INSERT INTO meetings + all transcript segments in one transaction, id=`meeting-{uuid}`. Titles are auto-generated timestamps: frontend useRecordingStart.generateMeetingTitle() → `Meeting DD_MM_YY_HH_MM_SS` (useRecordingStart.ts:41-50); Rust fallback `Meeting %Y-%m-%d_%H-%M-%S` (recording_commands.rs:219-226). No name prompt at start; rename later via meeting.rs update_meeting_title/update_meeting_name.

Recording orchestration: RecordingManager (recording_manager.rs) coordinates streams+pipeline+saver; Tauri layer recording_commands.rs holds global statics RECORDING_MANAGER/IS_RECORDING/TRANSCRIPTION_TASK. start_recording_with_devices_and_meeting validates the transcription model, resolves devices (preference→default), starts pipeline, registers a transcript-update listener. stop_recording force-flushes the pipeline, waits for transcription (≤10min), unloads Whisper/Parakeet, tracks analytics, saves audio+transcripts to disk, then emits `recording-stopped`; the SQLite save is deliberately DEFERRED to the frontend (useRecordingStop.ts) so the user sees all transcripts stream in first. Pause/resume supported.

All starts are MANUAL: button (useRecordingStart.handleRecordingStart), sidebar auto-start via sessionStorage `autoStartRecording` flag, tray 'Start Recording' (tray.rs:110 sets the same flag), or `start-recording-from-sidebar` event. Nothing starts recording automatically.

During recording, persistence is dual-write: recording_saver.rs writes metadata.json + incremental transcripts.json to a per-meeting folder, and the frontend writes transcripts to IndexedDB.

TranscriptRecovery (robust crash recovery): useTranscriptRecovery.ts + components/TranscriptRecovery + services/indexedDBService + audio/incremental_saver.rs. On relaunch, checkForRecoverableTranscripts scans IndexedDB for meetings 15s–7days old never saved to SQLite; recoverMeeting loads transcripts, recovers audio via `recover_audio_from_checkpoints` (merges .checkpoints/), saves via storageService, marks saved, cleans up checkpoints.

AUTO-DETECT MEETINGS: MISSING. Grep confirms no process/active-window detection (no EnumProcesses/GetForegroundWindow/NSWorkspace/running_applications for conferencing apps), no system-audio-activity trigger, no calendar/.ics/caldav integration. The `sysinfo` crate IS already a dependency (Cargo.toml:128) but only powers CPU/RAM hardware monitoring (whisper_engine/system_monitor.rs). notifications/settings.rs exposes `meeting_reminders`/'calendar events' and manager.rs:160 defines show_meeting_reminder(), but it is a DORMANT stub — never called by any scheduler and there is no calendar reader.

**Gaps**

- No auto-detection of any kind: recording only ever starts from an explicit user action (button/tray/sidebar flag).
- No process/active-window detection for Zoom/Teams/Meet; no way to know a call app is running or in-call.
- No microphone-in-use / system-audio-activity signal — the most app-agnostic 'a call is happening' indicator is not captured (would also cover Google Meet, Slack huddles, Discord, any web call).
- No calendar integration; the notifications `meeting_reminders`/`show_meeting_reminder` path is a dead stub with no scheduler and no event source.
- Schema cannot model an in-progress or auto-detected meeting: meetings has no status, started_at/ended_at, source_app, or auto_detected columns, and the DB row is only created at save time (repositories/transcript.rs), not at start.
- Meeting titles are pure timestamps (`Meeting DD_MM_YY_...`) — auto-detection has no mechanism to name a meeting from its source (calendar event, Zoom window title, foreground app).
- No settings surface for auto-detect (enable/disable, per-app allowlist, prompt-vs-auto-start, quiet hours) beyond the unused notification toggles.
- No debounce/consent guardrails to prevent recording participants without explicit user confirmation.

**Recommendations**

- **[P1 · effort L] Add a background meeting-detector service driven by microphone-in-use + process signals**
    - *Approach:* Create a Tauri-managed background task modeled on audio/device_monitor.rs (tokio loop, ~5s interval, adaptive backoff). Combine two signals: (1) app-agnostic 'mic is hot' — Windows: WASAPI capture-session state (IAudioSessionManager2/IAudioSessionEnumerator, AudioSessionStateActive) or IMMDevice capture activity; macOS: CoreAudio kAudioDevicePropertyDeviceIsRunningSomewhere on the default input device; (2) source identification via sysinfo (already a dep, Cargo.toml:128) process enumeration for Zoom/zoom.us, Teams/ms-teams, Slack, Discord, Webex, plus browser processes. On a rising-edge transition (idle→active) with debounce (e.g. 2 consecutive positive polls), emit a `meeting-detected` Tauri event carrying the inferred source-app name. Do NOT auto-start by default: the frontend shows a non-intrusive toast 'Meeting detected in {app} — Start recording?' that reuses the existing autoStart path (sessionStorage `autoStartRecording` / start-recording-from-sidebar). The mic-in-use signal is the reliable, browser-inclusive detector; process name only labels/refines it.
    - *Why:* Highest signal-to-noise and app-agnostic (catches Google Meet/Slack/Discord that pure process-name detection misses), reuses the proven device_monitor polling pattern, the sysinfo dependency, the tray/event start infrastructure, and defaults to a prompt so it never records without consent.
- **[P1 · effort M] Ship a lightweight process/window-title detector as the first increment**
    - *Approach:* As a faster standalone first step, poll sysinfo process list every ~5s for a curated allowlist of conferencing binaries and, where needed (Google Meet in Chrome/Edge), read the foreground/window title (Windows: EnumWindows+GetWindowText; macOS: needs Accessibility/Screen-Recording permission via CGWindowList). Emit `meeting-detected` with app + inferred title (e.g. Zoom window title 'Zoom Meeting'). Feed the detected app/title into meeting naming so auto-started meetings get a real name instead of a timestamp.
    - *Why:* Delivers visible value quickly without unsafe audio-session code, and provides the human-readable meeting name that the timestamp-only naming (useRecordingStart.ts:41-50) currently lacks. Serves as the labeling layer for the audio-based detector.
- **[P2 · effort M] Model in-progress and auto-detected meetings in the schema**
    - *Approach:* Add a migration extending meetings with status TEXT ('in_progress'|'completed'|'interrupted'), started_at/ended_at TEXT, source_app TEXT, and auto_detected INTEGER. Create the meeting row at record START (new create_meeting in repositories/meeting.rs) and update it on stop, rather than only INSERT-ing at save (repositories/transcript.rs:27). Keep TranscriptRecovery working by reconciling the IndexedDB/disk session with the pre-created row.
    - *Why:* The current model literally cannot represent an active or auto-detected meeting, which blocks reliable auto-start UX, richer recovery, and analytics. This is the foundational data change the detection features depend on.
- **[P2 · effort L] Calendar-triggered start/reminders wired to the dormant notification path**
    - *Approach:* Activate the existing show_meeting_reminder() (notifications/manager.rs:160) with a real scheduler. Prefer local-first sources to match the privacy positioning: macOS EventKit (with calendar permission) and local .ics import; treat Google/Outlook/Graph as optional account-coupled add-ons. A background scheduler checks upcoming events and, N minutes before (meeting_reminder_minutes already in settings.rs), fires a reminder and offers a pre-filled, correctly-named 'Start recording' action. Store scheduled meetings locally so calendar access can be fully optional.
    - *Why:* Gives meetings real titles/attendees and proactive start, but calendar access adds permission, privacy, and account-coupling complexity that partly conflicts with the local-first ethos — so it ranks below signal-based detection.
- **[P3 · effort S] Auto-detect settings & consent guardrails**
    - *Approach:* Add a settings panel (extend the notification/config surface already in ConfigContext.tsx + notifications/settings.rs) with: master enable/disable, per-app allowlist, prompt-vs-auto-start toggle (prompt as default), quiet hours, and a debounce/cooldown so a single call can't re-prompt repeatedly. Enforce that any auto-start still routes through IS_RECORDING guards and honors the transcription-model-ready check in recording_commands.rs.
    - *Why:* Auto-recording touches consent/legal concerns (capturing other participants) and battery/CPU cost; explicit user control and sensible defaults are required before enabling detection broadly.

**Risks:** False positives are the core risk: a conferencing app being open (or music playing) is not a call, so process-name-only detection will nag users — mitigate by gating on the microphone-in-use signal plus debounce, and defaulting to prompt rather than auto-start. Consent/legal: auto-starting a recording can capture participants without their knowledge; auto-start must be opt-in and honor a clear prompt. Privacy/positioning: enumerating processes, reading window titles, or reading calendars runs counter to the privacy-first, local-only ethos — keep all detection local, never send app names/titles in analytics, and document it. Platform permissions: macOS window-title reading needs Accessibility/Screen-Recording entitlements and mic-in-use detection needs CoreAudio access; these can silently fail without the right entitlements. Browser meetings (Google Meet) are invisible to process-name detection (just Chrome/Edge), so relying on process names alone leaves a major gap — the audio-session/mic-in-use approach is what closes it. Concurrency: any auto-start must respect the existing IS_RECORDING global and the sessionStorage autoStart flag to avoid double-start races. Background polling has a battery/CPU cost — keep the interval >=5s with cheap checks and adaptive backoff like device_monitor.rs already does.


---

## Advanced exports (PDF/DOCX/Markdown/Google Docs)

**Maturity:** `partial`  ·  verified (high confidence)

**Where it lives — file reference**

- `frontend/src/hooks/meeting-details/useCopyOperations.ts`
- `frontend/src/components/AISummary/BlockNoteSummaryView.tsx`
- `frontend/src/lib/blocknote-markdown.ts`
- `frontend/src/components/AISummary/index.tsx`
- `frontend/src/components/MeetingDetails/SummaryUpdaterButtonGroup.tsx`
- `frontend/src/components/MeetingDetails/TranscriptButtonGroup.tsx`
- `frontend/src/app/meeting-details/page-content.tsx`
- `frontend/src-tauri/src/api/api.rs`
- `frontend/src-tauri/src/summary/commands.rs`
- `frontend/src-tauri/src/summary/metadata.rs`
- `frontend/src-tauri/Cargo.toml`
- `frontend/package.json`

**How it works today**

The only user-facing "export" that ships in the Community/open-source app is **copy-to-clipboard as Markdown** plus **reveal the recording folder** — there is no file export (no Save As), no PDF, no DOCX, and no Google Docs anywhere in the codebase.

Real, wired export paths:
1. **Copy Summary (Markdown → clipboard)** — `useCopyOperations.handleCopySummary` (frontend/src/hooks/meeting-details/useCopyOperations.ts:108-190). It obtains Markdown from `BlockNoteSummaryViewRef.getMarkdown()`, prepends a metadata header (`# Meeting Summary: <title>`, meeting ID, formatted date, "Copied on"), and calls `navigator.clipboard.writeText`. It has 3 fallback tiers: BlockNote `getMarkdown()` → `aiSummary.markdown` → a hand-rolled legacy-JSON→Markdown converter. Wired to the "Copy" button in `SummaryUpdaterButtonGroup.tsx` (onCopySummary at page-content.tsx:206).
2. **Copy Transcript (Markdown → clipboard)** — `handleCopyTranscript` (useCopyOperations.ts:60-105). Fetches ALL transcripts via the `api_get_meeting_transcripts` Tauri command, formats each line as `[MM:SS] text`, prepends `# Transcript of the Meeting:` + `## Date:` header, writes to clipboard. Wired to "Copy" in `TranscriptButtonGroup.tsx` (page-content.tsx:178).
3. **Markdown generation engine** — `BlockNoteSummaryView.getMarkdown()` (frontend/src/components/AISummary/BlockNoteSummaryView.tsx:171-217) delegates to `blocksToMarkdownSafely` (frontend/src/lib/blocknote-markdown.ts), a thin wrapper over BlockNote's **`blocksToMarkdownLossy`** (explicitly lossy). For the "legacy" summary format it warns and returns an empty string (BlockNoteSummaryView.tsx:211).
4. **Open Recording Folder** — the `open_meeting_folder` Tauri command (frontend/src-tauri/src/api/api.rs:1008) reveals the on-disk meeting folder (audio + `metadata.json`) in the OS file manager. This is the closest thing to "get your artifacts out," but it does not produce any document.

Dead/legacy code: `AISummary/index.tsx` contains `convertToMarkdown()` (lines 560-593) and `handleExport()` (lines 595-606) which build a Markdown Blob and trigger a `.md` file **download** via a temp `<a download>` element — but the entire toolbar that invoked it is commented out (lines 700-791), and this component only renders for the "legacy" summary format, so the download path is unreachable in the current BlockNote/Markdown flows.

Persistence (not export): summaries are stored in SQLite (via `api_save_summary`/`api_get_summary` in summary/commands.rs); only `metadata.json` (language prefs) is written to the meeting folder (summary/metadata.rs `std::fs::write`). No `.md`/`.pdf`/`.docx` is ever written to disk. The README even mislabels the feature GIF: `docs/meetily-export.gif` is captioned "Import and Enhance" (README.md:151) — it demonstrates audio import/retranscribe, not export. README.md:242 explicitly reserves "advanced export formats" for the paid **PRO** tier.

Infrastructure already present but unused for document export: `tauri-plugin-dialog` 2.3.0 and `tauri-plugin-fs` 2.4.0 (Cargo.toml:151-152) + `@tauri-apps/plugin-fs` (package.json:60) give a ready save-file path. There are **no** PDF/DOCX libraries (no jspdf, docx, printpdf, genpdf, docx-rs) and **no** Google/OAuth/googleapis code anywhere.

**Gaps**

- No file export at all: users can only copy Markdown to the clipboard; there is no 'Save As' / download-to-disk for the summary or transcript despite tauri-plugin-dialog + plugin-fs already being installed.
- No PDF export — no library (jspdf/printpdf/genpdf/typst) and no code path.
- No DOCX export — no library (docx npm / docx-rs) and no code path; DOCX is the most requested business format and is entirely absent.
- No Google Docs / Google Drive export — no OAuth2, no googleapis client, no token storage anywhere in JS or Rust.
- Markdown is generated via BlockNote's blocksToMarkdownLossy (explicitly lossy): tables, colors, nested/custom blocks, and formatting fidelity can be silently dropped — any PDF/DOCX built from it inherits the loss.
- Legacy-format summaries yield an EMPTY Markdown from getMarkdown() (BlockNoteSummaryView.tsx:211); export of older meetings would silently produce nothing unless routed through the separate legacy converter in handleCopySummary.
- Three divergent, duplicated Markdown/header generators exist (useCopyOperations legacy branch, AISummary.convertToMarkdown dead code, BlockNote getMarkdown) with inconsistent header formats and no shared export service.
- No combined 'summary + transcript' single-document export, and no bundle/ZIP of audio + summary + transcript.
- Dead code (AISummary handleExport/convertToMarkdown + commented-out toolbar) should be removed or promoted; it confuses the actual export surface.
- No export analytics beyond trackCopy('summary'/'transcript'); no PDF/DOCX/GoogleDocs events.
- 'Advanced export formats' are positioned as a PRO-only paid feature (README.md:242), so there is a product/positioning decision to make before building them into Community.

**Recommendations**

- **[P0 · effort S] Ship real file export (Save As .md) and unify Markdown generation into one service**
    - *Approach:* Add a shared exportService that produces canonical Markdown for (a) summary, (b) transcript, and (c) a combined document, reusing the existing getMarkdown()/legacy-converter logic so there is ONE header format and ONE lossy-conversion fallback chain. Add an 'Export' split-button/dropdown next to the existing Copy button in SummaryUpdaterButtonGroup.tsx and TranscriptButtonGroup.tsx. For file writing, reuse the already-installed @tauri-apps/plugin-dialog save() + @tauri-apps/plugin-fs writeTextFile() (Cargo has tauri-plugin-dialog 2.3.0 + tauri-plugin-fs 2.4.0). Default filename from sanitized meeting title + date. This is near-zero new dependency risk and mostly deletes the dead handleExport/convertToMarkdown in AISummary/index.tsx.
    - *Why:* Copy-to-clipboard already exists but users cannot produce a shareable file; the save infrastructure is present and unused. Consolidating the three divergent Markdown generators also fixes the empty-legacy-export bug and header inconsistencies at the same time.
- **[P1 · effort M] DOCX export from BlockNote JSON (not from lossy Markdown)**
    - *Approach:* Add the pure-JS `docx` npm package (no native deps, works inside the Tauri webview). Write a mapper from BlockNote block JSON (already the source of truth: data.summary_json / editor.document) to docx Paragraph/HeadingLevel/Table/Bullet runs, so fidelity does not degrade through Markdown. Serialize with Packer.toBlob()/toBuffer() and save via plugin-dialog + plugin-fs. Include the meeting metadata header (title, date, participants if available). Provide a fallback: if only Markdown exists (legacy), parse via BlockNote tryParseMarkdownToBlocks then map.
    - *Why:* DOCX is the #1 business-document format and is completely missing. Mapping from BlockNote JSON avoids the blocksToMarkdownLossy fidelity loss. `docx` is pure JS so it sidesteps Tauri CSP/native-build complications.
- **[P1 · effort M] PDF export via a Markdown/HTML → PDF pipeline**
    - *Approach:* Preferred: render the summary to styled HTML (react-markdown + remark-gfm are already dependencies) into an off-screen print template, then generate the PDF in Rust to avoid webview CSP limits — either the `typst` crate (high-quality, embeddable, deterministic) or `printpdf`/`genpdf` fed by a Markdown-to-layout step, exposed as a new `export_summary_pdf` Tauri command that writes to a user-chosen path. Lighter-weight alternative: a client-side lib (e.g. jsPDF + html2canvas or pdf-lib) triggered from the webview and saved via plugin-fs, accepting rasterization/CSP trade-offs. Reuse the same shared exportService HTML so PDF/DOCX/MD stay visually consistent.
    - *Why:* PDF is the standard 'send to anyone' artifact and is absent. Doing generation in Rust keeps it local-first, avoids Tauri CSP friction with heavy browser PDF libs, and yields crisper text than html2canvas rasterization.
- **[P2 · effort L] Direct Google Docs export via Google Docs API (OAuth2 + documents.create + batchUpdate)**
    - *Approach:* Implement an OAuth2 Authorization-Code-with-PKCE flow using the system browser and a transient localhost loopback redirect (tauri-plugin-oauth, or a small Rust warp/axum listener) with scope https://www.googleapis.com/auth/documents (+ drive.file for folder placement). Store refresh/access tokens securely via OS keychain (keyring crate) rather than plugin-store plaintext. On export: call documents.create to make an empty doc, then map BlockNote JSON to a documents.batchUpdate request array (insertText, updateParagraphStyle for HEADING_1..N, createParagraphBullets for lists, insertTable for tables), sending requests in reverse index order per Google's guidance. Make it strictly opt-in with a clear consent dialog since it sends meeting content off-device. Consider gating behind the beta-features flag used elsewhere (useConfig().betaFeatures).
    - *Why:* Requested as a marquee integration and there is zero Google/OAuth code today. Note two real constraints: (1) it contradicts the app's local-first/privacy-first positioning, so it must be explicit opt-in with egress consent and secure token storage; (2) README.md:242 already frames advanced export as a PRO/paid differentiator, so confirm whether this belongs in Community before investing.
- **[P3 · effort M] Combined & bundled export (summary + transcript, plus audio ZIP)**
    - *Approach:* Extend the shared exportService to emit a single combined document (summary followed by timestamped transcript) in MD/PDF/DOCX, and add an 'Export bundle' option that ZIPs the summary document + transcript + the existing recording file from the meeting folder (already reachable via open_meeting_folder / folder_path in MeetingsRepository). Use a Rust zip crate command to assemble.
    - *Why:* Users frequently need one self-contained deliverable (or an archive with the audio) rather than copying summary and transcript separately; the meeting folder path is already tracked in the DB.

**Risks:** Fidelity: all current Markdown flows go through BlockNote's blocksToMarkdownLossy, which can silently drop tables, colors, nested/custom blocks — any MD/PDF/DOCX built on it inherits that loss, so DOCX/PDF should map from BlockNote JSON directly. Correctness: legacy-format summaries return empty Markdown from getMarkdown() (BlockNoteSummaryView.tsx:211), so naive export would produce blank files for older meetings unless routed through the legacy converter. Duplication: three divergent header/Markdown generators exist; building export on top of them without consolidation multiplies inconsistency. Tauri/CSP: heavy client-side PDF libraries (html2canvas, some jsPDF paths) can conflict with the Tauri webview CSP and produce rasterized, non-selectable text — Rust-side generation (typst/printpdf) is safer and keeps processing local. Privacy/positioning: Google Docs export sends meeting content off-device, directly contradicting the local-first/privacy-first value prop; it needs explicit consent, OS-keychain token storage (not plaintext plugin-store), a configured Google Cloud OAuth project, and Google's app-verification for sensitive scopes. Business: README.md:242 positions advanced export as a paid PRO feature, so there is an explicit product decision about which formats ship in the free Community app. Maintenance: adding docx/pdf/typst/googleapis pulls in new dependencies and increases bundle/build complexity (especially Rust PDF crates on Windows given the existing LLVM/libclang toolchain sensitivity).


---

## Calendar integration

**Maturity:** `missing`  ·  verified (high confidence)

**Where it lives — file reference**

- `frontend/src-tauri/src/notifications/settings.rs`
- `frontend/src-tauri/src/notifications/manager.rs`
- `frontend/src-tauri/src/notifications/types.rs`
- `frontend/src-tauri/src/database/models.rs`
- `frontend/src-tauri/src/database/repositories/meeting.rs`
- `frontend/src-tauri/src/database/repositories/transcript.rs`
- `frontend/src-tauri/src/database/setup.rs`
- `frontend/src-tauri/src/audio/import.rs`
- `frontend/src-tauri/src/lib.rs`
- `frontend/src-tauri/src/api/api.rs`
- `frontend/src-tauri/Cargo.toml`
- `frontend/src/app/settings/page.tsx`
- `frontend/src/components/Sidebar/index.tsx`
- `frontend/src/app/notes/[id]/page.tsx`
- `README.md`

**How it works today**

There is NO calendar integration in Meetily today — zero OAuth, zero provider API calls, zero event sync. All four "calendar" hits in the codebase are cosmetic or aspirational:

1. `frontend/src/components/Sidebar/index.tsx` (line 4 import; lines 590 & 592) — the lucide-react `Calendar` glyph reused as a decorative folder icon for the "meetings" and "notes" tree nodes. No behavior.

2. `frontend/src/app/notes/[id]/page.tsx` (line 2 import; line 95) — this whole page is static mock data. It defines a hardcoded `sampleData` object and `generateStaticParams()` for four fake note IDs; the string "Calendar integration" is literally a bullet inside a fake "Project Ideas" note. Not a real feature surface.

3. `frontend/src-tauri/src/notifications/settings.rs` (lines 16-17) — a `pub meeting_reminders: bool` field whose doc comment reads "Enable meeting reminders based on calendar events." This is aspirational: there is no calendar source feeding it. The notification plumbing it implies does exist but is dead — `NotificationManager::show_meeting_reminder(minutes_until, meeting_title)` at `notifications/manager.rs:160`, the `NotificationType::MeetingReminder(u64)` variant and `Notification::meeting_reminder(..)` constructor at `notifications/types.rs:23,168`, and `meeting_reminder_minutes: vec![15, 5]` defaults. I grepped the entire `src-tauri/src` tree: `show_meeting_reminder` is defined but NEVER called by any scheduler, so no reminder ever actually fires.

4. `README.md:233` — "Calendar Integration: Seamless integration with your calendar *(Coming Soon)*".

The data model confirms the absence. `MeetingModel` (`frontend/src-tauri/src/database/models.rs:5-12`) has only `id, title, created_at, updated_at, folder_path` — no scheduled start/end, no attendees, no join URL, no external event id, no source. Meetings are created REACTIVELY at recording/import time (INSERT at `database/repositories/transcript.rs:28` and `audio/import.rs:707`), never proactively from a calendar event. Recording is started only via the `start_recording` Tauri command (`lib.rs:84`), which delegates to `audio::recording_commands::start_recording_with_devices_and_meeting`. The settings page (`frontend/src/app/settings/page.tsx`) has no integrations/OAuth/Google/Microsoft UI (grep returned nothing).

Building blocks already present that a calendar feature can reuse: `reqwest` 0.11 with `json` (Cargo.toml:114) for REST calls to Google Calendar API v3 and Microsoft Graph; `chrono` w/ serde for RFC3339 time math; `regex` 1.11 for join-link parsing; `url` 2.5; `tokio` full + `tauri` `tray-icon` for a background scheduler; `tauri-plugin-store` 2.4 for settings; the full notification system; and an `open_external_url` command (`api/api.rs:1149`) that shells out to open the system browser (usable to launch an OAuth consent page). Missing dependencies: no `oauth2` crate, no `keyring`/secure-token-storage crate, no `tauri-plugin-oauth`/deep-link plugin (grep for deep-link/oauth2/keyring returned nothing).

**Gaps**

- No OAuth infrastructure of any kind: no oauth2 crate, no PKCE flow, no loopback/redirect listener, no deep-link plugin, no token store. OAuth for a desktop app must be built from scratch.
- No provider clients: no Google Calendar API v3 client and no Microsoft Graph client. reqwest exists but nothing calls calendar endpoints.
- No secure token storage: refresh/access tokens would need OS-keychain storage (keyring crate) — none present. tauri-plugin-store persists plaintext JSON, unacceptable for OAuth tokens.
- Meeting data model cannot represent a calendar event: MeetingModel has no scheduled_start/end, external_event_id, source, join_url, attendees, or calendar_id. No calendar_events table exists.
- No proactive meeting creation path: meetings are only INSERTed at recording/import time; there is no way to pre-create records from upcoming events.
- No background scheduler/polling: no tokio task or cron that periodically syncs a calendar or watches for upcoming/starting meetings. Incremental sync tokens (Google syncToken / Graph delta) are unused.
- Join-link detection is entirely absent: nothing parses event location/description/hangoutLink/onlineMeeting.joinUrl for Zoom/Teams/Meet/Webex URLs.
- The meeting-reminder notification plumbing is dead code: show_meeting_reminder() is never invoked, so even the one calendar-adjacent capability that is scaffolded does nothing.
- No 'meeting auto-detect' engine: no detection of a running conferencing app / active call, which the auto-record feature is meant to combine with calendar signals.
- No settings/UI surface: no connect-account flow, no upcoming-events list, no per-event 'record' toggle, no consent/opt-in controls.
- Privacy tension unaddressed: the app is marketed as privacy-first/local-first; calendar sync introduces mandatory outbound calls to Google/Microsoft with no current opt-in gating or disclosure wiring.

**Recommendations**

- **[P1 · effort L] Add a desktop OAuth 2.0 + PKCE foundation with OS-keychain token storage (Google first, then Microsoft)**
    - *Approach:* Add the `oauth2` crate and `keyring` (5.x) crate. Implement native-app Authorization Code + PKCE: build the consent URL, open it with the existing `open_external_url` command (api/api.rs:1149), and capture the redirect on a loopback listener (http://127.0.0.1:{ephemeral_port}) using a tiny embedded HTTP server (tiny_http or hyper) — or adopt the community `tauri-plugin-oauth` which does exactly this. Google: client type 'Desktop app', scope `https://www.googleapis.com/auth/calendar.events.readonly` (read-only), plus `offline_access` semantics via `access_type=offline` to get a refresh token. Microsoft: MSAL-style public client against `https://login.microsoftonline.com/common/oauth2/v2.0/authorize`, scopes `Calendars.Read offline_access`. Store refresh tokens in the OS keychain via `keyring` (macOS Keychain / Windows Credential Manager / libsecret), NEVER in tauri-plugin-store plaintext. Expose Tauri commands `calendar_connect_google`, `calendar_connect_microsoft`, `calendar_disconnect`, `calendar_list_accounts`. Handle token refresh centrally in an `AuthenticatedClient` wrapper over reqwest.
    - *Why:* Every other calendar capability depends on authenticated API access; there is currently none. PKCE-with-loopback is the Google/Microsoft-sanctioned pattern for installed desktop apps (the 'client secret' is non-confidential, so PKCE is the real protection). Keychain storage is mandatory to keep the privacy-first promise credible.
- **[P1 · effort M] Extend the schema for calendar events and read-only event sync**
    - *Approach:* Add a DB migration in database/setup.rs creating a `calendar_events` table (columns: id, provider {google|microsoft}, account_id, external_event_id UNIQUE, calendar_id, title, description, scheduled_start, scheduled_end, join_url, join_provider, attendees_json, organizer, sync_token/etag, last_synced_at, linked_meeting_id nullable FK -> meetings.id). Keep it separate from `meetings` so un-recorded events don't pollute the meeting list and the existing reactive recording flow (transcript.rs:28) stays intact; set `linked_meeting_id` only when a recording is actually created for that event. Implement Google Calendar `events.list` (with `syncToken` incremental sync) and Microsoft Graph `/me/calendarView` (with delta query) clients over the authenticated reqwest wrapper. Add commands `calendar_sync_now`, `calendar_get_upcoming(range)`.
    - *Why:* MeetingModel cannot represent an event (no start/end/join/attendees). A dedicated events table plus optional linkage preserves the current architecture, enables incremental sync (cheap, respectful of rate limits and privacy), and gives the UI something to render.
- **[P2 · effort M] Upcoming-events UI with one-click / pre-created meeting records**
    - *Approach:* Add an 'Integrations' section to frontend/src/app/settings/page.tsx for connect/disconnect and sync status, and an 'Upcoming' list (reuse the Sidebar Calendar iconography) driven by `calendar_get_upcoming`. Each event row shows title, time, attendees, and a detected join link with a 'Record this meeting' action that calls `start_recording_with_devices_and_meeting` pre-filled with the event title, then writes back `linked_meeting_id`. Optionally auto-create a draft `meetings` row when a recording starts for an event so summaries/notes attach to the right record.
    - *Why:* Turns synced data into user value immediately and de-risks the sensitive auto-record feature by keeping a human in the loop first. Directly satisfies the 'auto-create meeting records' goal without silent background recording.
- **[P2 · effort S] Meeting-join-link detection**
    - *Approach:* Add a pure-Rust `join_link` module using the already-present `regex` crate. On each synced event, scan `location`, `description`, Google `hangoutLink`/`conferenceData.entryPoints`, and Graph `onlineMeeting.joinUrl`/`onlineMeetingUrl`/body for known patterns: Google Meet (`meet.google.com/`), Zoom (`*.zoom.us/j/` and `/w/`), Microsoft Teams (`teams.microsoft.com/l/meetup-join/`, `teams.live.com`), Webex (`*.webex.com/meet`/`/join`). Persist the first match plus a normalized `join_provider` enum into `calendar_events.join_url`. Expose it in the upcoming-events UI as a clickable badge.
    - *Why:* Join-link detection is the bridge between a calendar entry and the 'is a real conference happening' signal that drives auto-record and reminders. It is cheap (regex over already-fetched fields) and unlocks smarter automation.
- **[P2 · effort S] Wire real calendar-driven meeting reminders (activate the dead notification plumbing)**
    - *Approach:* Add a lightweight tokio background scheduler (spawned at app setup in lib.rs, respecting `NotificationSettings.meeting_reminders`) that, after each sync, computes per-event fire times from `meeting_reminder_minutes` (default [15,5]) and calls the existing, currently-unused `NotificationManager::show_meeting_reminder(minutes_until, Some(event.title))` (manager.rs:160). Include the join link and a 'Start recording' notification action where the platform supports it. Re-plan timers on sync and on settings change; persist next-fire state so restarts don't spam.
    - *Why:* The notification type, constructor, settings, and gating all already exist but are never invoked — the smallest concrete step to make 'meeting reminders based on calendar events' (settings.rs:16) true rather than aspirational.
- **[P3 · effort M] Opt-in auto-record on event start, fused with meeting auto-detect**
    - *Approach:* Build behind an explicit opt-in toggle (default OFF) with clear consent copy. Combine two signals: (a) a calendar event with a detected join link is starting (from the scheduler), and (b) a lightweight 'meeting auto-detect' heuristic — a conferencing process is running (Zoom/Teams/Meet-in-browser) and/or system audio is active. When both fire, either prompt ('Meeting X is starting — start recording?') or, if the user chose fully-automatic mode, call `start_recording_with_devices_and_meeting` with the event title and stop on event end / call end. Add jurisdiction-aware consent warnings and never record silently without a clear indicator.
    - *Why:* This is the highest-value but most legally/ethically sensitive capability (recording consent varies by region). Landing it last, opt-in, and gated on a real-call signal (not just a calendar block that may be skipped) avoids false-positive recordings and protects the privacy-first brand. Directly implements the 'auto-record on event start' + 'ties into meeting auto-detect' requirement.

**Risks:** Privacy/brand tension is the dominant risk: Meetily is marketed and architected as privacy-first and local-first (README, PRIVACY_POLICY.md, CLAUDE.md), but calendar sync mandates outbound calls to Google/Microsoft and pulls potentially sensitive event titles, attendee emails, and descriptions off-device. This must be strictly opt-in, disclosed, minimally scoped (read-only calendar.events.readonly / Calendars.Read), and locally cached — with an easy disconnect that purges tokens and synced rows. Security: OAuth tokens are high-value secrets; storing them anywhere but the OS keychain (e.g., tauri-plugin-store plaintext or the SQLite DB) would be a serious leak vector, and the desktop 'client secret' is non-confidential so PKCE + loopback redirect is required, not optional. Legal: auto-recording risks violating one/two-party consent laws; auto-record must default OFF, prompt, and show a visible recording indicator. Operational: OAuth app verification/branding review (Google's sensitive-scope verification, Microsoft app registration/admin consent for org tenants) is a multi-week external dependency and can block distribution; API quotas/rate limits require incremental sync (syncToken/delta) and backoff. Maintenance: two providers double the surface (token refresh edge cases, schema drift, revoked-grant handling). Scheduler correctness: timezones, all-day events, recurring-event expansion, declined/cancelled events, and sleep/suspend wake behavior are common sources of wrong-time reminders and spurious recordings. Finally, the misleading dead code and README 'Coming Soon' set user expectations that should be reconciled when shipping.


---

## Product/UX surface inventory

**Maturity:** `functional`  ·  verified (high confidence)

**Where it lives — file reference**

- `frontend/src/app/page.tsx`
- `frontend/src/app/settings/page.tsx`
- `frontend/src/app/meeting-details/page.tsx`
- `frontend/src/app/meeting-details/page-content.tsx`
- `frontend/src/app/notes/[id]/page.tsx`
- `frontend/src/app/layout.tsx`
- `frontend/src/app/_components/TranscriptPanel.tsx`
- `frontend/src/components/Sidebar/index.tsx`
- `frontend/src/components/MeetingDetails/SummaryPanel.tsx`
- `frontend/src/components/MeetingDetails/TranscriptPanel.tsx`
- `frontend/src/components/MeetingDetails/SummaryGeneratorButtonGroup.tsx`
- `frontend/src/components/MeetingDetails/RetranscribeDialog.tsx`
- `frontend/src/components/AISummary/BlockNoteSummaryView.tsx`
- `frontend/src/components/ModelSettingsModal.tsx`
- `frontend/src/components/TranscriptSettings.tsx`
- `frontend/src/components/SummaryModelSettings.tsx`
- `frontend/src/components/RecordingSettings.tsx`
- `frontend/src/components/PreferenceSettings.tsx`
- `frontend/src/components/BetaSettings.tsx`
- `frontend/src/components/RecordingControls.tsx`
- `frontend/src/components/ImportAudio/ImportAudioDialog.tsx`
- `frontend/src/components/onboarding/OnboardingFlow.tsx`
- `frontend/src/hooks/meeting-details/useCopyOperations.ts`
- `frontend/src/hooks/meeting-details/useTemplates.ts`
- `frontend/src/components/AudioPlayer.tsx`
- `frontend/src-tauri/src/summary/template_commands.rs`

**How it works today**

ROUTES (Next.js App Router, frontend/src/app):
1) `/` — Home / live recording (page.tsx). Renders `_components/TranscriptPanel` (live virtualized transcript + Copy + Language button, gated to localWhisper), `RecordingControls` (floating pill: start/pause/resume/stop with animated audio bars + device-error alerts + `speech-detected` feedback), `StatusOverlays` (processing/saving), `SettingsModals` (language modal via `useModalState`), and `TranscriptRecovery` dialog. On startup it prunes IndexedDB (`deleteOldMeetings(7)`, `deleteSavedMeetings(24)`) and calls `checkForRecoverableTranscripts()`.
2) `/settings` (settings/page.tsx) — 5 animated tabs: General=`PreferenceSettings`, Recordings=`RecordingSettings`, Transcription=`TranscriptSettings`, Summary=`SummaryModelSettings`, Beta=`BetaSettings`. Loads transcript config via `api_get_transcript_config`.
3) `/meeting-details?id=<id>` (page.tsx → page-content.tsx) — Two-pane view. Left `MeetingDetails/TranscriptPanel` (paginated via `usePaginatedTranscripts`+`api_get_meeting_transcripts`, `VirtualizedTranscriptView`, `TranscriptButtonGroup` with Copy/Open-folder/Retranscribe, plus a custom-prompt `<textarea>` for AI context). Right `SummaryPanel` (BlockNote editor, generate/regenerate/stop, template dropdown, `ModelSettingsModal` dialog, summary-language picker, save-all, copy, open-folder). Auto-generates a summary only when `?source=recording` and `isAutoSummary` is on (page.tsx lines 64-117, 316-336). Fetches summary via `api_get_summary`, detects blocknote/markdown/legacy formats.
4) `/notes/[id]` (notes/[id]/page.tsx) — DEAD PLACEHOLDER: renders four hardcoded sample notes (team-sync-dec-26, product-review, project-ideas, action-items) via `generateStaticParams`; not wired to the DB. Reachable if a sidebar item id lacks a '-' (Sidebar routing line 581-583).

APP SHELL (layout.tsx): stacks providers (Analytics, RecordingState, Transcript, Config, OllamaDownload, Onboarding, UpdateCheck, Sidebar, Tooltip, RecordingPostProcessing, ImportDialog). Gates the whole app behind `OnboardingFlow` when `get_onboarding_status` is incomplete. Wires global Tauri drag-drop (`tauri://drag-enter/leave/drop`) to the beta audio-import overlay/dialog, and a `request-recording-toggle` tray listener. `MainContent` is just a collapse-aware margin wrapper.

ONBOARDING (OnboardingFlow.tsx, rendered by layout): 4 steps — Welcome, SetupOverview (download transcription+summary engines; DB init), DownloadProgress (Parakeet + summary model auto-picked by platform/RAM), Permissions (macOS-only mic+screen-recording).

SIDEBAR (Sidebar/index.tsx): Meetily logo, transcript-content search (`searchTranscripts`, highlights matches with snippet), single flat "Meeting Notes" list (per-item hover Edit-title modal + Delete confirm via `api_save_meeting_title`/`api_delete_meeting`), Start Recording button, Import Audio button (beta-gated), Settings link, About dialog (`Info`→`About`), hardcoded `v0.4.0` footer, collapse toggle, and `window.openSettings` for the tray. Collapsed rail shows Home/Record/Import/Notes/Settings/About icons.

SUMMARY EDITING (AISummary/BlockNoteSummaryView.tsx + BlockNoteEditor/Editor.tsx): BlockNote rich editor handling three formats (blocknote JSON / markdown / legacy JSON), dirty tracking, save to `summary_json`+`markdown`. Copy exports markdown to clipboard with a metadata header (useCopyOperations.ts). Templates come from `api_list_templates` (useTemplates.ts) and are chosen via dropdown; selected default `standard_meeting`.

MODEL MANAGEMENT: `TranscriptSettings` picker exposes Parakeet + Local Whisper (Deepgram/ElevenLabs/Groq/OpenAI options are coded but commented out) with `WhisperModelManager`/`ParakeetModelManager` download/select/delete. `ModelSettingsModal` (summary) supports builtin-ai, claude, custom-openai, groq, ollama, openai, openrouter with dynamic model fetch+fallback lists, API-key lock/show, Ollama custom endpoint (fetch/pull/delete `gemma3:1b`), `BuiltInModelManager`, and Custom-OpenAI (endpoint/model/key/max_tokens/temperature/top_p + Test Connection).

SETTINGS OPTIONS (concrete): General → notifications on/off, Meeting Recordings folder open (DB/Models rows commented out), analytics consent. Recordings → Save-audio toggle, save-location open-folder, file-format info (mp4 timestamped), recording-start participant-reminder toggle (tauri-plugin-store), default mic/system devices. Transcription → provider + per-provider model manager + API-key field. Summary → Auto-Summary toggle, summary language, full summary model config. Beta → single flag "Import Audio & Retranscribe".

IMPORT/RETRANSCRIBE (beta): `ImportAudioDialog` (file picker/drag-drop → validate → title/language/model → `startImport` → navigate to new meeting) and `RetranscribeDialog` (`start_retranscription_command` with language+model, progress/cancel events). Both use `useTranscriptionModels`; Parakeet forces auto language.

**Gaps**

- Export is clipboard-only (markdown via useCopyOperations.ts). No PDF/DOCX/Markdown-file export, no per-meeting share, and no email/calendar integration — a table-stakes gap for a meeting-notes app.
- `/notes/[id]` (notes/[id]/page.tsx) is a dead placeholder serving four hardcoded sample notes not backed by the DB; it is still reachable via sidebar routing and undermines trust if hit.
- No in-app playback of saved recordings. AudioPlayer.tsx exists but is imported nowhere (dead code); users can only 'Open Folder'. The transcript timestamps aren't clickable-to-audio.
- No summary-template editor UI even though the Rust backend supports custom templates (custom-templates dir + `api_validate_template` explicitly 'for template editor UI', template_commands.rs). Custom templates require manually dropping JSON files.
- Cloud transcription providers (Deepgram/ElevenLabs/Groq/OpenAI) are implemented in TranscriptSettings.tsx but commented out of the picker, so users only get Parakeet/Whisper despite the code paths and API-key UI existing.
- No speaker diarization / speaker labels surfaced in the transcript UI; segments are plain text + confidence only, with no mic-vs-system attribution shown.
- Meeting-title editing inside meeting-details is disabled (EditableTitle is commented out in SummaryPanel.tsx); titles can only be renamed from the sidebar modal.
- 'Find in summary' is a TODO stub (SummaryPanel.tsx onFind logs to console).
- Organization is a single flat meeting list — no tags, folders, dates grouping, favorites, or bulk multi-select; the 'notes' folder concept in the sidebar tree is structurally present but unused.
- No dark mode (BlockNote forced theme='light', app hardcodes bg-gray-50); no theme toggle.
- Onboarding permission guidance is macOS-only (PermissionsStep gated by isMac); Windows/Linux users get no permission step.
- Sidebar footer version is hardcoded 'v0.4.0' (Sidebar/index.tsx line 814) rather than reading getVersion() like About.tsx, so it will silently go stale.
- No search within an individual meeting's transcript; only global cross-meeting sidebar search exists.
- Storage-location UI is half-built: Database and Models folder cards are commented out in PreferenceSettings.tsx, leaving only Recordings.

**Recommendations**

- **[P1 · effort S] Remove or rebuild the dead /notes/[id] route**
    - *Approach:* Delete frontend/src/app/notes/[id]/page.tsx (hardcoded sample data) and remove the `/notes/${id}` branch in Sidebar/index.tsx routing (lines 581-583), OR repurpose the route to render real DB-backed notes. Lowest-risk fix is deletion since all real meetings route to /meeting-details.
    - *Why:* A reachable route that shows fake 'Team Sync - Dec 26' data is a credibility and QA hazard in a privacy-first product; it is pure legacy debt.
- **[P0 · effort M] Add file/export and share for summaries and transcripts**
    - *Approach:* Add an Export menu to TranscriptButtonGroup/SummaryUpdaterButtonGroup: Markdown/PDF/DOCX file save via Tauri `dialog.save` + a Rust command (use `pulldown-cmark`→HTML→`printpdf`/`docx-rs`, or reuse the existing blocksToMarkdownSafely output). Optionally 'Copy as HTML'.
    - *Why:* Copy-to-clipboard is the only egress today; sharing meeting notes to email/docs is the core job-to-be-done and its absence caps adoption.
- **[P1 · effort M] Wire in-app recording playback with transcript sync**
    - *Approach:* Mount the existing AudioPlayer.tsx (backed by useAudioPlayer.ts) in MeetingDetails, loading the meeting's saved audio from folder_path via a Tauri convertFileSrc/asset command; make VirtualizedTranscriptView segment timestamps click-to-seek using audio_start_time.
    - *Why:* Playback + click-to-seek is expected in meeting tools and the component largely exists but is unused; high value for low incremental effort.
- **[P2 · effort M] Build a summary-template editor UI**
    - *Approach:* Add a Templates section (Settings > Summary or a dedicated modal) that lists `api_list_templates`, previews `api_get_template_details`, and lets users create/edit JSON validated by the already-present `api_validate_template`, writing to the custom-templates dir the loader already reads.
    - *Why:* Backend support is complete and even annotated 'for template editor UI', but users can't reach it without hand-editing files; unlocks personalization cheaply.
- **[P2 · effort M] Surface speaker attribution in the transcript**
    - *Approach:* Render mic-vs-system (and any diarization) per segment as a labeled chip/color in VirtualizedTranscriptView; if diarization isn't produced yet, at minimum tag microphone vs system source which the pipeline already separates.
    - *Why:* Unattributed walls of text are hard to scan and reduce summary quality expectations; even 2-speaker mic/system labeling is a meaningful UX win.
- **[P2 · effort S] Finish half-built settings surfaces**
    - *Approach:* Un-comment/restore the Database and Models folder cards in PreferenceSettings.tsx (commands open_database_folder/open_models_folder already exist), replace the hardcoded Sidebar 'v0.4.0' with getVersion(), and either enable or fully remove the commented cloud transcription providers in TranscriptSettings.tsx.
    - *Why:* Multiple settings areas are visibly stubbed/commented, creating inconsistency and stale info; these are quick, high-polish wins.
- **[P3 · effort L] Add lightweight meeting organization (search-in-meeting, grouping, tags)**
    - *Approach:* Group the flat sidebar list by date, add per-meeting favorite/tag fields (extend the meetings schema + Tauri commands) with filter chips, and add an in-meeting transcript find box in MeetingDetails/TranscriptPanel.
    - *Why:* As meeting counts grow the single flat list plus 7-day IndexedDB pruning makes retrieval hard; organization is the main scalability gap in the UX.

**Risks:** Overall the primary loop (onboard → record → live transcribe → save → auto/generate summary → edit in BlockNote → copy) is fully wired and reasonably polished, plus import/retranscribe, crash recovery, and broad model management — hence 'functional'. The main risks are: (1) credibility/QA risk from the reachable fake `/notes/[id]` route; (2) product-completeness risk from export/playback/template-editor being absent despite backend readiness, which will read as 'demo-grade' next to competitors; (3) drift/dead-code risk (unused AudioPlayer, commented providers/storage cards, hardcoded version) indicating unfinished surfaces that can mislead users; (4) platform-parity risk since onboarding permission guidance is macOS-only. None of these block the core journey, but they cap perceived polish and the app's usefulness beyond a single machine. This inventory is UI/route-level; it does not verify that every cited Tauri command behaves correctly end-to-end (e.g., retranscription accuracy, export fidelity) — those need the backend-focused analyses.


---

## Appendix

**Related docs / references**
- `CLAUDE.md` — architecture overview and development conventions (repo root)
- `docs/architecture.md`, `docs/BUILDING.md`, `docs/GPU_ACCELERATION.md` — build & architecture
- Auto-memory `windows-build-prereqs` — the verified Windows CUDA build toolchain (LLVM 18.1.8 pin, CUDA↔VS integration, no `WHISPER_DONT_GENERATE_BINDINGS`)
- `frontend/src-tauri/src/lib.rs` — the canonical list of all Tauri commands (best index of backend capabilities)
- `frontend/src-tauri/migrations/` — the source of truth for the DB schema
- `frontend/src-tauri/src/config.rs` — model catalogs (`WHISPER_MODEL_CATALOG`), defaults (`DEFAULT_WHISPER_MODEL`, `DEFAULT_PARAKEET_MODEL`)

**How this document was produced**
- Verified deep analysis on 2026-07-16 across 12 feature areas. Each area was analyzed by a specialist
  pass that read the actual code, then adversarially verified by a second pass. All 12 maturity ratings
  were confirmed (high confidence, no corrections).
- When regenerating: re-run the per-area analysis, keep the *“Where it lives”* file references current,
  and update maturity as features land. Paths are relative to the repo root `D:\meetily`.

*Priorities: P0 (do first) → P3 (later). Effort: S (small) → XL (extra-large).*
