use std::{pin, task};
/// [smol::future::zip]
pub fn zip<F1, F2>(future1: F1, future2: F2) -> Zip<F1, F2>
where
    F1: Future,
    F2: Future,
{
    Zip {
        future1,
        output1: None,
        future2,
        output2: None,
    }
}
pin_project_lite::pin_project! {
    /// [smol::future::Zip]
    pub struct Zip<F1, F2>
    where
        F1: Future,
        F2: Future,
    {
        #[pin]
        future1: F1,
        output1: Option<F1::Output>,
        #[pin]
        future2: F2,
        output2: Option<F2::Output>,
    }
}
impl<F1, F2> Future for Zip<F1, F2>
where
    F1: Future,
    F2: Future,
{
    type Output = (<F1 as Future>::Output, <F2 as Future>::Output);
    fn poll(self: pin::Pin<&mut Self>, cx: &mut task::Context<'_>) -> task::Poll<Self::Output> {
        let this = self.project();
        if this.output1.is_none() {
            if let task::Poll::Ready(out) = this.future1.poll(cx) {
                *this.output1 = Some(out);
            }
        }
        if this.output2.is_none() {
            if let task::Poll::Ready(out) = this.future2.poll(cx) {
                *this.output2 = Some(out);
            }
        }
        match (&this.output1, &this.output2) {
            (Some(out1), Some(out2)) => {
                task::Poll::Ready((this.output1.take().unwrap(), this.output2.take().unwrap()))
            }
            _ => task::Poll::Pending,
        }
    }
}
