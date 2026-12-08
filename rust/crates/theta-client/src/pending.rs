use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, Waker};

use crate::ApiError;

/// The result once it has arrived, and who to wake when it does.
struct Inner<T> {
    result: Option<Result<T, ApiError>>,
    waker: Option<Waker>,
}

type Slot<T> = Arc<Mutex<Inner<T>>>;

/// A result that arrives later; poll it once per frame.
///
/// A mutex-guarded slot rather than a channel or a future: it is the same code
/// on native (filled from ehttp's worker thread) and wasm (filled from the
/// fetch callback), and it needs no executor. It is also a [`Future`], for a
/// client that has one (the web pages, `theta-web`).
pub struct Pending<T> {
    slot: Slot<T>,
}

impl<T> Pending<T> {
    pub(crate) fn new() -> (Self, impl FnOnce(Result<T, ApiError>)) {
        let slot: Slot<T> = Arc::new(Mutex::new(Inner {
            result: None,
            waker: None,
        }));
        let writer = Arc::clone(&slot);
        let resolve = move |result| {
            let waker = {
                let mut inner = writer.lock().unwrap_or_else(PoisonError::into_inner);
                inner.result = Some(result);
                inner.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        };
        (Self { slot }, resolve)
    }

    pub(crate) fn ready(result: Result<T, ApiError>) -> Self {
        Self {
            slot: Arc::new(Mutex::new(Inner {
                result: Some(result),
                waker: None,
            })),
        }
    }

    /// The result, once: `None` until it has arrived, and after it was taken.
    pub fn poll(&mut self) -> Option<Result<T, ApiError>> {
        self.slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .result
            .take()
    }
}

impl<T> Future for Pending<T> {
    type Output = Result<T, ApiError>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut inner = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
        match inner.result.take() {
            Some(result) => Poll::Ready(result),
            None => {
                inner.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

// The slot holds no pin-sensitive state.
impl<T> Unpin for Pending<T> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yields_its_result_exactly_once() {
        let (mut pending, resolve) = Pending::<u8>::new();
        assert!(pending.poll().is_none());
        resolve(Ok(7));
        assert_eq!(pending.poll(), Some(Ok(7)));
        assert!(pending.poll().is_none());
    }

    #[test]
    fn as_a_future_it_wakes_when_the_result_arrives() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::task::Wake;

        struct Count(AtomicUsize);
        impl Wake for Count {
            fn wake(self: Arc<Self>) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }
        let count = Arc::new(Count(AtomicUsize::new(0)));
        let waker = Waker::from(Arc::clone(&count));
        let mut cx = Context::from_waker(&waker);
        let (mut pending, resolve) = Pending::<u8>::new();
        assert!(Pin::new(&mut pending).poll(&mut cx).is_pending());
        resolve(Ok(9));
        assert_eq!(count.0.load(Ordering::SeqCst), 1);
        assert_eq!(Pin::new(&mut pending).poll(&mut cx), Poll::Ready(Ok(9)));
    }
}
