---
---
# INTRO:
---
---

### **Option & Result Operations (`std::option` & `std::result`)**

Rust replaces `null` pointers and unchecked exceptions with two core algebraic enums:
- **`Option<T>`** (`Some(T)` | `None`): Represents the presence or absence of a value.
- **`Result<T, E>`** (`Ok(T)` | `Err(E)`): Represents either success (`Ok`) or an expected failure (`Err`).

Instead of verbose `match` blocks, idiomatic Rust uses combinator methods to transform, chain, unwrap, and convert between `Option` and `Result` without breaking control flow.

#### 1. `Option<T>` Reference Table

| Category | Method | What It Does |
| :--- | :--- | :--- |
| **State Checks** | `is_some()` / `is_none()` | Returns `true` if the option is `Some` or `None`. |
| | `is_some_and(pred)` | Returns `true` if `Some(val)` and `pred(val)` returns `true`. |
| **Unwrapping** | `unwrap()` / `expect(msg)` | Extracts `T` from `Some(T)`; panics on `None` (`expect` adds a custom panic message). |
| | `unwrap_or(default)` | Returns `T` if `Some`, otherwise returns `default` (eagerly evaluated). |
| | `unwrap_or_else(f)` | Returns `T` if `Some`, otherwise computes `f()` lazily. |
| | `unwrap_or_default()` | Returns `T` if `Some`, otherwise returns `T::default()`. |
| | `unwrap_unchecked()` | `unsafe`: Extracts `T` assuming `Some` without checking (UB if `None`). |
| **Transformations** | `map(f)` | Maps `Option<T>` to `Option<U>` by applying `f` to `Some(val)`. |
| | `map_or(default, f)` | Applies `f` to `Some(val)` or returns `default` if `None`. |
| | `map_or_else(def_f, f)` | Applies `f` to `Some(val)` or computes `def_f()` if `None`. |
| | `inspect(f)` | Calls `f(&val)` if `Some(val)` for debugging/logging without consuming it. |
| | `filter(pred)` | Returns `None` if `None` or if `pred(&val)` is `false`; otherwise keeps `Some(val)`. |
| **Chaining (Monadic)** | `and(optb)` | Returns `None` if `self` is `None`, otherwise returns `optb`. |
| | `and_then(f)` | Calls `f(val)` (which returns `Option<U>`) if `Some`; flattens nested `Option<Option<U>>`. |
| | `or(optb)` | Returns `self` if `Some`, otherwise returns `optb`. |
| | `or_else(f)` | Returns `self` if `Some`, otherwise calls `f()` returning `Option<T>`. |
| | `xor(optb)` | Returns `Some` if **exactly one** of `self` or `optb` is `Some`; otherwise `None`. |
| **Mutation in Place** | `insert(val)` | Inserts `val` into the option (overwriting old value) and returns `&mut T`. |
| | `get_or_insert(val)` | Inserts `val` if `None`, then returns `&mut T` to the contained value. |
| | `get_or_insert_with(f)` | Lazily computes `f()` and inserts it if `None`, returning `&mut T`. |
| | `take()` | Takes the value out of the option, leaving `None` in its place. |
| | `replace(val)` | Replaces the actual value in the option with `val`, returning the old `Option<T>`. |
| **References & Conversion** | `as_ref()` / `as_mut()` | Converts `&Option<T>` to `Option<&T>` (or `Option<&mut T>`) without moving `T`. |
| | `as_deref()` / `as_deref_mut()` | Converts `Option<String>` to `Option<&str>` (or `Option<Vec<T>>` to `Option<&[T]>`). |
| | `ok_or(err)` / `ok_or_else(f)` | Converts `Option<T>` into `Result<T, E>`, mapping `None` to `Err(err)`. |
| | `zip(other)` / `zip_with(other, f)` | Combines `Option<T>` and `Option<U>` into `Option<(T, U)>` (returns `None` if either is `None`). |
| | `unzip()` | Converts `Option<(T, U)>` into `(Option<T>, Option<U>)`. |
| | `flatten()` | Converts `Option<Option<T>>` into `Option<T>`. |
| | `copied()` / `cloned()` | Converts `Option<&T>` into `Option<T>` via `Copy` or `Clone`. |

---

#### 2. `Result<T, E>` Reference Table

| Category | Method | What It Does |
| :--- | :--- | :--- |
| **State Checks** | `is_ok()` / `is_err()` | Returns `true` if the result is `Ok` or `Err`. |
| | `is_ok_and(pred)` / `is_err_and(pred)` | Returns `true` if variant matches and `pred` evaluates to `true`. |
| **Unwrapping** | `unwrap()` / `expect(msg)` | Extracts `T` from `Ok(T)`; panics on `Err` (printing `E` via `Debug`). |
| | `unwrap_err()` / `expect_err(msg)` | Extracts `E` from `Err(E)`; panics on `Ok` (useful in tests). |
| | `unwrap_or(default)` | Returns `T` if `Ok`, otherwise returns `default`. |
| | `unwrap_or_else(f)` | Returns `T` if `Ok`, otherwise calls `f(err)` to compute fallback `T`. |
| | `unwrap_or_default()` | Returns `T` if `Ok`, otherwise returns `T::default()`. |
| **Transformations** | `map(f)` | Transforms `Ok(T)` to `Ok(U)` via `f(t)`, leaving `Err(E)` untouched. |
| | `map_err(f)` | Transforms `Err(E)` to `Err(F)` via `f(e)`, leaving `Ok(T)` untouched. |
| | `map_or(default, f)` | Applies `f(t)` if `Ok`, or returns `default` if `Err`. |
| | `map_or_else(err_f, ok_f)` | Applies `ok_f(t)` if `Ok`, or `err_f(e)` if `Err`. |
| | `inspect(f)` / `inspect_err(f)` | Runs side-effect closure `f(&val)` on `Ok` or `Err` without altering the `Result`. |
| **Chaining (Monadic)** | `and(res)` | Returns `self` if `Err`, otherwise returns `res`. |
| | `and_then(f)` | Calls `f(t)` (returning `Result<U, E>`) if `Ok`; short-circuits on `Err`. |
| | `or(res)` | Returns `self` if `Ok`, otherwise returns `res`. |
| | `or_else(f)` | Returns `self` if `Ok`, otherwise calls `f(e)` (returning `Result<T, F>`) for error recovery. |
| **References & Conversion** | `as_ref()` / `as_mut()` | Converts `&Result<T, E>` to `Result<&T, &E>` (or mutable references). |
| | `as_deref()` / `as_deref_mut()` | Coerces `Result<String, E>` to `Result<&str, &E>`. |
| | `ok()` | Converts `Result<T, E>` into `Option<T>`, discarding the error (`Err` $\rightarrow$ `None`). |
| | `err()` | Converts `Result<T, E>` into `Option<E>`, discarding the value (`Ok` $\rightarrow$ `None`). |
| | `transpose()` | Swaps `Result<Option<T>, E>` into `Option<Result<T, E>>` (and vice versa on `Option`). |
| | `flatten()` | Converts `Result<Result<T, E>, E>` into `Result<T, E>`. |
| | `copied()` / `cloned()` | Converts `Result<&T, E>` into `Result<T, E>`. |


---
---
# MAIN:
---
---


# Project: `option_result_lab` (Mastering Error & Null-Free Control Flow)

Build a **Config Parser, Validation Pipeline, and In-Memory Cache Engine** using combinators and `?` propagation without writing manual `match` statements unless explicitly required.

## Stage 1 — Safe Extraction, Fallbacks & In-Place Mutation (`Option`)

File: `option_basics.rs`

| Exercise | What you must implement | Target methods |
| :--- | :--- | :--- |
| 1 | Resolve a server port from `Option<u16>` with a lazy fallback function and a default fallback | `unwrap_or`, `unwrap_or_else`, `unwrap_or_default` |
| 2 | Implement a lazy cache lookup (`&mut Option<Config>`) that initializes the value only if missing | `get_or_insert_with`, `insert` |
| 3 | Steal ownership of a buffer from a struct field (`&mut Option<Vec<u8>>`) and swap in a replacement | `take`, `replace` |
| 4 | Validate that an optional timeout is `Some` and strictly between `100` and `5000` ms | `is_some_and`, `filter` |
| 5 | Ensure that *either* a primary token *or* a backup token is provided, but not both | `xor`, `or`, `or_else` |

Concepts: lazy vs. eager evaluation, in-place mutation behind `&mut`, exclusive-or option logic.

---

## Stage 2 — Reference Borrowing, Zipping & Chaining (`Option`)

File: `option_combinators.rs`

| Exercise | What you must implement | Target methods |
| :--- | :--- | :--- |
| 6 | Read the length of an `Option<String>` without moving or cloning the string | `as_ref`, `as_deref`, `map` |
| 7 | Combine `Option<Host>` and `Option<Port>` into a single `Option<SocketAddr>` | `zip`, `zip_with`, `and_then` |
| 8 | Flatten a nested `Option<Option<User>>` from a two-tier cache lookup | `flatten`, `and_then` |
| 9 | Convert an `Option<&u64>` into an owned `u64` and compute a fallback string if missing | `copied`, `map_or_else` |

Concepts: avoiding partial moves with `as_ref`/`as_deref`, monadic flattening, combining independent options.

---

## Stage 3 — Error Transformation & Recovery (`Result`)

File: `result_pipeline.rs`

| Exercise | What you must implement | Target methods |
| :--- | :--- | :--- |
| 10 | Parse a raw string into `u32` and map `ParseIntError` into a custom `AppError::InvalidNumber` | `map_err`, `map` |
| 11 | Chain three fallible steps (read env var $\rightarrow$ parse integer $\rightarrow$ check non-zero) without `match` | `and_then`, `?` operator |
| 12 | Recover from a primary database connection error by falling back to a secondary replica | `or_else`, `or` |
| 13 | Log error diagnostics to stderr mid-pipeline without consuming or altering the `Result` | `inspect`, `inspect_err` |
| 14 | Write unit test assertions verifying both expected `Ok` values and specific `Err` variants | `is_ok_and`, `is_err_and`, `unwrap_err` |

Concepts: error type translation, railway-oriented programming (`and_then` / `or_else`), non-invasive telemetry.

---

## Stage 4 — Bridging `Option` & `Result` + Iterator Integration

File: `option_result_bridge.rs`

| Exercise | What you must implement | Target methods |
| :--- | :--- | :--- |
| 15 | Convert a missing lookup (`Option<User>`) into `Result<User, AppError::NotFound>` | `ok_or`, `ok_or_else` |
| 16 | Parse an optional header (`Option<&str>`) into `Result<Option<u32>, ParseIntError>` cleanly | `map`, `transpose` |
| 17 | Convert a `Result<T, E>` into `Option<T>` while capturing any discarded error in a separate log | `inspect_err`, `ok`, `err` |
| 18 | Collect a `Vec<Result<i32, E>>` into `Result<Vec<i32>, E>` (short-circuiting on first error) | `FromIterator` (`collect::<Result<_, _>>()`), `partition` |

Concepts: boundary conversion between absence and error, `transpose` for nested `Option`/`Result`, short-circuiting collection.
