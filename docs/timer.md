# Timer Documentation

The timer module provides efficient async timing functionality for the smol runtime, enabling tasks to wait for specific durations or schedule periodic operations.

## Overview

The smol timer system is built around a reactor-based architecture that uses a background thread to manage timer events efficiently. It integrates with the system's polling mechanism to provide accurate timing with minimal overhead.

## Architecture

```mermaid
graph TD
    A[Timer::after] --> B[Timer Future]
    B --> C[Register with Reactor]
    C --> D[Background Poller Thread]
    D --> E[System Poll]
    E --> F[Timer Ready?]
    F -->|No| E
    F -->|Yes| G[Wake Timer]
    G --> H[Future Completes]
```

## Core Components

### Timer Struct

```rust
pub struct Timer {
    waker: Option<task::Waker>,
    when: Option<time::Instant>,
    period: time::Duration,
}
```

**Fields:**
- `waker`: The waker to notify when timer fires
- `when`: The target time for the timer to fire
- `period`: For interval timers, the repeat period

### Reactor System

```rust
struct Reactor {
    poller: polling::Poller,
    timers: sync::Mutex<collections::BTreeMap<time::Instant, task::Waker>>,
}
```

**Components:**
- `poller`: System polling interface for efficient waiting
- `timers`: Ordered map of timer fire times to their wakers

## Timer Types

### One-Shot Timers

One-shot timers fire once after a specified duration.

```rust
use smol::Timer;
use std::time::Duration;

// Wait for 1 second
Timer::after(Duration::from_secs(1)).await;
```

### Interval Timers

Interval timers fire repeatedly at regular intervals.

```rust
use smol::Timer;
use std::time::Duration;

let mut interval = Timer::interval(Duration::from_millis(500));
loop {
    interval.next().await;
    println!("Tick!");
}
```

### Never-Firing Timers

Special timers that never fire, useful for conditional timing.

```rust
let timer = Timer::never();
// This will wait forever
timer.await;
```

## Core Methods

### `Timer::after(duration: Duration) -> Timer`

Creates a one-shot timer that fires after the specified duration.

```rust
use std::time::Duration;

// Wait for 2 seconds
Timer::after(Duration::from_secs(2)).await;

// Wait for 100 milliseconds
Timer::after(Duration::from_millis(100)).await;
```

### `Timer::interval(duration: Duration) -> Interval`

Creates an interval timer that fires repeatedly.

```rust
let mut interval = Timer::interval(Duration::from_secs(1));

for i in 0..5 {
    interval.next().await;
    println!("Interval tick {}", i);
}
```

### `Timer::never() -> Timer`

Creates a timer that never fires.

```rust
// Useful for conditional timing
let timer = if should_timeout {
    Timer::after(Duration::from_secs(30))
} else {
    Timer::never()
};

timer.await; // Will wait 30 seconds or forever
```

## Usage Patterns

### Basic Delays

```rust
use smol::Timer;
use std::time::Duration;

smol::block_on(async {
    println!("Starting...");
    Timer::after(Duration::from_secs(1)).await;
    println!("1 second later");
    Timer::after(Duration::from_millis(500)).await;
    println!("Another 500ms later");
});
```

### Periodic Tasks

```rust
use smol::Timer;
use std::time::Duration;

smol::block_on(async {
    let mut interval = Timer::interval(Duration::from_secs(2));
    let mut count = 0;
    
    loop {
        interval.next().await;
        count += 1;
        println!("Periodic task execution #{}", count);
        
        if count >= 5 {
            break;
        }
    }
});
```

### Timeout Operations

```rust
use smol::{Timer, future};
use std::time::Duration;

smol::block_on(async {
    let operation = async {
        // Simulate long-running operation
        Timer::after(Duration::from_secs(3)).await;
        "Operation completed"
    };
    
    let timeout = Timer::after(Duration::from_secs(2));
    
    match future::race(operation, timeout).await {
        future::Either::Left(result) => println!("Got result: {}", result),
        future::Either::Right(_) => println!("Operation timed out"),
    }
});
```

### Rate Limiting

```rust
use smol::Timer;
use std::time::{Duration, Instant};

smol::block_on(async {
    let rate_limit = Duration::from_millis(100); // Max 10 operations per second
    let mut last_operation = Instant::now();
    
    for i in 0..20 {
        let elapsed = last_operation.elapsed();
        if elapsed < rate_limit {
            Timer::after(rate_limit - elapsed).await;
        }
        
        println!("Operation {}", i);
        last_operation = Instant::now();
    }
});
```

### Heartbeat Systems

```rust
use smol::{Timer, channel};
use std::time::Duration;

smol::block_on(async {
    let (heartbeat_tx, heartbeat_rx) = channel::unbounded();
    
    // Heartbeat sender
    smol::spawn(async move {
        let mut interval = Timer::interval(Duration::from_secs(1));
        loop {
            interval.next().await;
            if heartbeat_tx.send("heartbeat").await.is_err() {
                break;
            }
        }
    }).detach();
    
    // Heartbeat monitor
    smol::spawn(async move {
        loop {
            let timeout = Timer::after(Duration::from_secs(5));
            match smol::future::race(heartbeat_rx.recv(), timeout).await {
                smol::future::Either::Left(Ok(_)) => {
                    println!("Heartbeat received");
                },
                smol::future::Either::Left(Err(_)) => {
                    println!("Heartbeat channel closed");
                    break;
                },
                smol::future::Either::Right(_) => {
                    println!("Heartbeat timeout!");
                    break;
                }
            }
        }
    }).await;
});
```

## Advanced Features

### Timer Precision

```rust
use smol::Timer;
use std::time::{Duration, Instant};

smol::block_on(async {
    let start = Instant::now();
    Timer::after(Duration::from_millis(100)).await;
    let elapsed = start.elapsed();
    
    println!("Requested: 100ms, Actual: {:?}", elapsed);
    // Typically within a few milliseconds of the target
});
```

### Combining Timers

```rust
use smol::{Timer, future};
use std::time::Duration;

smol::block_on(async {
    let timer1 = Timer::after(Duration::from_secs(1));
    let timer2 = Timer::after(Duration::from_secs(2));
    let timer3 = Timer::after(Duration::from_secs(3));
    
    // Wait for first timer to fire
    future::race3(timer1, timer2, timer3).await;
    println!("First timer fired");
    
    // Wait for all timers
    future::join3(
        Timer::after(Duration::from_secs(1)),
        Timer::after(Duration::from_secs(1)),
        Timer::after(Duration::from_secs(1))
    ).await;
    println!("All timers completed");
});
```

### Conditional Timing

```rust
use smol::Timer;
use std::time::Duration;

async fn conditional_delay(should_delay: bool, duration: Duration) {
    if should_delay {
        Timer::after(duration).await;
    } else {
        Timer::never().await; // Never completes
    }
}

smol::block_on(async {
    // This will wait 1 second
    conditional_delay(true, Duration::from_secs(1)).await;
    
    // This would wait forever (but we won't await it)
    let _forever = conditional_delay(false, Duration::from_secs(1));
});
```

## Performance Characteristics

### Efficiency

- **Single Background Thread**: All timers share one polling thread
- **BTreeMap Storage**: Efficient insertion and lookup by time
- **System Integration**: Uses OS polling for accurate timing
- **Minimal Overhead**: Low cost per timer registration

### Accuracy

```rust
use smol::Timer;
use std::time::{Duration, Instant};

smol::block_on(async {
    let durations = [1, 10, 100, 1000]; // milliseconds
    
    for &ms in &durations {
        let target = Duration::from_millis(ms);
        let start = Instant::now();
        Timer::after(target).await;
        let actual = start.elapsed();
        
        let error = if actual > target {
            actual - target
        } else {
            target - actual
        };
        
        println!("Target: {:?}, Actual: {:?}, Error: {:?}", 
                 target, actual, error);
    }
});
```

### Scalability

```rust
use smol::Timer;
use std::time::{Duration, Instant};

smol::block_on(async {
    let start = Instant::now();
    
    // Create many concurrent timers
    let timers: Vec<_> = (0..1000).map(|i| {
        smol::spawn(async move {
            Timer::after(Duration::from_millis(i % 100)).await;
            i
        })
    }).collect();
    
    let results: Vec<_> = future::join_all(timers).await;
    println!("Completed {} timers in {:?}", results.len(), start.elapsed());
});
```

## Integration Patterns

### With Channels

```rust
use smol::{Timer, channel};
use std::time::Duration;

smol::block_on(async {
    let (tx, rx) = channel::bounded(1);
    
    // Producer with timing
    smol::spawn(async move {
        for i in 0..10 {
            Timer::after(Duration::from_millis(200)).await;
            if tx.send(i).await.is_err() {
                break;
            }
        }
    }).detach();
    
    // Consumer with timeout
    while let Ok(msg) = rx.recv().await {
        println!("Received: {}", msg);
        
        // Process with timeout
        let timeout = Timer::after(Duration::from_millis(100));
        let processing = async {
            // Simulate processing
            Timer::after(Duration::from_millis(50)).await;
            "processed"
        };
        
        match future::race(processing, timeout).await {
            future::Either::Left(result) => println!("Processed: {}", result),
            future::Either::Right(_) => println!("Processing timeout"),
        }
    }
});
```

### With I/O Operations

```rust
use smol::Timer;
use std::time::Duration;

async fn read_with_timeout() -> Result<String, &'static str> {
    let read_operation = async {
        // Simulate I/O operation
        Timer::after(Duration::from_millis(800)).await;
        "data".to_string()
    };
    
    let timeout = Timer::after(Duration::from_secs(1));
    
    match future::race(read_operation, timeout).await {
        future::Either::Left(data) => Ok(data),
        future::Either::Right(_) => Err("timeout"),
    }
}

smol::block_on(async {
    match read_with_timeout().await {
        Ok(data) => println!("Read: {}", data),
        Err(e) => println!("Error: {}", e),
    }
});
```

### With Retry Logic

```rust
use smol::Timer;
use std::time::Duration;

async fn retry_with_backoff<F, T, E>(
    mut operation: F,
    max_retries: usize,
    initial_delay: Duration,
) -> Result<T, E>
where
    F: FnMut() -> Result<T, E>,
{
    let mut delay = initial_delay;
    
    for attempt in 0..max_retries {
        match operation() {
            Ok(result) => return Ok(result),
            Err(e) => {
                if attempt == max_retries - 1 {
                    return Err(e);
                }
                
                println!("Attempt {} failed, retrying in {:?}", attempt + 1, delay);
                Timer::after(delay).await;
                delay *= 2; // Exponential backoff
            }
        }
    }
    
    unreachable!()
}

smol::block_on(async {
    let mut attempts = 0;
    let result = retry_with_backoff(
        || {
            attempts += 1;
            if attempts < 3 {
                Err("simulated failure")
            } else {
                Ok("success")
            }
        },
        5,
        Duration::from_millis(100),
    ).await;
    
    println!("Result: {:?}", result);
});
```

## Error Handling

Timers in smol are generally infallible, but there are some considerations:

### Timer Cancellation

```rust
use smol::{Timer, future};
use std::time::Duration;

smol::block_on(async {
    let timer = Timer::after(Duration::from_secs(5));
    let cancel_signal = async {
        Timer::after(Duration::from_secs(1)).await;
        "cancelled"
    };
    
    match future::race(timer, cancel_signal).await {
        future::Either::Left(_) => println!("Timer completed"),
        future::Either::Right(msg) => println!("Timer {}", msg),
    }
});
```

### Resource Cleanup

```rust
use smol::Timer;
use std::time::Duration;

smol::block_on(async {
    // Timers are automatically cleaned up when dropped
    {
        let _timer = Timer::after(Duration::from_secs(10));
        // Timer is cancelled when it goes out of scope
    }
    
    println!("Timer was cancelled");
});
```

## Best Practices

1. **Use Appropriate Precision**: Don't use microsecond precision for delays that don't require it
2. **Prefer Intervals for Periodic Tasks**: Use `Timer::interval` instead of looping with `Timer::after`
3. **Handle Timeouts Gracefully**: Always have a fallback plan when operations time out
4. **Avoid Busy Waiting**: Use timers instead of polling in tight loops
5. **Consider System Load**: Timer accuracy may vary under heavy system load

## Common Patterns

### Debouncing

```rust
use smol::{Timer, channel};
use std::time::{Duration, Instant};

smol::block_on(async {
    let (input_tx, input_rx) = channel::unbounded();
    let (output_tx, output_rx) = channel::unbounded();
    
    // Debounce input events
    smol::spawn(async move {
        let mut last_event: Option<Instant> = None;
        let debounce_duration = Duration::from_millis(300);
        
        while let Ok(event) = input_rx.recv().await {
            last_event = Some(Instant::now());
            
            // Wait for debounce period
            Timer::after(debounce_duration).await;
            
            // Check if we're still the latest event
            if let Some(last) = last_event {
                if last.elapsed() >= debounce_duration {
                    output_tx.send(event).await.unwrap();
                }
            }
        }
    }).detach();
    
    // Send rapid events
    for i in 0..10 {
        input_tx.send(format!("event {}", i)).await.unwrap();
        Timer::after(Duration::from_millis(50)).await;
    }
    
    // Only the last event should be debounced
    drop(input_tx);
    while let Ok(event) = output_rx.recv().await {
        println!("Debounced: {}", event);
    }
});
```

### Watchdog Timer

```rust
use smol::{Timer, channel};
use std::time::Duration;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

smol::block_on(async {
    let watchdog_reset = Arc::new(AtomicBool::new(false));
    let reset_clone = watchdog_reset.clone();
    
    // Watchdog timer
    let watchdog = smol::spawn(async move {
        loop {
            Timer::after(Duration::from_secs(5)).await;
            
            if !reset_clone.swap(false, Ordering::Relaxed) {
                println!("Watchdog timeout! System appears hung.");
                break;
            }
        }
    });
    
    // Main task that should reset watchdog
    let main_task = smol::spawn(async move {
        for i in 0..10 {
            // Simulate work
            Timer::after(Duration::from_secs(1)).await;
            
            // Reset watchdog
            watchdog_reset.store(true, Ordering::Relaxed);
            println!("Work iteration {} completed", i);
        }
    });
    
    main_task.await;
    watchdog.cancel().await;
});
``` 
