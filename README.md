# smol

## Example

```rust
use smol::{channel, future};
use std::time;
fn main() {
    future::block_on(async {
        let (tx, rx) = channel::unbounded();
        let tx_clone = tx.clone();
        smol::spawn(async move {
            loop {
                tx_clone.send("A").await.unwrap();
                smol::Timer::after(time::Duration::from_secs(1)).await;
            }
        })
        .detach();
        let tx_clone = tx.clone();
        smol::spawn(async move {
            loop {
                tx_clone.send("B").await.unwrap();
                smol::Timer::after(time::Duration::from_secs(1)).await;
            }
        })
        .detach();
        smol::spawn(async move {
            loop {
                let msg = rx.recv().await.unwrap();
                println!("{}", msg);
            }
        })
        .await
    });
}
```
