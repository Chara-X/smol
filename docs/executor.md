# Executor Documentation

The executor is the core component of the smol runtime, responsible for scheduling and running async tasks.

## Overview

The `Executor` struct provides a single-threaded async runtime that efficiently manages task execution using a work-stealing approach with a concurrent queue.

## Architecture

```mermaid
graph TD
    A[New Task] --> B[Spawn]
    B --> C[Task Queue]
    C --> D[Executor::tick]
    D --> E[Run Task]
    E --> F[Task Complete?]
    F -->|No| C
    F -->|Yes| G[Return Result]
    
    H[Waker] --> I[Wake Executor]
    I --> D
```

## Core Components

### Executor Struct

```rust
pub struct Executor {
    queue: concurrent_queue::ConcurrentQueue<async_task::Runnable>,
    wakers: sync::Mutex<Vec<task::Waker>>,
}
```

- **queue**: Thread-safe queue for storing runnable tasks
- **wakers**: Collection of wakers for notifying when new tasks are available

## Key Methods

### `new()` - Constructor

Creates a new executor instance with an empty task queue and waker list.

```rust
pub fn new() -> Executor
```

**Usage:**
```rust
let executor = smol::Executor::new();
```

### `spawn()` - Task Spawning

Spawns a new async task and returns a handle to await its completion.

```rust
pub fn spawn<T>(&self, future: impl Future<Output = T> + Send) -> async_task::Task<T>
where T: Send
```

**Parameters:**
- `future`: The async task to execute

**Returns:** A `Task<T>` handle that can be awaited

**Usage:**
```rust
let task = executor.spawn(async {
    println!("Hello from task!");
    42
});
let result = task.await; // result = 42
```

### `tick()` - Single Task Execution

Executes one task from the queue, if available.

```rust
pub fn tick(&self) -> impl Future<Output = ()>
```

**Behavior:**
- If tasks are available: Runs one task and returns `Ready(())`
- If no tasks: Registers current waker and returns `Pending`

**Usage:**
```rust
// Execute one task
executor.tick().await;

// Or in a loop
loop {
    executor.tick().await;
}
```

### `run()` - Execute Future to Completion

Runs a future to completion while processing background tasks.

```rust
pub async fn run<T>(&self, future: impl Future<Output = T>) -> T
```

**Parameters:**
- `future`: The main future to execute

**Returns:** The result of the main future

**Usage:**
```rust
let result = executor.run(async {
    println!("Main task");
    "done"
}).await;
```

## Internal Implementation Details

### Task Scheduling

1. **Task Creation**: When `spawn()` is called, a new `async_task::Task` is created
2. **Queue Addition**: The runnable portion is added to the concurrent queue
3. **Waker Notification**: If any threads are waiting, their wakers are triggered
4. **Immediate Scheduling**: The task is scheduled to run immediately

### Waker Management

The executor maintains a vector of wakers to efficiently notify waiting threads:

```rust
let (runnable, task) = unsafe {
    async_task::spawn_unchecked(future, move |runnable| {
        self.queue.push(runnable).unwrap();
        if let Some(waker) = self.wakers.lock().unwrap().pop() {
            waker.wake();
        }
    })
};
```

### Safety Considerations

- Uses `spawn_unchecked` for performance, requiring `Send` bounds on futures and outputs
- Thread-safe queue operations using `concurrent_queue`
- Mutex protection for waker collection

## Usage Patterns

### Basic Executor Usage

```rust
use smol::Executor;

fn main() {
    let executor = Executor::new();
    
    smol::block_on(executor.run(async {
        let task1 = executor.spawn(async { println!("Task 1"); 1 });
        let task2 = executor.spawn(async { println!("Task 2"); 2 });
        
        let (result1, result2) = futures::join!(task1, task2);
        println!("Results: {}, {}", result1, result2);
    }));
}
```

### Custom Event Loop

```rust
use smol::Executor;
use std::time::Duration;

fn main() {
    let executor = Executor::new();
    
    // Spawn background tasks
    executor.spawn(async {
        loop {
            println!("Background task running...");
            smol::Timer::after(Duration::from_secs(1)).await;
        }
    }).detach();
    
    // Run event loop
    smol::block_on(async {
        loop {
            executor.tick().await;
        }
    });
}
```

### Work Distribution

```rust
use smol::Executor;

fn main() {
    let executor = Executor::new();
    
    smol::block_on(executor.run(async {
        let tasks: Vec<_> = (0..10).map(|i| {
            executor.spawn(async move {
                // Simulate work
                for j in 0..1000 {
                    if j % 100 == 0 {
                        smol::future::yield_now().await;
                    }
                }
                i * i
            })
        }).collect();
        
        let results: Vec<_> = futures::future::join_all(tasks).await;
        println!("Computed squares: {:?}", results);
    }));
}
```

## Performance Characteristics

### Strengths

- **Low Overhead**: Minimal runtime cost per task
- **Lock-Free Queue**: Efficient task scheduling
- **Single-Threaded**: No context switching overhead
- **Cooperative**: Tasks yield voluntarily

### Considerations

- **CPU-bound Tasks**: May block other tasks if not yielding
- **Single Thread**: Cannot utilize multiple CPU cores
- **Memory Usage**: Tasks remain in memory until completion

## Integration with Other Components

### Timer Integration

The executor works seamlessly with the timer system:

```rust
executor.spawn(async {
    smol::Timer::after(Duration::from_secs(1)).await;
    println!("Timer fired!");
});
```

### Channel Integration

Perfect for channel-based communication:

```rust
let (tx, rx) = smol::channel::unbounded();

executor.spawn(async move {
    tx.send("Hello").await.unwrap();
});

executor.spawn(async move {
    let msg = rx.recv().await.unwrap();
    println!("Received: {}", msg);
});
```

## Error Handling

### Task Panics

Tasks that panic are contained and don't affect the executor:

```rust
let task = executor.spawn(async {
    panic!("This won't crash the executor");
});

// This will propagate the panic when awaited
let result = task.await; // Panics here
```

### Resource Cleanup

The executor properly cleans up resources on drop:

```rust
impl Drop for Executor {
    fn drop(&mut self) {
        for waker in self.wakers.lock().unwrap().drain(..) {
            waker.wake();
        }
    }
}
```

## Best Practices

1. **Yield Regularly**: CPU-intensive tasks should call `yield_now()` periodically
2. **Use Detach Carefully**: Only detach tasks that don't need their results
3. **Handle Panics**: Wrap risky operations in `catch_unwind`
4. **Monitor Queue Size**: Watch for task accumulation in long-running applications
5. **Prefer Small Tasks**: Break large operations into smaller, yielding tasks

## Debugging Tips

### Task Monitoring

```rust
// Monitor active tasks
println!("Queue length: {}", executor.queue.len());
```

### Performance Profiling

```rust
let start = std::time::Instant::now();
executor.tick().await;
println!("Tick took: {:?}", start.elapsed());
```

### Memory Usage

```rust
// Monitor waker count
let waker_count = executor.wakers.lock().unwrap().len();
println!("Waiting wakers: {}", waker_count);
``` 
