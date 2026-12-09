# General

| Module             | Importance | What to understand                               |
| ------------------ | ---------- | ------------------------------------------------ |
|    ✅         |   |                   |
| `std::slice`       | Essential  | Borrowed contiguous sequences                    |
| `std::vec`         | Essential  | Dynamic arrays                                   |
| `std::iter`        | Essential  | Iterator mechanics                               |
| `std::mem`         | Essential  | Ownership and memory operations                  |
|❌          |   |                   |
| `std::option`      | Essential  | Optional values                                  |
| `std::result`      | Essential  | Error handling                                   |
| `std::cmp`         | Essential  | Comparisons and ordering                         |
| `std::collections` | Essential  | HashMap, HashSet, VecDeque, BinaryHeap, BTreeMap |
| `std::ops`         | Important  | Operators and ranges                             |
| `std::convert`     | Important  | From, Into, TryFrom, TryInto                     |
| `std::borrow`      | Important  | Borrowing abstractions                           |
| `std::fmt`         | Important  | Formatting and Debug                             |
| `std::default`     | Important  | Default trait                                    |
| `std::clone`       | Important  | Clone and cloning semantics                      |
| `std::marker`      | Later      | Send, Sync, Copy, Sized                          |

--- 
# OSTEP RELATED ->

## FS & proc
  - std::fs
  - std::path 
  - std::env 
  - std::process 
## I/O:
  - std::io => Read,Write,BufRead,BufReader,BufWriter,stdin,stdout,sdterr
## Concurrency:
  - std::thread
  - std::sync
  - std::sync::atomic
    * Threads,Mutex,RwLock,Arc,channels,atomic,sycn.
## Networking:
  - std::net => TCP, UDP, socket, IP addr, Listeners, streams
## Platform-specific interfaces
  - std::os -> unix 
  - std::ffi -> OS string, fds, FFIs bounderies,

--- 

### Slice: 

  - swap-rev
  - len-emp
  - get/get_mut
  - iter/iter_mut 
  - windows/chunks 
  - split_at/split_at_mut


### Vec:

  - new/with_capacity
  - push/pop/inssert()
  - remove/swap_remove/clear/truncate/drain/dedup
  - reverse
  - capacity
  - retain 

### Mem:

  - swap
  - replace
  - take 
  - drap 
  - size_of::<T>()/align_of::<T>()

```rust 
  vec.swap(a,b); //-> Save extra space.
  std::mem::swap(&mut vec[x], &mut vec[y]); // -> save extra space +  Own: Onwership.
  Vec::remove(Index); // -> shifting -> remove + shift item left.
  std::mem::replace(&mut vec[index],new_val); // -> again mvoe ownership.
  vec.insert(index,val); // -> insert at certain point.
```

### Iter:

  - iter/iter_mut/into_iter
  - enumerate
  - rev
  - map/filter/filter_map
  - find/position
  - any/all
  - collect/zip/fold


