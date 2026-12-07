//! DM crypto counters for Prometheus. Ported from
//! `backend/src/crypto/dm/metrics.ts`: unwraps, cache hits and misses,
//! OpenBao errors, open failures, and whether OpenBao answered the last call.
//!
//! The original keeps them in module state; here they belong to the
//! `DmCrypto` that counts them. Nothing serves them yet: the `/metrics`
//! listener (`backend/src/lib/metrics-server.ts`) is not ported.

use std::fmt::Write;
use std::sync::atomic::{AtomicI8, AtomicU64, Ordering};

#[derive(Debug, Default)]
pub struct DmMetrics {
    unwraps: AtomicU64,
    cache_hits: AtomicU64,
    cache_misses: AtomicU64,
    openbao_errors: AtomicU64,
    open_failures: AtomicU64,
    /// 1 after an OpenBao round trip that succeeded, -1 after one that
    /// failed, 0 before the first.
    openbao_up: AtomicI8,
}

impl DmMetrics {
    pub fn unwraps(&self) -> u64 {
        self.unwraps.load(Ordering::Relaxed)
    }
    pub fn cache_hits(&self) -> u64 {
        self.cache_hits.load(Ordering::Relaxed)
    }
    pub fn cache_misses(&self) -> u64 {
        self.cache_misses.load(Ordering::Relaxed)
    }
    pub fn openbao_errors(&self) -> u64 {
        self.openbao_errors.load(Ordering::Relaxed)
    }
    pub fn open_failures(&self) -> u64 {
        self.open_failures.load(Ordering::Relaxed)
    }
    /// Whether the last OpenBao call succeeded; `None` before the first.
    pub fn openbao_up(&self) -> Option<bool> {
        match self.openbao_up.load(Ordering::Relaxed) {
            0 => None,
            up => Some(up > 0),
        }
    }

    /// A field that would not open (tamper, wrong row, missing key). The
    /// reader that renders the placeholder counts it, as `openText` does in
    /// `backend/src/modules/dms/sealed.ts`.
    pub fn count_open_failure(&self) {
        self.open_failures.fetch_add(1, Ordering::Relaxed);
    }

    pub(super) fn count_unwrap(&self) {
        self.unwraps.fetch_add(1, Ordering::Relaxed);
    }
    pub(super) fn count_cache_hit(&self) {
        self.cache_hits.fetch_add(1, Ordering::Relaxed);
    }
    pub(super) fn count_cache_miss(&self) {
        self.cache_misses.fetch_add(1, Ordering::Relaxed);
    }
    pub(super) fn openbao_answered(&self) {
        self.openbao_up.store(1, Ordering::Relaxed);
    }
    pub(super) fn openbao_failed(&self) {
        self.openbao_errors.fetch_add(1, Ordering::Relaxed);
        self.openbao_up.store(-1, Ordering::Relaxed);
    }

    /// `renderDmMetrics`: the text exposition format, the gauge only once it
    /// is known.
    pub fn render(&self) -> String {
        let counters = [
            (
                "theta_dm_unwraps_total",
                "Conversation data keys unwrapped by the key provider.",
                self.unwraps(),
            ),
            (
                "theta_dm_key_cache_hits_total",
                "Conversation key lookups answered from the cache.",
                self.cache_hits(),
            ),
            (
                "theta_dm_key_cache_misses_total",
                "Conversation key lookups that needed an unwrap.",
                self.cache_misses(),
            ),
            (
                "theta_dm_openbao_errors_total",
                "OpenBao calls that failed or were refused.",
                self.openbao_errors(),
            ),
            (
                "theta_dm_open_failures_total",
                "DM fields that would not open (tamper, AAD mismatch, missing key).",
                self.open_failures(),
            ),
        ];
        let mut out = String::new();
        for (name, help, value) in counters {
            // Writing to a String cannot fail.
            let _ = write!(
                out,
                "# HELP {name} {help}\n# TYPE {name} counter\n{name} {value}\n"
            );
        }
        if let Some(up) = self.openbao_up() {
            let _ = write!(
                out,
                "# HELP theta_dm_openbao_up Whether the last OpenBao call from this process succeeded.\n\
                 # TYPE theta_dm_openbao_up gauge\ntheta_dm_openbao_up {}\n",
                u8::from(up)
            );
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_every_counter_and_the_gauge_only_once_it_is_known() {
        let metrics = DmMetrics::default();
        for _ in 0..3 {
            metrics.count_open_failure();
        }
        let before = metrics.render();
        assert!(before.contains(
            "# TYPE theta_dm_open_failures_total counter\ntheta_dm_open_failures_total 3\n"
        ));
        assert!(before.contains("theta_dm_unwraps_total 0\n"));
        assert!(!before.contains("theta_dm_openbao_up"));
        metrics.openbao_failed();
        assert!(
            metrics
                .render()
                .contains("# TYPE theta_dm_openbao_up gauge\ntheta_dm_openbao_up 0\n")
        );
        assert!(
            metrics
                .render()
                .contains("theta_dm_openbao_errors_total 1\n")
        );
        metrics.openbao_answered();
        assert!(metrics.render().ends_with("theta_dm_openbao_up 1\n"));
    }

    /// The whole text, as `renderDmMetrics` writes it for the same numbers.
    #[test]
    fn the_exposition_is_the_originals_line_for_line() {
        let metrics = DmMetrics::default();
        metrics.count_unwrap();
        metrics.count_cache_hit();
        metrics.count_cache_hit();
        metrics.count_cache_miss();
        metrics.openbao_failed();
        assert_eq!(
            metrics.render(),
            "# HELP theta_dm_unwraps_total Conversation data keys unwrapped by the key provider.\n\
             # TYPE theta_dm_unwraps_total counter\n\
             theta_dm_unwraps_total 1\n\
             # HELP theta_dm_key_cache_hits_total Conversation key lookups answered from the cache.\n\
             # TYPE theta_dm_key_cache_hits_total counter\n\
             theta_dm_key_cache_hits_total 2\n\
             # HELP theta_dm_key_cache_misses_total Conversation key lookups that needed an unwrap.\n\
             # TYPE theta_dm_key_cache_misses_total counter\n\
             theta_dm_key_cache_misses_total 1\n\
             # HELP theta_dm_openbao_errors_total OpenBao calls that failed or were refused.\n\
             # TYPE theta_dm_openbao_errors_total counter\n\
             theta_dm_openbao_errors_total 1\n\
             # HELP theta_dm_open_failures_total DM fields that would not open (tamper, AAD mismatch, missing key).\n\
             # TYPE theta_dm_open_failures_total counter\n\
             theta_dm_open_failures_total 0\n\
             # HELP theta_dm_openbao_up Whether the last OpenBao call from this process succeeded.\n\
             # TYPE theta_dm_openbao_up gauge\n\
             theta_dm_openbao_up 0\n"
        );
    }
}
