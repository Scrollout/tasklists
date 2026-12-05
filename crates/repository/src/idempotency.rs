//! Idempotency keys (FR-015, research R3).
//!
//! The key row is claimed with `ON CONFLICT DO NOTHING` as the first statement of each write
//! transaction. A concurrent claim of the same key waits on the unique index until the other
//! transaction ends; then it replays the stored response (same fingerprint) or reports the key
//! as reused (different fingerprint). Only successful responses are stored: rejected or failed
//! requests roll back, key row included.

use domain::IdempotencyKey;
use domain::ports::{RequestFingerprint, StoredResponse, WriteRequest};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, postgres::PgQueryResult};

/// Result of claiming a key.
pub(crate) enum Claim {
    /// First use: go ahead and store the response with [`complete`].
    New,
    /// Used before with the same request.
    Replay(StoredResponse),
    /// Used before with a different request.
    Reused,
}

/// SHA-256 over the length-prefixed method, path, body, and `If-Match` (when present).
pub(crate) fn fingerprint_hash(fingerprint: &RequestFingerprint) -> [u8; 32] {
    let mut hasher = Sha256::new();
    let if_match = fingerprint.if_match.as_deref().map(str::as_bytes);
    for part in [
        fingerprint.method.as_bytes(),
        fingerprint.path.as_bytes(),
        &fingerprint.body,
    ]
    .into_iter()
    .chain(if_match)
    {
        hasher.update((part.len() as u64).to_be_bytes());
        hasher.update(part);
    }
    hasher.finalize().into()
}

/// Claims the key. If the conflicting row is gone when it is read (the sweeper deleted it
/// after it expired), the request is new: the claim runs once more.
pub(crate) async fn claim(
    connection: &mut PgConnection,
    write: &WriteRequest,
) -> Result<Claim, sqlx::Error> {
    if let Some(claim) = try_claim(connection, write).await? {
        return Ok(claim);
    }
    // The second attempt cannot meet an expired row again: the sweeper deleted it, and a
    // conflict now is a live row. If it is gone once more, storage fails the request.
    try_claim(connection, write)
        .await?
        .ok_or(sqlx::Error::RowNotFound)
}

/// One claim attempt; `None` if the conflicting row vanished before it was read.
async fn try_claim(
    connection: &mut PgConnection,
    write: &WriteRequest,
) -> Result<Option<Claim>, sqlx::Error> {
    let hash = fingerprint_hash(&write.fingerprint);
    let claimed: PgQueryResult = sqlx::query_file!(
        "queries/insert_idempotency_key.sql",
        write.key.as_uuid(),
        &hash[..],
        write.received_at.as_offset_date_time(),
    )
    .execute(&mut *connection)
    .await?;
    if claimed.rows_affected() == 1 {
        return Ok(Some(Claim::New));
    }
    let Some(stored) = sqlx::query_file!("queries/select_idempotency_key.sql", write.key.as_uuid())
        .fetch_optional(&mut *connection)
        .await?
    else {
        return Ok(None);
    };
    if stored.fingerprint != hash {
        return Ok(Some(Claim::Reused));
    }
    let status = u16::try_from(stored.response_status)
        .map_err(|error| sqlx::Error::Decode(Box::new(error)))?;
    Ok(Some(Claim::Replay(StoredResponse {
        status,
        body: stored.response_body,
    })))
}

pub(crate) async fn complete(
    connection: &mut PgConnection,
    key: IdempotencyKey,
    response: &StoredResponse,
) -> Result<(), sqlx::Error> {
    let status =
        i16::try_from(response.status).map_err(|error| sqlx::Error::Encode(Box::new(error)))?;
    sqlx::query_file!(
        "queries/complete_idempotency_key.sql",
        key.as_uuid(),
        status,
        response.body
    )
    .execute(connection)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fingerprint(method: &str, path: &str, body: &[u8]) -> RequestFingerprint {
        RequestFingerprint {
            method: method.to_owned(),
            path: path.to_owned(),
            body: body.to_vec(),
            if_match: None,
        }
    }

    #[test]
    fn fingerprint_parts_cannot_shift() {
        let a = fingerprint("POST", "/a", b"bc");
        let b = fingerprint("POST", "/ab", b"c");
        assert_ne!(fingerprint_hash(&a), fingerprint_hash(&b));
        assert_eq!(fingerprint_hash(&a), fingerprint_hash(&a.clone()));
    }

    #[test]
    fn fingerprint_covers_if_match() {
        let without = fingerprint("PUT", "/a", b"b");
        let with = |tag: &str| RequestFingerprint {
            if_match: Some(tag.to_owned()),
            ..without.clone()
        };
        assert_ne!(fingerprint_hash(&without), fingerprint_hash(&with("\"1\"")));
        assert_ne!(
            fingerprint_hash(&with("\"1\"")),
            fingerprint_hash(&with("\"5\""))
        );
    }
}
