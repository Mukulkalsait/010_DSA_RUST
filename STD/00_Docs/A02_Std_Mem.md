
---
---
# INTRO: 
---
---

### **C. Ownership and memory operations**

- `swap`: exchange two values.
- `replace`: exchange a value with a supplied replacement and retrieve the old one.
- `take`: retrieve the old value and leave the type's default value behind.

For example, `take()` is particularly useful when working with types such as `Vec<T>` and `Option<T>`.

| Category | Item | What It Does |
| :--- | :--- | :--- |
| **Ownership & Swaps** | `replace(&mut dest, src)` | Replaces the value at `dest` with `src` and returns the old value without dropping either. |
| | `take(&mut dest)` | Replaces the value at `dest` with `T::default()` and returns the previous value. |
| | `swap(&mut x, &mut y)` | Exchanges the values at two mutable locations in place without running destructors. |
| | `drop(x)` | Explicitly takes ownership of `x` and immediately runs its destructor. |
| **Layout & Metadata** | `size_of::<T>()` | Returns the size of type `T` in bytes (compile-time constant). |
| | `size_of_val(&val)` | Returns the runtime size in bytes of the pointed-to value (works on DSTs like `[T]` and `dyn Trait`). |
| | `align_of::<T>()` | Returns the ABI-required minimum alignment of type `T` in bytes. |
| | `align_of_val(&val)` | Returns the runtime alignment in bytes of the pointed-to value. |
| | `offset_of!(Struct, field)` | Macro returning the byte offset of `field` from the start of `Struct` or union. |
| | `needs_drop::<T>()` | Returns `true` if dropping `T` executes drop glue; `false` if trivial/no-op. |
| | `variant_count::<T>()` | Returns the number of variants in enum `T`. |
| **Enum Tags** | `discriminant(&val)` | Returns an opaque `Discriminant<T>` token representing the active enum variant (ignoring payload). |
| **Destructor Control** | `forget(x)` | Takes ownership of `x` and leaks it without running its destructor (`Drop`). |
| | `ManuallyDrop<T>` | Zero-cost wrapper struct that suppresses automatic `Drop`; allows manual `ManuallyDrop::drop` or `into_inner`. |
| **Raw & Uninit (`unsafe`)** | `transmute::<Src, Dst>(val)` | Reinterprets the raw bits of `Src` as `Dst` (requires identical sizes). |
| | `transmute_copy::<Src, Dst>(&src)` | Copies `size_of::<Dst>()` bytes from `&src` and interprets them as `Dst`. |
| | `zeroed::<T>()` | Creates a value of type `T` with all bytes set to `0x00` (UB if all-zeros is invalid for `T`). |
| | `MaybeUninit<T>` | Union wrapper for safely working with uninitialized memory (`uninit`, `write`, `assume_init`, `assume_init_drop`). |



### **Raw Pointers & Unchecked Memory Access (`std::ptr`)**

While references (`&T`, `&mut T`) enforce aliasing and lifetime rules at compile time, raw pointers (`*const T`, `*mut T`, and `NonNull<T>`) are plain memory addresses with no automatic lifetime tracking or `Drop` execution. Creating a raw pointer is **safe** in Rust, while dereferencing, reading, or writing through one requires **`unsafe`**.

#### 1. Pointer Creation & Nullability (`std::ptr`)

| Item / Method | Signature / What It Does |
| :--- | :--- |
| **`ptr::null::<T>()` / `ptr::null_mut::<T>()`** | Creates a null (`0x0`) raw pointer (`*const T` or `*mut T`). |
| **`ptr::addr_of!(expr)` / `ptr::addr_of_mut!(expr)`** | Creates a raw pointer to a field or unaligned place **without creating an intermediate reference** (prevents UB on uninitialized or packed struct fields). |
| **`ptr::from_ref(&r)` / `ptr::from_mut(&mut r)`** | Explicitly converts a shared or mutable reference into `*const T` or `*mut T`. |
| **`ptr.is_null()`** | Returns `true` if the raw pointer is null (`0x0`). |
| **`ptr.addr()` / `ptr.with_addr(addr)`** | Extracts the integer memory address (`usize`) or creates a new pointer with updated address while preserving **pointer provenance**. |
| **`ptr.cast::<U>()`** | Casts `*const T` $\rightarrow$ `*const U` (or `*mut T` $\rightarrow$ `*mut U`) cleanly without verbose `as` casts. |
| **`ptr.offset(count)` / `ptr.add(count)` / `ptr.sub(count)`** | `unsafe`: Advances pointer by `count * size_of::<T>()` bytes within the same allocated object (`wrapping_add` is the safe, non-UB wrapping alternative). |

---

#### 2. Reading, Writing & Copying Memory (`unsafe` Operations)

| Function | Signature / What It Does |
| :--- | :--- |
| **`ptr::read(src)`** | `unsafe`: Bitwise-copies `T` out of `src` without dropping `src` (moves ownership out of raw memory). |
| **`ptr::write(dst, val)`** | `unsafe`: Overwrites `dst` with `val` **without reading or dropping** the old value at `dst` (crucial for uninitialized memory). |
| **`ptr::replace(dst, src)`** | `unsafe`: Replaces the value at `dst` with `src` and returns the old value (raw pointer version of `mem::replace`). |
| **`ptr::swap(x, y)`** | `unsafe`: Exchanges the values pointed to by two raw pointers `x` and `y` (even if they overlap). |
| **`ptr::drop_in_place(to_drop)`** | `unsafe`: Executes the destructor (`Drop`) of the value at `to_drop` in place without freeing the underlying allocation. |
| **`ptr::copy_nonoverlapping(src, dst, count)`** | `unsafe`: Equivalent to C's `memcpy`—copies `count` elements of `T` from `src` to `dst` (regions **must not** overlap). |
| **`ptr::copy(src, dst, count)`** | `unsafe`: Equivalent to C's `memmove`—copies `count` elements of `T` even if `src` and `dst` memory regions overlap. |
| **`ptr::write_bytes(dst, val, count)`** | `unsafe`: Equivalent to C's `memset`—sets `count * size_of::<T>()` bytes starting at `dst` to `val`. |
| **`ptr::read_unaligned` / `ptr::write_unaligned`** | `unsafe`: Reads or writes `T` from a memory address that does not meet `align_of::<T>()` (e.g., `#[repr(packed)]` structs). |
| **`ptr::eq(a, b)`** | Compares two raw pointers by **address** (ignoring fat-pointer metadata if needed, or comparing full thin pointers). |

---

#### 3. Non-Null Covariance Wrapper (`std::ptr::NonNull<T>`)

`NonNull<T>` is a `*mut T` wrapper guaranteed never to be null (enabling `Option<NonNull<T>>` niche optimization to stay `size_of::<usize>()`) and covariant over `T`.

| Method | What It Does |
| :--- | :--- |
| `NonNull::new(ptr)` | Wraps `*mut T` into `Option<NonNull<T>>`, returning `None` if `ptr` is null. |
| `NonNull::new_unchecked(ptr)` | `unsafe`: Creates `NonNull<T>` assuming `ptr` is non-null. |
| `NonNull::dangling()` | Creates a well-aligned, non-null pointer that must never be dereferenced (used for empty `Vec`/`Box` allocations). |
| `NonNull::from(&mut r)` | Safely constructs `NonNull<T>` from a mutable reference. |
| `nn.as_ptr()` / `nn.as_ref()` / `nn.as_mut()` | Extracts raw `*mut T` or (`unsafe`) borrows `&T` / `&mut T`. |


Concepts: avoiding intermediate reference UB (`addr_of!`), `memcpy` vs. `memmove` overlap semantics, unaligned packed memory access, `NonNull` niche optimization.
---
---
# MAIN:
---
---


# Project 1: `mem_lab` (Mastering `std::mem`)

Build a **Low-Level Arena & Manual Memory Manager** without relying on standard `Vec` or `Box` abstractions.

## Stage 1 — Safe Ownership & Borrowing Tricks

File: `ownership.rs`

| Exercise | What you must implement | `std::mem` target |
| :--- | :--- | :--- |
| 1 | Swap two elements inside a mutable slice without cloning | `mem::swap` |
| 2 | Extract a `String` out of a struct field (`&mut self`) leaving an empty string behind | `mem::take` |
| 3 | Transition an enum state (`State::Active(Buffer)` → `State::Idle`) and return the owned `Buffer` | `mem::replace` |
| 4 | Check if two enum instances share the same variant regardless of their inner payload | `mem::discriminant` |
| 5 | Explicitly drop a guard or large buffer mid-function before continuing execution | `mem::drop` |

Concepts: borrow checker rules, moving out of mutable references, enum tags, explicit drop timing.

---

## Stage 2 — Memory Layout & ABI Inspection

File: `layout.rs`

| Exercise | What you must implement | `std::mem` target |
| :--- | :--- | :--- |
| 6 | Compute the size and alignment of primitive, struct, and enum types | `mem::size_of`, `mem::align_of` |
| 7 | Inspect a `#[repr(C)]` struct and assert the exact byte offset of each field | `mem::offset_of!` |
| 8 | Write a generic function that skips running a cleanup loop if a type has no drop glue | `mem::needs_drop` |
| 9 | Compute the runtime byte size and alignment of slices (`&[T]`) and trait objects (`&dyn Trait`) | `mem::size_of_val`, `mem::align_of_val` |
| 10 | Query the total number of variants in an enum at compile time | `mem::variant_count` |

Concepts: ABI alignment, struct padding, dynamically sized types (DSTs), drop glue optimization.

---

## Stage 3 — Uninitialized Memory & Custom Stack Array

File: `uninit_array.rs`

| Exercise | What you must implement | `std::mem` target |
| :--- | :--- | :--- |
| 11 | Allocate an uninitialized stack array `[MaybeUninit<T>; 16]` for types without `Default` or `Copy` | `MaybeUninit::uninit` |
| 12 | Safely write values into the first `K` slots and track initialized length | `MaybeUninit::write` |
| 13 | Expose the initialized prefix as a safe `&[T]` or `&mut [T]` slice | `MaybeUninit::assume_init_ref` |
| 14 | Implement `Drop` to drop *only* the `K` initialized elements without touching uninitialized slots | `MaybeUninit::assume_init_drop` |

Concepts: uninitialized memory safety, partial initialization, avoiding double-frees.

---

## Stage 4 — Manual Drop & Raw Bit Casting (`unsafe`)

File: `raw_memory.rs`

| Exercise | What you must implement | `std::mem` target |
| :--- | :--- | :--- |
| 15 | Wrap a heap allocation in `ManuallyDrop<T>`, extract a raw pointer, and prevent automatic drop | `ManuallyDrop::new`, `mem::forget` |
| 16 | Reclaim the value later and manually execute its destructor | `ManuallyDrop::drop`, `ManuallyDrop::into_inner` |
| 17 | Reinterpret a `[u8; 4]` byte array as a `u32` (and compare against safe `u32::from_ne_bytes`) | `mem::transmute`, `mem::transmute_copy` |
| 18 | Zero-initialize a C-compatible POD struct (`#[repr(C)]`) safely | `mem::zeroed` |

Concepts: FFI ownership transfer, bit-level reinterpretation, undefined behavior boundaries.


# MAIN: (`std::ptr` — Building Raw Data Structures)
## Stage 5 — Raw Pointers, `NonNull<T>` & `memcpy`/`memmove` (`std::ptr`)

File: `raw_pointers.rs`

| Exercise | What you must implement | Target items |
| :--- | :--- | :--- |
| 19 | Create a raw pointer to a field inside an uninitialized `MaybeUninit<Packet>` struct without creating an intermediate reference | `ptr::addr_of_mut!`, `ptr::write` |
| 20 | Implement manual array element insertion and deletion using `ptr::copy` (`memmove`) to shift elements left and right in place | `ptr::copy`, `ptr::read`, `ptr::write` |
| 21 | Fast-copy a slice of `Copy` elements into an uninitialized heap buffer using `ptr::copy_nonoverlapping` (`memcpy`) | `ptr::copy_nonoverlapping`, `ptr::write_bytes` |
| 22 | Read and write a `u32` from a `#[repr(packed)]` network frame buffer without triggering unaligned reference UB | `ptr::read_unaligned`, `ptr::write_unaligned` |
| 23 | Build a minimal custom `RawVec<T>` header holding `NonNull<T>` and `cap: usize` that uses `NonNull::dangling()` when capacity is `0` | `NonNull::dangling`, `NonNull::new`, `ptr::drop_in_place` |
