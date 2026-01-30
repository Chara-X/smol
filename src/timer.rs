use crate::prelude::*;
use std::{collections, mem, panic, pin, sync, task, thread, time};
static REACTOR: sync::LazyLock<Reactor> = sync::LazyLock::new(|| {
    thread::spawn(move || {
        loop {
            let mut timers = REACTOR.timers.lock().unwrap();
            let now = time::Instant::now();
            let timeout = timers
                .iter()
                .next()
                .map(|(when, _)| when.saturating_duration_since(now));
            let pending = timers.split_off(&now);
            let ready = mem::replace(&mut *timers, pending);
            drop(timers);
            REACTOR
                .poller
                .wait(&mut polling::Events::new(), timeout)
                .unwrap();
            for waker in ready.values().cloned() {
                panic::catch_unwind(|| waker.wake()).ok();
            }
        }
    });
    Reactor {
        poller: polling::Poller::new().unwrap(),
        timers: sync::Mutex::new(collections::BTreeMap::new()),
    }
});
/// [smol::Timer]
pub struct Timer {
    waker: Option<task::Waker>,
    when: Option<time::Instant>,
    period: time::Duration,
}
impl Timer {
    /// [smol::Timer::never]
    pub fn never() -> Timer {
        Timer {
            waker: None,
            when: None,
            period: time::Duration::MAX,
        }
    }
    /// [smol::Timer::after]
    pub fn after(duration: time::Duration) -> Timer {
        Timer {
            waker: None,
            when: Some(time::Instant::now() + duration),
            period: time::Duration::MAX,
        }
    }
    /// [smol::Timer::interval]
    pub fn interval(period: time::Duration) -> Timer {
        Timer {
            waker: None,
            when: Some(time::Instant::now() + period),
            period,
        }
    }
    /// [smol::Timer::set_after]
    pub fn set_after(&mut self, duration: time::Duration) {
        self.when = Some(time::Instant::now() + duration);
        if let Some(waker) = self.waker.as_ref() {
            REACTOR.insert_timer(self.when.unwrap(), waker);
        }
    }
    /// [smol::Timer::set_interval]
    pub fn set_interval(&mut self, period: time::Duration) {
        self.when = Some(time::Instant::now());
        self.period = period;
        if let Some(waker) = self.waker.as_ref() {
            REACTOR.insert_timer(self.when.unwrap(), waker);
        }
    }
}
impl Future for Timer {
    type Output = time::Instant;
    fn poll(self: pin::Pin<&mut Self>, cx: &mut task::Context<'_>) -> task::Poll<Self::Output> {
        match self.poll_next(cx) {
            task::Poll::Ready(Some(when)) => task::Poll::Ready(when),
            task::Poll::Pending => task::Poll::Pending,
            task::Poll::Ready(None) => unreachable!(),
        }
    }
}
impl Stream for Timer {
    type Item = time::Instant;
    fn poll_next(
        self: pin::Pin<&mut Self>,
        cx: &mut task::Context<'_>,
    ) -> task::Poll<Option<Self::Item>> {
        let this = self.get_mut();
        let Some(when) = this.when else {
            return task::Poll::Pending;
        };
        if time::Instant::now() >= when {
            if this.waker.is_some() {
                REACTOR.remove_timer(when);
                this.waker = None;
            }
            let result_time = when;
            this.when = when.checked_add(this.period).inspect(|&next| {
                REACTOR.insert_timer(next, cx.waker());
                this.waker = Some(cx.waker().clone());
            });
            return task::Poll::Ready(Some(result_time));
        }
        match &this.waker {
            Some(waker) if !waker.will_wake(cx.waker()) => {
                REACTOR.remove_timer(when);
                REACTOR.insert_timer(when, cx.waker());
                this.waker = Some(cx.waker().clone());
            }
            None => {
                REACTOR.insert_timer(when, cx.waker());
                this.waker = Some(cx.waker().clone());
            }
            Some(_) => {}
        }
        task::Poll::Pending
    }
}
impl Drop for Timer {
    fn drop(&mut self) {
        if let (Some(when), Some(_)) = (self.when, self.waker.take()) {
            REACTOR.remove_timer(when);
        }
    }
}
struct Reactor {
    poller: polling::Poller,
    timers: sync::Mutex<collections::BTreeMap<time::Instant, task::Waker>>,
}
impl Reactor {
    fn insert_timer(&self, when: time::Instant, waker: &task::Waker) {
        self.timers.lock().unwrap().insert(when, waker.clone());
        self.poller.notify().unwrap();
    }
    fn remove_timer(&self, when: time::Instant) {
        self.timers.lock().unwrap().remove(&when);
    }
}
