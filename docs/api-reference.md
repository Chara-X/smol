# Smol API Reference

Complete API reference for the smol async runtime library.

## Table of Contents

- [Core Functions](#core-functions)
- [Executor](#executor)
- [Channel](#channel)
- [Timer](#timer)
- [Future Utilities](#future-utilities)
- [I/O Traits](#io-traits)
- [Stream Utilities](#stream-utilities)
- [Prelude](#prelude)

## Core Functions

### `block_on<T>(future: impl Future<Output = T>) -> T`

Blocks the current thread until the given future completes.

```rust
use smol;

fn main() {
    let result = smol::block_on(async {
        42
    });
    println!("Result: {}", result); // Result: 42
}
```

### `spawn<T>(future: impl Future<Output = T> + Send + 'static) -> Task<T>`

Spawns a new async task on the global executor.

```rust
use smol;

smol::block_on(async {
    let task = smol::spawn(async {
        println!("Hello from spawned task!");
        "done"
    });
    
    let result = task.await;
    println!("Task result: {}", result);
});
```

### `unblock<T, F>(f: F) -> impl Future<Output = T>`

Runs a blocking function on a thread pool.

```rust
use smol;

smol::block_on(async {
    let result = smol::unblock(|| {
        // Some blocking operation
        std::thread::sleep(std::time::Duration::from_secs(1));
        "blocking operation complete"
    }).await;
    
    println!("Result: {}", result);
});
```

## Executor

### `Executor`

The core task executor for the smol runtime.

#### Constructor

```rust
impl Executor {
    pub fn new() -> Executor
}
```

#### Methods

##### `spawn<T>(&self, future: impl Future<Output = T> + Send) -> Task<T>`

Spawns a task on this executor.

```rust
use smol::Executor;

let executor = Executor::new();
let task = executor.spawn(async { 42 });
```

##### `tick(&self) -> impl Future<Output = ()>`

Executes one task from the queue.

```rust
executor.tick().await;
```

##### `run<T>(&self, future: impl Future<Output = T>) -> impl Future<Output = T>`

Runs a future to completion while processing background tasks.

```rust
let result = executor.run(async {
    println!("Main task");
    42
}).await;
```

## Channel

### Functions

#### `bounded<T>(cap: usize) -> (Sender<T>, Receiver<T>)`

Creates a bounded channel with specified capacity.

```rust
use smol::channel;

let (tx, rx) = channel::bounded::<i32>(10);
```

#### `unbounded<T>() -> (Sender<T>, Receiver<T>)`

Creates an unbounded channel.

```rust
use smol::channel;

let (tx, rx) = channel::unbounded::<String>();
```

### `Sender<T>`

Multi-producer channel sender.

#### Methods

##### `send(&self, msg: T) -> Send<'_, T>`

Sends a message through the channel (async).

```rust
tx.send("hello").await.unwrap();
```

##### `try_send(&self, msg: T) -> Result<(), TrySendError<T>>`

Attempts to send immediately without blocking.

```rust
match tx.try_send("hello") {
    Ok(()) => println!("Sent immediately"),
    Err(TrySendError::Full(msg)) => println!("Channel full"),
    Err(TrySendError::Closed(msg)) => println!("Channel closed"),
}
```

##### `capacity(&self) -> Option<usize>`

Returns the channel capacity (None for unbounded).

```rust
let cap = tx.capacity();
```

##### `len(&self) -> usize`

Returns the current number of messages in the channel.

```rust
let count = tx.len();
```

##### `sender_count(&self) -> usize`

Returns the number of active senders.

```rust
let senders = tx.sender_count();
```

##### `receiver_count(&self) -> usize`

Returns the number of active receivers.

```rust
let receivers = tx.receiver_count();
```

#### Traits

- `Clone`: Allows multiple senders
- `Send + Sync`: Thread-safe

### `Receiver<T>`

Multi-consumer channel receiver.

#### Methods

##### `recv(&self) -> Recv<'_, T>`

Receives a message from the channel (async).

```rust
let msg = rx.recv().await.unwrap();
```

##### `try_recv(&self) -> Result<T, TryRecvError>`

Attempts to receive immediately without blocking.

```rust
match rx.try_recv() {
    Ok(msg) => println!("Got: {}", msg),
    Err(TryRecvError::Empty) => println!("No messages"),
    Err(TryRecvError::Closed) => println!("Channel closed"),
}
```

##### Channel state methods

Same as `Sender`: `capacity()`, `len()`, `sender_count()`, `receiver_count()`

#### Traits

- `Clone`: Allows multiple receivers
- `Send + Sync`: Thread-safe

### Error Types

#### `SendError<T>`

Error when sending fails due to all receivers being dropped.

```rust
pub struct SendError<T>(pub T);
```

#### `TrySendError<T>`

Error for non-blocking send operations.

```rust
pub enum TrySendError<T> {
    Full(T),    // Channel is full
    Closed(T),  // All receivers dropped
}
```

#### `RecvError`

Error when receiving fails due to all senders being dropped.

```rust
pub struct RecvError;
```

#### `TryRecvError`

Error for non-blocking receive operations.

```rust
pub enum TryRecvError {
    Empty,   // No messages available
    Closed,  // All senders dropped
}
```

## Timer

### `Timer`

Async timer for delays and intervals.

#### Static Methods

##### `after(duration: Duration) -> Timer`

Creates a one-shot timer.

```rust
use smol::Timer;
use std::time::Duration;

Timer::after(Duration::from_secs(1)).await;
```

##### `interval(duration: Duration) -> Interval`

Creates an interval timer.

```rust
let mut interval = Timer::interval(Duration::from_millis(500));
loop {
    interval.next().await;
    println!("Tick!");
}
```

##### `never() -> Timer`

Creates a timer that never fires.

```rust
let timer = Timer::never();
// timer.await; // Would wait forever
```

#### Traits

- `Future<Output = Instant>`: Can be awaited

### `Interval`

Repeating timer created by `Timer::interval()`.

#### Methods

##### `next(&mut self) -> impl Future<Output = Instant>`

Waits for the next interval tick.

```rust
interval.next().await;
```

## Future Utilities

### `block_on<T>(future: impl Future<Output = T>) -> T`

Blocks current thread until future completes.

```rust
use smol::future;

let result = future::block_on(async { 42 });
```

### `yield_now() -> impl Future<Output = ()>`

Yields execution to other tasks.

```rust
use smol::future;

// In a long-running task
for i in 0..1000000 {
    if i % 1000 == 0 {
        future::yield_now().await;
    }
    // Do work
}
```

### `zip<A, B>(future_a: A, future_b: B) -> Zip<A, B>`

Combines two futures into one that completes when both complete.

```rust
use smol::future;

let (a, b) = future::zip(
    async { "first" },
    async { "second" }
).await;
```

### `FutureExt` Trait

Extension trait adding methods to all futures.

#### `or<F>(self, other: F) -> Or<Self, F>`

Returns the result of whichever future completes first.

```rust
use smol::future::FutureExt;

let result = async { "first" }
    .or(async { "second" })
    .await;
```

#### `race<F>(self, other: F) -> Race<Self, F>`

Similar to `or`, races two futures.

```rust
use smol::future::FutureExt;

let winner = future_a.race(future_b).await;
```

## I/O Traits

### `AsyncRead`

Trait for async reading.

```rust
use smol::io::AsyncRead;

async fn read_data<R: AsyncRead + Unpin>(mut reader: R) -> std::io::Result<Vec<u8>> {
    let mut buffer = vec![0; 1024];
    let bytes_read = reader.read(&mut buffer).await?;
    buffer.truncate(bytes_read);
    Ok(buffer)
}
```

#### Required Methods

```rust
fn poll_read(
    self: Pin<&mut Self>,
    cx: &mut Context<'_>,
    buf: &mut [u8]
) -> Poll<Result<usize>>;
```

### `AsyncWrite`

Trait for async writing.

```rust
use smol::io::AsyncWrite;

async fn write_data<W: AsyncWrite + Unpin>(mut writer: W, data: &[u8]) -> std::io::Result<()> {
    writer.write_all(data).await?;
    writer.flush().await?;
    Ok(())
}
```

#### Required Methods

```rust
fn poll_write(
    self: Pin<&mut Self>,
    cx: &mut Context<'_>,
    buf: &[u8]
) -> Poll<Result<usize>>;

fn poll_flush(
    self: Pin<&mut Self>,
    cx: &mut Context<'_>
) -> Poll<Result<()>>;

fn poll_close(
    self: Pin<&mut Self>,
    cx: &mut Context<'_>
) -> Poll<Result<()>>;
```

### `AsyncBufRead`

Trait for buffered async reading.

```rust
use smol::io::AsyncBufRead;

async fn read_lines<R: AsyncBufRead + Unpin>(reader: R) -> std::io::Result<Vec<String>> {
    let mut lines = Vec::new();
    let mut reader = BufReader::new(reader);
    
    loop {
        let mut line = String::new();
        let bytes_read = reader.read_line(&mut line).await?;
        if bytes_read == 0 {
            break;
        }
        lines.push(line);
    }
    
    Ok(lines)
}
```

### `AsyncSeek`

Trait for async seeking.

```rust
use smol::io::{AsyncSeek, SeekFrom};

async fn seek_to_end<S: AsyncSeek + Unpin>(mut seeker: S) -> std::io::Result<u64> {
    seeker.seek(SeekFrom::End(0)).await
}
```

### Utility Functions

#### `copy<R, W>(reader: R, writer: W) -> impl Future<Output = Result<u64>>`

Copies data from reader to writer.

```rust
use smol::io;

let bytes_copied = io::copy(&mut reader, &mut writer).await?;
```

#### I/O Types

##### `BufReader<R>`

Buffered reader wrapper.

```rust
use smol::io::BufReader;

let buf_reader = BufReader::new(reader);
```

##### `Cursor<T>`

In-memory cursor for reading/writing.

```rust
use smol::io::Cursor;

let cursor = Cursor::new(vec![1, 2, 3, 4, 5]);
```

## Stream Utilities

### `StreamExt` Trait

Extension trait for streams.

#### `map<F>(self, f: F) -> Map<Self, F>`

Maps each stream item.

```rust
use smol::stream::StreamExt;

let doubled = stream.map(|x| x * 2);
```

#### `filter<F>(self, f: F) -> Filter<Self, F>`

Filters stream items.

```rust
let evens = stream.filter(|&x| x % 2 == 0);
```

#### `for_each<F>(self, f: F) -> impl Future<Output = ()>`

Processes each stream item.

```rust
stream.for_each(|item| async move {
    println!("Item: {}", item);
}).await;
```

#### `collect<C>(self) -> impl Future<Output = C>`

Collects stream into a collection.

```rust
let items: Vec<_> = stream.collect().await;
```

### Stream Creation Functions

#### `iter<I>(iter: I) -> Iter<I::IntoIter>`

Creates a stream from an iterator.

```rust
use smol::stream;

let stream = stream::iter(0..10);
```

#### `once<T>(item: T) -> Once<T>`

Creates a stream with a single item.

```rust
let stream = stream::once(42);
```

#### `empty<T>() -> Empty<T>`

Creates an empty stream.

```rust
let stream: stream::Empty<i32> = stream::empty();
```

#### `repeat<T>(item: T) -> Repeat<T>`

Creates a stream that repeats an item.

```rust
let stream = stream::repeat("hello");
```

#### `unfold<T, F, Fut, S>(state: S, f: F) -> Unfold<F, Fut, S>`

Creates a stream by unfolding a state.

```rust
let stream = stream::unfold(0, |state| async move {
    if state < 10 {
        Some((state, state + 1))
    } else {
        None
    }
});
```

## Prelude

The prelude module re-exports commonly used items.

```rust
use smol::prelude::*;
```

### Exported Items

- `Future` trait from `std::future`
- `Stream` trait and utilities
- `AsyncRead`, `AsyncWrite`, `AsyncSeek`, `AsyncBufRead` traits
- `FutureExt` and `StreamExt` extension traits
- Common result types and utilities

## Type Aliases

### `Result<T, E = Box<dyn std::error::Error + Send + Sync>>`

Common result type for async operations.

```rust
use smol::Result;

async fn my_function() -> Result<String> {
    Ok("success".to_string())
}
```

## Attribute Macros

While smol doesn't provide proc macros, it's designed to work well with:

- `#[derive(Clone, Debug)]` on types used with channels
- `#[pin_project]` from `pin-project-lite` for custom futures

## Feature Flags

Smol is designed to be lightweight with minimal optional features:

- All core functionality is always available
- No optional features in the current version
- Dependency features are managed through Cargo.toml

## Platform Support

Smol supports all platforms that Rust supports:

- **Linux**: Full support with epoll
- **macOS**: Full support with kqueue  
- **Windows**: Full support with IOCP
- **Other Unix**: Support with poll
- **WebAssembly**: Limited support (no threads)

## Safety

Smol uses unsafe code internally but provides safe APIs:

- All public APIs are safe to use
- Internal unsafe code is carefully audited
- Memory safety is guaranteed for safe API usage
- Thread safety is provided through proper synchronization

## Error Handling Best Practices

```rust
use smol::{channel, Timer};
use std::time::Duration;

// Always handle channel errors
match sender.send(value).await {
    Ok(()) => println!("Sent successfully"),
    Err(e) => eprintln!("Send failed: {}", e),
}

// Use Result types for fallible operations
async fn fallible_operation() -> Result<String, Box<dyn std::error::Error>> {
    let (tx, rx) = channel::bounded(1);
    
    Timer::after(Duration::from_millis(100)).await;
    tx.send("data".to_string()).await
        .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;
    
    rx.recv().await
        .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)
}
``` 
