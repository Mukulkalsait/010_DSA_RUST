---
---
# INTRO:
---
---

### **Smart Pointers & Interior Mutability (`std::boxed`, `std::rc`, `std::sync`, `std::cell`)**

Rust's default ownership model enforces **single ownership** and **compile-time borrow checking** (`&T` XOR `&mut T`). When building recursive data structures, shared graphs, or multi-threaded state, you need **Smart Pointers** (which own heap data and implement `Deref` + `Drop`) and **Interior Mutability** primitives (which move borrow checking from compile time to runtime or hardware atomics).

#### 1. Heap Allocation & Reference Counting (`Box`, `Rc`, `Arc`, `Weak`)

| Type | Category | Method | What It Does |
| :--- | :--- | :--- | :--- |
| **`Box<T>`** | Creation & Access | `Box::new(val)` | Allocates `val` on the heap and returns an owning pointer. |
| | | `Box::pin(val)` | Allocates `val` on the heap in a `Pin<Box<T>>` so it cannot be moved in memory. |
| | Raw Conversion | `Box::into_raw(b)` | Consumes the `Box` and returns a `*mut T` raw pointer without running `Drop`. |
| | | `Box::from_raw(ptr)` | `unsafe`: Constructs a `Box<T>` from a raw pointer (takes ownership for `Drop`). |
| | | `Box::leak<'a>(b)` | Consumes and leaks the `Box`, returning a `'a mut T` reference with `'static` lifetime. |
| **`Rc<T>`** | Single-Threaded Shared | `Rc::new(val)` | Wraps `val` in a non-atomic reference-counted heap allocation. |
| | | `Rc::clone(&rc)` | Increments the strong reference count ($O(1)$, cheap pointer copy). |
| | | `Rc::strong_count(&rc)` / `weak_count(&rc)` | Returns the number of active strong or weak pointers to the allocation. |
| | | `Rc::downgrade(&rc)` | Creates a non-owning `Weak<T>` pointer (prevents reference cycles). |
| | | `Rc::try_unwrap(rc)` | Returns `Ok(T)` if `strong_count == 1`, otherwise returns `Err(rc)`. |
| | | `Rc::get_mut(&mut rc)` | Returns `Some(&mut T)` only if there are no other `Rc` or `Weak` pointers. |
| | | `Rc::make_mut(&mut rc)` | Clones the inner value (Copy-on-Write) if shared, returning `&mut T`. |
| **`Arc<T>`** | Thread-Safe Shared | `Arc::new(val)` | Atomically reference-counted pointer safe to send across threads (`Send + Sync` if `T` is). |
| | | `Arc::clone(&arc)` | Atomically increments the strong reference count. |
| | | `Arc::downgrade(&arc)` | Creates a thread-safe `Weak<T>` pointer (`std::sync::Weak`). |
| | | `Arc::try_unwrap(arc)` / `get_mut` / `make_mut` | Same exclusive-access and Copy-on-Write semantics as `Rc<T>`, using atomic checks. |
| **`Weak<T>`** | Cycle Breaking | `Weak::new()` | Creates a dangling `Weak<T>` that points to nothing (`upgrade()` always returns `None`). |
| | | `weak.upgrade()` | Attempts to upgrade `Weak<T>` to `Option<Rc<T>>` (or `Option<Arc<T>>`); `None` if dropped. |

---

#### 2. Single-Threaded Interior Mutability (`Cell`, `RefCell`, `OnceCell`)

| Type | Category | Method | What It Does |
| :--- | :--- | :--- | :--- |
| **`Cell<T>`** | `Copy` / Zero-Overhead | `Cell::new(val)` | Wraps a value allowing mutation through `&Cell<T>` without runtime borrow flags. |
| | | `get()` | Copies and returns the inner value (requires `T: Copy`). |
| | | `set(val)` | Replaces the inner value, dropping the old one. |
| | | `replace(val)` / `take()` | Swaps in `val` (or `T::default()`) and returns the old value (works without `Copy`). |
| | | `update(f)` | Updates the inner value in place using `f(T) -> T` (requires `T: Copy`). |
| **`RefCell<T>`** | Dynamic Borrow Check | `RefCell::new(val)` | Wraps `val` and enforces borrowing rules at **runtime** (panics on violation). |
| | | `borrow()` / `borrow_mut()` | Returns a smart guard `Ref<T>` or `RefMut<T>`; panics if aliasing rules are violated. |
| | | `try_borrow()` / `try_borrow_mut()` | Non-panicking versions returning `Result<Ref<T>, BorrowError>` / `BorrowMutError`. |
| | | `replace(val)` / `take()` | Replaces or takes the inner value (panics if currently borrowed). |
| | | `into_inner()` | Consumes the `RefCell<T>` and returns the owned `T`. |
| **`OnceCell<T>`** | Lazy Initialization | `OnceCell::new()` | Creates an uninitialized cell that can be written to **at most once**. |
| | | `set(val)` | Initializes the cell if empty (`Ok(())`), or returns `Err(val)` if already set. |
| | | `get()` / `get_mut()` | Returns `Option<&T>` or `Option<&mut T>` to the initialized value. |
| | | `get_or_init(f)` | Returns `&T`, running closure `f()` once to initialize it if still empty. |

---

#### 3. Thread-Safe Interior Mutability (`Mutex`, `RwLock`, `OnceLock`)

| Type | Category | Method | What It Does |
| :--- | :--- | :--- | :--- |
| **`Mutex<T>`** | Mutual Exclusion | `Mutex::new(val)` | Protects `T` with an OS/futex lock so only one thread accesses it at a time. |
| | | `lock()` | Blocks the current thread until the lock is acquired; returns `LockResult<MutexGuard<T>>`. |
| | | `try_lock()` | Attempts to acquire the lock without blocking; returns `TryLockResult`. |
| | | `into_inner()` / `get_mut()` | Extracts or mutably borrows `T` without locking when you hold unique ownership (`&mut self`). |
| | | `is_poisoned()` | Returns `true` if a thread panicked while holding the `MutexGuard`. |
| **`RwLock<T>`** | Reader-Writer Lock | `RwLock::new(val)` | Allows **multiple concurrent readers** OR **one exclusive writer**. |
| | | `read()` / `try_read()` | Acquires shared read access (`RwLockReadGuard<T>`). |
| | | `write()` / `try_write()` | Acquires exclusive write access (`RwLockWriteGuard<T>`). |
| **`OnceLock<T>`** | Thread-Safe Init | `OnceLock::new()` | Thread-safe equivalent of `OnceCell<T>` (ideal for `static` globals). |
| | | `get_or_init(f)` / `set(val)` | Safely initializes the value once across competing threads. |


---
---
# MAIN:
---
---


# Project: `smart_pointers_lab` (Mastering Smart Pointers & Interior Mutability)

Build a **Recursive AST, Reference-Counted Graph with Parent Pointers, and Thread-Safe Cache** without using `unsafe` blocks (except where explicitly testing raw `Box` FFI conversion).

## Stage 1 — Recursive Heap Structures & Raw Pointer FFI (`Box<T>`)

File: `box_ops.rs`

| Exercise | What you must implement | Target items |
| :--- | :--- | :--- |
| 1 | Build a recursive binary expression tree (`enum Expr { Num(i64), Add(Box<Expr>, Box<Expr>) }`) and evaluate it | `Box::new`, recursion |
| 2 | Implement a singly-linked list `Node<T>` using `Option<Box<Node<T>>>` with `push_front` and `pop_front` | `Box::new`, `Option::take` |
| 3 | Convert a `Box<Config>` into a raw pointer (`*mut Config`), inspect it, and safely reclaim ownership | `Box::into_raw`, `Box::from_raw` |
| 4 | Allocate a runtime configuration slice on the heap and leak it to obtain a `&'static [u8]` reference | `Box::leak`, `into_boxed_slice` |

Concepts: breaking infinite type size with indirection, heap ownership transfer, FFI raw pointer round-trips.

---

## Stage 2 — Shared Ownership & Breaking Reference Cycles (`Rc<T>` & `Weak<T>`)

File: `rc_graph.rs`

| Exercise | What you must implement | Target items |
| :--- | :--- | :--- |
| 5 | Share an immutable configuration struct across three simulated services and verify `strong_count` | `Rc::new`, `Rc::clone`, `Rc::strong_count` |
| 6 | Implement Copy-on-Write mutation on an `Rc<Vec<i32>>` so it only clones when `strong_count > 1` | `Rc::make_mut`, `Rc::get_mut` |
| 7 | Build a `TreeNode` holding `Vec<Rc<TreeNode>>` children and a `RefCell<Weak<TreeNode>>` parent pointer | `Rc::downgrade`, `Weak::upgrade` |
| 8 | Drop the root node and prove with `Weak::upgrade()` and `strong_count` that no memory cycle leak occurred | `Weak::upgrade`, `Rc::weak_count` |

Concepts: shared ownership graphs, Copy-on-Write optimization, avoiding `Rc` memory leaks with `Weak<T>`.

---

## Stage 3 — Runtime Borrow Checking & Zero-Cost Cells (`Cell<T>` & `RefCell<T>`)

File: `interior_mut.rs`

| Exercise | What you must implement | Target items |
| :--- | :--- | :--- |
| 9 | Add a hit counter (`Cell<usize>`) and a resettable flag (`Cell<bool>`) inside an immutable `&self` struct | `Cell::get`, `Cell::set`, `Cell::update` |
| 10 | Implement a mock logger (`Rc<RefCell<Vec<String>>>`) shared across multiple components that push logs via `&self` | `RefCell::borrow`, `RefCell::borrow_mut` |
| 11 | Safely handle overlapping borrow attempts without panicking by using `try_borrow_mut()` | `RefCell::try_borrow_mut`, `BorrowMutError` |
| 12 | Implement lazy one-time initialization on an immutable struct field using `OnceCell<String>` | `OnceCell::get_or_init`, `OnceCell::set` |

Concepts: `Cell` for `Copy` types vs. `RefCell` for dynamic borrows, preventing runtime borrow panics, lazy cells.

---

## Stage 4 — Multi-Threaded Shared State (`Arc<T>`, `Mutex<T>`, `RwLock<T>`, `OnceLock<T>`)

File: `sync_pointers.rs`

| Exercise | What you must implement | Target items |
| :--- | :--- | :--- |
| 13 | Spawn 4 threads sharing an `Arc<Mutex<Vec<usize>>>` where each thread pushes its ID and drops the guard immediately | `Arc::new`, `Arc::clone`, `Mutex::lock` |
| 14 | Build a read-heavy lookup cache using `Arc<RwLock<HashMap<String, i32>>>` with concurrent readers and 1 writer | `RwLock::read`, `RwLock::write` |
| 15 | Simulate a poisoned `Mutex` by panicking inside a thread holding the lock, then recover the inner data safely | `Mutex::is_poisoned`, `PoisonError::into_inner` |
| 16 | Define a global `static CONFIG: OnceLock<String>` and initialize it safely from multiple racing threads | `OnceLock::get_or_init`, `OnceLock::get` |

Concepts: `Send + Sync` bounds, minimizing lock contention scopes, reader-writer concurrency, lock poisoning recovery.
