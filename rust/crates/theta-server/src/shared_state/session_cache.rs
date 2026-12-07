//! Sessions this process resolved a moment ago, for the next GET. Ported from
//! `backend/src/auth/session-cache.ts`; the rules are the original's:
//!
//!   · GET and HEAD only: a write is always judged by the database.
//!   · A live session only: "no such session" is never stored.
//!   · For `THETA_SESSION_CACHE_TTL_MS`, never past the session's expiry.
//!   · Bounded: past `MAX_ENTRIES` the oldest entry goes.
//!   · Keyed by the token's HMAC, never the token.
//!   · A route that needs the truth (`GET /me`) asks for it: `Freshness::Fresh`.
//!
//! WHAT IS DIFFERENT FROM THE ORIGINAL'S: nothing is stored or served unless
//! this process is LISTENing for the other process's forgets
//! (`SharedState::start`), and everything is dropped when that connection is
//! lost. The original, alone, accepts that another pod does not hear a
//! revocation for one TTL; two processes answering the same browser tab is
//! where that would show (ADR 0006).

use crate::locale::Locale;
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// A ceiling, not the working size.
const MAX_ENTRIES: usize = 50_000;
/// `forgotten` is only needed for lookups still in flight.
const MAX_FORGOTTEN: usize = 10_000;

/// What a resolved session is, without the carrier it arrived on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedSession {
    pub session_id: i64,
    pub user_id: i64,
    pub is_staff: bool,
    pub locale: Option<Locale>,
    /// `sessions.last_seen_at` / `users.last_seen_at` as ms (0 = never), for
    /// the touch throttles.
    pub session_seen_at: i64,
    pub user_seen_at: i64,
}

struct Entry {
    session: CachedSession,
    /// Not served at or after this: the TTL, or the session's expiry if sooner.
    served_until: i64,
    /// Which insertion this is, to tell a re-inserted hash from its old place
    /// in `order`.
    seq: u64,
}

#[derive(Default)]
struct Inner {
    entries: HashMap<String, Entry>,
    /// Insertion order, oldest first (a JavaScript `Map` keeps it by itself).
    order: VecDeque<(String, u64)>,
    hashes_by_user: HashMap<i64, Vec<String>>,
    /// See `remember`: why a lookup that began before a forget may not store.
    epoch: u64,
    floor: u64,
    forgotten: HashMap<i64, u64>,
    seq: u64,
}

pub struct SessionCache {
    ttl_ms: i64,
    /// LISTENing: see the module note.
    ready: AtomicBool,
    inner: Mutex<Inner>,
}

impl SessionCache {
    /// `ttl_ms` 0 turns the cache off.
    pub fn new(ttl_ms: u32) -> Self {
        Self {
            ttl_ms: i64::from(ttl_ms),
            ready: AtomicBool::new(false),
            inner: Mutex::new(Inner::default()),
        }
    }

    pub fn enabled(&self) -> bool {
        self.ttl_ms > 0
    }

    fn inner(&self) -> std::sync::MutexGuard<'_, Inner> {
        // A panic while the lock was held leaves plain maps behind; they are
        // still maps, and the worst a stale one costs is a database lookup.
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The listener says whether forgets can be heard. Going either way
    /// empties the cache: what was stored before cannot be vouched for.
    pub fn set_ready(&self, ready: bool) {
        self.ready.store(ready, Ordering::SeqCst);
        self.forget_everything();
    }

    /// `sessionCacheEpoch`: take this before the lookup whose result
    /// `remember` may store.
    pub fn epoch(&self) -> u64 {
        self.inner().epoch
    }

    /// `cachedSession`.
    pub fn get(&self, token_hash: &str, now: i64) -> Option<CachedSession> {
        if !self.enabled() || !self.ready.load(Ordering::SeqCst) {
            return None;
        }
        let mut inner = self.inner();
        let entry = inner.entries.get(token_hash)?;
        if now >= entry.served_until {
            let user_id = entry.session.user_id;
            inner.drop_entry(token_hash, user_id);
            return None;
        }
        Some(entry.session.clone())
    }

    /// `rememberSession`: store a session the database has just answered
    /// for. `since` is the `epoch()` taken before that lookup began.
    ///
    /// A GET reads the row, a write commits and forgets the account, and then
    /// the GET stores what it read: the entry would carry the old row for a
    /// full TTL. So every forget takes a number from `epoch` and records it
    /// per account, and a lookup stores only if nothing forgot its account
    /// since the lookup began.
    pub fn remember(
        &self,
        token_hash: &str,
        session: CachedSession,
        expires_at: i64,
        since: u64,
        now: i64,
    ) {
        if !self.enabled() || !self.ready.load(Ordering::SeqCst) {
            return;
        }
        let mut inner = self.inner();
        let user_id = session.user_id;
        if since < inner.floor || inner.forgotten.get(&user_id).is_some_and(|at| *at > since) {
            return;
        }
        let served_until = (now + self.ttl_ms).min(expires_at);
        if served_until <= now {
            return;
        }
        inner.seq += 1;
        let seq = inner.seq;
        inner.entries.insert(
            token_hash.to_owned(),
            Entry {
                session,
                served_until,
                seq,
            },
        );
        inner.order.push_back((token_hash.to_owned(), seq));
        let hashes = inner.hashes_by_user.entry(user_id).or_default();
        if !hashes.iter().any(|h| h == token_hash) {
            hashes.push(token_hash.to_owned());
        }

        // Oldest first, which is also soonest out of time.
        while let Some((hash, seq)) = inner.order.front().cloned() {
            let Some(old) = inner.entries.get(&hash).filter(|e| e.seq == seq) else {
                inner.order.pop_front(); // re-inserted or dropped since
                continue;
            };
            if old.served_until > now && inner.entries.len() <= MAX_ENTRIES {
                break;
            }
            let user_id = old.session.user_id;
            inner.order.pop_front();
            inner.drop_entry(&hash, user_id);
        }
    }

    /// `forgetNow`: the account's sessions changed, or what they resolve to
    /// did. Called for a forget this process makes and for each one it hears.
    pub fn forget_user(&self, user_id: i64) {
        let mut inner = self.inner();
        inner.epoch += 1;
        if inner.forgotten.len() >= MAX_FORGOTTEN {
            inner.forgotten.clear();
            inner.floor = inner.epoch;
        }
        let epoch = inner.epoch;
        inner.forgotten.insert(user_id, epoch);
        if let Some(hashes) = inner.hashes_by_user.remove(&user_id) {
            for hash in hashes {
                inner.entries.remove(&hash);
            }
        }
    }

    /// Forgets may have been missed: nothing stored, and no lookup in flight,
    /// can be vouched for.
    pub fn forget_everything(&self) {
        let mut inner = self.inner();
        inner.epoch += 1;
        inner.floor = inner.epoch;
        inner.entries.clear();
        inner.order.clear();
        inner.hashes_by_user.clear();
        inner.forgotten.clear();
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.inner().entries.len()
    }
}

impl Inner {
    fn drop_entry(&mut self, token_hash: &str, user_id: i64) {
        self.entries.remove(token_hash);
        if let Some(hashes) = self.hashes_by_user.get_mut(&user_id) {
            hashes.retain(|h| h != token_hash);
            if hashes.is_empty() {
                self.hashes_by_user.remove(&user_id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(user_id: i64) -> CachedSession {
        CachedSession {
            session_id: user_id * 10,
            user_id,
            is_staff: false,
            locale: None,
            session_seen_at: 0,
            user_seen_at: 0,
        }
    }

    fn listening(ttl_ms: u32) -> SessionCache {
        let cache = SessionCache::new(ttl_ms);
        cache.set_ready(true);
        cache
    }

    const FAR: i64 = i64::MAX;

    #[test]
    fn serves_for_the_ttl_and_never_past_the_sessions_expiry() {
        let cache = listening(5_000);
        cache.remember("a", session(1), FAR, cache.epoch(), 1_000);
        assert_eq!(cache.get("a", 1_000), Some(session(1)));
        assert_eq!(cache.get("a", 5_999), Some(session(1)));
        assert_eq!(cache.get("a", 6_000), None, "at the TTL");
        assert_eq!(cache.len(), 0, "and dropped when it was asked for");

        cache.remember("b", session(2), 3_000, cache.epoch(), 1_000);
        assert_eq!(cache.get("b", 2_999), Some(session(2)));
        assert_eq!(cache.get("b", 3_000), None, "the session expired first");

        cache.remember("c", session(3), 1_000, cache.epoch(), 1_000);
        assert_eq!(cache.get("c", 1_000), None, "already expired: not stored");
    }

    #[test]
    fn off_at_ttl_zero_and_until_it_is_listening() {
        let off = listening(0);
        off.remember("a", session(1), FAR, off.epoch(), 0);
        assert_eq!(off.get("a", 0), None);

        let deaf = SessionCache::new(5_000);
        deaf.remember("a", session(1), FAR, deaf.epoch(), 0);
        assert_eq!(deaf.get("a", 0), None, "not listening: nothing is stored");
        deaf.set_ready(true);
        deaf.remember("a", session(1), FAR, deaf.epoch(), 0);
        assert_eq!(deaf.get("a", 0), Some(session(1)));
        deaf.set_ready(false);
        assert_eq!(
            deaf.get("a", 0),
            None,
            "the connection went: nothing is served"
        );
        deaf.set_ready(true);
        assert_eq!(deaf.get("a", 0), None, "and what was stored before is gone");
    }

    #[test]
    fn forgetting_an_account_drops_all_its_sessions_and_only_its() {
        let cache = listening(5_000);
        let since = cache.epoch();
        cache.remember("a1", session(1), FAR, since, 0);
        cache.remember("a2", session(1), FAR, since, 0);
        cache.remember("b", session(2), FAR, since, 0);
        cache.forget_user(1);
        assert_eq!(cache.get("a1", 1), None);
        assert_eq!(cache.get("a2", 1), None);
        assert_eq!(cache.get("b", 1), Some(session(2)));
    }

    #[test]
    fn a_lookup_that_began_before_a_forget_does_not_store() {
        let cache = listening(5_000);
        let began = cache.epoch();
        cache.forget_user(1); // the write commits while the lookup is out
        cache.remember("a", session(1), FAR, began, 0);
        assert_eq!(cache.get("a", 1), None, "it read the old row");
        cache.remember("b", session(2), FAR, began, 0);
        assert_eq!(cache.get("b", 1), Some(session(2)), "another account's may");
        cache.remember("a", session(1), FAR, cache.epoch(), 0);
        assert_eq!(cache.get("a", 1), Some(session(1)), "a later lookup may");

        let began = cache.epoch();
        cache.forget_everything();
        cache.remember("c", session(3), FAR, began, 0);
        assert_eq!(
            cache.get("c", 1),
            None,
            "nor one that began before everything went"
        );
    }

    #[test]
    fn storing_drops_what_is_out_of_time_from_the_old_end() {
        let cache = listening(5_000);
        cache.remember("old", session(1), FAR, cache.epoch(), 0);
        cache.remember("again", session(2), FAR, cache.epoch(), 1_000);
        cache.remember("again", session(2), FAR, cache.epoch(), 4_000);
        cache.remember("new", session(3), FAR, cache.epoch(), 5_500);
        assert_eq!(cache.len(), 2, "`old` ran out at 5000");
        assert_eq!(
            cache.get("again", 5_500),
            Some(session(2)),
            "re-inserted: newest"
        );
    }
}
