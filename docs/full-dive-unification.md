# Full Dive — unified architecture and migration plan

Status: proposed integration plan. The Windows v0.4.7 source is imported unchanged; no upstream branch, tag or rename has yet been performed.

## Agreed requirements

- One repository and long-lived main branch, with short-lived feature branches.
- Windows + macOS, shared Rust core, native platform adapters.
- Lightweight only: target machines with 8–16 GB RAM and no dedicated GPU. Support lower RAM where practical.
- Installed application under 200 MB, including essential models. Measure actual installed files, including necessary downloaded runtime/model files; exclude build toolchains and existing OS components.
- Target under 100 MB idle RAM and under 1 GB while processing routine speech; measure peak process-tree memory including helper processes. These are targets, not measured claims.
- Local speech input/output, local deterministic routine routing, text-only OpenRouter escalation for complex tasks.
- Optional/heavyweight local LLM edition deferred.

## Migration gates

| Phase | Change | Gate before proceeding |
|---|---|---|
| 0 | Snapshot both baselines | Record current upstream main SHA; tag original Mac revision. Preserve Windows 0.4.7 zip. |
| 1 | Import Windows as an isolated subtree | Mac source and launch paths unchanged; Windows files under platforms/windows; no build outputs or secrets. |
| 2 | Shared command contract | Versioned action names, typed arguments, explicit target/context, structured outcomes and errors. Establish common test corpus and reject ambiguous requests. |
| 3 | Pilot shared Rust core | Extract deterministic parsing and normalization, then context handling. Windows adapter first, Mac via a small CLI or library bridge. Verify identical behavior before replacing legacy code. |
| 4 | Share browser and cloud interfaces | Chromium extension/transport, capability discovery and target routing; provider credentials in OS stores; opt-in model escalation and action review. |
| 5 | Platform adapters and packaging | Native speech, overlay, desktop automation remain OS-specific; build and test independently. |
| 6 | Integrate | Both OS builds and regression suites pass; memory/size budgets measured; PR review and merge into main. |
| 7 | Rename | Only maintainer renames repository to FullDive after merge; update clone remotes, docs, CI links. |

## Phase 1 instructions (authorized collaborator only)

On a computer with Git installed, start from a fresh clone of the existing repository. If a tag or branch below already exists, stop and coordinate with the maintainer; do not overwrite it.

```powershell
git clone https://github.com/lorenzojh/FullDiveV2.git
cd FullDiveV2
git status
git rev-parse HEAD
git tag mac-before-unification
git switch -c unified-architecture
```

Extract the unification ZIP directly into that clone's root, only if platforms/windows and docs/full-dive-unification.md do not already exist. Do not overwrite any original files. The archive has exactly those two destination paths.

```powershell
git status --short
git add platforms/windows docs/full-dive-unification.md
git diff --cached --stat
git diff --cached --check
git commit -m "Import Full Dive Windows baseline for cross-platform unification"
```

Check the staged diff and confirm original Mac files were not edited. On Windows, from platforms/windows run cargo test, cargo build --release, browser-test.cmd and whisper-self-test.cmd. On macOS follow the existing repo build/test instructions. Neither runtime was verified in the creation environment; the four mocked Windows browser tests passed.

When approval and write access are confirmed, publish the branch and baseline tag without touching main:

```powershell
git push -u origin unified-architecture
git push origin mac-before-unification
```

Open a pull request later for review; do not merge until both platform builds and the agreed migration gates are satisfied. Avoid force pushes, history rewrites, committing credentials/models/logs, or changing the Mac paths during the initial import.
