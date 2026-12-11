---
---
# INTRO: 
---
---


| Category | Method | What It Does |
| :--- | :--- | :--- |
| **Core** | `next(&mut self)` ✅  | Advances the iterator and returns `Some(val)` or `None`. (The only required method). |
| | `size_hint(&self)` | Returns `(lower, Option<upper>)` bounds on remaining length. |
| **Adapters (Lazy)** | `map(f)` ✅ | Transforms each item using closure `f`. |
| | `filter(p)`  ✅| Keeps only items matching predicate `p`. |
| | `filter_map(f)`  ✅| Filters and maps simultaneously (unwraps `Some`, discards `None`). |
| | `flat_map(f)`  | Maps each item to an iterator and flattens the results into one stream. |
| | `flatten()` | Flattens an iterator of iterators into a single sequence. |
| | `enumerate()` ✅ | Yields `(index, item)` pairs starting from `0`. |
| | `zip(other)` | Pairs items from two iterators into `(a, b)` until either ends. |
| | `chain(other)` | Appends `other` iterator to the end of the current one. |
| | `take(n)` ✅ | Yields only the first `n` items. |
| | `take_while(p)` | Yields items while predicate `p` is true, then stops permanently. |
| | `skip(n)` | Skips the first `n` items and yields the rest. |
| | `skip_while(p)` | Skips items while `p` is true, then yields everything after. |
| | `step_by(step)` | Yields the first item, then steps forward by `step` each time. |
| | `peekable()` | Wraps the iterator to allow looking at the next item via `.peek()` without consuming it. |
| | `fuse()` | Ensures `next()` always returns `None` forever after the first `None`. |
| | `inspect(f)` | Calls closure `f(&item)` on each item without modifying it (great for debugging). |
| | `rev()` ✅ | Reverses the iterator direction (requires `DoubleEndedIterator`). |
| | `cycle()` | Repeats the iterator endlessly from the start (requires `Clone`). |
| | `scan(state, f)` | Stateful map: maintains mutable internal `state` across items. |
| | `map_while(p)` | Maps items while `p` returns `Some`, stopping at the first `None`. |
| | `map_windows(f)` | Calls `f` on overlapping contiguous windows of size `N` (`[T; N]`). |
| | `array_chunks::<N>()` | Groups items into non-overlapping fixed arrays `[T; N]` (nightly/unstable on some channels; use `chunks` on slices). |
| | `by_ref(&mut self)` | Borrows the iterator by mutable reference so adapters don't consume ownership. |
| | `cloned()` | Clones every `&T` item into `T` (requires `Clone`). |
| | `copied()` | Copies every `&T` item into `T` (requires `Copy`). |
| **Consumers** | `collect::<B>()` | Consumes the iterator and builds a collection (e.g., `Vec`, `HashMap`, `String`). |
| | `for_each(f)` | Calls closure `f` on every item in order. |
| | `try_for_each(f)` | Like `for_each`, but stops early if `f` returns `Err` or `None`. |
| | `fold(init, f)` | Accumulates items into a single value starting from `init`. |
| | `try_fold(init, f)` | Short-circuiting `fold` that stops early on `Err` or `None`. |
| | `reduce(f)` | Like `fold`, but uses the first item as the initial accumulator. |
| | `try_reduce(f)` | Short-circuiting version of `reduce`. |
| | `count()` | Consumes the iterator and returns the total number of items. |
| | `last()` | Consumes the iterator and returns the final item (`Option<T>`). |
| | `nth(n)` | Consumes up to index `n` and returns the `n`-th item (`0`-indexed). |
| | `advance_by(n)` | Advances the iterator by `n` items without returning them. |
| | `sum()` | Sums all numeric items (requires `Sum` trait). |
| | `product()` | Multiplies all numeric items (requires `Product` trait). |
| | `unzip()` | Converts an iterator of pairs `(A, B)` into two separate collections `(Vec<A>, Vec<B>)`. |
| | `partition(p)` | Splits items into two collections based on boolean predicate `p`. |
| **Search & Checks** | `find(p)` | Returns the first item matching predicate `p` (`Option<T>`). |
| | `find_map(f)` | Applies `f` and returns the first non-`None` result. |
| | `try_find(p)` | Short-circuiting `find` for fallible predicates returning `Result`/`Option`. |
| | `position(p)` | Returns the index of the first item matching `p` (`Option<usize>`). |
| | `rposition(p)` | Searches from the back and returns the index of the first match (requires `DoubleEndedIterator + ExactSizeIterator`). |
| | `any(p)` | Returns `true` if any item matches `p` (short-circuits). |
| | `all(p)` | Returns `true` if every item matches `p` (short-circuits). |
| **Comparisons** | `max()` / `min()` | Returns the maximum or minimum item (requires `Ord`). |
| | `max_by(cmp)` / `min_by(cmp)` | Finds max/min using a custom comparator closure. |
| | `max_by_key(f)` / `min_by_key(f)` | Finds max/min based on a key extracted by `f`. |
| | `cmp(other)` | Lexicographically compares two iterators (`Ordering`). |
| | `partial_cmp(other)` | Lexicographically compares iterators of `PartialOrd` items. |
| | `eq(other)` / `ne(other)` | Checks if two iterators yield equal (or unequal) sequences. |
| | `lt` / `le` / `gt` / `ge` | Lexicographical `<`, `<=`, `>`, `>=` checks against `other`. |
| | `is_sorted()` | Returns `true` if items are in non-decreasing order. |
| | `is_sorted_by(cmp)` | Checks sorted order using a custom comparator. |
| | `is_sorted_by_key(f)` | Checks sorted order using a key extractor. |


You should understand these particularly well:

- `iter()` versus `iter_mut()` versus `into_iter()`.
- `map()` versus `for`.
- `collect()` and type inference.
- `fold()` and accumulation.

These aren't just convenient functions. They are fundamental to idiomatic Rust.

# Project 2: `iter_lab` (Mastering `std::iter::Iterator`)

Build a **Zero-Allocation Data Stream & Custom Iterator Engine** using pure iterator chains instead of `for` loops and intermediate `Vec` allocations.

## Stage 1 — Implementing Custom Iterators

File: `custom_iter.rs`

| Exercise | What you must implement | `Iterator` target |
| :--- | :--- | :--- |
| 1 | Build a custom `Fibonacci` or `RangeStep` struct and implement `Iterator` | `next`, `size_hint` |
| 2 | Implement `DoubleEndedIterator` so your custom iterator can run backwards | `next_back`, `rev` |
| 3 | Implement `ExactSizeIterator` and verify length tracking during consumption | `len`, `nth`, `last` |
| 4 | Fuse a custom iterator that intermittently returns `None` so it permanently terminates | `fuse` |

Concepts: custom state machines, double-ended traversal, exact length contracts, iterator fusing.

---

## Stage 2 — Lazy Transformation & Filtering Adapters

File: `transforms.rs`

| Exercise | What you must implement | `Iterator` target |
| :--- | :--- | :--- |
| 5 | Parse a stream of raw text lines: trim, ignore empty lines, parse `i32`, and drop parse errors | `map`, `filter`, `filter_map` |
| 6 | Flatten a nested 2D grid (`Vec<Vec<T>>`) into a 1D stream and attach coordinates `(idx, val)` | `flatten`, `flat_map`, `enumerate` |
| 7 | Pair two separate slices into key-value tuples and chain a fallback default stream at the end | `zip`, `chain` |
| 8 | Convert an iterator of `&T` references into owned `T` values without manual dereferencing | `copied`, `cloned` |

Concepts: lazy evaluation, zero-allocation stream composition, reference-to-value conversion.

---

## Stage 3 — Slicing, Windowing & Stateful Iteration

File: `window_state.rs`

| Exercise | What you must implement | `Iterator` target |
| :--- | :--- | :--- |
| 9 | Skip a 3-line header, take the next 10 records, and sample every 2nd record | `skip`, `take`, `step_by` |
| 10 | Read log entries until a `"STOP"` sentinel appears, skipping initial `"WAIT"` statuses | `skip_while`, `take_while`, `map_while` |
| 11 | Compute a cumulative running sum and a 3-element sliding window average without extra `Vec`s | `scan`, `map_windows` |
| 12 | Borrow an iterator mid-stream to consume a header, then pass the rest to another function | `by_ref` |
| 13 | Build a basic tokenizer that looks ahead at the next character before deciding to consume it | `peekable`, `inspect` |

Concepts: stateful adapters, borrowing iterators without losing ownership, single-token lookahead.

---

## Stage 4 — Consumers, Short-Circuiting & Comparisons

File: `consumers.rs`

| Exercise | What you must implement | `Iterator` target |
| :--- | :--- | :--- |
| 14 | Partition a stream of numbers into `(evens, odds)` and unzip a stream of pairs into two `Vec`s | `partition`, `unzip`, `collect` |
| 15 | Sum a list of checked integers, aborting immediately on overflow (`None`) | `fold`, `try_fold`, `reduce`, `try_reduce` |
| 16 | Find the first valid config value, locate its index from the back, and verify rule compliance | `find`, `find_map`, `rposition`, `any`, `all` |
| 17 | Find the struct with the highest computed score and verify if two streams are lexicographically sorted | `max_by_key`, `min_by`, `cmp`, `is_sorted` |

Concepts: short-circuiting fallible folds, single-pass partitioning, zero-allocation extrema search.
