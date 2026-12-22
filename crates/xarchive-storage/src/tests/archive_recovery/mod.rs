//! Archive recovery dispatch, attempt claims and v2 finalization.

mod cancellation;
mod claims;
mod dispatch;
mod v2_committed;
mod v2_finalization;

use super::*;
use crate::{ArchiveService, FileStore};
use xarchive_core::JobState;

fn test_candidate_metadata(
    tweet_id: &str,
    media: Vec<xarchive_core::ArchiveMedia>,
) -> ArchiveMetadata {
    ArchiveMetadata {
        schema_version: 1,
        tweet_id: tweet_id.into(),
        url: format!("https://x.com/a/status/{tweet_id}"),
        tweet_type: "post".into(),
        author: xarchive_core::ArchiveAuthor {
            user_id: None,
            username: None,
            display_name: None,
        },
        created_at: None,
        text: "recovery candidate".into(),
        media,
        archived_at: "now".into(),
        reply_to: None,
        quoted_tweet: None,
    }
}
