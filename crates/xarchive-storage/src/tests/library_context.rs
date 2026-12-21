//! Library thread/quote context and auto-tag rule behavior.

use super::*;

struct Fixture {
    db: Database,
}

impl Fixture {
    fn new() -> Self {
        let db = Database::open_in_memory().expect("open in-memory db");
        db.upsert_user("100", Some("alice"), Some("Alice"), "2026-12-10T09:00:00Z")
            .expect("alice");
        db.upsert_user("200", Some("bob"), Some("Bob"), "2026-12-10T09:00:00Z")
            .expect("bob");
        Self { db }
    }

    fn user_row(&self, x_user_id: &str) -> i64 {
        self.db
            .connection
            .query_row(
                "SELECT id FROM users WHERE x_user_id = ?1",
                [x_user_id],
                |row| row.get(0),
            )
            .or_else(|_| {
                self.db
                    .connection
                    .query_row("SELECT id FROM users LIMIT 1", [], |row| row.get(0))
            })
            .expect("user row")
    }

    #[allow(clippy::too_many_arguments)]
    fn archived(
        &self,
        tweet_id: &str,
        user: &str,
        text: &str,
        created: &str,
        reply_to: Option<&str>,
        quoted: Option<&str>,
        media: &[&str],
    ) -> i64 {
        let row = self
            .db
            .insert_tweet_for_user(
                tweet_id,
                &format!("https://x.com/u/status/{tweet_id}"),
                "post",
                text,
                Some(self.user_row(user)),
                created,
            )
            .expect("insert tweet");
        self.db
            .connection
            .execute(
                "UPDATE tweets SET archive_directory = ?2, archived_at = ?3, reply_to_tweet_id = ?4, quoted_tweet_id = ?5 WHERE id = ?1",
                params![row, format!("u/{tweet_id}"), created, reply_to, quoted],
            )
            .expect("mark archived");
        for (index, kind) in media.iter().enumerate() {
            self.db
                .connection
                .execute(
                    "INSERT INTO media (tweet_id, media_index, media_type, relative_path, mime_type, size_bytes, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, 'x/y', 1, ?5, ?5)",
                    params![row, index as i64 + 1, kind, format!("{:02}.bin", index + 1), created],
                )
                .expect("media");
        }
        row
    }
}

#[test]
fn context_resolves_thread_ancestors_replies_and_quote() {
    let fx = Fixture::new();
    fx.archived(
        "1",
        "100",
        "root",
        "2026-12-10T10:00:00Z",
        None,
        None,
        &["photo"],
    );
    fx.archived(
        "2",
        "100",
        "mid",
        "2026-12-10T10:01:00Z",
        Some("1"),
        None,
        &[],
    );
    fx.archived(
        "3",
        "100",
        "leaf",
        "2026-12-10T10:02:00Z",
        Some("2"),
        Some("9"),
        &[],
    );
    fx.archived(
        "4",
        "100",
        "reply",
        "2026-12-10T10:03:00Z",
        Some("3"),
        None,
        &["video"],
    );
    fx.archived(
        "9",
        "100",
        "quoted",
        "2026-12-10T09:00:00Z",
        None,
        None,
        &["photo"],
    );

    let context = fx
        .db
        .get_archived_tweet_context("3")
        .expect("context")
        .expect("exists");
    let ancestors: Vec<_> = context
        .ancestors
        .iter()
        .map(|d| d.card.tweet_id.as_str())
        .collect();
    assert_eq!(ancestors, ["1", "2"]);
    assert!(context.missing_ancestor_id.is_none());
    assert_eq!(context.replies.len(), 1);
    assert_eq!(context.replies[0].card.tweet_id, "4");
    let quoted = context.quoted.expect("quote");
    assert_eq!(quoted.tweet_id, "9");
    assert_eq!(quoted.detail.expect("archived quote").media.len(), 1);
}

#[test]
fn context_reports_missing_parent_unarchived_quote_and_cycles() {
    let fx = Fixture::new();
    fx.archived(
        "20",
        "100",
        "orphan",
        "2026-12-10T10:00:00Z",
        Some("19"),
        Some("77"),
        &[],
    );
    let context = fx.db.get_archived_tweet_context("20").unwrap().unwrap();
    assert!(context.ancestors.is_empty());
    assert_eq!(context.missing_ancestor_id.as_deref(), Some("19"));
    let quoted = context.quoted.unwrap();
    assert_eq!(quoted.tweet_id, "77");
    assert!(quoted.detail.is_none());

    fx.archived(
        "30",
        "100",
        "a",
        "2026-12-10T10:00:00Z",
        Some("31"),
        None,
        &[],
    );
    fx.archived(
        "31",
        "100",
        "b",
        "2026-12-10T10:01:00Z",
        Some("30"),
        None,
        &[],
    );
    let cyclic = fx.db.get_archived_tweet_context("30").unwrap().unwrap();
    assert!(cyclic.ancestors.len() <= 1);
    assert!(fx.db.get_archived_tweet_context("404").unwrap().is_none());
}

#[test]
fn auto_tag_rules_validate_match_and_reapply() {
    let fx = Fixture::new();
    fx.archived(
        "1",
        "100",
        "Product LAUNCH 2026",
        "2026-12-10T10:00:00Z",
        None,
        None,
        &["photo"],
    );
    fx.archived(
        "2",
        "200",
        "plain text",
        "2026-12-10T10:01:00Z",
        None,
        None,
        &["video"],
    );

    assert!(fx.db.add_auto_tag_rule("bogus", "x", "t", "now").is_err());
    assert!(
        fx.db
            .add_auto_tag_rule("text_regex", "(", "t", "now")
            .is_err()
    );
    assert!(
        fx.db
            .add_auto_tag_rule("media_type", "audio", "t", "now")
            .is_err()
    );
    assert!(
        fx.db
            .add_auto_tag_rule("username", "@bob", "bad\ntag", "now")
            .is_err()
    );

    fx.db
        .add_auto_tag_rule("username", "@Bob", "bob-fan", "now")
        .unwrap();
    fx.db
        .add_auto_tag_rule("text_regex", r"launch\s+\d{4}", "launch", "now")
        .unwrap();
    fx.db
        .add_auto_tag_rule("media_type", "image", "pics", "now")
        .unwrap();
    let video = fx
        .db
        .add_auto_tag_rule("media_type", "video", "clips", "now")
        .unwrap();
    assert!(
        fx.db
            .add_auto_tag_rule("media_type", "video", "clips", "now")
            .is_err()
    );

    assert_eq!(
        fx.db
            .count_auto_tag_rule_matches("text_contains", "plain")
            .unwrap(),
        1
    );

    let report = fx.db.reapply_auto_tag_rules("now").unwrap();
    assert_eq!((report.scanned, report.matched, report.attached), (2, 2, 4));
    assert_eq!(
        fx.db.reapply_auto_tag_rules("later").unwrap().attached,
        0,
        "reapply is idempotent"
    );

    assert!(fx.db.set_auto_tag_rule_enabled(video.id, false).unwrap());
    fx.db.remove_tweet_tag_by_id("2", "clips").unwrap();
    fx.db.reapply_auto_tag_rules("later").unwrap();
    let counts = fx.db.list_tag_counts().unwrap();
    assert!(counts.iter().all(|tag| tag.name != "clips"));

    let by_tags = fx
        .db
        .query_archived_library(&ArchivedLibraryFilter {
            tags: vec!["launch".into(), "pics".into()],
            limit: 10,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(by_tags.total, 1);
    assert_eq!(by_tags.items[0].tweet_id, "1");
}

#[test]
fn manual_tags_attach_detach_and_reject_unarchived() {
    let fx = Fixture::new();
    fx.archived("1", "100", "x", "2026-12-10T10:00:00Z", None, None, &[]);
    assert!(fx.db.add_tweet_tag_by_id("1", "keep", "now").unwrap());
    assert!(!fx.db.add_tweet_tag_by_id("1", "keep", "now").unwrap());
    assert!(fx.db.add_tweet_tag_by_id("999", "keep", "now").is_err());
    assert!(fx.db.add_tweet_tag_by_id("1", "  ", "now").is_err());
    assert_eq!(fx.db.list_tag_counts().unwrap()[0].count, 1);
    assert!(fx.db.remove_tweet_tag_by_id("1", "keep").unwrap());
    assert!(!fx.db.remove_tweet_tag_by_id("1", "keep").unwrap());
}

#[test]
fn archive_commit_auto_tags_new_tweets() {
    let fx = Fixture::new();
    fx.db
        .add_auto_tag_rule("text_contains", "hello", "greeting", "now")
        .unwrap();
    let row = fx
        .db
        .insert_tweet_for_user(
            "5",
            "https://x.com/u/status/5",
            "post",
            "hello world",
            Some(fx.user_row("100")),
            "now",
        )
        .unwrap();
    fx.db
        .connection
        .execute(
            "UPDATE tweets SET archive_directory = 'u/5', archived_at = 'now' WHERE id = ?1",
            [row],
        )
        .unwrap();
    fx.db.auto_tag_after_commit(row, "now");
    assert_eq!(fx.db.list_tweet_tags(row).unwrap(), ["greeting"]);
}

#[test]
fn auto_tag_rule_routing_migration_and_arbitration() {
    use rusqlite::Connection;
    use xarchive_core::{ArchiveAuthor, ArchiveMedia, ArchiveMetadata};

    // Old DB compatibility: apply 0001..=0023 with a pre-existing rule, then upgrade via prepare().
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);",
    )
    .unwrap();
    for (idx, sql) in crate::connection::MIGRATIONS.iter().take(23).enumerate() {
        let ver = (idx + 1) as i64;
        conn.execute_batch(sql).unwrap();
        conn.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, '2026-12-01T00:00:00Z')",
            [ver],
        )
        .unwrap();
    }
    conn.execute(
        "INSERT INTO auto_tag_rules (kind, pattern, tag, enabled, created_at) VALUES ('username', 'legacy', 'leg', 1, '2026-12-01T00:00:00Z')",
        [],
    )
    .unwrap();
    let prepared = crate::connection::prepare(conn).unwrap();
    let db = Database {
        connection: prepared,
    };
    let rules = db.list_auto_tag_rules().unwrap();
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].target_chat_id, None);
    assert_eq!(rules[0].message_thread_id, None);

    // Validation boundaries.
    assert!(
        db.add_auto_tag_rule_with_route("username", "bad1", "t", Some("not valid"), None, "now")
            .is_err()
    );
    assert!(
        db.add_auto_tag_rule_with_route("username", "bad2", "t", Some("plain_no_at"), None, "now")
            .is_err()
    );
    assert!(
        db.add_auto_tag_rule_with_route("username", "bad3", "t", Some("-100123"), Some(0), "now")
            .is_err()
    );
    assert!(
        db.add_auto_tag_rule_with_route("username", "bad4", "t", Some("-100123"), Some(-5), "now")
            .is_err()
    );
    let blank_normalized = db
        .add_auto_tag_rule_with_route("username", "blank", "blank", Some("   "), None, "now")
        .unwrap();
    assert_eq!(blank_normalized.target_chat_id, None);

    // Specificity arbitration: username > text_regex > text_contains > media_type, tie-break id ASC.
    let r_media = db
        .add_auto_tag_rule_with_route(
            "media_type",
            "photo",
            "pics",
            Some("@media_ch"),
            Some(1),
            "now",
        )
        .unwrap();
    let r_contains = db
        .add_auto_tag_rule_with_route(
            "text_contains",
            "launch",
            "lc",
            Some("-1002"),
            Some(2),
            "now",
        )
        .unwrap();
    let r_regex_1 = db
        .add_auto_tag_rule_with_route(
            "text_regex",
            r"launch\s+2026",
            "rx1",
            Some("-1003"),
            Some(3),
            "now",
        )
        .unwrap();
    let _r_regex_2 = db
        .add_auto_tag_rule_with_route(
            "text_regex",
            r"launch",
            "rx2",
            Some("-1004"),
            Some(4),
            "now",
        )
        .unwrap();
    let r_user = db
        .add_auto_tag_rule_with_route("username", "@alice", "ali", Some("-1005"), None, "now")
        .unwrap();
    let _r_tag_only = db
        .add_auto_tag_rule("username", "@alice", "ali-extra", "now")
        .unwrap();

    let meta = ArchiveMetadata {
        schema_version: 1,
        tweet_id: "900".into(),
        url: "https://x.com/alice/status/900".into(),
        tweet_type: "post".into(),
        author: ArchiveAuthor {
            user_id: Some("100".into()),
            username: Some("alice".into()),
            display_name: Some("Alice".into()),
        },
        text: "Big launch 2026 today".into(),
        created_at: None,
        archived_at: "2026-12-10T00:00:00Z".into(),
        reply_to: None,
        quoted_tweet: None,
        media: vec![ArchiveMedia {
            index: 0,
            media_id: None,
            media_type: "photo".into(),
            file: "media/0.jpg".into(),
            mime_type: Some("image/jpeg".into()),
            size_bytes: 10,
            sha256: "abc".into(),
        }],
    };

    let (tags, route) = db
        .resolve_tags_and_route_for_archive_metadata(0, &meta)
        .unwrap();
    assert_eq!(tags, vec!["pics", "lc", "rx1", "rx2", "ali", "ali-extra"]);
    let winning = route.expect("winning route");
    assert_eq!(winning.rule_id, r_user.id);
    assert_eq!(winning.target_chat_id.as_deref(), Some("-1005"));
    assert_eq!(winning.message_thread_id, None);

    // Disable username rule -> regex wins, tie-broken by id ASC (r_regex_1 over r_regex_2).
    db.set_auto_tag_rule_enabled(r_user.id, false).unwrap();
    let (_, route) = db
        .resolve_tags_and_route_for_archive_metadata(0, &meta)
        .unwrap();
    assert_eq!(route.unwrap().rule_id, r_regex_1.id);

    // Disable both regex rules -> text_contains wins over media_type.
    db.set_auto_tag_rule_enabled(r_regex_1.id, false).unwrap();
    db.set_auto_tag_rule_enabled(_r_regex_2.id, false).unwrap();
    let (_, route) = db
        .resolve_tags_and_route_for_archive_metadata(0, &meta)
        .unwrap();
    assert_eq!(route.unwrap().rule_id, r_contains.id);

    // Disable text_contains -> media_type wins.
    db.set_auto_tag_rule_enabled(r_contains.id, false).unwrap();
    let (_, route) = db
        .resolve_tags_and_route_for_archive_metadata(0, &meta)
        .unwrap();
    assert_eq!(route.unwrap().rule_id, r_media.id);
}
