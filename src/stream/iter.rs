use super::*;
use std::{pin, task};
/// [smol::stream::iter]
pub fn iter<I>(iter: I) -> Iter<<I as IntoIterator>::IntoIter>
where
    I: IntoIterator,
{
    Iter {
        iter: iter.into_iter(),
    }
}
/// [smol::stream::Iter]
pub struct Iter<I> {
    iter: I,
}
impl<I> Stream for Iter<I>
where
    I: Iterator,
{
    type Item = <I as Iterator>::Item;
    fn poll_next(
        mut self: pin::Pin<&mut Self>,
        cx: &mut task::Context<'_>,
    ) -> task::Poll<Option<Self::Item>> {
        task::Poll::Ready(self.iter.next())
    }
}
impl<I> Unpin for Iter<I> {}
