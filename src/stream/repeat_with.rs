use super::*;
use std::{pin, task};
/// [smol::stream::repeat_with]
pub fn repeat_with<T, F>(repeater: F) -> RepeatWith<F>
where
    F: FnMut() -> T,
{
    RepeatWith { f: repeater }
}
/// [smol::stream::RepeatWith]
pub struct RepeatWith<F> {
    f: F,
}
impl<T, F> Stream for RepeatWith<F>
where
    F: FnMut() -> T,
{
    type Item = T;
    fn poll_next(
        mut self: pin::Pin<&mut Self>,
        cx: &mut task::Context<'_>,
    ) -> task::Poll<Option<Self::Item>> {
        task::Poll::Ready(Some((self.f)()))
    }
}
impl<F> Unpin for RepeatWith<F> {}
