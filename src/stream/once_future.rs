use super::*;
use std::{pin, task};
/// [smol::stream::once_future]
pub fn once_future<F>(future: F) -> OnceFuture<F>
where
    F: Future,
{
    OnceFuture {
        future: Some(future),
    }
}
pin_project_lite::pin_project! {
    /// [smol::stream::OnceFuture]
    pub struct OnceFuture<F> {
        #[pin]
        future: Option<F>,
    }
}
impl<F> Stream for OnceFuture<F>
where
    F: Future,
{
    type Item = <F as Future>::Output;
    fn poll_next(
        self: pin::Pin<&mut Self>,
        cx: &mut task::Context<'_>,
    ) -> task::Poll<Option<Self::Item>> {
        let mut this = self.project();
        match this.future.as_mut().as_pin_mut().map(|f| f.poll(cx)) {
            Some(task::Poll::Ready(t)) => {
                this.future.set(None);
                task::Poll::Ready(Some(t))
            }
            Some(task::Poll::Pending) => task::Poll::Pending,
            None => task::Poll::Ready(None),
        }
    }
}
