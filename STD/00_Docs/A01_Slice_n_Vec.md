---
---
# INTRO: 
---
---

### **B. Slice Operations**

| Function                | Purpose                             |
| ----------------------- | ----------------------------------- |
| `slice.swap(i, j)`      | Swap two elements in place          |
| `slice.reverse()`       | Reverse a slice                     |
| `slice.len()`           | Number of elements                  |
| `slice.is_empty()`      | Check emptiness                     |
| `slice.get(i)`          | Safely retrieve an element          |
| `slice.get_mut(i)`      | Safely retrieve a mutable element   |
| `slice.iter()`          | Iterate by reference                |
| `slice.iter_mut()`      | Iterate by mutable reference        |
| `slice.windows(n)`      | Iterate over overlapping windows    |
| `slice.chunks(n)`       | Iterate over non-overlapping chunks |
| `slice.split_at(i)`     | Split into two borrowed slices      |
| `slice.split_at_mut(i)` | Split into two mutable slices       |


### **B. Vec operations**

| Function                | Purpose                               |
| ----------------------- | ------------------------------------- |
| `Vec::new()`            | Create an empty Vec                   |
| `Vec::with_capacity(n)` | Allocate capacity                     |
| `vec.push(x)`           | Append an element                     |
| `vec.pop()`             | Remove and return last element        |
| `vec.insert(i, x)`      | Insert at an index                    |
| `vec.remove(i)`         | Remove and return element             |
| `vec.swap_remove(i)`    | Remove by replacing with last element |
| `vec.clear()`           | Remove all elements                   |
| `vec.truncate(n)`       | Reduce length                         |
| `vec.reserve(n)`        | Ensure additional capacity            |
| `vec.capacity()`        | Current allocated capacity            |
| `vec.drain(range)`      | Remove a range and yield its elements |
| `vec.retain(predicate)` | Keep elements satisfying a condition  |
| `vec.dedup()`           | Remove consecutive duplicates         |


> `remove()` preserves the order of remaining elements, whereas `swap_remove()` doesn't.

---
---
# MAIN: 
---
---

## **Stage 1 — Reversing and rotation**

File: `reversing.rs`

| Exercise | What you must implement                   |
| -------- | ----------------------------------------- |
| 1        | Reverse a Vec in place using two pointers |
| 2        | Reverse a Vec using additional storage    |
| 3        | Left rotate by one position               |
| 4        | Right rotate by one position              |
| 5        | Rotate by K positions                     |

Concepts: indexing, swapping, traversal, temporary storage, modulo.

## **Stage 2 — Shifting**

File: `shifting.rs`

| Exercise | What you must implement                                           |
| -------- | ----------------------------------------------------------------- |
| 6        | Shift all elements right by one position                          |
| 7        | Shift all elements left by one position                           |
| 8        | Shift right while preserving the original last element separately |
| 9        | Shift left while preserving the original first element separately |

Concepts: mutation, ownership, copying, moving values.

## **Stage 3 — Insertion**

File: `insertion.rs`

| Exercise | What you must implement                         |
| -------- | ----------------------------------------------- |
| 10       | Insert an element at index 0                    |
| 11       | Insert an element at the end                    |
| 12       | Insert an element at an arbitrary index         |
| 13       | Insert while maintaining sorted order           |
| 14       | Insert multiple elements at requested positions |

Concepts: capacity, length, index validation, shifting, ownership.

This stage is particularly important.

## **Stage 4 — Removal**

File: `removal.rs`

| Exercise | What you must implement                 |
| -------- | --------------------------------------- |
| 15       | Remove the first element                |
| 16       | Remove the last element                 |
| 17       | Remove an element at an arbitrary index |
| 18       | Remove all occurrences of a value       |
| 19       | Remove duplicates from a sorted Vec     |

Concepts: shifting left, ownership transfer, returning removed values.

## **Stage 5 — Searching**

File: `searching.rs`

| Exercise | What you must implement        |
| -------- | ------------------------------ |
| 20       | Linear search                  |
| 21       | Find minimum and maximum       |
| 22       | Pairwise minimum and maximum   |
| 23       | Binary search                  |
| 24       | Find first and last occurrence |

Concepts: comparisons, traversal, algorithmic optimization.

## **Stage 6 — Sorting**

File: `sorting.rs`

| Exercise | What you must implement              |
| -------- | ------------------------------------ |
| 25       | Bubble sort                          |
| 26       | Selection sort                       |
| 27       | Insertion sort                       |
| 28       | Reverse-order sorting                |
| 29       | Sorting with custom comparison logic |

You already understand the first three algorithms, so this stage is about reconstructing them using Vec and slices, not relearning them.

## **Stage 7 — Data structures using Vec**

Separate files:

- `stack.rs`
- `queue.rs`

| Exercise | What you must implement            |
| -------- | ---------------------------------- |
| 30       | Stack: push, pop, peek             |
| 31       | Queue: enqueue, dequeue, front     |
| 32       | Implement a queue using two stacks |

This will prepare you for the next major DSA structures.


---
# EXTRAS
---

# **7. How to manage your practice**

I want you to maintain a small README in the project.

For every exercise, record:

```
Exercise:
Concept:
Approach:
Time Complexity:
Space Complexity:
Edge Cases:
Status:
```

Use three statuses:

- Not started
- Implemented and tested
- Understood and can reconstruct without reference

Don't mark something complete merely because it compiled.

**Your completion criteria:** You should be able to explain the algorithm, reconstruct it, identify edge cases, and state its complexity.

# **8. What we're doing right now**

We are not going to implement all 32 exercises at once.

Start with these three:

## **Your first Vec assignments**

Start here

**01 — Reverse Vec in place**

Implement two-pointer reversal using `Vec<T>`.

**02 — Left rotation**

Reconstruct your existing array implementation for `Vec<T>`.

**03 — Right rotation**

Implement the opposite operation without looking at existing implementations.

**Rules**

- No `reverse()`.
- No `rotate_left()` or `rotate_right()`.
- No copying the entire Vec into another Vec for the in-place exercises.
- Use generic types where appropriate.
- Test empty, single-element and duplicate-element vectors.

One final thing: **don't try to implement Vec itself.** We're learning algorithms operating on Rust's `Vec<T>`, not rebuilding Rust's standard-library collection and allocator.

Once these three are done, show me your implementations. I'll review your logic, indexing, ownership and complexity, and we'll move to shifting.

This is the path we'll follow, one exercise at a time.
