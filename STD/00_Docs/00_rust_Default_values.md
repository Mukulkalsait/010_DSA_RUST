
In Rust, variables do not have implicit default values when declared (uninitialized variables are a compile error). Instead, default values are handled explicitly through the Default trait (T::default()). [1, 2, 3] 
## Standard Library Default Values
When you call Type::default() or Default::default(), standard types return sensible "zero" or empty values: [2] 

| Type | Default Value | Notes |
|---|---|---|
| i32 / u64 (and all integers) | 0 | Applies to i8–i128, u8–u128, isize, usize |
| f32 / f64 (floats) | 0.0 | |
| bool | false | |
| char | '\0' | Null character |
| String / &str | "" | Empty string |
| Vec<T> | vec![] | Empty vector (no heap allocation yet) |
| Option<T> | None | Always None, even if T doesn't implement Default |
| Result<T, E> | Does not implement Default | Rust cannot guess whether a default should be Ok or Err |
| Arrays [T; N] | [T::default(); N] | Works if T: Default (historically capped at 32 elements, now works for any N if T: Copy or via std::array::from_fn) |
| Tuples (A, B) | (A::default(), B::default()) | Works up to 12 elements if all elements implement Default |

------------------------------
## How to Set Default Values on Custom Types## 1. For Structs
You can automatically generate defaults using #[derive(Default)] if every field inside the struct already implements Default. [1, 2] 

``` rust
// Y: AUTO DEFAULT
#[derive(Default, Debug)]struct Config {
    port: u16,          // defaults to 0
    host: String,       // defaults to ""
    timeout: Option<u64>, // defaults to None
}

// Y: COSTUME DEFAULT
impl Default for Config {
    fn default() -> Self {
        Self {
            port: 8080,
            host: String::from("127.0.0.1"),
            timeout: Some(30),
        }
    }
}

// G: USAGE
let cfg = Config::default();
// OR 
let custom_cfg = Config { 
    port: 8080,
    ..Default::default()
};


```

## 2. For Enums
Enums have no automatic default because Rust doesn't know which variant you prefer. You have two ways to set one: [1] 

* Using #[derive(Default)] + #[default] attribute: Mark the chosen variant with #[default]. (If the variant holds data, that inner data must also implement Default). [1, 2] 

``` rust
// Y: AUTO DEFAULT
#[derive(Default, Debug)]enum ConnectionState {
    #[default]
    Disconnected,
    Connecting,
    Connected(u32),
}

// Y: COSTUME DEFAULT
impl Default for ConnectionState {
    fn default() -> Self {
        ConnectionState::Connected(1)
    }
}

// Y: USAGE
let state = ConnectionState::default(); 

```
------------------------------
## Quick Tip for Option and Result Fallbacks
When working with Option<T> or Result<T, E> at runtime, you can fall back to a type's default value using .unwrap_or_default():

``` rust
let missing_num: Option<i32> = None;
let val = missing_num.unwrap_or_default(); // 0

let failed_str: Result<String, &str> = Err("error");
let text = failed_str.unwrap_or_default(); // ""
