use super::*;
use std::{pin, task};
/// [smol::stream::once]
pub fn once<T>(t: T) -> Once<T> {
    Once { value: Some(t) }
}
pin_project_lite::pin_project! {
    /// [smol::stream::Once]
    pub struct Once<T> {
        value: Option<T>,
    }
}
impl<T> Stream for Once<T> {
    type Item = T;
    fn poll_next(
        self: pin::Pin<&mut Self>,
        cx: &mut task::Context<'_>,
    ) -> task::Poll<Option<Self::Item>> {
        task::Poll::Ready(self.project().value.take())
    }
}
