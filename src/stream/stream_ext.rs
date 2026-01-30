use super::*;
use std::{pin, task};
/// [smol::stream::StreamExt]
pub trait StreamExt: Stream {
    /// [smol::stream::StreamExt::poll_next]
    fn poll_next(&mut self, cx: &mut task::Context<'_>) -> task::Poll<Option<Self::Item>>
    where
        Self: Unpin,
    {
        pin::Pin::new(&mut *self).poll_next(cx)
    }
    /// [smol::stream::StreamExt::next]
    fn next(&mut self) -> NextFuture<'_, Self>
    where
        Self: Unpin,
    {
        NextFuture { stream: self }
    }
    /// [smol::stream::StreamExt::count]
    fn count(self) -> CountFuture<Self>
    where
        Self: Sized,
    {
        CountFuture {
            stream: self,
            count: 0,
        }
    }
}
impl<S> StreamExt for S where S: Stream + ?Sized {}
/// [smol::stream::NextFuture]
pub struct NextFuture<'a, St>
where
    St: ?Sized,
{
    stream: &'a mut St,
}
impl<St> Future for NextFuture<'_, St>
where
    St: Stream + Unpin + ?Sized,
{
    type Output = Option<<St as Stream>::Item>;
    fn poll(mut self: pin::Pin<&mut Self>, cx: &mut task::Context<'_>) -> task::Poll<Self::Output> {
        self.stream.poll_next(cx)
    }
}
pin_project_lite::pin_project! {
    /// [smol::stream::CountFuture]
    pub struct CountFuture<S: ?Sized> {
        count: usize,
        #[pin]
        stream: S,
    }
}
impl<S> Future for CountFuture<S>
where
    S: Stream + ?Sized,
{
    type Output = usize;
    fn poll(mut self: pin::Pin<&mut Self>, cx: &mut task::Context<'_>) -> task::Poll<Self::Output> {
        loop {
            match task::ready!(self.as_mut().project().stream.poll_next(cx)) {
                None => return task::Poll::Ready(self.count),
                Some(_) => *self.as_mut().project().count += 1,
            }
        }
    }
}
