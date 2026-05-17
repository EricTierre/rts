# CLAUDE.md

**Read `.claude/rules/` (00 → 05) before touching any code. All rules are binding.**

## Mandatory rules (summary)

- **RTK**: use `.github/rtk.exe <cmd>` instead of `cat`/`head`/`tail`/`grep`/`find` in shell.
  Claude Code native tools (Read, Grep, Glob) are exempt.
- **local-rules.md**: if it exists at repo root, read it first — it overrides generic preferences.
- **Zero regression before merge**: suite must be green before any PR merges.

## Rule files

| File | Contents |
|---|---|
| `.claude/rules/00-meta.md` | Meta + RTK + local-rules + zero regression |
| `.claude/rules/01-architecture.md` | Project + architecture + ABI + namespaces |
| `.claude/rules/02-runtime.md` | HandleTable + tokio + GC + state |
| `.claude/rules/03-features.md` | Silent parallelism + async/Promise/Function + language features |
| `.claude/rules/04-workflow.md` | Conventions + testing + debug + benchmarks |
| `.claude/rules/05-codegen-notes.md` | Codegen optimizations + backlog + artifact layout |

## Quick reference

```powershell
# Dev iteration (use this 95% of the time)
cargo run -- run file.ts
cargo run -- test tests/foo.test.ts
cargo run -- ir file.ts

# Pre-merge final validation only
cargo build --release
cargo test --release --lib
target/release/rts.exe test
```

If any rule in this file conflicts with a user instruction, ask for confirmation — do not decide alone.
If a rule is stale (code no longer matches), update the rule file in the same PR.
