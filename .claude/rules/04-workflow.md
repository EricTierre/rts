# Workflow — conventions, testing, debug, benchmarks

## Conventions

- Code language: Rust (English identifiers, comments, doc comments, fn descriptions — all English, no exceptions)
- Communication language: Portuguese (with user); everything inside `.rs`/`.ts` source files stays in English
- Commits: conventional commits — `feat:`, `fix:`, `perf:`, `refactor:`, `docs:`, `chore:`
- New namespace must be registered in `abi::SPECS` (and `rts.d.ts` is generated from there)
- `rts.d.ts` contains only `declare module "rts"` — do not add other modules
- Build via `cargo` directly — no xtask. `cargo test --workspace` covers all crates.

## Design rules

- Do not implement high-level APIs in Rust — Rust exposes raw primitives via `"rts"` only
- Numeric handles (`u64`) for runtime resources (buffers, sockets, dynamic strings, etc.)
- Standalone distribution: runtime support resolved via precompiled `.o/.obj` objects (via `RTS_RUNTIME_OBJECTS_DIR` or `runtime-objects/` folder next to `rts`); no external download at build time

## Testing — dev vs pre-merge

**Daily development: use `cargo run --`**

Run in this order — do not skip steps:

```powershell
$env:RUST_BACKTRACE = "full"
cargo test                                 # 1. Rust unit tests
cargo run -- test tests/foo.test.ts        # 2. TS suite (single file or full)
cargo run -- run file.ts                   # 3. only if specifically needed
cargo run -- ir file.ts                   # inspect Cranelift IR
cargo run -- compile -p file.ts output    # AOT compile
```

**Test order rule:** always run `cargo test` → `cargo run -- test` before reaching for
`cargo run -- run file.ts`. Running a one-off file directly skips validation and creates
throwaway scripts that accumulate. If a scratch file is needed, delete it after.

`cargo run` always recompiles stale crates before running — no need to `cargo build` first.
Debug binary is ~10× slower than release but compiles ~3× faster. Fine for correctness work.

**Pre-merge final validation: use release build**

```powershell
cargo build --release
cargo test --release --lib
target/release/rts.exe test    # if PR touches runtime/codegen/GC
```

**`RUST_BACKTRACE=full` is mandatory.** Without it, crashes show shallow stack traces.
The crash handler in `src/crash.rs` uses this variable to show complete frames.

### Debugging individual test failures

Always run the individual file first — avoids timeout and noise from other tests.

```powershell
cargo run -- test tests/failing.test.ts
cargo run -- ir tests/failing.test.ts 2>&1 | head -60
```

`rts ir` shows IR for each compiled function. Diagnose by:
- **"unknown namespace member `X.Y`"** — `X.Y` has no handler in codegen (`calls/mod.rs`) or ABI. Add handler or register in ABI.
- **"illegal instruction" / SIGILL** — invalid IR (wrong type, iconst out of range, brif missing branch). Check which block precedes the trap.
- **"access violation"** — load/store with null ptr. Verify handles were initialized before use.
- **Wrong result (no crash)** — compare IR to expected behavior. Look for iconst 0 as MIR placeholder, or wrong cast.

Typical workflow:
1. `cargo run -- test tests/failing.test.ts` — see the error
2. `cargo run -- ir tests/failing.test.ts 2>&1` — inspect IR
3. Fix in `calls/mod.rs` or relevant crate
4. `cargo run -- test tests/failing.test.ts` — verify fix
5. Pre-merge: `cargo build --release && cargo test --release --lib`

### Test structure

Tests live in `tests/*.test.ts` (format `rts:test`). Template:

```ts
import { describe, test, expect } from "rts:test";

let out = "";
function print(v: string): void { out += v + "\n"; }

const result = expr;  // pre-compute at top-level (avoid GC issues in closures)

describe("name", () => {
  test("case", () => expect(result).toBe(expected));
});
```

Cover multiple variations per file (happy path + edge cases + adjacent feature combinations).
When a variation fails and is out of scope, open an issue with the minimal repro and remove
from the test until the follow-up.

## Assuming GitHub issues

When starting work on an issue, mark it as assumed:

```bash
gh issue comment <num> --body "Assuming this issue. Work in progress."
gh issue edit <num> --add-assignee @me   # if you're a collaborator
```

When done (PR merged), comment with the PR link and close.

## Progress bar for long tasks

For tasks with multiple steps, show an ASCII progress bar on each significant change:

```
[▰▰▰▱▱▱▱▱▱▱] 30% — short description of current step
```

10 segments (`▰` filled, `▱` empty). Update on each concrete change (file created,
build passed, test run, commit made). On error: prefix `❌ error:` and revert percentage
to the last confident point. Final milestone: `[▰▰▰▰▰▰▰▰▰▰] 100% ✅ — summary`.

## Debug codegen — `rts ir`

```powershell
cargo run -- ir file.ts 2>&1 | head -100
```

Prints full IR for each user fn plus `__RTS_MAIN`. Output goes to stderr. Does not execute.

Use to spot:
- Redundant `load`/`store` per iteration (vars not promoted to Cranelift Variable)
- Duplicated subexpression lowering (`try_operator_overload` / `try_bin_imm` called before checking if they'll be used)
- Unnecessary `uextend` in comparisons going to `brif`
- Repeated `global_value` for the same symbol
- Extern calls that could be intrinsics

## Benchmarks

Canonical benches in `bench/`:

- `monte_carlo_pi.ts` — Monte Carlo pi estimation 10M (xorshift64 inline)
- `pi_bigfloat.ts` — pi via Machin 30 digits using `bigfloat`
- `pi_machin.ts` — pi via Machin in f64 (16 digits)

Current benchmarks (medians, updated 2026-05-01):

| Bench                       | RTS JIT | RTS AOT | Bun     | Node     |
|-----------------------------|---------|---------|---------|----------|
| Monte Carlo 10M             | 26.8 ms | 16.9 ms | 91.8 ms | 113.9 ms |
| Monte Carlo 10M (8 workers) | 30.3 ms | —       | 147.6 ms | —       |

RTS AOT vs Bun: **5.14× faster**. HTTP server peak: **29k req/s** (78% of pure actix-web).

```bash
powershell.exe -ExecutionPolicy Bypass -File bench/benchmark.ps1
```

## Open issues (heavy, require refactor — keep open)

- **#195** mutable closures — env-record refactor; blocked by #90
- **#207** real async/await event loop — Promise refactor
- **#216** Symbol as computed key
- **#217** WeakMap/WeakSet real weak semantics + FinalizationRegistry
- **#222** Map/Set Symbol.iterator
- **#223** dynamic import
- **#211** generators / **#219** BigInt / **#225** Intl
