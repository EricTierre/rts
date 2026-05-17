# Architecture — project, ABI, namespaces

## Project

RTS is a TypeScript-to-native compiler/runtime using Cranelift as codegen backend.
Goal: compile TS/JS to native binaries with a minimal Rust runtime, distributed as a
standalone toolchain (no external runtime library required).

Runtime layer is organized around the `crates/rts-abi/` + `SPECS` contract, with a
module-graph pipeline and incremental cache. Two execution paths: JIT via
`cranelift_jit::JITModule` (`rts run`) and AOT via `cranelift_object::ObjectModule`
(`rts compile`). See `RTS_REFACTOR.md` for the current refactor direction.

## Crate layout

```
crates/
  rts-ast/         — internal AST
  rts-parser/      — SWC parse + AST; converts arrow/fn expressions to top-level Item::Function
  rts-diagnostics/ — structured errors
  rts-abi/         — single ABI contract (SPECS, types, symbols, guards, signatures, Intrinsic)
  rts-hir/         — typed HIR (HirType: I8..I128/F32/F64/Bool/Str/Handle/Array/Function/Class/Object/Any/Unknown)
  rts-mir/         — SSA MIR (60+ Insts; passes: fold/fma/cse/dce/narrow/inline/verify)
  rts-codegen/     — Cranelift codegen + type_system + module graph + pipeline + cache + eval_jit
    src/codegen/
      emit.rs        — ObjectModule emitter (AOT)
      jit.rs         — JITModule emitter (rts run)
      mir_codegen/   — MIR → Cranelift IR (active by default)
      lower/         — AST → Cranelift IR (authoritative fallback)
    src/type_system/ — type checker, registry, resolver
    src/module/      — module resolver and dependency graph
    src/pipeline.rs  — orchestrates build/run; includes run_jit for JIT path
  rts-runtime/     — builtin module "rts" + "rts:<ns>" submodules + 40+ namespaces
  rts-linker/      — native linker (system linker with object backend fallback)
  rts-cli/         — CLI (run, compile, apis, init, repl, eval, ir)

src/               — bin facade (re-exports), runtime_objects.rs, main.rs
```

## Pipeline (MIR ON by default)

```
TS → SWC → AST → HIR → MIR → inline (fixed-point) → optimize (fold→fma→cse→dce)
                                                    → mir_codegen → Cranelift → JIT/AOT
                                                    ↘ AST fallback (automatic, silent)
```

`RTS_USE_MIR` routing:

| Value | Behavior |
|---|---|
| unset / `1` / `on` / `all` | MIR ON (default) |
| `0` / `off` / `none` | AST only |
| `fn1,fn2,...` | MIR only for listed functions |

Each user fn tries HIR→MIR→Cranelift. Falls back to AST codegen silently when it hits
an unmodeled construct (member on `this`/objects, classes, async/await, address-taken
fns, string params/returns).

`FnCtx.module` is `&mut dyn Module` — same codegen pipeline serves both AOT and JIT.

## ABI (`crates/rts-abi/`)

Single contract between codegen and runtime. No `dispatch()` per namespace, no `__rts_call_dispatch`.

- `abi::SPECS` — static slice of `NamespaceSpec` for all registered namespaces. Single source consumed by codegen, runtime, JIT, and the `rts.d.ts` generator.
- `abi::lookup(qualified)` — resolves `"io.print"` → `&NamespaceMember` with symbol and signature.
- `member.rs` — `NamespaceSpec`, `NamespaceMember`, `Intrinsic` (enum of inlinable ops). Each member declares `name`, `kind` (Function|Constant|AsyncFunction), `symbol`, `args[]`, `returns`, `doc`, `ts_signature`, `intrinsic: Option<Intrinsic>`. When `intrinsic` is `Some`, codegen emits Cranelift IR directly instead of `call <symbol>`.
- `types.rs` — `AbiType`: `Void | Bool | I32 | I64 | U64 | F64 | StrPtr | Handle`. `StrPtr` expands to two Cranelift slots (`ptr` + `len`).
- `signature.rs` — `lower_member()` converts spec to `LoweredSignature`.
- `symbols.rs` — convention `__RTS_<KIND>_<SCOPE>_<NS>_<NAME>` (e.g. `__RTS_FN_NS_IO_PRINT`). `rts_sym!` macro generates symbols at compile-time; `validate_symbol()` enforces uppercase ASCII.
- `guards.rs` — `guard_for(expected, caller)` decides passthrough/coerce/trap for `any`-typed arguments.

## Machine ABI — typed `extern "C"`, no dispatch

No `JsValue`, no `__rts_call_dispatch`, no boxing at the codegen/runtime boundary.

| TS type  | `AbiType`    | Cranelift repr                  | Note                                          |
|----------|--------------|---------------------------------|-----------------------------------------------|
| `number` | `I64` / `F64`| `i64` / `f64`                   | native bits, no boxing                        |
| `bool`   | `Bool`       | `i64` (0/1)                     | `extern "C"` returns i64, not i8              |
| `string` | `StrPtr`     | 2 slots: `(i64 ptr, i64 len)`   | UTF-8; static ptr from codegen, or GC handle |
| handle   | `Handle`     | `u64`                           | HandleTable (gen:16 + slot:48)                |
| void     | `Void`       | —                               | no return                                     |
| integers | `I32` / `U64`| `i32` / `u64`                   | counts, status codes, sizes                   |

Implementation rules:
- Each namespace member becomes `#[unsafe(no_mangle)] pub extern "C" fn __RTS_FN_NS_<NS>_<NAME>(...)`
- No namespace function accepts/returns `JsValue` at the `extern "C"` boundary
- Dynamic strings (e.g. read results) are allocated by `gc` and returned as `u64` handle; read via `gc::string_ptr(handle)` + `gc::string_len(handle)`
- Call sites with `any` arguments go through `abi::guards::guard_for(...)` to decide coerce/trap

## Namespace file structure

```
crates/rts-runtime/src/namespaces/<ns>/
  mod.rs    — import map + NamespaceSpec export only
  abi.rs    — source of truth for namespace members (name, symbol, args, return, doc, ts)
  <group>.rs — operational impl grouped by responsibility
```

No `dispatch()` per namespace — each function is a direct `#[no_mangle] extern "C"`.

## Active namespaces (40+)

`io`, `fs`, `gc`, `math`, `num`, `bigfloat`, `time`, `env`, `path`, `buffer`, `string`,
`process`, `os`, `collections`, `hash`, `fmt`, `crypto`, `net`, `tls`, `thread`,
`atomic`, `sync`, `parallel`, `mem`, `hint`, `ptr`, `ffi`, `regex`, `runtime`, `test`,
`trace`, `ui`, `alloc`, `json`, `date`, `http_server`, `promise`, `events`, plus
`globals/` sub-namespaces: `number`, `string`, `date`, `regexp`, `error`, `events`,
`console`, `json`, `timers`, `fetch`, `performance`, `global_this`, `text_encoding`, `url`,
`symbol`, `weakmap`, `weakset`, `boolean`.

Key namespaces:
- `gc/` — string pool + HandleTable (slab, gen:16 + slot:48); Entry types: String/BigFixed/Buffer/ProcessChild/Map/Vec/Function/PromiseAsync/Free
- `math/` — floor/ceil/round/sqrt/trig/minmax/random + intrinsics inline
- `collections/` — HashMap<string,i64> (`map_*`) + Vec<i64> (`vec_*`) via HandleTable
- `thread/` — 4 mechanisms: `spawn`/`join` (std::thread, ~30k/s), `spawn_async_join` (tokio spawn_blocking, ~400k/s), `spawn_async` (fire-and-forget), `spawn_detached` (pool 8 workers, 5M/s)
- `http_server/` — actix-web HTTP/1.1 over shared tokio runtime; measured peak 29k req/s
- `parallel/` — rayon map/for_each/reduce; backing for silent parallelism passes

Full per-namespace API: run `cargo run -- apis` or check `abi.rs` files.
