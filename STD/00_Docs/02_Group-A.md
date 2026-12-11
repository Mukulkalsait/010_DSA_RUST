
### Group A — Memory, Sequences, Iteration & Control Flow (Essential)

| Status | Code | Document | Modules Covered | Key Focus |
| :---: | :--- | :--- | :--- | :--- |
| [ ] | **A01** | [`A01_Slice_n_Vec.md`](./00_Docs/A01_Slice_n_Vec.md) | `std::slice`, `std::vec` | Contiguous views (`&[T]`), heap vectors, capacity, shifting, in-place algorithms |
| [ ] | **A02** | [`A02_Std_Mem.md`](./00_Docs/A02_Std_Mem.md) | `std::mem`, `std::ptr` | `swap`/`replace`/`take`, ABI layout, `MaybeUninit`, `ManuallyDrop`, `NonNull`, raw pointers |
| [ ] | **A03** | [`A03_Iter.md`](./00_Docs/A03_Iter.md) | `std::iter` | `Iterator`, `DoubleEndedIterator`, lazy adapters, short-circuiting consumers |
| [ ] | **A04** | [`A04_Options_n_Resualt.md`](./00_Docs/A04_Options_n_Resualt.md) | `std::option`, `std::result` | Monadic combinators (`and_then`, `or_else`, `transpose`), `?` propagation |

##### Slice n Vec:
### **A. Slice and Vec operations**
>>> [SLICE_N_VECTOR](./A01_Slice_n_Vec.md)

> SLICE:
  - swap-rev
  - len-emp
  - get/get_mut
  - iter/iter_mut 
  - windows/chunks 
  - split_at/split_at_mut

> VEC :
  - new/with_capacity
  - push/pop/inssert()
  - remove/swap_remove/clear/truncate/drain/dedup
  - reverse
  - capacity
  - retain 

##### Mem:
### **B. Memory Operations**
>>> [MEMORY](./A02_Std_Mem.md)

  > safe
  - swap replace take drap 
  - size_of::<T>()/align_of::<T>()
  - size_of_val(&val) -> Generic/traits size.
  - offset_of!(con, field) -> return ofset info.
  - neets_drop::<T>() -> returns(bool) [if dropable(T) -> true else false(copy and all)]
  - discriminint(&val) -> return enum varient of val | helps compair actual enums without massive code.
  - forget(x) -> Takes ownership of x an LEAK IT | never drop | safe because use heap | use for FFI ForaignFunctionInterace.
  - mem::uninitialized() -> ...

  > unsafe
  - mem::ManuallyDrop<T>::drop(&mut val)/into_inner(val) -> manual drop or extract.
  - mem::transmute::<Src,Dst>(val) -> Reimprimnt Raw bits of src and dist| TYPES MUST MATCH or DANGEROUS |
  - mem::transmute_copy::<Src,Dis>(&src) -> COMPLEX READ ON TIME.
  - mem::zeroed::<T>() -> return val of T with every byte set -> 0x00
  - mem::MayBeUnit<T> -> wrapper to to work with uninitialized val. -> 
  

```rust 
  vec.swap(a,b); //-> Save extra space.
  std::mem::swap(&mut vec[x], &mut vec[y]); // -> save extra space +  Own: Onwership.
  Vec::remove(Index); // -> shifting -> remove + shift item left.
  std::mem::replace(&mut vec[index],new_val); // -> again mvoe ownership.
  vec.insert(index,val); // -> insert at certain point.

#[repr(C)]
struct Packet { header: u8, payload: u32 }

assert_eq!(mem::size_of::<Packet>(), 8);           // 1 byte + 3 padding + 4 bytes
assert_eq!(mem::align_of::<Packet>(), 4);
assert_eq!(mem::offset_of!(Packet, payload), 4);
assert_eq!(mem::needs_drop::<String>(), true);
assert_eq!(mem::needs_drop::<u32>(), false);

enum Msg { Text(String), Number(i32) }

let m1 = Msg::Text("a".into());
let m2 = Msg::Text("b".into());
assert_eq!(mem::discriminant(&m1), mem::discriminant(&m2)); // true

```

### **C. Iterators and conversion**
> [all methods list](./A03_Iter.md)

  - iter/iter_mut/into_iter
  - enumerate
  - rev
  - map/filter/filter_map
  - find/position
  - any/all
  - collect/zip/fold

### D. OPTIONS AND RESUALTS
> [Options<T> and Result<T>](./A04_Options_n_Resualt.md)

