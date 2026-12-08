//! DM text, sealed at rest. Ported from `backend/src/crypto/dm/` (cipher,
//! keys, kek, local-kek, openbao, metrics), `backend/src/data/dm-keys.ts` and
//! the associated data of `backend/src/modules/dms/sealed.ts`.
//!
//! The words of a message are stored sealed (`dm1.…`) under a data key per
//! conversation. That key is stored only WRAPPED (`conversations.dek_wrapped`)
//! by a key-encryption key that lives in OpenBao or, in development and in
//! the replay snapshot, in a local setting. Row-level security decides who is
//! handed a wrapped key: a viewer who is not in the conversation gets no row.
//!
//! What a Conversation slice needs from here:
//!
//!   - `DmCrypto::conversation_keys`: the keys of the conversations on a
//!     page, read as the viewer and unwrapped in one batch (cached 5 minutes);
//!   - `DmCrypto::ensure_conversation_key`: the key a write seals under;
//!   - `open_field` and `seal_field` with the `FieldRef` that names the row;
//!   - `DmCrypto::probe` and `start_probe` for the reachability gauge.
//!
//! THE TWO WAYS THIS FAILS, as types a caller can tell apart:
//!
//!   - `KeysUnavailable`: a key cannot be had (OpenBao unreachable, sealed,
//!     or refusing us). The caller answers the original's `dmUnavailable`
//!     problem (503) and writes nothing. NEVER a plaintext fallback.
//!   - `OpenError`: one field will not open (tampered, moved to another row,
//!     not a sealed value). The reader renders a placeholder and the
//!     conversation still loads. Nothing here ever hands a stored value back as text.
//!
//! No error or `Debug` output of this module carries key material, a wrapped
//! key or plaintext: paths, statuses and row ids only. Nothing here logs. A
//! database error (`DmError::Db`) is passed on as sqlx gives it; the two
//! statements here bind a wrapped key at most, never a key or text.

mod cipher;
mod kek;
mod metrics;
mod openbao;

pub use cipher::{FIELD_PREFIX, is_sealed};
pub use kek::{DEV_DM_LOCAL_KEK, DmConfig};
pub use metrics::DmMetrics;
pub use openbao::{OpenBaoAuth, OpenBaoOptions};

use crate::Error;
use crate::db::ViewerTx;
use crate::http::URI_COMPONENT;
use futures_util::future::try_join_all;
use kek::{KeyProvider, LocalKek};
use percent_encoding::utf8_percent_encode;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::OnceCell;
use zeroize::Zeroizing;

/// How long an unwrapped key is kept: with it, OpenBao's audit log holds at
/// most one unwrap per conversation per process per 5 minutes.
pub const KEY_CACHE_TTL_MS: u64 = 5 * 60_000;
/// At most this many keys are cached; the oldest goes first.
pub const KEY_CACHE_CAP: usize = 10_000;

/// How often the original probes the key provider: once a minute.
pub const PROBE_INTERVAL: Duration = Duration::from_secs(60);

/// Milliseconds since the epoch. A test moves it instead of waiting.
pub type Clock = Arc<dyn Fn() -> u64 + Send + Sync>;

fn system_clock() -> Clock {
    Arc::new(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
    })
}

/// A key cannot be had. Answer `dmUnavailable` (503); never fall back.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("DM keys unavailable: {reason}")]
pub struct KeysUnavailable {
    reason: String,
}

impl KeysUnavailable {
    fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

/// One field will not open: `Format` is not a sealed value at all, `Auth` is
/// one that does not authenticate under this key and this row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum OpenError {
    #[error("DM field could not be opened (format)")]
    Format,
    #[error("DM field could not be opened (auth)")]
    Auth,
}

/// OpenBao answered, and said no (403, 400).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("OpenBao refused {path} ({status})")]
pub struct OpenBaoRefused {
    pub status: u16,
    pub path: String,
}

/// What the key provider itself can say. Only `rewrap` hands a refusal on as
/// it is; to a request a refusal is the same outage as no answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProviderError {
    #[error(transparent)]
    Unavailable(#[from] KeysUnavailable),
    #[error(transparent)]
    Refused(#[from] OpenBaoRefused),
}

/// Why a key could not be fetched for a viewer.
#[derive(Debug, thiserror::Error)]
pub enum DmError {
    #[error(transparent)]
    KeysUnavailable(#[from] KeysUnavailable),
    #[error("database: {0}")]
    Db(#[from] sqlx::Error),
}

/// A conversation's 32-byte data key. Wiped when dropped; every holder has a
/// copy of its own, so wiping the cache's never reaches a caller mid-seal.
#[derive(Clone)]
pub struct DataKey(Zeroizing<[u8; 32]>);

impl DataKey {
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(Zeroizing::new(bytes))
    }

    /// `None` unless it is exactly 32 bytes.
    fn from_slice(bytes: &[u8]) -> Option<Self> {
        Some(Self::from_bytes(bytes.try_into().ok()?))
    }

    fn generate() -> Self {
        use aes_gcm::aead::{KeyInit, OsRng};
        Self::from_bytes(aes_gcm::Aes256Gcm::generate_key(OsRng).into())
    }

    fn bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl std::fmt::Debug for DataKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DataKey(..)")
    }
}

/// The message columns that hold sealed text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageField {
    BodyRaw,
    BodyHtml,
    BodyBlocks,
    ActionText,
}

/// The row and field a sealed value belongs to. Its `aad` is authenticated
/// with the text, so a value copied to another row, field or conversation
/// fails to open. One place for every one of them, as sealed.ts is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldRef {
    table: &'static str,
    id: String,
    field: String,
    conversation_id: i64,
}

impl FieldRef {
    fn new(
        table: &'static str,
        id: impl ToString,
        field: impl Into<String>,
        conversation_id: i64,
    ) -> Self {
        Self {
            table,
            id: id.to_string(),
            field: field.into(),
            conversation_id,
        }
    }

    /// `<table>:<row id>:<field>:c=<conversation id>`.
    pub fn aad(&self) -> String {
        format!(
            "{}:{}:{}:c={}",
            self.table, self.id, self.field, self.conversation_id
        )
    }

    pub fn message(id: i64, conversation_id: i64, field: MessageField) -> Self {
        let field = match field {
            MessageField::BodyRaw => "body_raw",
            MessageField::BodyHtml => "body_html",
            MessageField::BodyBlocks => "body_blocks",
            MessageField::ActionText => "action_text",
        };
        Self::new("messages", id, field, conversation_id)
    }

    /// A conversation's name.
    pub fn name(conversation_id: i64) -> Self {
        Self::new("conversations", conversation_id, "name", conversation_id)
    }

    /// The excerpt in a notification's `data`.
    pub fn excerpt(notification_id: i64, conversation_id: i64) -> Self {
        Self::new("notifications", notification_id, "excerpt", conversation_id)
    }

    /// Line `n` of a DM report's frozen snapshot.
    pub fn snapshot(report_id: i64, n: usize, conversation_id: i64) -> Self {
        Self::new(
            "dm_reports",
            report_id,
            format!("snapshot:{n}"),
            conversation_id,
        )
    }

    /// The description of picture `k` on line `n` of a report's snapshot.
    pub fn snapshot_picture(report_id: i64, n: usize, k: usize, conversation_id: i64) -> Self {
        Self::new(
            "dm_reports",
            report_id,
            format!("snapshot:{n}:picture:{k}"),
            conversation_id,
        )
    }

    /// A bot trace's transcript.
    pub fn transcript(trace_id: i64, conversation_id: i64) -> Self {
        Self::new("group_bot_traces", trace_id, "transcript", conversation_id)
    }

    /// A DM picture's description, keyed by (message, upload).
    pub fn attachment_alt(message_id: i64, upload_id: i64, conversation_id: i64) -> Self {
        Self::new(
            "message_attachments",
            format!("{message_id}:{upload_id}"),
            "alt_text",
            conversation_id,
        )
    }

    /// A Messenger import's staged message text, keyed by (import, idx).
    pub fn import_item(import_id: i64, idx: i32, conversation_id: i64) -> Self {
        Self::new(
            "messenger_import_items",
            format!("{import_id}:{idx}"),
            "body",
            conversation_id,
        )
    }

    /// The response `idempotency_keys.body` keeps for a retry.
    pub fn stored_response(user_id: i64, key: &str, conversation_id: i64) -> Self {
        Self::new(
            "idempotency_keys",
            format!("{user_id}:{}", utf8_percent_encode(key, URI_COMPONENT)),
            "body",
            conversation_id,
        )
    }
}

/// Seal `text` for the row `field` names. The same text seals to a different
/// value every time.
pub fn seal_field(key: &DataKey, field: &FieldRef, text: &str) -> String {
    cipher::seal(key, &field.aad(), text)
}

/// Open a stored value as the row `field` names. An error for anything that
/// is not a sealed value of exactly that row under that key; the stored
/// value is never returned as it is.
pub fn open_field(key: &DataKey, field: &FieldRef, value: &str) -> Result<String, OpenError> {
    cipher::open(key, &field.aad(), value)
}

/// The key behind a DM report the viewer may moderate.
#[derive(Debug, Clone)]
pub struct ReportKey {
    pub conversation_id: i64,
    pub key: DataKey,
}

struct Entry {
    key: DataKey,
    expires: u64,
    /// Its place in `order`: lower went in earlier.
    seq: u64,
}

type Unwrapped = Result<HashMap<String, DataKey>, KeysUnavailable>;

/// One unwrap under way, for every caller that misses on one of its keys.
struct Batch {
    misses: Vec<String>,
    /// A batch started before a `forget_keys` must not refill the cache.
    generation: u64,
    now: u64,
    result: OnceCell<Unwrapped>,
}

/// One caller's wait on a batch. See `DmCrypto::settled`.
struct Waiting<'a> {
    keys: &'a Mutex<Keys>,
    batch: &'a Arc<Batch>,
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        let mut keys = self.keys.lock().unwrap_or_else(PoisonError::into_inner);
        let listed = self
            .batch
            .misses
            .iter()
            .filter(|w| {
                keys.pending
                    .get(*w)
                    .is_some_and(|b| Arc::ptr_eq(b, self.batch))
            })
            .count();
        // Every other holder of the batch is another caller waiting on it;
        // they take their reference under this same lock.
        let last_waiter = Arc::strong_count(self.batch) <= listed + 1;
        if self.batch.result.initialized() || last_waiter {
            for wrapped in &self.batch.misses {
                if keys
                    .pending
                    .get(wrapped)
                    .is_some_and(|b| Arc::ptr_eq(b, self.batch))
                {
                    keys.pending.remove(wrapped);
                }
            }
        }
    }
}

#[derive(Default)]
struct Keys {
    cache: HashMap<String, Entry>,
    order: BTreeMap<u64, String>,
    next_seq: u64,
    pending: HashMap<String, Arc<Batch>>,
    generation: u64,
}

impl Keys {
    fn drop_entry(&mut self, wrapped: &str) {
        if let Some(entry) = self.cache.remove(wrapped) {
            self.order.remove(&entry.seq);
        }
    }

    fn lookup(&mut self, wrapped: &str, now: u64) -> Option<DataKey> {
        let entry = self.cache.get(wrapped)?;
        if entry.expires <= now {
            self.drop_entry(wrapped);
            return None;
        }
        Some(entry.key.clone())
    }

    fn remember(&mut self, wrapped: &str, key: &DataKey, now: u64) {
        self.drop_entry(wrapped);
        while self.cache.len() >= KEY_CACHE_CAP {
            let Some((_, oldest)) = self.order.pop_first() else {
                break;
            };
            self.cache.remove(&oldest);
        }
        let seq = self.next_seq;
        self.next_seq += 1;
        self.order.insert(seq, wrapped.to_owned());
        self.cache.insert(
            wrapped.to_owned(),
            Entry {
                key: key.clone(),
                expires: now + KEY_CACHE_TTL_MS,
                seq,
            },
        );
    }
}

/// Conversation keys, cached, and the provider that unwraps them.
///
/// KEYED BY THE WRAPPED VALUE, not the conversation id: a rewrapped key is a
/// clean miss, a shredded conversation a clean absence, and a reused id can
/// never be handed a stale key.
///
/// ONE UNWRAP PER KEY IN FLIGHT. Concurrent misses on the same wrapped key
/// share the unwrap that is already under way, and its failure, instead of
/// each asking OpenBao; a batch asks only for the keys nobody else is already
/// asking for.
pub struct DmCrypto {
    provider: KeyProvider,
    metrics: Arc<DmMetrics>,
    clock: Clock,
    keys: Mutex<Keys>,
}

/// THE PROCESS'S ONE `DmCrypto`, as the original holds one: built from the
/// environment the first time a route needs a DM key, and kept, so its key
/// cache is shared by every request. `Err` when the environment names a
/// provider this side refuses: the route that asked is then the original's
/// to answer.
pub fn shared() -> Result<&'static DmCrypto, Error> {
    static SHARED: std::sync::LazyLock<Result<DmCrypto, String>> =
        std::sync::LazyLock::new(|| DmCrypto::from_env().map_err(|why| why.to_string()));
    SHARED.as_ref().map_err(|why| Error::Config(why.clone()))
}

impl DmCrypto {
    /// The provider the environment names (`DM_KEY_PROVIDER` and its settings).
    pub fn from_env() -> Result<Self, Error> {
        Self::new(DmConfig::from_env()?)
    }

    pub fn new(config: DmConfig) -> Result<Self, Error> {
        Self::with_clock(config, system_clock())
    }

    /// The same, on a clock a test can move (`setKeyClockForTest`, and the
    /// client's `now`): it times both the key cache and the OpenBao token's
    /// lease. Public because the tests that need it live in `tests/`.
    pub fn with_clock(config: DmConfig, clock: Clock) -> Result<Self, Error> {
        let metrics = Arc::new(DmMetrics::default());
        let provider = match config {
            DmConfig::Local { kek } => KeyProvider::Local(LocalKek(kek)),
            DmConfig::OpenBao(options) => KeyProvider::OpenBao(openbao::OpenBaoClient::new(
                options,
                metrics.clone(),
                clock.clone(),
            )?),
        };
        Ok(Self {
            provider,
            metrics,
            clock,
            keys: Mutex::new(Keys::default()),
        })
    }

    /// `openbao` or `local`.
    pub fn provider_name(&self) -> &'static str {
        self.provider.name()
    }

    pub fn metrics(&self) -> &DmMetrics {
        &self.metrics
    }

    fn keys(&self) -> std::sync::MutexGuard<'_, Keys> {
        // The lock is never held across an await and nothing panics under it.
        self.keys.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Wait for a batch, running its unwrap if nobody else is.
    ///
    /// A FUTURE CAN BE DROPPED, a promise cannot: a request that goes away
    /// takes its wait with it. `Waiting` takes the batch out of `pending`
    /// when it settles, and also when the last caller waiting on it is
    /// dropped before it does, so an abandoned batch is not left behind for
    /// a conversation nobody opens again. While another caller still waits,
    /// that caller runs the unwrap and the batch stays where it is.
    async fn settled(&self, batch: Arc<Batch>, wanted: Vec<String>) -> Unwrapped {
        let waiting = Waiting {
            keys: &self.keys,
            batch: &batch,
        };
        let result = batch
            .result
            .get_or_init(|| async {
                let unwrapped = self.provider.unwrap(&batch.misses).await?;
                let mut keys = self.keys();
                let mut got = HashMap::new();
                for (wrapped, key) in batch.misses.iter().zip(unwrapped) {
                    let Some(key) = key else { continue };
                    self.metrics.count_unwrap();
                    if batch.generation == keys.generation {
                        keys.remember(wrapped, &key, batch.now);
                    }
                    got.insert(wrapped.clone(), key);
                }
                Ok(got)
            })
            .await;
        drop(waiting);
        let got = result.as_ref().map_err(Clone::clone)?;
        Ok(wanted
            .into_iter()
            .filter_map(|w| got.get(&w).cloned().map(|key| (w, key)))
            .collect())
    }

    /// Wrapped → key: cache hits, plus ONE unwrap call for every miss nobody
    /// is already unwrapping. What does not unwrap is absent; a provider that
    /// cannot be asked is the error.
    pub async fn unwrap_keys(
        &self,
        wrapped: &[String],
    ) -> Result<HashMap<String, DataKey>, KeysUnavailable> {
        let now = (self.clock)();
        let mut out = HashMap::new();
        let mut waits = Vec::new();
        {
            let mut keys = self.keys();
            let mut misses: Vec<String> = Vec::new();
            for w in wrapped {
                if out.contains_key(w) || misses.contains(w) {
                    continue;
                }
                if waits
                    .iter()
                    .any(|(_, wanted): &(_, Vec<String>)| wanted.contains(w))
                {
                    continue;
                }
                if let Some(hit) = keys.lookup(w, now) {
                    self.metrics.count_cache_hit();
                    out.insert(w.clone(), hit);
                    continue;
                }
                self.metrics.count_cache_miss();
                match keys.pending.get(w) {
                    Some(in_flight) => waits.push((in_flight.clone(), vec![w.clone()])),
                    None => misses.push(w.clone()),
                }
            }
            if !misses.is_empty() {
                let batch = Arc::new(Batch {
                    misses: misses.clone(),
                    generation: keys.generation,
                    now,
                    result: OnceCell::new(),
                });
                for w in &misses {
                    keys.pending.insert(w.clone(), batch.clone());
                }
                waits.push((batch, misses));
            }
        }
        let settled = waits
            .into_iter()
            .map(|(batch, wanted)| self.settled(batch, wanted));
        for got in try_join_all(settled).await? {
            out.extend(got);
        }
        Ok(out)
    }

    /// The keys of the conversations the viewer may see, for one page. RLS
    /// filters the read: a conversation the viewer is not in has no entry.
    pub async fn conversation_keys(
        &self,
        tx: &mut ViewerTx,
        ids: &[i64],
    ) -> Result<HashMap<i64, DataKey>, DmError> {
        let wrapped = wrapped_conversation_keys(tx, ids).await?;
        let all: Vec<String> = wrapped.iter().map(|(_, w)| w.clone()).collect();
        let keys = self.unwrap_keys(&all).await?;
        Ok(wrapped
            .into_iter()
            .filter_map(|(id, w)| keys.get(&w).cloned().map(|key| (id, key)))
            .collect())
    }

    /// The key behind each report the viewer may moderate
    /// (`app_dm_report_keys`: moderators are not participants).
    pub async fn report_keys(
        &self,
        tx: &mut ViewerTx,
        report_ids: &[i64],
    ) -> Result<HashMap<i64, ReportKey>, DmError> {
        let mut unique: Vec<i64> = report_ids.iter().copied().filter(|id| *id > 0).collect();
        unique.sort_unstable();
        unique.dedup();
        if unique.is_empty() {
            return Ok(HashMap::new());
        }
        let rows: Vec<(i64, i64, String)> = sqlx::query_as(
            "SELECT report_id, conversation_id, dek_wrapped FROM app_dm_report_keys($1::bigint[])",
        )
        .bind(&unique)
        .fetch_all(tx.conn())
        .await?;
        let all: Vec<String> = rows.iter().map(|(_, _, w)| w.clone()).collect();
        let keys = self.unwrap_keys(&all).await?;
        Ok(rows
            .into_iter()
            .filter_map(|(report_id, conversation_id, w)| {
                let key = keys.get(&w)?.clone();
                Some((
                    report_id,
                    ReportKey {
                        conversation_id,
                        key,
                    },
                ))
            })
            .collect())
    }

    /// A fresh key for a NEW conversation, already cached under its wrapped
    /// form, which is what the caller stores.
    pub async fn new_conversation_key(&self) -> Result<(DataKey, String), KeysUnavailable> {
        let started = self.keys().generation;
        let (key, wrapped) = self.provider.new_data_key().await?;
        let mut keys = self.keys();
        if started == keys.generation {
            keys.remember(&wrapped, &key, (self.clock)());
        }
        Ok((key, wrapped))
    }

    /// THE KEY A WRITE SEALS UNDER, creating one for a conversation from
    /// before encryption on its first write.
    ///
    /// A stored key that does not unwrap is REFUSED, not replaced: writing
    /// under a new key would leave everything already sealed unreadable.
    ///
    /// TWO FIRST WRITERS both see no key and both mint one; the UPDATE lets
    /// exactly one store it (the other waits on the row lock and then matches
    /// nothing), and the loser re-reads the winner's key in a new statement
    /// and seals under THAT. Fetch the key BEFORE locking the conversation
    /// row, so no OpenBao round trip happens while that lock is held.
    pub async fn ensure_conversation_key(
        &self,
        tx: &mut ViewerTx,
        id: i64,
    ) -> Result<DataKey, DmError> {
        if let Some((_, stored)) = wrapped_conversation_keys(tx, &[id]).await?.pop() {
            let key = self.unwrap_keys(std::slice::from_ref(&stored)).await?;
            return key.get(&stored).cloned().ok_or_else(|| {
                KeysUnavailable::new(format!("conversation {id}: its key does not unwrap")).into()
            });
        }
        let (fresh, wrapped) = self.new_conversation_key().await?;
        if set_conversation_key_if_missing(tx, id, &wrapped).await? {
            return Ok(fresh);
        }
        // Never stored and never used, so it is forgotten.
        self.keys().drop_entry(&wrapped);
        drop(fresh);
        self.conversation_keys(tx, &[id])
            .await?
            .remove(&id)
            .ok_or_else(|| {
                KeysUnavailable::new(format!(
                    "conversation {id}: no key after a concurrent create"
                ))
                .into()
            })
    }

    /// Re-wrap under the newest key version, for the rotation job. The data
    /// keys do not change. A refusal comes back as it is.
    pub async fn rewrap(&self, wrapped: &[String]) -> Result<Vec<String>, ProviderError> {
        self.provider.rewrap(wrapped).await
    }

    /// Ask the provider an authenticated no-op. Its result lands in the
    /// gauge and the error counter. Always fine for the local provider.
    pub async fn probe(&self) -> Result<(), KeysUnavailable> {
        self.provider.probe().await
    }

    /// THE REACHABILITY PROBE: what makes the "backend cannot reach OpenBao"
    /// alert fire even when nobody is reading a DM. At once and then every
    /// `interval` (`PROBE_INTERVAL` is the original's). Nothing is started for
    /// the local provider. Needs a tokio runtime.
    pub fn start_probe(self: &Arc<Self>, interval: Duration) -> ProbeHandle {
        if matches!(self.provider, KeyProvider::Local(_)) {
            return ProbeHandle(None);
        }
        let dm = self.clone();
        ProbeHandle(Some(tokio::spawn(async move {
            let mut ticks = tokio::time::interval(interval);
            loop {
                ticks.tick().await;
                // Counted and gauged by the client; nothing to add here.
                let _ = dm.probe().await;
            }
        })))
    }

    /// Wipe and forget every cached key, and keep any unwrap under way from
    /// refilling the cache. `forgetDmKeys`: for tests, and nothing else.
    pub fn forget_keys(&self) {
        let mut keys = self.keys();
        keys.cache.clear();
        keys.order.clear();
        keys.pending.clear();
        keys.generation += 1;
    }
}

/// The running probe. Dropping it leaves the probe running, as discarding
/// the original's stop function does.
pub struct ProbeHandle(Option<tokio::task::JoinHandle<()>>);

impl ProbeHandle {
    pub fn stop(self) {
        if let Some(task) = self.0 {
            task.abort();
        }
    }
}

/// `wrappedConversationKeys`: the only read of `conversations.dek_wrapped`.
/// Under the viewer it is filtered by RLS like any other read.
async fn wrapped_conversation_keys(
    tx: &mut ViewerTx,
    ids: &[i64],
) -> Result<Vec<(i64, String)>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as(
        "SELECT id, dek_wrapped FROM conversations WHERE id = ANY($1) AND dek_wrapped IS NOT NULL",
    )
    .bind(ids)
    .fetch_all(tx.conn())
    .await
}

/// `setConversationKeyIfMissing`: store a first key, only if there is none.
/// `updated_at` does not move (that column is the inbox fingerprint, and a
/// key is not news). `false` means somebody else's key won.
async fn set_conversation_key_if_missing(
    tx: &mut ViewerTx,
    id: i64,
    wrapped: &str,
) -> Result<bool, sqlx::Error> {
    let stored: Option<(i64,)> = sqlx::query_as(
        "UPDATE conversations SET dek_wrapped = $1 WHERE id = $2 AND dek_wrapped IS NULL RETURNING id",
    )
    .bind(wrapped)
    .bind(id)
    .fetch_optional(tx.conn())
    .await?;
    Ok(stored.is_some())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    /// The literals are what sealed.ts builds for the same arguments.
    #[test]
    fn associated_data_names_the_table_the_row_the_field_and_the_conversation() {
        for (field, aad) in [
            (
                FieldRef::message(4711, 12, MessageField::BodyRaw),
                "messages:4711:body_raw:c=12",
            ),
            (
                FieldRef::message(4711, 12, MessageField::BodyHtml),
                "messages:4711:body_html:c=12",
            ),
            (
                FieldRef::message(4711, 12, MessageField::BodyBlocks),
                "messages:4711:body_blocks:c=12",
            ),
            (
                FieldRef::message(4711, 12, MessageField::ActionText),
                "messages:4711:action_text:c=12",
            ),
            (FieldRef::name(12), "conversations:12:name:c=12"),
            (FieldRef::excerpt(9, 12), "notifications:9:excerpt:c=12"),
            (FieldRef::snapshot(5, 0, 12), "dm_reports:5:snapshot:0:c=12"),
            (
                FieldRef::snapshot_picture(5, 2, 1, 12),
                "dm_reports:5:snapshot:2:picture:1:c=12",
            ),
            (
                FieldRef::transcript(7, 12),
                "group_bot_traces:7:transcript:c=12",
            ),
            (
                FieldRef::attachment_alt(4711, 33, 12),
                "message_attachments:4711:33:alt_text:c=12",
            ),
            (
                FieldRef::import_item(3, 14, 12),
                "messenger_import_items:3:14:body:c=12",
            ),
            // encodeURIComponent("a b/ø!~*'()-_.%") in Node.
            (
                FieldRef::stored_response(42, "a b/ø!~*'()-_.%", 12),
                "idempotency_keys:42:a%20b%2F%C3%B8!~*'()-_.%25:body:c=12",
            ),
        ] {
            assert_eq!(field.aad(), aad);
        }
    }

    #[test]
    fn a_field_sealed_for_one_row_does_not_open_as_another() {
        let key = DataKey::from_bytes([7; 32]);
        let here = FieldRef::message(4711, 12, MessageField::BodyRaw);
        let sealed = seal_field(&key, &here, "hemmelig");
        assert_eq!(open_field(&key, &here, &sealed).unwrap(), "hemmelig");
        for elsewhere in [
            FieldRef::message(4712, 12, MessageField::BodyRaw),
            FieldRef::message(4711, 12, MessageField::BodyHtml),
            FieldRef::message(4711, 13, MessageField::BodyRaw),
            FieldRef::name(12),
        ] {
            assert_eq!(
                open_field(&key, &elsewhere, &sealed),
                Err(OpenError::Auth),
                "{}",
                elsewhere.aad()
            );
        }
        // Another conversation's key, the right row.
        let other = DataKey::from_bytes([8; 32]);
        assert_eq!(open_field(&other, &here, &sealed), Err(OpenError::Auth));
    }

    #[test]
    fn a_key_never_shows_in_debug_output() {
        let key = DataKey::from_bytes([7; 32]);
        assert_eq!(format!("{key:?}"), "DataKey(..)");
        let report = ReportKey {
            conversation_id: 12,
            key,
        };
        assert!(!format!("{report:?}").contains('7'));
    }

    fn local() -> DmCrypto {
        DmCrypto::new(DmConfig::Local {
            kek: Zeroizing::new([9; 32]),
        })
        .unwrap()
    }

    #[tokio::test]
    async fn a_new_key_is_cached_under_its_wrapped_form() {
        let dm = local();
        let (key, wrapped) = dm.new_conversation_key().await.unwrap();
        let got = dm
            .unwrap_keys(std::slice::from_ref(&wrapped))
            .await
            .unwrap();
        assert_eq!(got[&wrapped].bytes(), key.bytes());
        assert_eq!((dm.metrics().cache_hits(), dm.metrics().unwraps()), (1, 0));
    }

    #[tokio::test]
    async fn what_does_not_unwrap_is_absent_not_an_error() {
        let dm = local();
        let (_, wrapped) = dm.new_conversation_key().await.unwrap();
        let other = "local:v1:AAAA".to_owned();
        let got = dm
            .unwrap_keys(&[wrapped.clone(), other.clone(), wrapped.clone()])
            .await
            .unwrap();
        assert!(got.contains_key(&wrapped) && !got.contains_key(&other));
        assert_eq!(got.len(), 1);
    }

    #[tokio::test]
    async fn forgetting_wipes_the_cache() {
        let dm = local();
        let (_, wrapped) = dm.new_conversation_key().await.unwrap();
        dm.forget_keys();
        dm.unwrap_keys(std::slice::from_ref(&wrapped))
            .await
            .unwrap();
        assert_eq!(
            (
                dm.metrics().cache_hits(),
                dm.metrics().cache_misses(),
                dm.metrics().unwraps()
            ),
            (0, 1, 1)
        );
    }

    /// An OpenBao that accepts the connection and never answers.
    async fn silent_openbao() -> (tokio::net::TcpListener, DmCrypto) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let dm = DmCrypto::new(DmConfig::OpenBao(OpenBaoOptions {
            addr: format!("http://{}", listener.local_addr().unwrap()),
            transit_mount: "transit-dm".into(),
            key_name: "theta-dm".into(),
            auth: OpenBaoAuth::Token {
                token: "dev-token".into(),
            },
            timeout: Duration::from_secs(30),
            extra_ca_file: None,
        }))
        .unwrap();
        (listener, dm)
    }

    #[tokio::test]
    async fn a_request_that_goes_away_leaves_no_unwrap_behind() {
        let (_listener, dm) = silent_openbao().await;
        let wanted = ["vault:v1:a".to_owned(), "vault:v1:b".to_owned()];
        let short = Duration::from_millis(50);

        // The only caller is dropped mid-unwrap: nothing stays pending.
        assert!(
            tokio::time::timeout(short, dm.unwrap_keys(&wanted))
                .await
                .is_err()
        );
        assert!(dm.keys().pending.is_empty());

        // Two callers, one dropped: the other still waits, so the batch stays
        // for a third to share; when the last goes, so does the batch.
        let mut patient = Box::pin(dm.unwrap_keys(&wanted));
        assert!(tokio::time::timeout(short, &mut patient).await.is_err());
        let passing = dm.unwrap_keys(&wanted[..1]);
        assert!(tokio::time::timeout(short, passing).await.is_err());
        assert_eq!(dm.keys().pending.len(), 2);
        drop(patient);
        assert!(dm.keys().pending.is_empty());
    }

    #[test]
    fn the_cache_holds_a_capped_number_of_keys_oldest_out_first() {
        let mut keys = Keys::default();
        let key = DataKey::from_bytes([1; 32]);
        for i in 0..=KEY_CACHE_CAP {
            keys.remember(&format!("w{i}"), &key, 0);
        }
        assert_eq!(keys.cache.len(), KEY_CACHE_CAP);
        assert!(keys.lookup("w0", 1).is_none(), "the oldest went");
        assert!(keys.lookup("w1", 1).is_some());
        // Remembering again moves a key to the back of the queue.
        keys.remember("w1", &key, 0);
        keys.remember("one-more", &key, 0);
        assert!(keys.lookup("w1", 1).is_some());
        assert!(keys.lookup("w2", 1).is_none());
        assert_eq!(keys.cache.len(), keys.order.len());
    }

    #[test]
    fn a_cached_key_lasts_five_minutes() {
        let mut keys = Keys::default();
        keys.remember("w", &DataKey::from_bytes([1; 32]), 1_000);
        assert!(keys.lookup("w", 1_000 + KEY_CACHE_TTL_MS - 1).is_some());
        assert!(keys.lookup("w", 1_000 + KEY_CACHE_TTL_MS).is_none());
        assert!(keys.cache.is_empty() && keys.order.is_empty());
    }
}
