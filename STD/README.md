# Rust Standard + Related Library (`std`) Mastery Vault

A structured, systems-level reference and hands-on lab curriculum covering the core Rust standard library—moving from raw memory, slices, and ownership to zero-allocation iterators, concurrency, networking, and POSIX/FFI boundaries.

---

## Foundation & Reference Docs

* **[`00_rust_Default_values.md`](./00_Docs/00_rust_Default_values.md)** — Default initial values, zero-cost states, and baseline type behaviors.
* **[`01_INTRO.md`](./00_Docs/01_INTRO.md)** — Overview of how to use `# INTRO:` and `# MAIN:` lab sheets.

---

## Curriculum & Progress Tracker

### Group A — Memory, Sequences, Iteration & Control Flow (Essential)
-> [FILE:00_Docs/02_Group-A.md](./00_Docs/02_Group-A.md)

### Group B — Smart Pointers, Text/Paths & Conversions (Essential)
-> [FILE:./00_Docs/03_Group-B.md](./00_Docs/03_Group-B.md)

### Group C — Ordering, Data Structures, Operators & Callables (Essential / Important)
-> [FILE:./00_Docs/04_Group-C.md](./00_Docs/04_Group-C.md)

### Group D — Formatting & Borrowing Abstractions (Important)
-> [FILE:./00_Docs/05_Group-D.md](./00_Docs/05_Group-D.md)

### Group E — Compiler Marker & Value Traits
-> [FILE:./00_Docs/06_Group-E.md](./00_Docs/06_Group-E.md)

### Groups F to J — Systems, I/O, Concurrency, Networking & Unix FFI
-> [FILE:./00_Docs/07_Group-F_to_J.md](./00_Docs/07_Group-F_to_J.md)

## Execution Workflow

1. **Read `# INTRO:`** in the target `00_Docs/*.md` file to review all method signatures, safety contracts, and trade-offs.
2. **Implement `# MAIN:`** stages inside [`indipendent_code_test/`](./indipendent_code_test/) as standalone modules or Cargo test targets.
3. **Verify with `cargo test`** (and `cargo clippy` / Miri for `unsafe` memory and pointer exercises in **A02** and **J01**).
4. **Check off `[x]`** in the tables above once all exercises for that module pass.


| Module             | Importance | What to understand                               |
| ------------------ | ---------- | ------------------------------------------------ |
|    ✅ DONE         |   |                   |
| = A =         |   |                   |
| `std::{slice+ Vec}`       | Essential  | Borrowed contiguous sequences  Dynamic arrays|
| ❌ Pending          |   |                   |
| `std::mem`         | Essential  | Ownership and memory operations                  |
| `std::iter`        | Essential  | Iterator mechanics                               |
| `std::{option+ Result}`      | Essential  | Optional values Error handling    |
| = B =         |   |                   |
| `Smartpointers`         | Essential  | Performance / Box Rc Arc Weak Cell RefCell OnceCell Mutex RwLock|
| `String-&str-Path`         | Essential  | Slices and paths                         |
| `Type+Trait Conversion`         | Essential  | Slices / From,Into,TryFrom,TryInto / Paths                        |
| = C =         |   |                   |
| `std::cmp`         | Essential  | Comparisons and ordering                         |
| `std::collections` | Essential  | HashMap, HashSet, VecDeque, BinaryHeap, BTreeMap |
| `std::ops`         | Important  | Operators and ranges                             |
| `function+closures`         | Important  |                              |
| = D =         |   |                   |
| `std::fmt`         | Important  | Formatting and Debug                             |
| `std::borrow`      | Important  | Borrowing abstractions                           |
| = E: Core TRAITS =         |   |                   |
| `std::{default + clone + marker}`    | Important  | Default trait + Clone and cloning Send, Sync, Copy, Sized |

#  ->

## **3. The standard library you need for systems engineering**
#### You should progressively learn these areas:  OSTEP RELATED
>>> **File-system and operating system interaction**
  - `std::fs`, 
  - `std::path`, 
  - `std::env`, 
  - `std::process`

>>> **Input and output**
  - `std::io` 
    - `Read`, 
    - `Write`, 
    - `BufRead`, 
    - `BufReader`,
    - `BufWriter`,
    - `stdin`,
    - `stdout`,
    - `stderr`.

>>> **Concurrency**
  - `std::thread`,
  - `std::sync`,
  - `std::sync::atomic`
    - ***Threads, Mutex, RwLock, Arc, channels, atomics and synchronization.***

>>> **Networking**
  - `std::net`
    - ***TCP, UDP, sockets, IP addresses, listeners and streams.***

>>> **Platform-specific interfaces**
  - `std::os`,
  -  `std::os::unix`,
  - `std::ffi`
    - ***Unix-specific extensions, OS strings, file descriptors and FFI boundaries.***








