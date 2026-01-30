use super::*;
use std::{pin, task};
/// [smol::stream::repeat]
pub fn repeat<T>(item: T) -> Repeat<T>
where
    T: Clone,
{
    Repeat { item }
}
/// [smol::stream::Repeat]
pub struct Repeat<T> {
    item: T,
}
impl<T> Stream for Repeat<T>
where
    T: Clone,
{
    type Item = T;
    fn poll_next(
        self: pin::Pin<&mut Self>,
        cx: &mut task::Context<'_>,
    ) -> task::Poll<Option<Self::Item>> {
        task::Poll::Ready(Some(self.item.clone()))
    }
}
