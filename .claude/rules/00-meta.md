# Meta rules — read first

Read this file first. After this, read 01 through 05 in order — all are equally binding.

## RULE #0 — ABSOLUTE META-RULE

**Before any task, read all files in `.claude/rules/` in numeric order and follow every rule. No exceptions.**

### How to apply

1. At session start (or when any rule file changes), read files in order before touching code.
2. Sections marked `## MANDATORY RULE:` are binding even when the task context seems unrelated.
3. If a rule conflicts with a user instruction, ask for confirmation — do not decide alone.
4. If a rule is stale (code no longer matches), update the file in the same PR — never leave a lying rule in place.

### Reading map

| File | Contents |
|---|---|
| `.claude/rules/00-meta.md` | This file — meta + RTK + local-rules + zero regression |
| `.claude/rules/01-architecture.md` | Project + architecture + ABI + namespaces |
| `.claude/rules/02-runtime.md` | HandleTable + tokio + GC + state |
| `.claude/rules/03-features.md` | Silent parallelism + async/Promise/Function + language features |
| `.claude/rules/04-workflow.md` | Conventions + testing + debug + benchmarks |
| `.claude/rules/05-codegen-notes.md` | Codegen optimizations + backlog + artifact layout |

### Binding meta-rules (canonical list)

- **RULE #0** (this) — read all files in order
- **MANDATORY RULE: RTK** (below)
- **MANDATORY REQUIREMENT: local-rules.md** (below)
- **MANDATORY RULE: ZERO REGRESSION BEFORE MERGE** (below)

Adding/removing meta-rules requires updating this list in the same commit.

## MANDATORY RULE: RTK FOR SPECIFIC COMMANDS

Shell commands must use `.github/rtk.exe <cmd>`:

| Command | Replacement |
|---------|-------------|
| `cat`   | `.github/rtk.exe cat` |
| `head`  | `.github/rtk.exe head` |
| `tail`  | `.github/rtk.exe tail` |
| `grep`  | `.github/rtk.exe grep` |
| `find`  | `.github/rtk.exe find` |

**Exception:** Claude Code native tools (Read, Grep, Glob) do not go through the hook and are not rewritten.

## MANDATORY REQUIREMENT: local-rules.md

Before any task, check if `local-rules.md` exists at repo root.

**If it exists, reading is mandatory** — not optional, do not skip, do not assume content, do not proceed without reading. If it does not exist, proceed normally.

Its content takes priority over generic preferences. The file is personal (gitignored).

## MANDATORY RULE: ZERO REGRESSION BEFORE MERGE

**Every PR — no exceptions — may only be merged after all tests in the current suite pass, together with new tests for the feature/fix.**

### Pre-merge validation (run with release build)

```bash
cargo build --release
cargo test --release --lib
target/release/rts.exe test   # if PR touches runtime/codegen/GC
```

### Daily development (use `cargo run --`)

During development, use `cargo run --` — no need to build release until pre-merge:

```powershell
cargo run -- run file.ts
cargo run -- test tests/foo.test.ts
cargo run -- ir file.ts
```

`cargo run` always recompiles stale crates before running. Debug binary is ~10× slower than release but compiles ~3× faster. Use release build only for benchmarks and final pre-merge validation.

### Practical rules

- **Broken build blocks merge.** Even "just a warning". Investigate first.
- **1 failing test blocks merge.** Does not matter if "unrelated to the PR". Failure is failure.
- **No "fix later" exceptions.** If the feature requires a refactor that breaks tests, fix both in the same PR with an explicit justification in the commit.
- **Codegen fixtures (`tests/fixtures/*.ts/.out`) are part of the suite.** If expected behavior changed, update `.out` and justify.
- **Large PRs touching multiple areas must run the suite incrementally**, not just at the end.
