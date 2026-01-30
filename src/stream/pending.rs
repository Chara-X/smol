use super::*;
use std::{marker, pin, task};
/// [smol::stream::pending]
pub fn pending<T>() -> Pending<T> {
    Pending(marker::PhantomData)
}
/// [smol::stream::Pending]
pub struct Pending<T>(marker::PhantomData<T>);
impl<T> Stream for Pending<T> {
    type Item = T;
    fn poll_next(
        self: pin::Pin<&mut Self>,
        cx: &mut task::Context<'_>,
    ) -> task::Poll<Option<Self::Item>> {
        task::Poll::Pending
    }
}
