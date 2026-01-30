# Smol Wiki Documentation

Welcome to the comprehensive documentation for the **Smol** project - a lightweight, fast async runtime for Rust.

## Table of Contents

- [Overview](#overview)
- [Architecture](#architecture)
- [Core Components](#core-components)
- [API Reference](#api-reference)
- [Examples](#examples)
- [Development](#development)
- [Contributing](#contributing)

## Overview

**Smol** is a small and fast async runtime for Rust that provides essential building blocks for asynchronous programming. It offers a minimalist approach to async execution with a focus on performance and simplicity.

### Key Features

- 🚀 **Lightweight**: Minimal overhead async runtime
- 🔄 **Executor**: Custom task scheduler and executor
- 📡 **Channels**: Bounded and unbounded async channels for communication
- ⏰ **Timers**: Async timer functionality
- 🔀 **Futures**: Extended future utilities and combinators
- 📤 **I/O**: Async I/O primitives and utilities
- 🌊 **Streams**: Stream processing utilities

### Project Structure

```
smol/
├── src/
│   ├── lib.rs              # Main library entry point
│   ├── executor.rs         # Core executor implementation
│   ├── spawn.rs           # Task spawning utilities
│   ├── timer.rs           # Timer implementation
│   ├── unblock.rs         # Blocking task utilities
│   ├── channel/           # Async channel implementation
│   ├── future/            # Future utilities and extensions
│   ├── io/                # Async I/O primitives
│   ├── stream/            # Stream processing utilities
│   └── prelude/           # Common imports
├── Cargo.toml             # Project configuration
└── docs/                  # Documentation (this wiki)
```

## Architecture

### Core Design Philosophy

Smol follows a modular architecture where each component is designed to be:
- **Independent**: Components can be used separately
- **Composable**: Easy to combine different parts
- **Efficient**: Minimal runtime overhead
- **Safe**: Memory-safe async operations

### Runtime Model

The smol runtime is built around a single-threaded executor that:
1. Maintains a queue of runnable tasks
2. Polls tasks when they're ready
3. Handles waker notifications
4. Manages timer events through a reactor

## Core Components

### 1. Executor (`executor.rs`)

The heart of the smol runtime, providing task scheduling and execution.

**Key Features:**
- Concurrent task queue using `concurrent_queue::ConcurrentQueue`
- Waker management for efficient task notification
- Spawn tasks with automatic scheduling
- Tick-based execution model

**Main Methods:**
- `new()` - Create a new executor
- `spawn()` - Spawn a new async task
- `tick()` - Execute one task from the queue
- `run()` - Run a future to completion

### 2. Channel System (`channel/`)

Provides async communication primitives for task coordination.

**Types:**
- **Bounded Channels**: Fixed capacity, backpressure support
- **Unbounded Channels**: Unlimited capacity (memory permitting)

**Features:**
- Multi-producer, multi-consumer (MPMC)
- Atomic reference counting for sender/receiver management
- Event-driven notifications using `event_listener`
- Graceful shutdown when all senders/receivers are dropped

### 3. Timer System (`timer.rs`)

Efficient async timer implementation with reactor-based scheduling.

**Components:**
- **Reactor**: Background thread managing timer events
- **Timer**: Future that resolves after a specified duration
- **Polling Integration**: Uses `polling` crate for efficient waiting

**Timer Types:**
- `Timer::after(duration)` - One-shot timer
- `Timer::interval(duration)` - Repeating timer
- `Timer::never()` - Timer that never fires

### 4. Future Utilities (`future/`)

Extended functionality for working with futures.

**Modules:**
- `block_on.rs` - Block current thread on future completion
- `future_ext.rs` - Extension traits for futures
- `yield_now.rs` - Yield execution to other tasks
- `zip.rs` - Combine multiple futures

### 5. I/O Primitives (`io/`)

Async I/O traits and utilities following the tokio model.

**Traits:**
- `AsyncRead` - Async reading interface
- `AsyncWrite` - Async writing interface
- `AsyncSeek` - Async seeking interface
- `AsyncBufRead` - Buffered async reading

**Utilities:**
- `BufReader` - Buffered reader implementation
- `Cursor` - In-memory I/O cursor
- `copy()` - Async copy between reader and writer

### 6. Stream Processing (`stream/`)

Utilities for working with async streams of data.

**Features:**
- Stream extension traits
- Stream generation utilities
- Stream transformation functions
- Integration with futures

## API Reference

### Quick Start

```rust
use smol::prelude::*;

fn main() {
    smol::block_on(async {
        println!("Hello from smol!");
    });
}
```

### Spawning Tasks

```rust
use smol::prelude::*;

fn main() {
    smol::block_on(async {
        let task = smol::spawn(async {
            println!("Running in background");
            42
        });
        
        let result = task.await;
        println!("Task completed with: {}", result);
    });
}
```

### Using Channels

```rust
use smol::channel;

fn main() {
    smol::block_on(async {
        let (tx, rx) = channel::unbounded();
        
        // Spawn sender task
        smol::spawn(async move {
            for i in 0..10 {
                tx.send(i).await.unwrap();
            }
        }).detach();
        
        // Receive messages
        while let Ok(msg) = rx.recv().await {
            println!("Received: {}", msg);
        }
    });
}
```

### Timer Usage

```rust
use smol::Timer;
use std::time::Duration;

fn main() {
    smol::block_on(async {
        println!("Starting timer...");
        Timer::after(Duration::from_secs(1)).await;
        println!("Timer finished!");
    });
}
```

### Stream Processing

```rust
use smol::stream::{self, StreamExt};

fn main() {
    smol::block_on(async {
        let stream = stream::iter(0..10);
        
        stream
            .map(|x| x * 2)
            .for_each(|x| async move {
                println!("Value: {}", x);
            })
            .await;
    });
}
```

## Examples

### Producer-Consumer Pattern

```rust
use smol::{channel, Timer};
use std::time::Duration;

fn main() {
    smol::block_on(async {
        let (tx, rx) = channel::bounded(5);
        
        // Producer
        let producer = smol::spawn(async move {
            for i in 0..20 {
                tx.send(format!("Item {}", i)).await.unwrap();
                Timer::after(Duration::from_millis(100)).await;
            }
        });
        
        // Consumer
        let consumer = smol::spawn(async move {
            while let Ok(item) = rx.recv().await {
                println!("Processing: {}", item);
                Timer::after(Duration::from_millis(50)).await;
            }
        });
        
        producer.await;
        consumer.await;
    });
}
```

### Parallel Task Execution

```rust
use smol::future;

fn main() {
    smol::block_on(async {
        let tasks = (0..10).map(|i| {
            smol::spawn(async move {
                println!("Task {} starting", i);
                smol::Timer::after(std::time::Duration::from_millis(100)).await;
                println!("Task {} finished", i);
                i * i
            })
        }).collect::<Vec<_>>();
        
        let results = future::join_all(tasks).await;
        println!("All tasks completed: {:?}", results);
    });
}
```

## Development

### Dependencies

The project uses several key dependencies:

- `async-task` - Task abstraction and spawning
- `concurrent-queue` - Lock-free concurrent queue
- `event-listener` - Event notification system
- `polling` - Cross-platform polling for I/O events
- `pin-project-lite` - Lightweight pin projection
- `piper` - Async pipe implementation
- `parking` - Thread parking utilities
- `fastrand` - Fast random number generation
- `slab` - Pre-allocated storage for reusable objects

### Building

```bash
cargo build
```

### Testing

```bash
cargo test
```

### Running Examples

```bash
cargo run --example <example_name>
```

### Linting Configuration

The project enforces strict linting rules:

```toml
[lints.rust]
missing_docs = "deny"          # All public APIs must be documented
unsafe_code = "allow"          # Unsafe code is permitted where necessary
unused_variables = "allow"     # Allows unused variables during development

[lints.clippy]
new_without_default = "allow"  # Custom new() functions are ok
len_without_is_empty = "allow" # Length methods don't require is_empty
missing_safety_doc = "allow"   # Safety docs not required for all unsafe
```

## Contributing

### Code Style

- Follow Rust standard formatting (`cargo fmt`)
- Ensure all clippy warnings are addressed
- Add documentation for all public APIs
- Include examples in documentation where helpful

### Testing

- Write unit tests for new functionality
- Include integration tests for complex features
- Test error conditions and edge cases
- Ensure async safety in concurrent scenarios

### Documentation

- Document all public APIs with rustdoc
- Include usage examples
- Explain safety requirements for unsafe code
- Update this wiki when adding major features

### Pull Request Process

1. Fork the repository
2. Create a feature branch
3. Implement your changes with tests
4. Ensure all tests pass
5. Update documentation as needed
6. Submit a pull request with clear description

---

**Note**: This documentation is automatically generated and maintained. For the most up-to-date API documentation, please refer to the rustdoc output: `cargo doc --open` 
