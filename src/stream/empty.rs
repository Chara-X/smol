use super::*;
use std::{marker, pin, task};
/// [smol::stream::empty]
pub fn empty<T>() -> Empty<T> {
    Empty(marker::PhantomData)
}
/// [smol::stream::Empty]
pub struct Empty<T>(marker::PhantomData<T>);
impl<T> Stream for Empty<T> {
    type Item = T;
    fn poll_next(
        self: pin::Pin<&mut Self>,
        cx: &mut task::Context<'_>,
    ) -> task::Poll<Option<Self::Item>> {
        task::Poll::Ready(None)
    }
}
impl<T> Unpin for Empty<T> {}
