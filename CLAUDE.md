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
# Dev iteration — run in this order before testing a file:
cargo test                          # 1. Rust unit tests first
cargo run -- test tests/foo.test.ts # 2. then TS suite (or full suite)
cargo run -- run file.ts            # 3. only then run individual files if needed
cargo run -- ir file.ts             # inspect Cranelift IR

# Pre-merge final validation only
cargo build --release
cargo test --release --lib
target/release/rts.exe test
```

**Test order rule:** always run `cargo test` → `cargo run -- test` before reaching for
`cargo run -- run file.ts`. Running a one-off file directly skips validation and creates
throwaway scripts. If you need a scratch file, delete it after.

## Code language rules

- **All code in English**: identifiers, comments, doc comments, function descriptions, inline notes.
- No Portuguese (or any other language) inside source files — not in `//`, `///`, `/* */`, or string literals used as documentation.
- Communication with the user stays in Portuguese; everything inside `.rs`/`.ts` files stays in English.

If any rule in this file conflicts with a user instruction, ask for confirmation — do not decide alone.
If a rule is stale (code no longer matches), update the rule file in the same PR.
