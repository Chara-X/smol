use std::{pin, task};
/// [smol::future::block_on]
pub fn block_on<T>(future: impl Future<Output = T>) -> T {
    let mut future = pin::pin!(future);
    let parker = parking::Parker::new();
    let waker = task::Waker::from(parker.unparker());
    let cx = &mut task::Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(cx) {
            task::Poll::Ready(output) => return output,
            task::Poll::Pending => parker.park(),
        }
    }
}
