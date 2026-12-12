# Unit 2 — Rust
## Topic 3: Pattern Matching

### 1. What is Pattern Matching?

- **Pattern matching** → Checking a value against patterns and executing matching code.
- Used to extract values from enums, tuples, and structs.
- Rust checks that `match` expressions cover all possible cases (**exhaustiveness**).
- Often replaces long `if-else` chains.

```rust
let number = 2;

match number {
    1 => println!("One"),
    2 => println!("Two"),
    _ => println!("Other"),
}
```

`_` → Wildcard matching any remaining value.

### 2. `match` Expressions

`match` can return a value.

```rust
let status = 200;

let message = match status {
    200 => "Success",
    404 => "Not Found",
    _ => "Unknown",
};
```

| Syntax | Purpose |
|---|---|
| `=>` | Separates pattern from expression |
| `_` | Matches anything without binding |
| `1 \| 2` | Matches either value |
| `1..=5` | Inclusive range |
| `name` | Binds matched value |

**Remember:** All `match` arms must produce compatible types when used as an expression.

### 3. Matching `Option<T>`

`Option` represents a value that may be absent.

```rust
let age = Some(20);

match age {
    Some(value) => println!("Age: {value}"),
    None => println!("No age provided"),
}
```

- `Some(value)` → Extracts the contained value.
- `None` → Handles absence.

**Remember:** Rust uses `Option<T>` instead of ordinary nullable references.

### 4. Matching `Result<T, E>`

`Result` represents success or failure.

```rust
let result: Result<i32, &str> = Ok(42);

match result {
    Ok(value) => println!("Success: {value}"),
    Err(error) => println!("Error: {error}"),
}
```

| Variant | Meaning |
|---|---|
| `Ok(value)` | Successful operation |
| `Err(error)` | Failed operation |

**Remember:** `match` makes both success and failure cases explicit.

### 5. `if let` — Simplified Matching

Use `if let` when you care about a particular pattern.

```rust
let score = Some(90);

if let Some(value) = score {
    println!("Score: {value}");
}
```

With `else`:

```rust
if let Some(value) = score {
    println!("{value}");
} else {
    println!("No score");
}
```

**`match` vs `if let`:**

| `match` | `if let` |
|---|---|
| Exhaustive branching | Focus on one pattern |
| Multiple cases | Simpler conditional extraction |
| Best for several variants | Best for one important variant |

### 6. `let else` — Early Exit

Use `let else` to extract a value or exit the current flow.

```rust
fn print_age(age: Option<u32>) {
    let Some(value) = age else {
        println!("Missing age");
        return;
    };

    println!("Age: {value}");
}
```

**Remember:** The `else` branch must diverge, such as using `return`, `break`, or `panic!`.

### 7. Destructuring Tuples & Structs

Destructuring extracts individual values.

**Tuple:**

```rust
let point = (10, 20);
let (x, y) = point;
```

**Struct:**

```rust
struct User {
    name: String,
    age: u32,
}

let user = User {
    name: String::from("Alice"),
    age: 22,
};

let User { name, age } = user;
```

**Remember:** Destructuring can move owned fields or copy `Copy` fields. Borrow when ownership must be preserved.

### 8. Match Guards

A **match guard** adds an additional condition to an arm.

```rust
let age = Some(20);

match age {
    Some(n) if n >= 18 => println!("Adult"),
    Some(_) => println!("Minor"),
    None => println!("Unknown"),
}
```

**Remember:** Match guards use `if` after a pattern and don't replace the need for exhaustive matching.

### 9. `while let`

Repeatedly executes while a pattern matches.

```rust
let mut nums = vec![1, 2, 3];

while let Some(value) = nums.pop() {
    println!("{value}");
}
```

Output:

```text
3
2
1
```

Useful when processing values until an `Option` becomes `None`.

### 10. Common Mistakes

- Forgetting the `_` arm when other cases are not covered.
- Confusing `Some(value)` with the contained value itself.
- Using `unwrap()` when absence or failure should be handled.
- Assuming `match` automatically borrows values; matching can move ownership.
- Using `if let` when multiple distinct cases deserve explicit handling.
- Forgetting that `let else` requires an early exit.

### 11. Quick Recall

- `match` → Exhaustive pattern matching.
- `=>` → Pattern arm separator.
- `_` → Wildcard.
- `|` → Alternative patterns.
- `..=` → Inclusive range.
- `Some(x)` → Extract optional value.
- `None` → Absent value.
- `Ok(x)` → Success.
- `Err(e)` → Failure.
- `if let` → Match one pattern.
- `let else` → Extract or exit.
- `while let` → Repeated matching.
- Destructuring → Extract fields.
- Match guard → Additional `if` condition.

**Core takeaway:** Pattern matching helps Rust handle different data states safely and explicitly. Master `match`, `if let`, `let else`, and matching `Option` / `Result` before moving to more complex enum and data-processing scenarios.