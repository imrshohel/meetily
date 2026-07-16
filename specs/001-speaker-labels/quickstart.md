# Quickstart: Speaker Source Labels (Me / Guest)

**Branch**: `001-speaker-labels` · **Spec**: [spec.md](./spec.md) · **Plan**: [plan.md](./plan.md)

## What this feature does

Tags each **live** transcript segment **Me** (your microphone) or **Guest** (system/remote audio),
persists it, shows it as an inline pill, and gates it behind a default-ON **Settings → Transcription**
toggle. Fully on-device. Built on upstream PR **#539**'s engine + our Me/Guest + pill + toggle deltas.

## Prerequisites

Standard Meetily Windows build toolchain (see `docs/BUILDING.md` / auto-memory
`windows-build-prereqs`): Rust (rustup), MSVC Build Tools, **LLVM 18.x** (`LIBCLANG_PATH`), CUDA VS
integration, `WHISPER_DONT_GENERATE_BINDINGS` **unset**. This feature adds **no** new build deps.

## Where the code lives (map)

- **Rust core**: `frontend/src-tauri/src/audio/source_attribution.rs` (NEW), `audio/pipeline.rs`,
  `audio/transcription/worker.rs`, `database/{models,repositories/transcript}.rs`, `api/api.rs`,
  settings command in `lib.rs`; migration in `frontend/src-tauri/migrations/`.
- **Frontend**: `frontend/src/lib/transcriptSource.ts` (NEW), the transcript view components, the
  Transcription settings toggle, `types/index.ts`, IndexedDB + copy/summary hooks.
- Full paths: see plan.md → *Project Structure*.

## Build & run

```bash
cd frontend
pnpm install            # first time
pnpm run tauri:dev      # auto-detects GPU; open in a NEW terminal (PATH/LIBCLANG_PATH)
```

## Test

```bash
# Rust core (classifier + persistence)
cd frontend/src-tauri && cargo test source_attribution
# Frontend mapper + components (repo uses Bun's test runner — bun:test API)
cd frontend && bun test transcriptSource
```

## Try it (manual acceptance)

1. **Use headphones** (so system audio does not bleed into the mic — the hint says so).
2. Record a meeting; speak, and play some system/remote audio.
3. Live transcript: your lines show a blue **Me** pill, system lines a grey **Guest** pill; overlap
   shows **Guest** with a dashed outline. Hover any pill → source + confidence.
4. Stop, reopen the meeting → labels persist. **Copy** → lines are prefixed `Me:` / `Guest:`.
5. Settings → Transcription → toggle **off** → next recording has no pills and identical text.

## Reference

`Zackriya-Solutions/meetily#539` is the implementation blueprint — its `transcriptSource.ts`,
`source_attribution.rs`, migration, and badge JSX can be cherry-picked, then adapted (Me/Guest
wording, pill style, and the new setting). `design-comparison.html` shows #539's original look vs ours.
