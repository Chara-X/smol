# Channel Documentation

The channel module provides async communication primitives for coordinating between tasks in the smol runtime.

## Overview

Smol channels are multi-producer, multi-consumer (MPMC) async channels that enable safe communication between concurrent tasks. They support both bounded and unbounded variants with efficient event-driven notifications.

## Channel Types

### Bounded Channels

Bounded channels have a fixed capacity and provide backpressure when full.

```rust
let (sender, receiver) = smol::channel::bounded::<i32>(10);
```

**Features:**
- Fixed capacity prevents unbounded memory growth
- Backpressure mechanism - senders block when full
- Ideal for rate-limiting and flow control

### Unbounded Channels

Unbounded channels have unlimited capacity (limited only by available memory).

```rust
let (sender, receiver) = smol::channel::unbounded::<String>();
```

**Features:**
- No capacity limits
- Senders never block due to channel capacity
- Useful for event broadcasting and fire-and-forget messaging

## Core Components

### Channel Structure

```rust
struct Channel<T> {
    queue: concurrent_queue::ConcurrentQueue<T>,
    sender_count: atomic::AtomicUsize,
    receiver_count: atomic::AtomicUsize,
    send_ops: event_listener::Event,
    recv_ops: event_listener::Event,
}
```

**Fields:**
- `queue`: Thread-safe queue for storing messages
- `sender_count`: Number of active senders
- `receiver_count`: Number of active receivers
- `send_ops`: Event notifications for send operations
- `recv_ops`: Event notifications for receive operations

### Sender API

The `Sender<T>` provides methods for sending messages and monitoring channel state.

#### Key Methods

##### `send(msg: T) -> Send<'_, T>`

Sends a message through the channel.

```rust
// For unbounded channels - never blocks
sender.send("Hello").await.unwrap();

// For bounded channels - may block when full
sender.send(42).await.unwrap();
```

**Behavior:**
- **Unbounded**: Always succeeds immediately
- **Bounded**: Blocks when channel is full until space is available

##### `try_send(msg: T) -> Result<(), TrySendError<T>>`

Attempts to send a message without blocking.

```rust
match sender.try_send("Hello") {
    Ok(()) => println!("Message sent immediately"),
    Err(TrySendError::Full(msg)) => println!("Channel full, got message back"),
    Err(TrySendError::Closed(msg)) => println!("Channel closed"),
}
```

##### Channel Information Methods

```rust
// Get channel capacity (None for unbounded)
let capacity = sender.capacity();

// Get current message count
let len = sender.len();

// Get number of active senders
let senders = sender.sender_count();

// Get number of active receivers
let receivers = sender.receiver_count();
```

#### Sender Cloning

Senders can be cloned to create multiple producers:

```rust
let sender2 = sender.clone();
// Both senders can send to the same channel
```

### Receiver API

The `Receiver<T>` provides methods for receiving messages.

#### Key Methods

##### `recv() -> Recv<'_, T>`

Receives a message from the channel.

```rust
let message = receiver.recv().await.unwrap();
println!("Received: {}", message);
```

**Behavior:**
- Blocks until a message is available
- Returns `Err(RecvError)` if all senders are dropped

##### `try_recv() -> Result<T, TryRecvError>`

Attempts to receive a message without blocking.

```rust
match receiver.try_recv() {
    Ok(msg) => println!("Got message: {}", msg),
    Err(TryRecvError::Empty) => println!("No messages available"),
    Err(TryRecvError::Closed) => println!("Channel closed"),
}
```

## Usage Patterns

### Basic Producer-Consumer

```rust
use smol::channel;

smol::block_on(async {
    let (tx, rx) = channel::unbounded();
    
    // Producer task
    smol::spawn(async move {
        for i in 0..10 {
            tx.send(i).await.unwrap();
        }
        // Sender dropped here, closing the channel
    }).detach();
    
    // Consumer task
    while let Ok(msg) = rx.recv().await {
        println!("Received: {}", msg);
    }
});
```

### Multiple Producers

```rust
use smol::channel;
use std::time::Duration;

smol::block_on(async {
    let (tx, rx) = channel::bounded(5);
    
    // Spawn multiple producer tasks
    for i in 0..3 {
        let tx_clone = tx.clone();
        smol::spawn(async move {
            for j in 0..10 {
                tx_clone.send(format!("Producer {} - Message {}", i, j)).await.unwrap();
                smol::Timer::after(Duration::from_millis(100)).await;
            }
        }).detach();
    }
    
    // Drop original sender
    drop(tx);
    
    // Receive all messages
    while let Ok(msg) = rx.recv().await {
        println!("Received: {}", msg);
    }
});
```

### Work Distribution

```rust
use smol::channel;

smol::block_on(async {
    let (work_tx, work_rx) = channel::bounded(10);
    let (result_tx, result_rx) = channel::unbounded();
    
    // Spawn worker tasks
    for worker_id in 0..3 {
        let work_rx = work_rx.clone();
        let result_tx = result_tx.clone();
        
        smol::spawn(async move {
            while let Ok(work_item) = work_rx.recv().await {
                let result = process_work(work_item, worker_id).await;
                result_tx.send(result).await.unwrap();
            }
        }).detach();
    }
    
    // Send work items
    for i in 0..20 {
        work_tx.send(i).await.unwrap();
    }
    drop(work_tx); // Signal no more work
    
    // Collect results
    drop(result_tx); // Drop our copy
    while let Ok(result) = result_rx.recv().await {
        println!("Result: {}", result);
    }
});

async fn process_work(item: i32, worker_id: usize) -> String {
    smol::Timer::after(Duration::from_millis(50)).await;
    format!("Worker {} processed item {}", worker_id, item)
}
```

### Event Broadcasting

```rust
use smol::channel;

smol::block_on(async {
    let (event_tx, _) = channel::unbounded();
    
    // Create multiple subscribers
    let mut subscribers = Vec::new();
    for i in 0..5 {
        let rx = event_tx.subscribe(); // Note: This would need custom implementation
        subscribers.push(smol::spawn(async move {
            while let Ok(event) = rx.recv().await {
                println!("Subscriber {} got event: {}", i, event);
            }
        }));
    }
    
    // Broadcast events
    for event in ["start", "update", "finish"] {
        event_tx.send(event).await.unwrap();
    }
    
    for subscriber in subscribers {
        subscriber.await;
    }
});
```

## Advanced Features

### Channel Monitoring

```rust
use smol::channel;

smol::block_on(async {
    let (tx, rx) = channel::bounded(5);
    
    // Monitor channel state
    println!("Channel capacity: {:?}", tx.capacity());
    println!("Current length: {}", tx.len());
    println!("Senders: {}", tx.sender_count());
    println!("Receivers: {}", rx.receiver_count());
    
    // Send some messages
    for i in 0..3 {
        tx.send(i).await.unwrap();
    }
    
    println!("Length after sending: {}", tx.len());
});
```

### Graceful Shutdown

```rust
use smol::channel;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

smol::block_on(async {
    let (tx, rx) = channel::unbounded();
    let shutdown = Arc::new(AtomicBool::new(false));
    
    // Producer with graceful shutdown
    let shutdown_clone = shutdown.clone();
    let producer = smol::spawn(async move {
        let mut counter = 0;
        while !shutdown_clone.load(Ordering::Relaxed) {
            if tx.send(counter).await.is_err() {
                break; // Channel closed
            }
            counter += 1;
            smol::Timer::after(Duration::from_millis(100)).await;
        }
    });
    
    // Consumer
    let consumer = smol::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            println!("Processed: {}", msg);
            if msg >= 10 {
                break;
            }
        }
    });
    
    consumer.await;
    shutdown.store(true, Ordering::Relaxed);
    producer.await;
});
```

## Error Handling

### Send Errors

```rust
use smol::channel::{TrySendError, SendError};

// Handle try_send errors
match sender.try_send(value) {
    Ok(()) => println!("Sent successfully"),
    Err(TrySendError::Full(value)) => {
        println!("Channel full, retrying...");
        sender.send(value).await.unwrap(); // Block until space available
    },
    Err(TrySendError::Closed(value)) => {
        println!("Channel closed, cannot send");
        // Handle the unreceived value
    }
}

// Handle async send errors
match sender.send(value).await {
    Ok(()) => println!("Sent successfully"),
    Err(SendError(value)) => {
        println!("Channel closed during send");
        // Handle the unreceived value
    }
}
```

### Receive Errors

```rust
use smol::channel::{TryRecvError, RecvError};

// Handle try_recv errors
match receiver.try_recv() {
    Ok(value) => println!("Received: {}", value),
    Err(TryRecvError::Empty) => println!("No messages available"),
    Err(TryRecvError::Closed) => println!("Channel closed"),
}

// Handle async recv errors
match receiver.recv().await {
    Ok(value) => println!("Received: {}", value),
    Err(RecvError) => println!("All senders dropped"),
}
```

## Performance Considerations

### Memory Usage

- **Bounded channels**: Memory usage is predictable and limited
- **Unbounded channels**: Memory grows with pending messages
- **Message size**: Larger messages consume more memory per slot

### Throughput Optimization

```rust
// Batch sending for better throughput
for batch in messages.chunks(100) {
    for msg in batch {
        sender.send(msg.clone()).await.unwrap();
    }
    smol::future::yield_now().await; // Allow other tasks to run
}

// Batch receiving
let mut batch = Vec::with_capacity(100);
while batch.len() < 100 {
    match receiver.try_recv() {
        Ok(msg) => batch.push(msg),
        Err(TryRecvError::Empty) => break,
        Err(TryRecvError::Closed) => return,
    }
}
process_batch(batch).await;
```

### Backpressure Management

```rust
// Monitor queue length to avoid overwhelming consumers
if sender.len() > sender.capacity().unwrap_or(1000) / 2 {
    // Slow down production
    smol::Timer::after(Duration::from_millis(10)).await;
}
```

## Integration Patterns

### With Timers

```rust
use smol::{channel, Timer};
use std::time::Duration;

smol::block_on(async {
    let (tx, rx) = channel::unbounded();
    
    // Periodic message sender
    smol::spawn(async move {
        let mut interval = Timer::interval(Duration::from_secs(1));
        let mut counter = 0;
        
        loop {
            interval.next().await;
            if tx.send(counter).await.is_err() {
                break;
            }
            counter += 1;
        }
    }).detach();
    
    // Process messages with timeout
    loop {
        let timeout = Timer::after(Duration::from_secs(5));
        match smol::future::race(rx.recv(), timeout).await {
            smol::future::Either::Left(Ok(msg)) => {
                println!("Received: {}", msg);
            },
            smol::future::Either::Left(Err(_)) => {
                println!("Channel closed");
                break;
            },
            smol::future::Either::Right(_) => {
                println!("Timeout waiting for message");
                break;
            }
        }
    }
});
```

### With Streams

```rust
use smol::{channel, stream::StreamExt};

smol::block_on(async {
    let (tx, rx) = channel::unbounded();
    
    // Convert receiver to stream
    let stream = smol::stream::unfold(rx, |rx| async move {
        match rx.recv().await {
            Ok(item) => Some((item, rx)),
            Err(_) => None,
        }
    });
    
    // Process stream
    stream
        .map(|x| x * 2)
        .filter(|&x| x > 10)
        .for_each(|x| async move {
            println!("Processed: {}", x);
        })
        .await;
});
```

## Best Practices

1. **Choose the Right Channel Type**:
   - Use bounded channels for backpressure and memory control
   - Use unbounded channels for event broadcasting and fire-and-forget

2. **Handle Closure Properly**:
   - Always handle `RecvError` and `SendError`
   - Drop senders when done to signal completion to receivers

3. **Avoid Deadlocks**:
   - Don't hold both sender and receiver in the same task with bounded channels
   - Use `try_send`/`try_recv` when you can't afford to block

4. **Monitor Performance**:
   - Watch channel length in bounded channels
   - Profile memory usage with unbounded channels

5. **Resource Management**:
   - Clone senders/receivers only when needed
   - Drop unused ends to prevent resource leaks

## Common Pitfalls

1. **Forgotten Drops**: Not dropping senders can cause receivers to wait indefinitely
2. **Bounded Channel Deadlocks**: Circular dependencies with bounded channels
3. **Memory Leaks**: Unbounded channels with faster producers than consumers
4. **Error Ignoring**: Not handling channel closure errors appropriately 
