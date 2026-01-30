use super::*;
use crate::future::block_on;
use std::{future, panic, sync, thread};
static EXECUTOR: sync::LazyLock<Executor> = sync::LazyLock::new(|| {
    for n in 1..=thread::available_parallelism().unwrap().into() {
        thread::spawn(|| {
            loop {
                panic::catch_unwind(|| block_on(EXECUTOR.run(future::pending::<()>()))).ok();
            }
        });
    }
    Executor::new()
});
/// [fn@smol::spawn]
pub fn spawn<T: Send + 'static>(
    future: impl Future<Output = T> + Send + 'static,
) -> async_task::Task<T> {
    EXECUTOR.spawn(future)
}
