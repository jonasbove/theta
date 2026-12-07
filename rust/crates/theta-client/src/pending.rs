use std::sync::{Arc, Mutex, PoisonError};

use crate::ApiError;

type Slot<T> = Arc<Mutex<Option<Result<T, ApiError>>>>;

/// A result that arrives later; poll it once per frame.
///
/// A mutex-guarded slot rather than a channel or a future: it is the same code
/// on native (filled from ehttp's worker thread) and wasm (filled from the
/// fetch callback), and it needs no executor.
pub struct Pending<T> {
    slot: Slot<T>,
}

impl<T> Pending<T> {
    pub(crate) fn new() -> (Self, impl FnOnce(Result<T, ApiError>)) {
        let slot: Slot<T> = Arc::new(Mutex::new(None));
        let writer = Arc::clone(&slot);
        let resolve = move |result| {
            *writer.lock().unwrap_or_else(PoisonError::into_inner) = Some(result);
        };
        (Self { slot }, resolve)
    }

    pub(crate) fn ready(result: Result<T, ApiError>) -> Self {
        Self {
            slot: Arc::new(Mutex::new(Some(result))),
        }
    }

    /// The result, once. `None` while the request is in flight (and again
    /// after the result was taken, so drop the `Pending` when this is `Some`).
    pub fn poll(&mut self) -> Option<Result<T, ApiError>> {
        self.slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }
}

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
}
