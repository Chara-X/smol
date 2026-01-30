use super::*;
use std::{pin, task};
/// [smol::stream::unfold]
pub fn unfold<T, F, Fut, Item>(seed: T, f: F) -> Unfold<T, F, Fut>
where
    F: FnMut(T) -> Fut,
    Fut: Future<Output = Option<(Item, T)>>,
{
    Unfold {
        f,
        state: Some(seed),
        fut: None,
    }
}
pin_project_lite::pin_project! {
    /// [smol::stream::Unfold]
    pub struct Unfold<T, F, Fut> {
        f: F,
        state: Option<T>,
        #[pin]
        fut: Option<Fut>,
    }
}
impl<T, F, Fut, Item> Stream for Unfold<T, F, Fut>
where
    F: FnMut(T) -> Fut,
    Fut: Future<Output = Option<(Item, T)>>,
{
    type Item = Item;
    fn poll_next(
        self: pin::Pin<&mut Self>,
        cx: &mut task::Context<'_>,
    ) -> task::Poll<Option<Self::Item>> {
        let mut this = self.project();
        if let Some(state) = this.state.take() {
            this.fut.set(Some((this.f)(state)));
        }
        let step = task::ready!(this.fut.as_mut().as_pin_mut().unwrap().poll(cx));
        this.fut.set(None);
        if let Some((item, next_state)) = step {
            *this.state = Some(next_state);
            task::Poll::Ready(Some(item))
        } else {
            task::Poll::Ready(None)
        }
    }
}
