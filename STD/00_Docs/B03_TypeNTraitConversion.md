---
---
# INTRO:
---
---

### **Core Traits & Type Conversions (`std::convert`, `std::ops`, `std::fmt`, `std::error`)**

Rust does not have implicit type coercion (like `int` $\rightarrow$ `long` in C) or inheritance. Instead, polymorphism and zero-cost conversions are built on **Standard Library Traits**. Implementing these traits allows your custom types to plug directly into `?`, `.into()`, `println!`, and generic functions.

#### 1. Value-to-Value Conversion Traits (`std::convert`)

| Trait | Required Method | What It Does |
| :--- | :--- | :--- |
| **`From<T>`** | `fn from(val: T) -> Self` | Infallible value-to-value conversion from `T` into `Self` (automatically implements `Into<Self>` for `T`). |
| **`Into<T>`** | `fn into(self) -> T` | Consumes `self` and converts it into `T` (usually gained for free by implementing `From`). |
| **`TryFrom<T>`** | `fn try_from(val: T) -> Result<Self, Self::Error>` | Fallible conversion that can fail with an associated `Error` type (automatically provides `TryInto`). |
| **`TryInto<T>`** | `fn try_into(self) -> Result<T, Self::Error>` | Fallible consuming conversion, commonly paired with the `?` operator. |
| **`FromStr`** | `fn from_str(s: &str) -> Result<Self, Self::Err>` | Parses a string slice `&str` into `Self`; enables calling `"123".parse::<MyType>()`. |

---

#### 2. Reference & Smart Pointer Coercion Traits (`std::convert`, `std::ops`, `std::borrow`)

| Trait | Required Method | What It Does |
| :--- | :--- | :--- |
| **`AsRef<T>`** | `fn as_ref(&self) -> &T` | Cheap reference-to-reference conversion (e.g., accepting `impl AsRef<Path>` lets callers pass `&str`, `String`, or `PathBuf`). |
| **`AsMut<T>`** | `fn as_mut(&mut self) -> &mut T` | Cheap mutable reference-to-reference conversion. |
| **`Deref`** | `fn deref(&self) -> &Self::Target` | Enables automatic deref coercion (`*x` and `.method()` forwarding) for smart pointers and newtypes. |
| **`DerefMut`** | `fn deref_mut(&mut self) -> &mut Self::Target` | Mutable deref coercion for smart pointers. |
| **`Borrow<T>`** | `fn borrow(&self) -> &T` | Like `AsRef`, but guarantees the borrowed `T` has identical `Hash`, `Eq`, and `Ord` behavior (used by `HashMap::get`). |
| **`ToOwned`** | `fn to_owned(&self) -> Self::Owned` | Generalization of `Clone` that creates an owned type from a borrowed one (`&str` $\rightarrow$ `String`, `&[T]` $\rightarrow$ `Vec<T>`). |

---

#### 3. Formatting, Initialization & Error Traits (`std::fmt`, `std::default`, `std::error`)

| Trait | Required Method | What It Does |
| :--- | :--- | :--- |
| **`Debug`** | `fn fmt(&self, f: &mut Formatter) -> fmt::Result` | Developer-facing formatting (`{:?}` / `{:#?}`); usually derived via `#[derive(Debug)]`. |
| **`Display`** | `fn fmt(&self, f: &mut Formatter) -> fmt::Result` | User-facing formatting (`{}`); automatically implements `ToString` (`.to_string()`). |
| **`Default`** | `fn default() -> Self` | Constructs a sensible default value; required by `mem::take()` and `Option::unwrap_or_default()`. |
| **`Error`** | `fn source(&self) -> Option<&(dyn Error + 'static)>` | Marks a type as a standard error (requires `Debug + Display`), allowing error chaining and `?` boxing (`Box<dyn Error>`). |
| **`Drop`** | `fn drop(&mut self)` | Custom destructor run automatically when a value goes out of scope (RAII cleanup). |


---
---
# MAIN:
---
---


# Project: `traits_conversions_lab` (Mastering Idiomatic Rust Traits & Conversions)

Build a **Strongly-Typed Domain Model, Custom Error Hierarchy, and Newtype Wrapper Library** using standard traits instead of ad-hoc `.to_xyz()` methods.

## Stage 1 — Value Conversions & Parsing (`From`, `TryFrom`, `FromStr`)

File: `value_conversions.rs`

| Exercise | What you must implement | Target traits |
| :--- | :--- | :--- |
| 1 | Create a `Celsius(f64)` and `Fahrenheit(f64)` newtype pair and implement bidirectional `From` conversions | `From`, `Into` |
| 2 | Create a `Port(u16)` newtype that rejects port `0` by implementing `TryFrom<u16>` | `TryFrom`, `TryInto` |
| 3 | Implement `FromStr` for `Port` so `"8080".parse::<Port>()` handles both invalid integers and port `0` | `FromStr` |
| 4 | Implement `Default` for a `ServerConfig` struct and instantiate partial configs using struct update syntax `..Default::default()` | `Default` |

Concepts: type-driven validation (parse, don't validate), blanket `Into`/`TryInto` implementations, `FromStr` integration.

---

## Stage 2 — Flexible APIs & Smart Wrappers (`AsRef`, `Deref`, `Borrow`)

File: `ref_coercions.rs`

| Exercise | What you must implement | Target traits |
| :--- | :--- | :--- |
| 5 | Write a `count_lines<P: AsRef<Path>>(path: P)` function that accepts `&str`, `String`, `&Path`, and `PathBuf` seamlessly | `AsRef<Path>`, `AsRef<str>` |
| 6 | Build a `SecretString(String)` newtype implementing `Deref<Target = str>` so string methods work on it, while overriding `Debug` to print `"[REDACTED]"` | `Deref`, `Debug` |
| 7 | Build a `CaseInsensitiveKey(String)` implementing `Borrow<str>`, `Hash`, and `Eq` so a `HashMap<CaseInsensitiveKey, V>` can be queried with a plain `&str` | `Borrow`, `Hash`, `Eq` |

Concepts: polymorphic function arguments with `AsRef`, the Newtype pattern with `Deref`, zero-allocation `HashMap` lookups via `Borrow`.

---

## Stage 3 — Custom Error Hierarchy & `?` Propagation (`Display`, `Error`, `From`)

File: `error_design.rs`

| Exercise | What you must implement | Target traits |
| :--- | :--- | :--- |
| 8 | Define an enum `ConfigError` (`Io(std::io::Error)`, `Parse(std::num::ParseIntError)`, `InvalidPort(u16)`) and implement `Display` and `std::error::Error` | `Display`, `Error` (`source()`) |
| 9 | Implement `From<io::Error>` and `From<ParseIntError>` for `ConfigError` so `?` automatically converts both errors in a single loader function | `From`, `?` operator |
| 10 | Write a top-level function returning `Result<(), Box<dyn std::error::Error>>` that chains multiple distinct error types and walks `.source()` | `Error::source`, trait objects |

Concepts: composable error enums, automatic error lifting via `From` + `?`, preserving underlying error causes.

---

## Stage 4 — RAII Resource Guards (`Drop`)

File: `raii_guards.rs`

| Exercise | What you must implement | Target traits |
| :--- | :--- | :--- |
| 11 | Build a `TempFileGuard(PathBuf)` that automatically deletes its file from disk when dropped (even during a panic unwind) | `Drop`, `AsRef<Path>` |
| 12 | Build a `ScopeTimer(&'static str, Instant)` that logs elapsed execution time automatically when leaving any block | `Drop` |

Concepts: deterministic resource cleanup (RAII), stack unwinding safety.
