# comp

Python-style list comprehensions for Rust, written as a function-like procedural macro. This is a learning project that follows the tutorial [Rust procedural macros](https://www.youtube.com/watch?v=SMCRQj9Hbx8).

```rust
use comp_macro::comp;

let v: Vec<i32> = comp![x * 2 for x in [1, 2, 3, 4] if x % 2 == 0].collect();
assert_eq!(v, vec![4, 8]);
```

> [!TIP]
> To see the generated code, run `cargo expand`. It needs `cargo install cargo-expand`.
