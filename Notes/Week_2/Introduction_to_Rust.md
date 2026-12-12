# Unit 2 — Rust
## Topic 1: Introduction to Rust

### 1. What is Rust?

- **Rust** → Statically typed, compiled systems programming language.
- **Memory safe** → Prevents many memory errors at compile time.
- **Ownership** → Manages memory without requiring a garbage collector.
- **Zero-cost abstractions** → High-level features designed without unnecessary runtime overhead.
- **Concurrency safety** → Type system prevents many data races.

**Remember:** Rust prioritizes safety, performance, and predictability.

### 2. Rust Toolchain

| Tool | Purpose |
|---|---|
| `rustc` | Rust compiler |
| `cargo` | Build system and package manager |
| `rustup` | Manage Rust toolchains |
| `rustfmt` | Format code |
| `clippy` | Detect common mistakes |

```bash
cargo new hello_rust
cargo run
cargo check
cargo build
cargo test
```

- `cargo check` → Check code without producing the final executable.
- `cargo run` → Compile and execute.
- `cargo build --release` → Optimized build.

### 3. Variables & Mutability

Variables are **immutable by default**.

```rust
let x = 10;
let mut y = 20;
y += 5;

const MAX: u32 = 100;
```

| Keyword | Purpose |
|---|---|
| `let` | Declare variable |
| `mut` | Allow modification |
| `const` | Compile-time constant |
| Shadowing | Redeclare variable with `let` |

```rust
let x = 10;
let x = "hello"; // Shadowing allows a new type
```

**Remember:** Shadowing creates a new binding; `mut` changes an existing variable.

### 4. Basic Data Types

| Type | Examples |
|---|---|
| Integers | `i32`, `u32`, `i64`, `usize` |
| Floating-point | `f32`, `f64` |
| Boolean | `bool` |
| Character | `char` |
| Tuple | `(i32, bool)` |
| Array | `[i32; 3]` |
| String slice | `&str` |
| Owned string | `String` |

```rust
let age: u32 = 22;
let active = true;
let name: &str = "Varshini";
let numbers = [1, 2, 3];
```

- `String` → Growable, owned UTF-8 text.
- `&str` → Borrowed view of UTF-8 text.
- Arrays → Fixed size.

### 5. Functions & Expressions

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

- `fn` → Define function.
- `->` → Return type.
- Final expression without `;` → Implicit return.
- `return` → Explicit return.

**Remember:** Rust is expression-oriented; `if`, `match`, and blocks can produce values.

### 6. Control Flow

**Conditional:**

```rust
let result = if age >= 18 { "Adult" } else { "Minor" };
```

**Loops:**

```rust
for i in 0..5 {
    println!("{i}");
}
```

| Construct | Purpose |
|---|---|
| `if / else` | Conditional execution |
| `loop` | Repeat indefinitely until stopped |
| `while` | Repeat while condition is true |
| `for` | Iterate over a range/collection |
| `break` | Exit loop |
| `continue` | Skip current iteration |

### 7. Ownership — Most Important Rust Concept

Rust uses ownership to manage resources safely.

**Three ownership rules:**

1. Every value has an owner.
2. A value has one owner at a time.
3. When its owner goes out of scope, the value is dropped.

```rust
let s1 = String::from("Hello");
let s2 = s1; // Ownership moves

// println!("{s1}"); // Compile error
```

- **Move** → Transfers ownership.
- **Copy** → Duplicates simple values such as `i32`.
- **Clone** → Explicitly duplicates data.

**Remember:** Rust prevents use-after-free through compile-time ownership checks.

### 8. Borrowing & References

Borrowing allows access without transferring ownership.

```rust
let name = String::from("Rust");
let reference = &name;

println!("{reference}");
```

| Reference | Meaning |
|---|---|
| `&T` | Shared/immutable reference |
| `&mut T` | Exclusive mutable reference |
| `*reference` | Dereference |

**Borrowing rules:**

- Multiple shared references are allowed.
- An exclusive mutable reference cannot overlap with other active references to the same data.
- References must remain valid.

**Remember:** Rust prevents unsafe simultaneous mutation and aliasing. <Cite ref="turn553371search3"/>

### 9. Stack vs Heap

| Stack | Heap |
|---|---|
| Stores stack frames and local values | Stores dynamically allocated data |
| Automatic stack allocation/deallocation | Allocation managed through ownership |
| Usually fast and predictable | Supports dynamically sized data |

```rust
let x = 10;
let s = String::from("hello");
```

- `x` → Integer stored directly in the local stack frame.
- `s` → String metadata on stack, owned character buffer on heap.

### 10. Basic Error Handling

Rust represents recoverable failures explicitly.

| Type | Purpose |
|---|---|
| `Option<T>` | Value may exist or be absent |
| `Result<T, E>` | Operation may succeed or fail |
| `Some(value)` | Value exists |
| `None` | Value absent |
| `Ok(value)` | Success |
| `Err(error)` | Failure |

```rust
let number: Option<i32> = Some(10);

let result: Result<i32, &str> = Ok(42);
```

**Remember:** Rust avoids ordinary null references and encourages explicit handling of missing values and errors.

### 11. Why Rust is Predictable

- Ownership defines responsibility for memory.
- Immutability is the default.
- Borrow checking prevents many invalid references and data races.
- Types make missing values and recoverable errors explicit.
- `match` requires exhaustive handling of possibilities.
- Many errors are caught at compile time rather than during execution.

Rust is not purely functional, but features such as immutability, algebraic data types, and pattern matching share important ideas with functional programming.

### 12. Quick Recall

- `cargo` → Build and package management.
- `let` → Immutable binding by default.
- `mut` → Allow mutation.
- `const` → Constant.
- `fn` → Function.
- `String` → Owned text.
- `&str` → Borrowed string slice.
- `if`, `match` → Conditional expressions.
- `loop`, `while`, `for` → Iteration.
- Ownership → Manages resource lifetimes.
- Move → Transfer ownership.
- `clone()` → Explicit duplication.
- `&T` → Shared borrow.
- `&mut T` → Exclusive mutable borrow.
- `Option` → Possible absence.
- `Result` → Success or failure.

**Core takeaway:** Rust makes ownership, mutation, data types, and errors explicit. Its compiler catches many mistakes before execution, making programs easier to reason about and safer to maintain.