use crate::future::FutureExt as _;
use std::{future, sync, task};
/// [smol::Executor]
pub struct Executor {
    queue: concurrent_queue::ConcurrentQueue<async_task::Runnable>,
    wakers: sync::Mutex<Vec<task::Waker>>,
}
impl Executor {
    /// [smol::Executor::new]
    pub fn new() -> Executor {
        Executor {
            queue: concurrent_queue::ConcurrentQueue::unbounded(),
            wakers: sync::Mutex::new(vec![]),
        }
    }
    /// [smol::Executor::spawn]
    pub fn spawn<T>(&self, future: impl Future<Output = T> + Send) -> async_task::Task<T>
    where
        T: Send,
    {
        let (runnable, task) = unsafe {
            async_task::spawn_unchecked(future, move |runnable| {
                self.queue.push(runnable).unwrap();
                if let Some(waker) = self.wakers.lock().unwrap().pop() {
                    waker.wake();
                }
            })
        };
        runnable.schedule();
        task
    }
    /// [smol::Executor::tick]
    pub fn tick(&self) -> impl Future<Output = ()> {
        future::poll_fn(move |cx| match self.queue.pop().ok() {
            Some(r) => {
                r.run();
                task::Poll::Ready(())
            }
            None => {
                self.wakers.lock().unwrap().push(cx.waker().clone());
                task::Poll::Pending
            }
        })
    }
    /// [smol::Executor::run]
    pub async fn run<T>(&self, future: impl Future<Output = T>) -> T {
        future
            .or(async {
                loop {
                    self.tick().await;
                }
            })
            .await
    }
}
impl Drop for Executor {
    fn drop(&mut self) {
        for waker in self.wakers.lock().unwrap().drain(..) {
            waker.wake();
        }
    }
}
