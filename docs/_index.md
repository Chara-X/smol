# Smol Documentation Index

Welcome to the complete documentation for the **Smol** async runtime for Rust!

## Quick Navigation

### 📚 **Main Documentation**
- **[README](./README.md)** - Complete project overview and getting started guide
- **[API Reference](./api-reference.md)** - Comprehensive API documentation

### 🔧 **Core Components**
- **[Executor](./executor.md)** - Task scheduling and execution engine
- **[Channel](./channel.md)** - Async communication primitives  
- **[Timer](./timer.md)** - Async timing and scheduling

## Documentation Structure

```
docs/
├── _index.md          # This file - documentation index
├── README.md          # Main project documentation
├── api-reference.md   # Complete API reference
├── executor.md        # Executor deep dive
├── channel.md         # Channel system guide
└── timer.md          # Timer functionality guide
```

## What is Smol?

Smol is a lightweight, fast async runtime for Rust that provides essential building blocks for asynchronous programming. It focuses on:

- **🚀 Performance**: Minimal overhead execution
- **🔧 Simplicity**: Clean, easy-to-use APIs
- **⚡ Efficiency**: Optimal resource utilization
- **🛡️ Safety**: Memory-safe async operations

## Getting Started

1. **Start Here**: [README.md](./README.md) - Project overview and basic usage
2. **Learn the APIs**: [API Reference](./api-reference.md) - Complete function reference
3. **Deep Dive**: Component-specific guides for detailed understanding

## Key Features Overview

### Executor
- Single-threaded async runtime
- Efficient task scheduling with concurrent queues
- Cooperative multitasking with waker notifications

### Channels
- Multi-producer, multi-consumer (MPMC) communication
- Both bounded and unbounded variants
- Event-driven notifications for efficiency

### Timers
- Reactor-based timing system
- One-shot and interval timers
- High-precision async delays

### I/O & Streams
- Async traits for reading, writing, and seeking
- Stream processing utilities
- Integration with standard Rust async ecosystem

## Usage Examples Quick Reference

### Basic Async Execution
```rust
use smol;

fn main() {
    smol::block_on(async {
        println!("Hello, async world!");
    });
}
```

### Task Spawning
```rust
let task = smol::spawn(async {
    "Hello from background task"
});
let result = task.await;
```

### Channel Communication
```rust
let (tx, rx) = smol::channel::unbounded();
tx.send("message").await.unwrap();
let msg = rx.recv().await.unwrap();
```

### Timer Usage
```rust
use std::time::Duration;
smol::Timer::after(Duration::from_secs(1)).await;
```

## Documentation Features

Each documentation file includes:

- **🎯 Clear Examples**: Practical code samples
- **📋 Usage Patterns**: Common implementation approaches  
- **⚠️ Error Handling**: Proper error management techniques
- **🔧 Best Practices**: Recommended usage guidelines
- **🚀 Performance Tips**: Optimization recommendations

## External Resources

- **[Rust Async Book](https://rust-lang.github.io/async-book/)** - General async programming in Rust
- **[Tokio Documentation](https://docs.rs/tokio/)** - Alternative async runtime (for comparison)
- **[Futures Crate](https://docs.rs/futures/)** - Additional async utilities

## Contributing to Documentation

Found an error or want to improve the docs? 

1. Documentation is maintained alongside the code
2. Each module should be documented with examples
3. Update this index when adding new documentation files
4. Follow the established format and style

---

**Happy async programming with Smol! 🦀⚡** 
