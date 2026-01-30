use std::{pin, task};
/// [smol::stream::Stream]
pub trait Stream {
    /// [smol::stream::Stream::Item]
    type Item;
    /// [smol::stream::Stream::poll_next]
    fn poll_next(
        self: pin::Pin<&mut Self>,
        cx: &mut task::Context<'_>,
    ) -> task::Poll<Option<Self::Item>>;
}
