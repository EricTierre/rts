# Runtime — HandleTable, tokio, GC, state

## HandleTable (shard-aware)

Divided into 32 shards, lock-free between shards. `alloc_entry` distributes round-robin
by thread; `shard_for_handle` decodes O(1) the shard for any handle (encoded in low bits).
All 17+ handle-based namespaces use this API — no contention under parallel workloads.

## Shared tokio runtime

`crates/rts-runtime/src/runtime/async_rt.rs` exports `rt()` — `OnceLock<tokio::runtime::Runtime>`
multi-thread global. `on_thread_start`/`on_thread_stop` hooks register each worker in
`gc/thread_registry` so the GC scanner sees live handles in tokio tasks.

All async features must reuse this runtime:
- `http_server::serve` calls `rt().block_on(...)`
- `thread::spawn_async*` uses `rt().handle().spawn_blocking(...)`
- `runtime::tokio_ctx` provides "opaque u64 id + TypeId shard map" as generic sync↔async bridge

Convention: only opaque `u64` crosses the JIT boundary (`extern "C"`). Rust-rich types
(`Arc<T>`, channels, JoinHandle, `JITModule`) live in the shard map indexed by that id,
or in GC handles with `Entry::Function::keep_alive`.

## GC — mark+sweep with Cranelift stack maps

`gc-arena = "0.5"` is in `Cargo.toml` but **not integrated**. Real system: mark+sweep
using `UserStackMap` from Cranelift + conservative scanner via `SuspendThread + GetThreadContext`.

- Codegen calls `builder.declare_value_needs_stack_map(val)` for each handle
- `jit.rs` extracts `UserStackMap` after `define_function` and registers return-PCs in `stack_map_registry`
- Every N allocations (`GC_TICK_INTERVAL = 256`), `finish_cycle()` runs `mark_stack_roots()` then `sweep_all_shards()`
- `mark_stack_roots()` on Windows uses `GetCurrentThreadStackLimits` (official Win32 API). **Do not use `gs:[0x10]`** — in some contexts returns StackBase < RSP, leaving scanner blind and sweep collecting live handles (bug PR #400)

Real migration to gc-arena (issue #393) requires all 25+ `Entry` variants to derive
`Collect` with `Mutation<'gc>` token crossing the JIT — incompatible with the flat
`extern "C"` ABI. Deferred.

## Runtime vs compile execution paths

- **`rts run`**: compiles to executable memory via `JITModule`. No disk, no external linker. All ABI symbols registered in `JITBuilder::symbol` at JIT module startup (`crates/rts-codegen/src/codegen/jit.rs`).
- **`rts compile`**: usage-sliced object generation → external linker → native binary.

`FnCtx.module` is `&mut dyn Module` — `ObjectModule` and `JITModule` share the same pipeline.

## State patterns

No centralized state system — each namespace manages its own.

```rust
// shared state
static STATE: OnceLock<Arc<Mutex<MyState>>> = OnceLock::new();
fn state() -> Arc<Mutex<MyState>> { STATE.get_or_init(|| Arc::new(Mutex::new(MyState::default()))).clone() }

// per-thread cache
thread_local! { static CACHE: RefCell<HashMap<u64, Expr>> = RefCell::new(HashMap::new()); }
```

## No dead code

Dead code is deleted immediately in the same commit that kills it. Never comment out, never leave "just in case".
- `todo!()` / `unimplemented!()` acceptable as WIP markers; commented-out code is not.
- `dead_code` warnings are treated as errors — build must not finish with warnings.
