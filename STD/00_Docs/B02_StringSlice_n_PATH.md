---
---
# INTRO:
---
---

## Yes, that was std::path (Path and PathBuf).
- Here is why they are paired that way, and how &str differs from &[T]:
> 1 **Why &str is different from &[T]:**
   - &[T] (from your slice/Vec file) is a raw, generic slice of any elements ([u8], [i32], etc.) with no encoding rules.
   - &str is a string slice—under the hood it is a &[u8],
   - plus a strict compiler guarantee that the bytes are valid UTF-8.
   - Because multi-byte characters (like emojis or Hindi/Marathi text) take 1 to 4 bytes, 
   - &str has specialized methods (chars(), is_char_boundary(), lines(), trim()) that &[u8] does not have.
> 2 **Why String, &str, Path, PathBuf, and Cow belong together:**
   - They form Rust's text and OS-string ecosystem.
   - String / &str = guaranteed UTF-8 text (owned vs. borrowed).
   - PathBuf / Path = OS file paths (owned vs. borrowed). 
   - Operating systems (Linux/Windows) allow filenames that are not valid UTF-8, 
     - so Path wraps OsStr instead of str, and uses Cow<str> when converting back to text (to_string_lossy()).

### **Strings, Byte Slices & Paths (`std::string`, `std::str`, `std::path`, `std::borrow::Cow`)**

Rust guarantees that **`String`** and **`&str`** are always valid UTF-8, which means indexing by integer (`s[0]`) is disallowed to prevent splitting multi-byte characters. For OS file paths (which may contain non-UTF-8 bytes), Rust provides **`PathBuf`** and **`Path`**, and for zero-copy conditional allocation, **`Cow<'a, str>`**.

#### 1. `String` & `&str` Reference Table

| Category | Method | What It Does |
| :--- | :--- | :--- |
| **Creation & Capacity** | `String::new()` / `String::with_capacity(cap)` | Creates an empty owned UTF-8 string, optionally pre-allocating heap bytes. |
| | `String::from_utf8(vec)` / `from_utf8_lossy(&bytes)` | Converts `Vec<u8>` to `Result<String, FromUtf8Error>` or replaces invalid bytes with ``. |
| | `len()` / `is_empty()` / `capacity()` | Returns byte length (not char count!), emptiness, or allocated heap capacity. |
| **Inspection & Slicing** | `chars()` / `char_indices()` | Iterates over Unicode scalar values (`char`) or `(byte_idx, char)` pairs. |
| | `bytes()` / `as_bytes()` | Iterates over raw `u8` bytes or borrows the underlying `&[u8]` slice. |
| | `get(range)` | Safe UTF-8 boundary-checked substring slice returning `Option<&str>` (never panics). |
| | `is_char_boundary(idx)` | Returns `true` if byte index `idx` lies on a valid UTF-8 character boundary. |
| **Searching & Splitting** | `contains(pat)` / `starts_with(pat)` / `ends_with(pat)` | Checks if pattern (`char`, `&str`, or predicate) exists or matches at boundaries. |
| | `find(pat)` / `rfind(pat)` | Returns the starting byte index (`Option<usize>`) of the first or last match. |
| | `split(pat)` / `rsplit(pat)` / `split_once(pat)` | Splits `&str` into an iterator of substrings (`split_once` returns `Option<(&str, &str)>`). |
| | `split_whitespace()` / `lines()` | Iterates over whitespace-separated words or line-break-separated lines (`\n` / `\r\n`). |
| **Trimming & Parsing** | `trim()` / `trim_start()` / `trim_end()` | Returns `&str` with leading/trailing whitespace removed (zero allocation). |
| | `trim_matches(pat)` / `strip_prefix(p)` / `strip_suffix(s)` | Strips matching characters or exact prefix/suffix (`strip_*` returns `Option<&str>`). |
| | `parse::<T>()` | Parses `&str` into any type implementing `FromStr` (e.g., `i32`, `IpAddr`, `bool`). |
| **Mutation (`String`)** | `push(ch)` / `push_str(&s)` | Appends a single `char` or `&str` slice onto the end of the `String`. |
| | `insert(idx, ch)` / `insert_str(idx, &s)` | Inserts at byte index `idx` (panics if not a char boundary). |
| | `replace(from, to)` / `replacen(from, to, n)` | Allocates a new `String` replacing all (or `n`) occurrences of `from` with `to`. |
| | `retain(pred)` / `truncate(new_len)` / `clear()` | Filters characters in place, shortens to byte index, or clears buffer without freeing. |

---

#### 2. `Path` & `PathBuf` Reference Table

| Category | Method | What It Does |
| :--- | :--- | :--- |
| **Construction** | `Path::new(&s)` / `PathBuf::from(s)` | Wraps a string/OsStr as a borrowed `&Path` or owned `PathBuf`. |
| | `join(path)` / `push(path)` | Appends a path segment using the OS separator (`/` or `\`); replaces root if `path` is absolute. |
| | `pop()` | Truncates `PathBuf` to its parent directory in place; returns `false` if at root. |
| **Components** | `parent()` | Returns `Option<&Path>` of the path without its final component. |
| | `file_name()` / `file_stem()` / `extension()` | Extracts `Option<&OsStr>` for `"app.tar.gz"` $\rightarrow$ `"app.tar.gz"`, `"app.tar"`, `"gz"`. |
| | `with_extension(ext)` / `with_file_name(name)` | Returns a new `PathBuf` with the extension or file name replaced. |
| | `components()` / `ancestors()` | Iterates over individual `Component` segments or progressively shorter parent paths. |
| **Filesystem Queries** | `exists()` / `is_file()` / `is_dir()` / `is_symlink()` | Queries filesystem metadata to check existence and entry type. |
| | `canonicalize()` | Resolves all symlinks and relative segments (`.`, `..`) into an absolute `io::Result<PathBuf>`. |
| | `to_str()` / `to_string_lossy()` | Converts `&Path` to `Option<&str>` (strict UTF-8) or `Cow<str>` (lossy replacement). |

---

#### 3. Copy-on-Write (`std::borrow::Cow<'a, B>`)

| Item | What It Does |
| :--- | :--- |
| `Cow::Borrowed(&'a B)` | Holds a zero-copy reference when no mutation or allocation is needed. |
| `Cow::Owned(<B as ToOwned>::Owned)` | Holds an owned heap allocation (e.g., `String` or `Vec<T>`) only when modification occurs. |
| `to_mut(&mut self)` | Clones the borrowed data into `Cow::Owned` on first call and returns `&mut Owned`. |
| `into_owned(self)` | Extracts the owned value, cloning only if it was still `Cow::Borrowed`. |


---
---
# MAIN:
---
---


# Project: `strings_paths_lab` (Mastering UTF-8 Strings, Paths & Zero-Copy `Cow`)

Build a **Log Sanitizer, Safe UTF-8 Slicer, and Cross-Platform Path Resolver** minimizing unnecessary heap allocations.

## Stage 1 — Safe UTF-8 Slicing & Character Inspection

File: `utf8_slicing.rs`

| Exercise | What you must implement | Target items |
| :--- | :--- | :--- |
| 1 | Truncate a multi-byte UTF-8 string (containing emojis/accents) to at most `N` bytes without panicking | `is_char_boundary`, `get`, `char_indices` |
| 2 | Count both byte length and Unicode scalar character count (`chars().count()`) of a text buffer | `len`, `chars`, `bytes` |
| 3 | Extract key-value pairs from `"KEY=VALUE=EXTRA"` lines cleanly without splitting on the second `=` | `split_once`, `trim`, `strip_prefix` |
| 4 | Parse a comma-separated list of integers while stripping surrounding brackets `"[1, 2, 3]"` | `strip_prefix`, `strip_suffix`, `split`, `parse` |

Concepts: UTF-8 byte vs. char boundaries, non-panicking slicing, zero-copy string parsing.

---

## Stage 2 — Zero-Allocation Text Processing with `Cow<'a, str>`

File: `cow_sanitize.rs`

| Exercise | What you must implement | Target items |
| :--- | :--- | :--- |
| 5 | Write `escape_html(input: &str) -> Cow<'_, str>` that returns `Cow::Borrowed` if no `<` or `>` exists, allocating only when escaping | `Cow::Borrowed`, `Cow::Owned`, `contains` |
| 6 | Normalize whitespace in a log line using `Cow::to_mut()` only if tab characters `\t` are detected | `Cow::to_mut`, `into_owned` |
| 7 | Build a struct `LogEntry<'a>` storing `Cow<'a, str>` so it can accept both static `&'static str` and owned `String` | `From<&'a str>`, `From<String>` |

Concepts: avoiding redundant `String` allocations on hot paths, unified borrowed/owned APIs.

---

## Stage 3 — Path Manipulation & Filesystem Inspection (`Path` & `PathBuf`)

File: `path_resolver.rs`

| Exercise | What you must implement | Target items |
| :--- | :--- | :--- |
| 8 | Given a base directory and relative file path, construct a backup path with `.bak` extension | `PathBuf::join`, `with_extension` |
| 9 | Extract the file stem, extension, and parent directory from a path without panicking on root paths | `file_stem`, `extension`, `parent` |
| 10 | Walk up the `ancestors()` of a directory to locate the nearest folder containing a `"Cargo.toml"` file | `ancestors`, `join`, `exists` |
| 11 | Convert an `&OsStr` path safely into UTF-8 or a lossy display string | `to_str`, `to_string_lossy` |

Concepts: OS-native path handling, parent traversal, safe `OsStr` to UTF-8 conversion.




