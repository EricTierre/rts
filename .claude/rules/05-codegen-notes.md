# Codegen notes — optimizations, backlog, artifact layout

Codegen paths:
- `crates/rts-codegen/src/codegen/lower/` — AST authoritative fallback
- `crates/rts-codegen/src/codegen/mir_codegen/` — MIR layer (active by default)

## MIR codegen layer

`mir_codegen/` consumes `MirFunc` from `rts-mir` and emits Cranelift IR via `FunctionBuilder`.
`hint_bridge` converts `CraneliftTypeHint` → `cl::Type`; `lower.rs` translates `Inst`/`Terminator`;
`extern_resolver_default()` resolves RTS namespaces via `crate::abi::SPECS`.

Hybrid routing in `compile_user_fn`: each user fn tries MIR; silent bail to AST on unmodeled
constructs. Default ON; `RTS_USE_MIR=0` disables; `RTS_USE_MIR=fn1,fn2` restricts.

MIR pass order: `inline (fixed-point, 4 iters)` → `fold → fma → cse → dce`.
Atomics in `mir_codegen`: `Inst::AtomicLoad/Store/Rmw/Cas/Fence` map directly to Cranelift `atomic_*` with `MemOrder`/`RmwOp`.

## Notable codegen optimizations

- **Intrinsics inline** (`abi::Intrinsic`): `sqrt`, `abs_f64`, `min/max_f64`, `abs_i64`, `min/max_i64`, `random_f64` — emitted as Cranelift IR in `lower_intrinsic`
- **Tail call optimization**: user functions in `CallConv::Tail`; `return f(x)` in tail position emits `return_call` (requires `preserve_frame_pointers=true` on x86-64)
- **First-class function pointers** (#97 phase 1): `Expr::Ident` resolving a user fn materializes `func_addr` as i64; call via local ident does `call_indirect` with provisional Tail signature
- **Jump table switch**: when all non-default cases are integer literals, uses `cranelift_frontend::Switch`
- **Imm forms**: `x + N` / `x & MASK` / `x << K` emit `iadd_imm` / `band_imm` / `ishl_imm` — no intermediate iconst
- **MemFlags::trusted** on loads/stores for globals and RNG state
- **f64 modulo** via libc `fmod`
- **Namespace constants** (`math.PI` without parens) via `MemberKind::Constant` + `emit_constant_load`
- **Function class**: trampoline `invoke_n` dispatches by arity up to 8 via transmute to `extern "C" fn(i64...) -> i64`
- **expand_async_functions**: emits `f = (args) => promise.create(__async_inner_f, args)`

## Optimization backlog

- **#90** block params / mutable closures
- **#96**, **#97 phases 2/3** — function pointers full, closures
- **#92** autovec — closed as infeasible (Cranelift has no loop vectorizer)

## User artifact layout (Phase 1 target, in progress)

```
<project>/
  src/main.ts

  node_modules/.rts/
    objs/
      runtime/   — full builtin objects
      compile/   — AOT usage-sliced objects (rts compile only)
    modules/     — resolved + cached modules (.ometa)

  release/       — rts compile only
    <name>       — .exe / .dll / .so / .node
```

## Docs and specs

- `docs/specs/INDEX.md` — spec index
- `docs/specs/namespace-creation-guide.md` — namespace creation process
- `docs/specs/silent-parallelism.md` — 3-pass silent parallelism pipeline
- `docs/specs/async-promise-function.md` — async/Promise/Function unified system
- `RTS_REFACTOR.md` — current refactor roadmap
