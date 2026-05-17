# Active features — capabilities, parallelism, async/Promise/Function

## MIR pipeline (active by default)

```
TS → SWC → AST → HIR → MIR → inline (fixed-point) → optimize (fold→fma→cse→dce)
                                                    → mir_codegen → Cranelift
                                                    ↘ AST fallback (automatic, silent)
```

MIR capabilities: integer/float arithmetic, bitwise, shifts, comparisons, casts; full
control flow (if/else, while, do-while, for, break/continue, ternary→Select,
switch→br_table, throw→Trap, try/finally phase 1); SSA mutation via block params; cross-fn
calls + mutual recursion; extern calls to RTS namespaces via `CallExtern`; intrinsic
inlining (math.sqrt, abs/min/max f64/i64); string literals (data segment + StrPtr);
namespace constants (math.PI); simple arrays via `collections.vec_*`; automatic GC stack
maps via `declare_value_needs_stack_map`.

Unmodeled constructs bail to AST: member on `this`/objects, classes, async/await,
address-taken fns, string params/returns.

MIR passes (run in order: fold → fma → cse → dce, then inline in fixed-point up to 4 iters):
- `fold.rs` — constant folding + strength reduction (mul→shl, urem→band, etc.)
- `fma.rs` — FMA fusion `a*b+c → Fma` (conservative: only when FMul has 1 use)
- `cse.rs` — intra-block common subexpression elimination
- `dce.rs` — dead code elimination with fixed-point (preserves side-effecting insts)
- `inline.rs` — small function inlining, `INLINE_BUDGET=16`, no recursion
- `narrow.rs` — I8/U8 (mask 0xFF) and I16/U16 (mask 0xFFFF) canonicalization
- `verify.rs` — invariant checks

## Active language capabilities (codegen)

- **Object/array literals**: `{k: v}` and `[1,2,3]` via `collections.map_*`/`vec_*`
- **Classes**: constructor, method, `this`, `extends`, `super(args)`, `super.method()`, static methods, getters/setters. Instance stores `__rts_class` for real virtual dispatch.
- **Operator overload**: `a + b` → `a.add(b)` at compile-time when class defines the method (`add`/`sub`/`mul`/.../`eq`/`lt`/`bit_*`)
- **for...of** over arrays; bind inherits class when array has `: C[]` annotation
- **try/catch/finally phase 1**: thread-local error slot, no real unwind (#128 tracks phase 2)
- **String equality**: `s1 == s2` compares content via `gc.string_eq`
- **async/await**: Promise-centric pipeline (see below)
- **Function class**: `.call/.apply/.bind/.toString` + `.name/.length` + `new Function("body")`
- **Destructuring**: array/object, defaults, rest, nested, in fn/arrow params, for-of, catch, `{a: b}` alias

## Silent parallelism (Level-1)

Three codegen passes rewrite common TS patterns to `parallel.*` automatically. User does not need to mention threads:

- **`array_methods_pass`** — `arr.map(fn)`, `arr.forEach(fn)`, `arr.reduce(fn, init)` when `fn` is a user fn ident → rewrites to `parallel.map/for_each/reduce`. Runs first.
- **`reduce_pass`** — classic accumulator pattern (`let s = 0; for (x of arr) s += EXPR`) → `parallel.reduce`. Only associative ops (+, *).
- **`purity_pass`** — `for...of` whose body only calls `pure: true` namespace members and has no assignments → `parallel.for_each`.

96 functions marked `pure: true` today (math, string, num, fmt, path, hash, mem).
`parallel.*` accepts array literals, variables, and function return values.

Spec: `docs/specs/silent-parallelism.md`.

## async / Promise / Function (#437)

`async function f(a, b)` is transformed by `expand_async_functions`:

```
function __async_inner_f(a, b): i64 { body }
function f(a, b): i64 {
    const __args = [a, b];
    return promise.create(__async_inner_f, __args);
}
```

`promise.create(fn_handle, args_vec)`: allocates pending PromiseAsync, resolves fn, calls
`rt.spawn_blocking(move || invoke + settle)`. Auto-settles via resolve/reject based on
thread-local error slot.

`await x` → `promise.wait(x)` (blocks on oneshot, propagates rejection via error slot).

`Entry::Function { fn_ptr, arity, name, bound_this, bound_args, is_arrow, source, keep_alive }`.
Trampoline `invoke_n` transmutes to `extern "C" fn(i64...) -> i64` per arity up to 8.
`new Function("a", "body")` via `eval_compile::compile_function` → parser+JIT pipeline.

Known limitations:
- `this` binding in non-arrow fn: thisArg ignored in `.call(thisArg)`
- `fn.toString()` on static user fn: `"function name() { [native code] }"`
- `fn.prototype`, `arguments`: do not exist
- `invoke_n` arity > 8: panic

Spec: `docs/specs/async-promise-function.md`.
