### Group B — Smart Pointers, Text/Paths & Conversions (Essential)


| Status | Code | Document | Modules Covered | Key Focus |
| :---: | :--- | :--- | :--- | :--- |
| [ ] | **B01** | [`B01_SmartPointers.md`](./00_Docs/B01_SmartPointers.md) | `Box`, `Rc`, `Arc`, `Weak`, `Cell`, `RefCell`, `Mutex`, `RwLock` | Heap indirection, cycle breaking, runtime borrow checking, thread-safe interior mutability |
| [ ] | **B02** | [`B02_StringSlice_n_PATH.md`](./00_Docs/B02_StringSlice_n_PATH.md) | `std::string`, `std::str`, `std::path`, `Cow` | UTF-8 boundaries, OS paths (`Path`/`PathBuf`), zero-copy `Cow<'a, str>` |
| [ ] | **B03** | [`B03_TypeNTraitConversion.md`](./00_Docs/B03_TypeNTraitConversion.md) | `std::convert`, `std::error`, `FromStr`, `Drop` | `From`/`Into`, `TryFrom`/`TryInto`, `AsRef`, custom `Error` hierarchies, RAII guards |

