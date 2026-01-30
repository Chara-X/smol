use super::*;
use std::{pin, task};
/// [smol::stream::poll_fn]
pub fn poll_fn<T, F>(f: F) -> PollFn<F>
where
    F: FnMut(&mut task::Context<'_>) -> task::Poll<Option<T>>,
{
    PollFn { f }
}
/// [smol::stream::PollFn]
pub struct PollFn<F> {
    f: F,
}
impl<T, F> Stream for PollFn<F>
where
    F: FnMut(&mut task::Context<'_>) -> task::Poll<Option<T>>,
{
    type Item = T;
    fn poll_next(
        mut self: pin::Pin<&mut Self>,
        cx: &mut task::Context<'_>,
    ) -> task::Poll<Option<Self::Item>> {
        (self.f)(cx)
    }
}
impl<F> Unpin for PollFn<F> {}
