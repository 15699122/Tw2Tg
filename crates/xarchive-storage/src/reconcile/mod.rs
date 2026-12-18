//! Bidirectional channel reconciliation subsystem (Tw2TG v0.5.0 Batch 2).

pub mod album_grouper;
pub mod backfill;
pub mod desktop_json;
pub mod engine;
pub mod export;
pub mod queries;

pub use album_grouper::{
    GroupOrigin, KnownDeliveryAnchor, RemoteMediaGroup, group_remote_messages,
};
pub use desktop_json::{
    DesktopResultJsonProvider, extract_tweet_ids_from_text, normalize_telegram_chat_id,
    parse_desktop_result_json,
};
pub use engine::{reconcile_channel, reconcile_snapshot};
pub use export::{
    build_reconcile_retry_candidates, export_reconcile_report_to_file,
    export_reconcile_report_to_string,
};
