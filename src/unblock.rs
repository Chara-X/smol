use std::{collections, panic, sync, thread};
static EXECUTOR: sync::LazyLock<Executor> = sync::LazyLock::new(|| {
    for _ in 0..thread::available_parallelism().unwrap().into() {
        thread::spawn(move || {
            let mut queue = EXECUTOR.queue.lock().unwrap();
            loop {
                while let Some(runnable) = queue.pop_front() {
                    drop(queue);
                    panic::catch_unwind(|| runnable.run()).ok();
                    queue = EXECUTOR.queue.lock().unwrap();
                }
                let lock = EXECUTOR.cvar.wait(queue).unwrap();
                queue = lock;
            }
        });
    }
    Executor {
        queue: sync::Mutex::new(collections::VecDeque::new()),
        cvar: sync::Condvar::new(),
    }
});
/// [smol::unblock]
pub fn unblock<T, F>(future: F) -> async_task::Task<T>
where
    F: Future<Output = T> + Send + 'static,
    T: Send + 'static,
{
    let (runnable, task) = async_task::spawn(future, |runnable| {
        let mut queue = EXECUTOR.queue.lock().unwrap();
        queue.push_back(runnable);
        EXECUTOR.cvar.notify_one();
    });
    runnable.schedule();
    task
}
struct Executor {
    queue: sync::Mutex<collections::VecDeque<async_task::Runnable>>,
    cvar: sync::Condvar,
}
