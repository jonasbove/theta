//! The address of one upload at one rendition, and whether it carries a
//! signature. Ported from `backend/src/modules/media/sign-url.ts`
//! (`mediaUrlV1Variant`, `signatureExpiry`), `publicTierFor` in
//! `backend/src/data/media.ts` and the variant names in
//! `backend/src/modules/media/variants.ts`.
//!
//! ```text
//! public tier      /api/v1/media/<id>/<variant>
//! protected tier   /api/v1/media/<id>/<variant>?exp=<unix>&sig=<kid>.<b64url>
//!
//! sig = HMAC-SHA256(purpose_key("media-url", active kid),
//!                   "mediav1:<id>:<variant>:<exp>")
//! ```
//!
//! The expiry is rounded: `(floor(now / window) + 2) * window`, the second
//! boundary after the window `now` falls in, so every viewer inside one
//! window is handed a byte-identical URL.
//!
//! WHICH TIER is not the caller's to guess from what it happens to hold (a
//! group's privacy level): an upload is public tier when ANYTHING that
//! references it is visible to the anonymous viewer, and that is one
//! statement, [`public_tier`].
//!
//! NOT PORTED: the in-process tier cache (`modules/media/cache.ts`), which
//! remembers an upload as public for `MEDIA_PUBLIC_CACHE_TTL_SECONDS`. Without
//! it every answer asks the database, which is slower and never stale. Nor is
//! verifying a signature: that belongs to the byte routes.

use std::collections::HashSet;

use crate::crypto::{KeyRing, Purpose};
use crate::db::ViewerTx;
use crate::{AppState, Error};

/// `MEDIA_V1_PREFIX`.
pub const MEDIA_V1_PREFIX: &str = "/api/v1/media";

/// The `full` rendition's variant: the original bytes (a document).
pub const FULL_VARIANT: &str = "full";
/// `COVER_VARIANT`: a cover, capped at 2048 px.
pub const COVER_VARIANT: &str = "cover";
/// A cover's thumbnail and its 2x (two of `AVATAR_SIZES`' `s<n>` variants).
pub const THUMB_VARIANT: &str = "s96";
pub const THUMB_VARIANT_2X: &str = "s240";
/// `SQUARE_VARIANT` and `SQUARE_VARIANT_2X`: the square crops.
pub const SQUARE_VARIANT: &str = "sq96";
pub const SQUARE_VARIANT_2X: &str = "sq192";

/// `signatureExpiry`: the expiry every URL minted in this window shares, in
/// unix seconds. `now_ms` is `Date.now()`.
pub fn signature_expiry(now_ms: i64, window_seconds: u64) -> i64 {
    let window = i64::try_from(window_seconds.max(1)).unwrap_or(i64::MAX);
    let seconds = now_ms.div_euclid(1000);
    (seconds.div_euclid(window) + 2).saturating_mul(window)
}

/// Mints media URLs at one instant: every URL of one response carries the
/// same expiry, as the original's do within a window.
#[derive(Clone, Copy)]
pub struct Signer<'a> {
    keys: &'a KeyRing,
    window_seconds: u64,
    now_ms: i64,
}

impl<'a> Signer<'a> {
    /// The signer for a response written now.
    pub fn now(state: &'a AppState) -> Self {
        Self::at(
            &state.keys,
            state.settings.media_signed_window_seconds,
            chrono::Utc::now().timestamp_millis(),
        )
    }

    pub fn at(keys: &'a KeyRing, window_seconds: u64, now_ms: i64) -> Self {
        Self {
            keys,
            window_seconds,
            now_ms,
        }
    }

    /// `mediaUrlV1Variant`. `is_public` comes from [`public_tier`] and
    /// decides only whether the signature is attached.
    pub fn variant_url(&self, upload_id: i64, variant: &str, is_public: bool) -> String {
        let path = format!("{MEDIA_V1_PREFIX}/{upload_id}/{variant}");
        if is_public {
            return path;
        }
        let exp = signature_expiry(self.now_ms, self.window_seconds);
        let signature = self.keys.sign_with_key_id(
            Purpose::MediaUrl,
            &format!("mediav1:{upload_id}:{variant}:{exp}"),
        );
        format!("{path}?exp={exp}&sig={signature}")
    }

    /// `mediaUrlV1VariantOrNull`: `None` in, `None` out.
    pub fn variant_url_or_null(
        &self,
        upload_id: Option<i64>,
        variant: &str,
        is_public: bool,
    ) -> Option<String> {
        upload_id.map(|id| self.variant_url(id, variant, is_public))
    }
}

/// `referencedAndVisible(null)`: the upload `upl` is referenced by something
/// the ANONYMOUS viewer may see. The text is the one the original sends
/// (`visibility.ts` with no viewer has no parameters), kept verbatim: it is
/// the definition of "public tier", and the same upload can be referenced by
/// more than the thing the caller is serializing.
const REFERENCED_AND_VISIBLE_TO_ANYONE: &str = r#"(
       EXISTS (SELECT 1 FROM users usr
                WHERE usr.avatar_upload_id = upl.id
                  AND usr.deleted_at IS NULL)
    OR EXISTS (SELECT 1 FROM post_attachments pat
                 JOIN posts pst ON pst.id = pat.post_id
                WHERE pat.upload_id = upl.id
                  AND pst.deleted_at IS NULL
                  AND pst.published_at IS NOT NULL
                  AND ((EXISTS (
    SELECT 1 FROM groups g
    WHERE g.id = pst.group_id
      AND g.deleted_at IS NULL
      AND g.privacy_level = 'public_group'
      AND (g.parent_id IS NULL OR g.audience = 'open')
  ) AND (
    pst.container_type = 'group'
    OR EXISTS (
      SELECT 1 FROM events pcv
       WHERE pcv.id = pst.container_id
         AND pcv.deleted_at IS NULL
         AND (NOT pcv.is_private AND EXISTS (
    SELECT 1 FROM event_groups eg
    WHERE eg.event_id = pcv.id
      AND EXISTS (
    SELECT 1 FROM groups g
    WHERE g.id = eg.group_id
      AND g.deleted_at IS NULL
      AND g.privacy_level = 'public_group'
      AND (g.parent_id IS NULL OR g.audience = 'open')
  )
  ))
    )
  )) OR ((
    pst.is_public
    AND pst.parent_id IS NULL
    AND pst.container_type = 'group'
    AND EXISTS (
      SELECT 1 FROM groups g
      WHERE g.id = pst.group_id
        AND g.deleted_at IS NULL
        AND g.allow_public_posts
        AND (g.parent_id IS NULL OR g.audience = 'open')
    )
  )
                  AND pst.hidden_at IS NULL)))
    OR EXISTS (SELECT 1 FROM groups gcv
                WHERE gcv.cover_image_id = upl.id
                  AND EXISTS (
    SELECT 1 FROM groups g
    WHERE g.id = gcv.id
      AND g.deleted_at IS NULL
      AND (g.parent_id IS NULL OR g.audience = 'open')
  ))
    OR EXISTS (SELECT 1 FROM user_profiles prf
                WHERE prf.cover_image_id = upl.id)
    OR EXISTS (SELECT 1 FROM custom_emojis emo
                WHERE emo.upload_id = upl.id
                  AND EXISTS (
    SELECT 1 FROM groups g
    WHERE g.id = emo.group_id
      AND g.deleted_at IS NULL
      AND g.privacy_level = 'public_group'
      AND (g.parent_id IS NULL OR g.audience = 'open')
  ))
    OR EXISTS (SELECT 1 FROM events evt
                WHERE evt.cover_image_id = upl.id
                  AND ((NOT evt.is_private AND EXISTS (
    SELECT 1 FROM event_groups eg
    WHERE eg.event_id = evt.id
      AND EXISTS (
    SELECT 1 FROM groups g
    WHERE g.id = eg.group_id
      AND g.deleted_at IS NULL
      AND g.privacy_level = 'public_group'
      AND (g.parent_id IS NULL OR g.audience = 'open')
  )
  ))
    OR ((
    evt.is_public
    AND NOT evt.is_private
    AND EXISTS (
      SELECT 1 FROM event_groups epg
        JOIN groups epgg ON epgg.id = epg.group_id
       WHERE epg.event_id = evt.id
         AND epgg.deleted_at IS NULL
         AND epgg.allow_public_posts
         AND (epgg.parent_id IS NULL OR epgg.audience = 'open')
    )
  ) OR evt.groupless)))
    OR EXISTS (SELECT 1 FROM documents doc
                WHERE doc.upload_id = upl.id
                  AND EXISTS (
    SELECT 1 FROM groups g
    WHERE g.id = doc.group_id
      AND g.deleted_at IS NULL
      AND g.privacy_level = 'public_group'
      AND (g.parent_id IS NULL OR g.audience = 'open')
  ))
    OR EXISTS (SELECT 1 FROM message_attachments mat
                 JOIN messages msg ON msg.id = mat.message_id
                WHERE mat.upload_id = upl.id
                  AND msg.deleted_at IS NULL
                  AND msg.published_at IS NOT NULL
                  AND false)
  )"#;

/// `publicTierFor`: which of these uploads are public tier. One statement for
/// the whole page, inside the caller's transaction: the predicate is the
/// anonymous viewer's, the rows it reads are the ones row-level security
/// shows the caller's viewer, exactly as the original runs it.
pub async fn public_tier(tx: &mut ViewerTx, upload_ids: &[i64]) -> Result<HashSet<i64>, Error> {
    let mut ids: Vec<i64> = upload_ids.iter().copied().filter(|id| *id > 0).collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        return Ok(HashSet::new());
    }
    let rows: Vec<i64> = sqlx::query_scalar(&format!(
        "SELECT upl.id FROM uploads upl WHERE upl.id = ANY($1) AND {REFERENCED_AND_VISIBLE_TO_ANYONE}"
    ))
    .bind(&ids)
    .fetch_all(tx.conn())
    .await?;
    Ok(rows.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_expiry_is_two_boundaries_out() {
        // The first and the last second of a window share an expiry.
        assert_eq!(signature_expiry(7_200_000, 3600), 14_400);
        assert_eq!(signature_expiry(10_799_999, 3600), 14_400);
        assert_eq!(signature_expiry(10_800_000, 3600), 18_000);
        assert_eq!(signature_expiry(5_000, 2), 8);
        assert_eq!(signature_expiry(5_999, 2), 8);
        assert_eq!(signature_expiry(6_000, 2), 10);
    }

    #[test]
    fn a_public_url_carries_no_credential() {
        let keys = KeyRing::dev(b"dev-insecure-master-key-00000000");
        let signer = Signer::at(&keys, 3600, 0);
        assert_eq!(
            signer.variant_url(42, COVER_VARIANT, true),
            "/api/v1/media/42/cover"
        );
        assert_eq!(signer.variant_url_or_null(None, "s96", false), None);
    }
}
