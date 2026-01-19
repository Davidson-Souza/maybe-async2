# Maybe Async Procedural Macros

This crate provides procedural macros that help with writing code that works in both synchronous and asynchronous contexts.

## Features

- `maybe_async`: A macro that conditionally makes trait methods asynchronous based on a feature flag.
- `to_future`: A helper macro that converts an async function into a sync function that returns `impl Future<Output = T>`.

## Usage

Add to your Cargo.toml:

```toml
[dependencies]
maybe_async = { version = "0.1.0", path = "..." }

[features]
async = ["maybe_async/async"]
```

## Examples

### Using `maybe_async` to Create a Dual-Mode Trait

```rust
use maybe_async::maybe_async;

// Define a trait that can be either sync or async
#[maybe_async]
trait DataService {
    fn get_data(&self, id: u32) -> Result<String, String>;
    fn save_data(&self, id: u32, data: String) -> Result<(), String>;
}

// In sync mode (default), the trait remains as defined
// In async mode (with feature flag), the trait becomes:
// trait DataService {
//     fn get_data(&self, id: u32) -> impl Future<Output = Result<String, String>>;
//     fn save_data(&self, id: u32, data: String) -> impl Future<Output = Result<(), String>>;
// }
```

### Using `to_future` to Implement Async-Compatible Methods

```rust
use maybe_async::{maybe_async, to_future};

#[maybe_async]
trait DataService {
    fn get_data(&self, id: u32) -> Result<String, String>;
}

struct MyService;

// Sync implementation (when async feature is off)
#[cfg(not(feature = "async"))]
impl DataService for MyService {
    fn get_data(&self, id: u32) -> Result<String, String> {
        // Synchronous implementation
        Ok(format!("Data for ID {}", id))
    }
}

// Async implementation using to_future helper (when async feature is on)
#[cfg(feature = "async")]
impl DataService for MyService {
    #[to_future]
    async fn get_data(&self, id: u32) -> Result<String, String> {
        // Write normal async code
        // It will be transformed to return impl Future
        Ok(format!("Data for ID {}", id))
    }
}

// Usage in client code:
#[cfg(not(feature = "async"))]
fn main() {
    let service = MyService;
    let result = service.get_data(1); // Direct result
}

#[cfg(feature = "async")]
#[tokio::main]
async fn main() {
    let service = MyService;
    let result = service.get_data(1).await; // Awaitable future
}
```

## How It Works

### `maybe_async`

When the `async` feature is enabled, the macro transforms trait methods to return `impl Future<Output = T>` instead of just `T`. This allows you to write traits that can be used both synchronously and asynchronously, depending on the feature flag.

### `to_future`

The `to_future` macro takes an async function and transforms it into a sync function that returns a future. This is particularly useful when implementing traits that have been transformed by the `maybe_async` macro in async mode.

## Benefits

- Write code once that works in both synchronous and asynchronous contexts
- Maintain consistent APIs across different runtime environments
- Easily switch between sync and async modes without changing your core logic
- No need to maintain separate codebases for sync and async versions
