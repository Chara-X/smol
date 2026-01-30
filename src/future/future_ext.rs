use std::{any, panic, pin, task};
/// [smol::future::FutureExt]
pub trait FutureExt: Future {
    /// [smol::future::FutureExt::poll]
    fn poll(&mut self, cx: &mut task::Context<'_>) -> task::Poll<Self::Output>
    where
        Self: Unpin,
    {
        pin::Pin::new(self).poll(cx)
    }
    /// [smol::future::FutureExt::or]
    fn or<F>(self, other: F) -> Or<Self, F>
    where
        Self: Sized,
        F: Future<Output = Self::Output>,
    {
        Or {
            future1: self,
            future2: other,
        }
    }
    /// [smol::future::FutureExt::race]
    fn race<F>(self, other: F) -> Race<Self, F>
    where
        Self: Sized,
        F: Future<Output = Self::Output>,
    {
        Race {
            future1: self,
            future2: other,
            rng: fastrand::Rng::new(),
        }
    }
    /// [smol::future::FutureExt::catch_unwind]
    fn catch_unwind(self) -> CatchUnwind<Self>
    where
        Self: Sized + panic::UnwindSafe,
    {
        CatchUnwind { future: self }
    }
    /// [smol::future::FutureExt::boxed]
    fn boxed<'a>(self) -> pin::Pin<Box<dyn Future<Output = Self::Output> + Send + 'a>>
    where
        Self: Sized + Send + 'a,
    {
        Box::pin(self)
    }
    /// [smol::future::FutureExt::boxed_local]
    fn boxed_local<'a>(self) -> pin::Pin<Box<dyn Future<Output = Self::Output> + 'a>>
    where
        Self: Sized + 'a,
    {
        Box::pin(self)
    }
}
pin_project_lite::pin_project! {
    /// [smol::future::Or]
    pub struct Or<F1, F2> {
        #[pin]
        future1: F1,
        #[pin]
        future2: F2,
    }
}
impl<T, F1, F2> Future for Or<F1, F2>
where
    F1: Future<Output = T>,
    F2: Future<Output = T>,
{
    type Output = T;
    fn poll(self: pin::Pin<&mut Self>, cx: &mut task::Context<'_>) -> task::Poll<Self::Output> {
        let this = self.project();
        if let task::Poll::Ready(t) = this.future1.poll(cx) {
            return task::Poll::Ready(t);
        }
        if let task::Poll::Ready(t) = this.future2.poll(cx) {
            return task::Poll::Ready(t);
        }
        task::Poll::Pending
    }
}
pin_project_lite::pin_project! {
    /// [smol::future::Race]
    pub struct Race<F1, F2> {
        #[pin]
        future1: F1,
        #[pin]
        future2: F2,
        rng: fastrand::Rng,
    }
}
impl<T, F1, F2> Future for Race<F1, F2>
where
    F1: Future<Output = T>,
    F2: Future<Output = T>,
{
    type Output = T;
    fn poll(self: pin::Pin<&mut Self>, cx: &mut task::Context<'_>) -> task::Poll<Self::Output> {
        let this = self.project();
        if this.rng.bool() {
            if let task::Poll::Ready(t) = this.future1.poll(cx) {
                return task::Poll::Ready(t);
            }
            if let task::Poll::Ready(t) = this.future2.poll(cx) {
                return task::Poll::Ready(t);
            }
        } else {
            if let task::Poll::Ready(t) = this.future2.poll(cx) {
                return task::Poll::Ready(t);
            }
            if let task::Poll::Ready(t) = this.future1.poll(cx) {
                return task::Poll::Ready(t);
            }
        }
        task::Poll::Pending
    }
}
pin_project_lite::pin_project! {
    /// [smol::future::CatchUnwind]
    pub struct CatchUnwind<F> {
        #[pin]
        future: F,
    }
}
impl<F> Future for CatchUnwind<F>
where
    F: Future + panic::UnwindSafe,
{
    type Output = Result<<F as Future>::Output, Box<dyn any::Any + Send>>;
    fn poll(self: pin::Pin<&mut Self>, cx: &mut task::Context<'_>) -> task::Poll<Self::Output> {
        let this = self.project();
        panic::catch_unwind(panic::AssertUnwindSafe(|| this.future.poll(cx)))?.map(Ok)
    }
}
impl<F> FutureExt for F where F: Future + ?Sized {}
