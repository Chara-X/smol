//! [smol::channel]
use smol::channel;
use std::{
    pin,
    sync::{self, atomic},
    task,
};
/// [smol::channel::bounded]
pub fn bounded<T>(cap: usize) -> (Sender<T>, Receiver<T>) {
    let channel = sync::Arc::new(Channel {
        queue: concurrent_queue::ConcurrentQueue::bounded(cap),
        sender_count: atomic::AtomicUsize::new(1),
        receiver_count: atomic::AtomicUsize::new(1),
        send_ops: event_listener::Event::new(),
        recv_ops: event_listener::Event::new(),
    });
    (Sender(channel.clone()), Receiver(channel))
}
/// [smol::channel::unbounded]
pub fn unbounded<T>() -> (Sender<T>, Receiver<T>) {
    let channel = sync::Arc::new(Channel {
        queue: concurrent_queue::ConcurrentQueue::unbounded(),
        sender_count: atomic::AtomicUsize::new(1),
        receiver_count: atomic::AtomicUsize::new(1),
        send_ops: event_listener::Event::new(),
        recv_ops: event_listener::Event::new(),
    });
    (Sender(channel.clone()), Receiver(channel))
}
/// [channel::Sender]
pub struct Sender<T>(sync::Arc<Channel<T>>);
impl<T> Sender<T> {
    /// [channel::Sender::capacity]
    pub fn capacity(&self) -> Option<usize> {
        self.0.queue.capacity()
    }
    /// [channel::Sender::len]
    pub fn len(&self) -> usize {
        self.0.queue.len()
    }
    /// [channel::Sender::sender_count]
    pub fn sender_count(&self) -> usize {
        self.0.sender_count.load(atomic::Ordering::SeqCst)
    }
    /// [channel::Sender::receiver_count]
    pub fn receiver_count(&self) -> usize {
        self.0.receiver_count.load(atomic::Ordering::SeqCst)
    }
    /// [channel::Sender::send]
    pub fn send(&self, msg: T) -> Send<'_, T> {
        Send {
            sender: self,
            msg: Some(msg),
            listener: self.0.send_ops.listen(),
        }
    }
    /// [channel::Sender::close]
    pub fn close(&self) -> bool {
        self.0.close()
    }
    /// [channel::Sender::downgrade]
    pub fn downgrade(&self) -> WeakSender<T> {
        WeakSender(self.0.clone())
    }
}
impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        if self.0.sender_count.fetch_sub(1, atomic::Ordering::AcqRel) == 1 {
            self.0.close();
        }
    }
}
pin_project_lite::pin_project! {
    /// [channel::Send]
    pub struct Send<'a, T> {
        sender: &'a Sender<T>,
        msg: Option<T>,
        listener: event_listener::EventListener,
    }
}
impl<T> Future for Send<'_, T> {
    type Output = Result<(), channel::SendError<T>>;
    fn poll(self: pin::Pin<&mut Self>, cx: &mut task::Context<'_>) -> task::Poll<Self::Output> {
        let this = self.project();
        loop {
            match this.sender.0.queue.push(this.msg.take().unwrap()) {
                Ok(()) => {
                    this.sender.0.recv_ops.notify_additional(1);
                    return task::Poll::Ready(Ok(()));
                }
                Err(concurrent_queue::PushError::Full(msg)) => *this.msg = Some(msg),
                Err(concurrent_queue::PushError::Closed(msg)) => {
                    return task::Poll::Ready(Err(channel::SendError(msg)));
                }
            }
            task::ready!(pin::Pin::new(&mut *this.listener).poll(cx))
        }
    }
}
/// [channel::WeakSender]
pub struct WeakSender<T>(sync::Arc<Channel<T>>);
impl<T> WeakSender<T> {
    /// [channel::WeakSender::upgrade]
    pub fn upgrade(&self) -> Option<Sender<T>> {
        if self.0.queue.is_closed() {
            return None;
        }
        match self.0.sender_count.fetch_update(
            atomic::Ordering::Relaxed,
            atomic::Ordering::Relaxed,
            |count| if count != 0 { Some(count + 1) } else { None },
        ) {
            Ok(_) => Some(Sender(self.0.clone())),
            Err(_) => None,
        }
    }
}
impl<T> Clone for WeakSender<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
/// [channel::Receiver]
pub struct Receiver<T>(sync::Arc<Channel<T>>);
impl<T> Receiver<T> {
    /// [channel::Receiver::capacity]
    pub fn capacity(&self) -> Option<usize> {
        self.0.queue.capacity()
    }
    /// [channel::Receiver::len]
    pub fn len(&self) -> usize {
        self.0.queue.len()
    }
    /// [channel::Receiver::sender_count]
    pub fn sender_count(&self) -> usize {
        self.0.sender_count.load(atomic::Ordering::SeqCst)
    }
    /// [channel::Receiver::receiver_count]
    pub fn receiver_count(&self) -> usize {
        self.0.receiver_count.load(atomic::Ordering::SeqCst)
    }
    /// [channel::Receiver::recv]
    pub fn recv(&self) -> Recv<'_, T> {
        Recv {
            receiver: self,
            listener: self.0.recv_ops.listen(),
        }
    }
    /// [channel::Receiver::close]
    pub fn close(&self) -> bool {
        self.0.close()
    }
    /// [channel::Receiver::downgrade]
    pub fn downgrade(&self) -> WeakReceiver<T> {
        WeakReceiver(self.0.clone())
    }
}
impl<T> Clone for Receiver<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        if self.0.receiver_count.fetch_sub(1, atomic::Ordering::AcqRel) == 1 {
            self.0.close();
        }
    }
}
pin_project_lite::pin_project! {
    /// [channel::Recv]
    pub struct Recv<'a, T> {
        receiver: &'a Receiver<T>,
        listener: event_listener::EventListener,
    }
}
impl<T> Future for Recv<'_, T> {
    type Output = Result<T, channel::RecvError>;
    fn poll(self: pin::Pin<&mut Self>, cx: &mut task::Context<'_>) -> task::Poll<Self::Output> {
        let this = self.project();
        loop {
            match this.receiver.0.queue.pop() {
                Ok(msg) => return task::Poll::Ready(Ok(msg)),
                Err(concurrent_queue::PopError::Empty) => {}
                Err(concurrent_queue::PopError::Closed) => {
                    return task::Poll::Ready(Err(channel::RecvError));
                }
            }
            task::ready!(pin::Pin::new(&mut *this.listener).poll(cx))
        }
    }
}
/// [channel::WeakReceiver]
pub struct WeakReceiver<T>(sync::Arc<Channel<T>>);
impl<T> WeakReceiver<T> {
    /// [channel::WeakReceiver::upgrade]
    pub fn upgrade(&self) -> Option<Receiver<T>> {
        if self.0.queue.is_closed() {
            return None;
        }
        match self.0.receiver_count.fetch_update(
            atomic::Ordering::Relaxed,
            atomic::Ordering::Relaxed,
            |count| if count != 0 { Some(count + 1) } else { None },
        ) {
            Ok(_) => Some(Receiver(self.0.clone())),
            Err(_) => None,
        }
    }
}
impl<T> Clone for WeakReceiver<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
struct Channel<T> {
    queue: concurrent_queue::ConcurrentQueue<T>,
    sender_count: atomic::AtomicUsize,
    receiver_count: atomic::AtomicUsize,
    send_ops: event_listener::Event,
    recv_ops: event_listener::Event,
}
impl<T> Channel<T> {
    fn close(&self) -> bool {
        if self.queue.close() {
            self.send_ops.notify(usize::MAX);
            self.recv_ops.notify(usize::MAX);
            true
        } else {
            false
        }
    }
}
