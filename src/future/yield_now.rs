use std::{pin, task};
/// [smol::future::yield_now]
pub fn yield_now() -> YieldNow {
    YieldNow { yielded: false }
}
/// [smol::future::YieldNow]
pub struct YieldNow {
    yielded: bool,
}
impl Future for YieldNow {
    type Output = ();
    fn poll(mut self: pin::Pin<&mut Self>, cx: &mut task::Context<'_>) -> task::Poll<Self::Output> {
        if !self.yielded {
            self.yielded = true;
            cx.waker().wake_by_ref();
            task::Poll::Pending
        } else {
            task::Poll::Ready(())
        }
    }
}
