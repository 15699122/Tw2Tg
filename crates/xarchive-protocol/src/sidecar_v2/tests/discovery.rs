use super::*;

#[test]
fn validates_discovery_command_and_candidate_events() {
    let command = SidecarV2Command::discover(
        "r1",
        "batch-1",
        "https://x.com/alice",
        Some("edge".to_owned()),
        None,
    );
    assert_eq!(command.validate(), Ok(()));

    let mut bad = SidecarV2Command::discover("r1", "batch-1", "https://example.com/x", None, None);
    assert_eq!(bad.validate(), Err(ProtocolError::InvalidTweetUrl));
    bad = SidecarV2Command::discover("r1", "system", "https://x.com/alice", None, None);
    assert_eq!(bad.validate(), Err(ProtocolError::InvalidSidecarV2Identity));

    let candidate = DiscoveryCandidate {
        tweet_id: "123".to_owned(),
        url: "https://x.com/alice/status/123".to_owned(),
        created_at: Some("2026-09-01T00:00:00Z".to_owned()),
        tweet_type: "post".to_owned(),
        is_repost: false,
        has_media: true,
        media_count: 2,
        user_id: Some("9001".to_owned()),
        username: Some("alice".to_owned()),
    };
    let started = SidecarV2Event::discovery_started("batch-1", Some("r1".to_owned()));
    assert_eq!(started.validate(), Ok(()));
    let event = SidecarV2Event::candidate("batch-1", Some("r1".to_owned()), candidate);
    assert_eq!(event.validate(), Ok(()));
    let completed = SidecarV2Event::discovery_completed("batch-1", Some("r1".to_owned()), 42)
        .with_discovery_stats(DiscoveryStats {
            raw_records: 45,
            parsed_records: 43,
            rejected_records: 2,
            filtered_records: 1,
            emitted_candidates: 42,
            stop_reason: "COMPLETED".to_owned(),
        });
    assert_eq!(completed.validate(), Ok(()));

    let mut bad_stats = SidecarV2Event::discovery_completed("batch-1", Some("r1".to_owned()), 0)
        .with_discovery_stats(DiscoveryStats {
            raw_records: 0,
            parsed_records: 0,
            rejected_records: 0,
            filtered_records: 0,
            emitted_candidates: 0,
            stop_reason: "BOGUS_REASON".to_owned(),
        });
    assert_eq!(
        bad_stats.validate(),
        Err(ProtocolError::InvalidSidecarV2Event)
    );
    bad_stats
        .discovery_stats
        .as_mut()
        .expect("stats")
        .stop_reason = "EMPTY_SOURCE".to_owned();
    assert_eq!(bad_stats.validate(), Ok(()));

    // Candidate payload must not ride on unrelated events.
    let mut smuggled = SidecarV2Event::discovery_started("batch-1", Some("r1".to_owned()));
    smuggled.candidate = Some(DiscoveryCandidate {
        tweet_id: "123".to_owned(),
        url: "https://x.com/alice/status/123".to_owned(),
        created_at: None,
        tweet_type: "post".to_owned(),
        is_repost: false,
        has_media: false,
        media_count: 0,
        user_id: None,
        username: None,
    });
    assert_eq!(
        smuggled.validate(),
        Err(ProtocolError::InvalidSidecarV2Event)
    );

    // Invalid candidate identity is rejected.
    let mut invalid = SidecarV2Event::candidate(
        "batch-1",
        Some("r1".to_owned()),
        DiscoveryCandidate {
            tweet_id: "12x".to_owned(),
            ..event.candidate.expect("candidate")
        },
    );
    invalid.candidate.as_mut().expect("candidate").tweet_id = "12x".to_owned();
    assert!(invalid.validate().is_err());
}

#[test]
fn validates_bookmarks_url_and_early_stop_fields_including_2000_known_ids() {
    for url in [
        "https://x.com/i/bookmarks",
        "https://x.com/i/bookmarks/",
        "https://twitter.com/i/bookmarks",
        "https://twitter.com/i/bookmarks/",
    ] {
        let cmd = SidecarV2Command::discover("r-bm", "watch-bm-1", url, None, None);
        assert_eq!(cmd.validate(), Ok(()), "expected {url} to be valid");
    }

    for bad_url in [
        "https://x.com/i/lists/12345",
        "https://x.com/alice/likes",
        "https://x.com/i/bookmarks/extra",
        "https://x.com/i/bookmarks?foo=1",
    ] {
        let cmd = SidecarV2Command::discover("r-bad", "watch-bad", bad_url, None, None);
        assert_eq!(
            cmd.validate(),
            Err(ProtocolError::InvalidTweetUrl),
            "expected {bad_url} to be rejected"
        );
    }

    // 2,000 Snowflake IDs roundtrip safely well under the 1 MiB sidecar frame limit.
    let known_ids: Vec<String> = (0..2_000)
        .map(|i| format!("{}", 1_800_000_000_000_000_000_u64 + i))
        .collect();
    let cmd = SidecarV2Command::discover(
        "r-early",
        "watch-bm-2",
        "https://x.com/i/bookmarks",
        None,
        None,
    )
    .with_early_stop(
        Some("1800000000000001000".to_owned()),
        Some("2026-12-20T00:00:00Z".to_owned()),
        known_ids,
        Some(5),
        Some(100),
    );
    assert_eq!(cmd.validate(), Ok(()));
    let encoded = serde_json::to_string(&cmd).expect("encode discover");
    assert!(
        encoded.len() < 1024 * 1024,
        "2000 known_tweet_ids frame ({} bytes) must stay well under 1 MiB",
        encoded.len()
    );
    let decoded: SidecarV2Command = serde_json::from_str(&encoded).expect("decode discover");
    assert_eq!(decoded, cmd);

    // > 2,000 known_tweet_ids is rejected.
    let too_many: Vec<String> = (0..2_001).map(|i| format!("{}", 1000 + i)).collect();
    let over = SidecarV2Command::discover(
        "r-over",
        "watch-bm-3",
        "https://x.com/i/bookmarks",
        None,
        None,
    )
    .with_early_stop(None, None, too_many, Some(5), None);
    assert_eq!(over.validate(), Err(ProtocolError::InvalidSidecarV2Command));

    // Non-discover commands cannot carry early-stop fields.
    let mut smuggled = SidecarV2Command::hello("r-hello");
    smuggled.max_candidates = Some(10);
    assert_eq!(
        smuggled.validate(),
        Err(ProtocolError::InvalidSidecarV2Command)
    );

    // Phase 13B: max_new_candidates roundtrip, bounds, and non-discover rejection.
    let backfill_cmd = SidecarV2Command::discover(
        "r-backfill",
        "watch-bm-backfill",
        "https://x.com/i/bookmarks",
        None,
        None,
    )
    .with_early_stop(None, None, vec!["1001".to_owned()], None, Some(200))
    .with_max_new_candidates(Some(26));
    assert_eq!(backfill_cmd.validate(), Ok(()));
    let encoded_bf = serde_json::to_string(&backfill_cmd).expect("encode backfill");
    let decoded_bf: SidecarV2Command = serde_json::from_str(&encoded_bf).expect("decode backfill");
    assert_eq!(decoded_bf, backfill_cmd);

    let zero_new = backfill_cmd.clone().with_max_new_candidates(Some(0));
    assert_eq!(
        zero_new.validate(),
        Err(ProtocolError::InvalidSidecarV2Command)
    );
    let over_new = backfill_cmd.with_max_new_candidates(Some(10_001));
    assert_eq!(
        over_new.validate(),
        Err(ProtocolError::InvalidSidecarV2Command)
    );
    let mut smuggled_new = SidecarV2Command::hello("r-hello-new");
    smuggled_new.max_new_candidates = Some(26);
    assert_eq!(
        smuggled_new.validate(),
        Err(ProtocolError::InvalidSidecarV2Command)
    );

    // Phase 13B: SOURCE_EXHAUSTED and MAX_NEW_CANDIDATES are valid stop reasons.
    for reason in ["SOURCE_EXHAUSTED", "MAX_NEW_CANDIDATES"] {
        let mut ev =
            SidecarV2Event::discovery_completed("watch-bm-bf", Some("r-bf".to_owned()), 52);
        ev.discovery_stats = Some(DiscoveryStats {
            raw_records: 52,
            parsed_records: 52,
            rejected_records: 0,
            filtered_records: 0,
            emitted_candidates: 52,
            stop_reason: reason.to_owned(),
        });
        assert_eq!(
            ev.validate(),
            Ok(()),
            "stop_reason={reason} should be valid"
        );
    }
}
