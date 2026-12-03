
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



























----------------------

Good. Let's make this a proper Rust DSA practice project. We'll move from fixed-size arrays to `Vec<T>`, and focus on manually implementing operations rather than memorizing standard-library methods.

There are a few things to correct and understand first.

# **1.&#x20;**`std::array::from_fn`

This is useful when you want to construct an array by calculating the value for each index.

Its signature conceptually looks like:

```
std::array::from_fn(|index| value)
```

It has three important properties:

1. It calls your closure once for every array index.
2. The closure receives the current index (`usize`).
3. Rust determines the array length from the expected return type.

For example, imagine you want an array of seven elements:

```
let arr: [i32; 7] = std::array::from_fn(|i| {
    // Calculate the value for index i
});
```

The closure runs with:

```
i = 0
i = 1
i = 2
i = 3
i = 4
i = 5
i = 6
```

You decide what value each index should receive.

**Your exercise:**

Use `std::array::from_fn` to implement array reversal.

Your function should be generic over the array length:

```
pub fn array_reversal_new_arr<T: Copy, const N: usize>(
    arr: &[T; N]
) -> [T; N]
```

Don't use `Vec`, `collect`, or another array-building method.

Think about the relationship between the input index and output index.

# **2. Your left rotation implementation**

Correct

Your implementation:

```
pub fn left_rotation_first_move_to_last<T: Copy>(arr: &mut [T]) {
    if arr.is_empty() {
        return;
    }

    let first = arr[0];

    for i in 0..(arr.len() - 1) {
        arr[i] = arr[i + 1];
    }

    arr[arr.len() - 1] = first;
}
```

You don't need this condition:

```
arr.is_empty() || arr.len() < 1
```

`arr.is_empty()` already covers both conditions.

Your algorithm:

- Time: O(n)
- Auxiliary space: O(1)
- In-place: Yes.

### **Test it with these arrays**

**Rotation test cases**

Test 1

[12, 4, 9, 5, 0, 3, 4]

[4, 9, 5, 0, 3, 4, 12]

Test 2

[1]

[1]

Test 3

[5, 5, 5, 5]

[5, 5, 5, 5]

Test 4

[-8, 0, 12, -3]

[0, 12, -3, -8]

Test 5

[]

[]

One additional exercise: implement right rotation using the same understanding.

# **3. Pairwise minimum and maximum algorithm**

This is worth learning because it teaches you to optimize the number of comparisons.

Your current implementation finds minimum and maximum independently.

For an array of `n` elements:

- Finding minimum requires `n - 1` comparisons.
- Finding maximum requires `n - 1` comparisons.

Total:

\\[ 2(n-1) \\]

But we can do better.

### **Pairwise comparison**

Consider:

```
[12, 4, 9, 5, 0, 3]
```

Instead of independently checking every element against the current minimum and maximum, process elements in pairs.

For each pair:

1. Compare the two elements against each other.
2. Identify the smaller element.
3. Compare the smaller element against the global minimum.
4. Compare the larger element against the global maximum.

That means **three comparisons per pair**, rather than four.

For an even-sized array, the total becomes:

\\[ 1 + 3\left(\frac{n-2}{2}\right) \\]

Or:

\\[ \frac{3n}{2}-2 \\]

Fewer comparisons

| Method                | Comparisons  |
| --------------------- | ------------ |
| Independent min + max | \\(2n-2\\)   |
| Pairwise min + max    | \\(3n/2-2\\) |

Both are O(n) in time and O(1) in auxiliary space.

**What to search:**

- Pairwise minimum and maximum algorithm
- Tournament method for finding minimum and maximum

Don't implement these immediately. First understand the pairwise method, then implement it yourself.

### **About your two-pointer maximum**

I need to correct something from our previous discussion: your implementation is not guaranteed to return the correct maximum index.

This part is incorrect:

```
if max_duo.0 > max_duo.1 {
    max_duo.0
} else {
    max_duo.1
}
```

You're comparing indices rather than the values at those indices.

For example, the maximum could be at index 1 rather than index 5.

Also, handle empty slices.

Your idea of comparing candidates from opposite ends is interesting, but it doesn't reduce the number of comparisons compared with a normal linear scan.

# **4. Combining insertion, shifting and capacity**

You asked a good question: what meaningful problem requires all four concepts?

The answer is **dynamic array insertion**.

Consider this vector:

```
[10, 20, 30, 40]
```

You want to insert `25` at index `2`.

The desired result:

```
[10, 20, 25, 30, 40]
```

To accomplish this, your algorithm needs:

| Concept            | Purpose                                           |
| ------------------ | ------------------------------------------------- |
| Index traversal    | Locate the insertion position                     |
| Right shifting     | Move existing elements                            |
| Available capacity | Ensure the vector can accommodate another element |
| Insertion          | Place the new element in the correct position     |

This is exactly the kind of problem that combines your previous exercises.

One important Rust distinction:

- `len()` tells you how many initialized elements exist.
- `capacity()` tells you how many elements can fit before another allocation is required.

A `Vec<T>` cannot safely be extended merely by writing into unused capacity through indexing. Its length must be updated using safe vector operations.

We'll use this property when implementing manual insertion.

# **5. Our Vec project**

Now let's establish a fixed project structure. I recommend keeping the algorithms separated by responsibility.

**src/**

&#x20;main.rs

&#x20;vec/

mod.rs

Module declarations

reversing.rs

Reverse and rotation operations

shifting.rs

Left and right shifting

insertion.rs

Insert elements at arbitrary indices

removal.rs

Remove elements and preserve order

searching.rs

Linear search, min and max

sorting.rs

Bubble, insertion and selection sort

stack.rs

Stack implementation using Vec

queue.rs

Queue implementation using Vec

In `main.rs`, you'll declare the module. In `vec/mod.rs`, you'll declare the individual files.

Keep `main.rs` for testing your implementations. Put the actual algorithms in their respective modules.

I'd also recommend adding unit tests inside each file as you progress.

# **6. The actual learning sequence**

This is the sequence I want us to follow. Each exercise builds on the previous one.

Phase: Manual Vec implementations
