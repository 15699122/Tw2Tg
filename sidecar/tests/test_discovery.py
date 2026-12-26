"""P1-B metadata identity selection and P3-B account discovery tests."""

from __future__ import annotations

import io
import json
import stat
import sys
from pathlib import Path

from xarchive_downloader.errors import GalleryDlError
from xarchive_downloader.extraction import (
    DiscoveryRunner,
    DiscoveryStopPolicy,
    ExtractionConfig,
    ExtractionRunner,
    purge_metadata_files,
    read_metadata_matching,
)
from xarchive_downloader.protocol_v2 import (
    DiscoveryCandidate,
    candidate_to_json,
    is_profile_url,
    validate_command,
)
from xarchive_downloader.worker_v2 import ExtractionControl, handle_v2_command

FAKE_GALLERY_DL = """#!/usr/bin/env python3
import json
from pathlib import Path

target = Path.cwd()
meta_dir = target / "twitter" / "alice"
meta_dir.mkdir(parents=True, exist_ok=True)
(meta_dir / "123.info.json").write_text(json.dumps({
    "tweet_id": "123",
    "url": "https://x.com/alice/status/123",
    "username": "alice",
    "user_id": "9001",
    "created_at": "2026-09-01T00:00:00Z",
    "items": [
        {"url": "https://pbs.twimg.com/media/abc.jpg", "type": "animated_gif"},
        {"url": "https://pbs.twimg.com/media/def.jpg", "type": "photo"},
    ],
}), encoding="utf-8")
"""

FAKE_STREAMING_DISCOVERY_GALLERY_DL = """#!/usr/bin/env python3
import json
import time
from pathlib import Path

target = Path.cwd()
for tweet_id in ('100', '101'):
    (target / f'{tweet_id}.info.json').write_text(json.dumps({
        'tweet_id': tweet_id,
        'url': f'https://x.com/alice/status/{tweet_id}',
        'username': 'alice',
        'user_id': '9001',
        'created_at': '2026-09-02T00:00:00Z',
        'media': [{'url': f'https://pbs.twimg.com/media/{tweet_id}.jpg', 'type': 'photo'}],
    }), encoding='utf-8')
    if tweet_id == '100':
        time.sleep(0.4)
(target / 'finished').write_text('yes', encoding='utf-8')
"""


FAKE_GALLERY_DL_JSONL = """#!/usr/bin/env python3
import json
from pathlib import Path

metadata = {
    'tweet_id': 123,
    'date': '2026-09-02T00:00:00Z',
    'content': 'hello from gallery-dl',
    'author': {'id': 9001, 'name': 'alice', 'nick': 'Alice'},
    'user': {'id': 9001, 'name': 'alice', 'nick': 'Alice'},
    'reply_id': 111,
}
print(json.dumps([2, metadata]), flush=True)
print(json.dumps([3, 'https://video.twimg.com/tweet_video/abc.mp4', {**metadata, 'extension': 'mp4', 'filename': 'abc.mp4'}]), flush=True)
"""

FAKE_DISCOVERY_GALLERY_DL = """#!/usr/bin/env python3
import json
from pathlib import Path

target = Path.cwd()
target.mkdir(parents=True, exist_ok=True)
(target / "100.info.json").write_text(json.dumps({
    "tweet_id": "100",
    "url": "https://x.com/alice/status/100",
    "username": "alice",
    "user_id": "9001",
    "created_at": "2026-09-02T00:00:00Z",
    "media": [{"url": "https://pbs.twimg.com/media/a.jpg", "type": "photo"}],
}), encoding="utf-8")
(target / "101.info.json").write_text(json.dumps({
    "tweet_id": "101",
    "url": "https://x.com/alice/status/101",
    "username": "alice",
    "user_id": "9001",
    "retweet_id": "555",
    "created_at": "2026-09-03T00:00:00Z",
    "media": [{"url": "https://pbs.twimg.com/media/b.jpg", "type": "photo"}],
}), encoding="utf-8")
(target / "102.info.json").write_text(json.dumps({
    "tweet_id": "102",
    "url": "https://x.com/alice/status/102",
    "username": "alice",
    "created_at": "2026-09-04T00:00:00Z",
}), encoding="utf-8")
(target / "broken.info.json").write_text("{not json", encoding="utf-8")
"""


def _write_fake(tmp_path: Path, name: str, script: str) -> Path:
    path = tmp_path / name
    path.write_text(script, encoding="utf-8")
    path.chmod(path.stat().st_mode | stat.S_IXUSR)
    return path


def test_purge_removes_stale_metadata_before_extraction(tmp_path: Path) -> None:
    work = tmp_path / "work"
    work.mkdir()
    (work / "info.json").write_text(
        json.dumps({"tweet_id": "999", "url": "https://x.com/a/status/999"}),
        encoding="utf-8",
    )
    fake = _write_fake(tmp_path, "fake-gallery-dl", FAKE_GALLERY_DL)
    runner = ExtractionRunner(
        ExtractionConfig(
            executable=sys.executable,
            executable_args=(str(fake),),
            timeout_seconds=30.0,
        )
    )
    extraction = runner.run("https://x.com/alice/status/123", work)
    assert extraction.tweet_id == "123"
    remaining = sorted(path.name for path in work.rglob("*.info.json"))
    assert remaining == ["123.info.json"]


def test_metadata_selection_is_identity_based_not_order_based(tmp_path: Path) -> None:
    work = tmp_path / "work"
    work.mkdir()
    (work / "000-stale.info.json").write_text(
        json.dumps({"tweet_id": "999", "url": "https://x.com/a/status/999"}),
        encoding="utf-8",
    )
    (work / "123.info.json").write_text(
        json.dumps({"tweet_id": "123", "url": "https://x.com/a/status/123"}),
        encoding="utf-8",
    )
    assert purge_metadata_files(work) == 2
    (work / "123.info.json").write_text(
        json.dumps({"tweet_id": "123", "url": "https://x.com/a/status/123"}),
        encoding="utf-8",
    )
    data = read_metadata_matching(work, "https://x.com/a/status/123")
    assert data["tweet_id"] == "123"
    (work / "456.info.json").write_text(
        json.dumps({"tweet_id": "456"}), encoding="utf-8"
    )
    try:
        read_metadata_matching(work, "https://x.com/alice")
    except GalleryDlError as error:
        assert error.code == "METADATA_AMBIGUOUS"
    else:
        raise AssertionError("expected METADATA_AMBIGUOUS")


def test_metadata_selection_rejects_identity_mismatch(tmp_path: Path) -> None:
    work = tmp_path / "work"
    work.mkdir()
    (work / "999.info.json").write_text(
        json.dumps({"tweet_id": "999"}), encoding="utf-8"
    )
    try:
        read_metadata_matching(work, "https://x.com/a/status/123")
    except GalleryDlError as error:
        assert error.code == "METADATA_MISMATCH"
    else:
        raise AssertionError("expected METADATA_MISMATCH")


def test_extraction_supports_items_key_and_gif_media(tmp_path: Path) -> None:
    work = tmp_path / "work"
    fake = _write_fake(tmp_path, "fake-gallery-dl", FAKE_GALLERY_DL)
    runner = ExtractionRunner(
        ExtractionConfig(
            executable=sys.executable,
            executable_args=(str(fake),),
            timeout_seconds=30.0,
        )
    )
    extraction = runner.run("https://x.com/alice/status/123", work)
    assert extraction.user_id == "9001"
    assert [item.media_type for item in extraction.media] == ["unknown", "photo"]



def test_extraction_runner_reads_real_gallery_jsonl_shape(tmp_path: Path) -> None:
    fake = _write_fake(tmp_path, "fake-gallery-jsonl-extract", FAKE_GALLERY_DL_JSONL)
    runner = ExtractionRunner(
        ExtractionConfig(
            executable=sys.executable,
            executable_args=(str(fake),),
            timeout_seconds=30.0,
        )
    )
    result = runner.run("https://x.com/alice/status/123", tmp_path / "jsonl-extract")
    assert result.tweet_id == "123"
    assert result.username == "alice"
    assert result.user_id == "9001"
    assert result.text == "hello from gallery-dl"
    assert result.reply_to == "111"
    assert len(result.media) == 1
    assert result.media[0].url.endswith("abc.mp4")
    assert result.media[0].media_type == "video"


def test_jsonl_unavailable_error_reports_auth_required_not_metadata_mismatch(
    tmp_path: Path,
) -> None:
    from xarchive_downloader.gallery_metadata import (
        GALLERY_DL_JSONL,
        read_gallery_jsonl_matching,
    )

    work = tmp_path / "jsonl-unavailable"
    work.mkdir()
    (work / GALLERY_DL_JSONL).write_text(
        '[-1,{"error":"AbortExtraction","message":"\'Unavailable\'"}]\n',
        encoding="utf-8",
    )
    try:
        read_gallery_jsonl_matching(work, "https://x.com/i/status/2135326984557461655")
    except GalleryDlError as error:
        assert error.code == "AUTH_REQUIRED"
        assert "2135326984557461655" in error.message
        assert "cookies" in error.message.lower()
    else:
        raise AssertionError("expected AUTH_REQUIRED")


def test_jsonl_empty_reports_metadata_missing_not_mismatch(tmp_path: Path) -> None:
    from xarchive_downloader.gallery_metadata import (
        GALLERY_DL_JSONL,
        read_gallery_jsonl_matching,
    )

    work = tmp_path / "jsonl-empty"
    work.mkdir()
    (work / GALLERY_DL_JSONL).write_text("", encoding="utf-8")
    try:
        read_gallery_jsonl_matching(work, "https://x.com/i/status/2135326984557461655")
    except GalleryDlError as error:
        assert error.code == "METADATA_MISSING"
    else:
        raise AssertionError("expected METADATA_MISSING")


def test_real_gallery_jsonl_shape_yields_canonical_candidate(tmp_path: Path) -> None:
    fake = _write_fake(tmp_path, "fake-gallery-jsonl", FAKE_GALLERY_DL_JSONL)
    runner = DiscoveryRunner(
        ExtractionConfig(
            executable=sys.executable,
            executable_args=(str(fake),),
            timeout_seconds=30.0,
        )
    )
    candidates = runner.run("https://x.com/alice", tmp_path / "jsonl-work")
    assert [candidate.tweet_id for candidate in candidates] == ["123"]
    assert candidates[0].user_id == "9001"
    assert candidates[0].username == "alice"
    assert candidates[0].url == "https://x.com/alice/status/123"
    assert candidates[0].media_count == 1


def test_discovery_runner_emits_validated_candidates(tmp_path: Path) -> None:
    work = tmp_path / "discovery"
    work.mkdir(parents=True)
    (work / "old.info.json").write_text(
        json.dumps({"tweet_id": "42", "url": "https://x.com/alice/status/42"}),
        encoding="utf-8",
    )
    fake = _write_fake(tmp_path, "fake-discovery", FAKE_DISCOVERY_GALLERY_DL)
    runner = DiscoveryRunner(
        ExtractionConfig(
            executable=sys.executable,
            executable_args=(str(fake),),
            timeout_seconds=30.0,
        )
    )
    events: list[dict] = []
    candidates = runner.run("https://x.com/alice", work, emit=events.append)

    assert [candidate.tweet_id for candidate in candidates] == ["100", "101", "102"]
    assert candidates[0].user_id == "9001"
    assert candidates[0].has_media and candidates[0].media_count == 1
    assert candidates[1].is_repost and candidates[1].tweet_type == "retweet"
    assert not candidates[2].has_media
    candidate_events = [event for event in events if event["event"] == "candidate"]
    assert len(candidate_events) == 3
    assert candidate_events[0]["candidate"] == candidate_to_json(candidates[0])
    assert "42" not in {candidate.tweet_id for candidate in candidates}


def test_discovery_runner_emits_candidates_before_gallery_dl_exits(tmp_path: Path) -> None:
    work = tmp_path / "streaming-discovery"
    work.mkdir(parents=True)
    fake = _write_fake(tmp_path, "fake-streaming-discovery", FAKE_STREAMING_DISCOVERY_GALLERY_DL)
    runner = DiscoveryRunner(
        ExtractionConfig(
            executable=sys.executable,
            executable_args=(str(fake),),
            timeout_seconds=30.0,
        )
    )
    first_seen_before_exit: list[bool] = []

    def emit(event: dict) -> None:
        if event["event"] == "candidate":
            first_seen_before_exit.append(not (work / "finished").exists())

    candidates = runner.run("https://x.com/alice", work, emit=emit)
    assert [candidate.tweet_id for candidate in candidates] == ["100", "101"]
    assert first_seen_before_exit[0] is True


def test_handle_discover_streams_started_candidates_and_completed() -> None:
    output = io.StringIO()

    class FakeDiscoveryRunner:
        def __init__(self, config: ExtractionConfig) -> None:
            self.config = config

        def run(self, url, work_dir, emit=None, is_cancelled=None, on_tick=None):  # noqa: ANN001
            del url, work_dir, is_cancelled, on_tick
            candidate = DiscoveryCandidate(
                tweet_id="100",
                url="https://x.com/alice/status/100",
                tweet_type="post",
                has_media=True,
                media_count=1,
                created_at="2026-09-02T00:00:00Z",
                user_id="9001",
                username="alice",
            )
            if emit:
                emit({"event": "candidate", "candidate": candidate_to_json(candidate)})
            return [candidate]

    control = ExtractionControl()
    continue_loop = handle_v2_command(
        {
            "protocol_version": 2,
            "request_id": "r1",
            "cmd": "discover",
            "job_id": "batch-1",
            "url": "https://x.com/alice",
        },
        output,
        control=control,
        discovery_runner_factory=FakeDiscoveryRunner,
    )
    assert continue_loop is True
    events = [json.loads(line) for line in output.getvalue().splitlines()]
    assert [event["event"] for event in events] == [
        "discovery_started",
        "candidate",
        "discovery_completed",
    ]
    assert events[-1]["candidates_found"] == 1
    assert control.active_job is None


def test_handle_discover_rejects_busy_worker() -> None:
    output = io.StringIO()
    control = ExtractionControl()
    control.begin("other-job")
    handle_v2_command(
        {
            "protocol_version": 2,
            "request_id": "r1",
            "cmd": "discover",
            "job_id": "batch-1",
            "url": "https://x.com/alice",
        },
        output,
        control=control,
    )
    event = json.loads(output.getvalue().splitlines()[0])
    assert event["error_code"] == "SIDECAR_BUSY"


def test_bookmarks_url_and_early_stop_command_validation() -> None:
    assert is_profile_url("https://x.com/i/bookmarks") is True
    assert is_profile_url("https://x.com/i/bookmarks/") is True
    assert is_profile_url("https://twitter.com/i/bookmarks") is True
    assert is_profile_url("https://x.com/i/lists/12345") is False
    assert is_profile_url("https://x.com/alice/likes") is False

    known_ids = [str(1800000000000000000 + i) for i in range(2000)]
    cmd = {
        "protocol_version": 2,
        "request_id": "r-bm",
        "cmd": "discover",
        "job_id": "watch-bm-1",
        "url": "https://x.com/i/bookmarks",
        "known_tweet_ids": known_ids,
        "consecutive_known_stop": 5,
        "max_candidates": 100,
    }
    assert validate_command(cmd) is None

    over_cmd = dict(cmd, known_tweet_ids=known_ids + ["999"])
    assert validate_command(over_cmd) is not None

    non_discover = {
        "protocol_version": 2,
        "request_id": "r-hello",
        "cmd": "hello",
        "job_id": "system",
        "max_candidates": 10,
    }
    assert validate_command(non_discover) is not None


FAKE_EARLY_STOP_TIMELINE = """#!/usr/bin/env python3
import json
import sys
import time

# Emits: pinned old tweet (50), new (300), single old out-of-order (95), new (250),
# then two consecutive old tweets (90, 80), then sleeps so early-stop terminates it.
items = [
    {"tweet_id": 50, "date": "2025-01-01T00:00:00Z", "pinned": True, "author": {"id": 1, "name": "alice"}, "user": {"id": 1, "name": "alice"}},
    {"tweet_id": 300, "date": "2026-12-25T10:00:00Z", "author": {"id": 1, "name": "alice"}, "user": {"id": 1, "name": "alice"}},
    {"tweet_id": 95, "date": "2026-12-20T00:00:00Z", "author": {"id": 1, "name": "alice"}, "user": {"id": 1, "name": "alice"}},
    {"tweet_id": 250, "date": "2026-12-25T09:00:00Z", "author": {"id": 1, "name": "alice"}, "user": {"id": 1, "name": "alice"}},
    {"tweet_id": 90, "date": "2026-12-19T00:00:00Z", "author": {"id": 1, "name": "alice"}, "user": {"id": 1, "name": "alice"}},
    {"tweet_id": 80, "date": "2026-12-18T00:00:00Z", "author": {"id": 1, "name": "alice"}, "user": {"id": 1, "name": "alice"}},
]
for item in items:
    print(json.dumps([2, item]), flush=True)
    time.sleep(0.05)
time.sleep(30)
print(json.dumps([2, {"tweet_id": 10, "date": "2020-01-01T00:00:00Z", "author": {"id": 1, "name": "alice"}, "user": {"id": 1, "name": "alice"}}]), flush=True)
"""


def test_account_discovery_early_stop_ignores_pinned_and_single_out_of_order(tmp_path: Path) -> None:
    fake = _write_fake(tmp_path, "fake-early-timeline", FAKE_EARLY_STOP_TIMELINE)
    events: list[dict] = []
    runner = DiscoveryRunner(
        ExtractionConfig(
            executable=sys.executable,
            executable_args=(str(fake),),
            timeout_seconds=10.0,
        )
    )
    candidates = runner.run(
        "https://x.com/alice",
        tmp_path / "work",
        emit=events.append,
        stop_policy=DiscoveryStopPolicy(stop_after_tweet_id="100"),
    )
    ids = [c.tweet_id for c in candidates]
    assert ids == ["50", "300", "95", "250", "90", "80"]
    assert any("discovery early-stop: watermark_reached" in e.get("message", "") for e in events)


FAKE_EARLY_STOP_BOOKMARKS = """#!/usr/bin/env python3
import json
import time

# Emits: new(500), known(400), new(450) [resets streak!], known(300), known(200), known(100), then sleeps.
for tid in (500, 400, 450, 300, 200, 100):
    item = {"tweet_id": tid, "date": "2020-05-01T00:00:00Z", "author": {"id": 2, "name": "bob"}, "user": {"id": 2, "name": "bob"}}
    print(json.dumps([2, item]), flush=True)
    time.sleep(0.04)
time.sleep(30)
"""


def test_bookmarks_discovery_early_stop_uses_consecutive_known_hits_and_emits_completed(tmp_path: Path) -> None:
    fake = _write_fake(tmp_path, "fake-early-bookmarks", FAKE_EARLY_STOP_BOOKMARKS)
    output = io.StringIO()
    control = ExtractionControl()
    continue_loop = handle_v2_command(
        {
            "protocol_version": 2,
            "request_id": "r-bm-stop",
            "cmd": "discover",
            "job_id": "watch-bookmarks-1",
            "url": "https://x.com/i/bookmarks",
            "known_tweet_ids": ["400", "300", "200", "100"],
            "consecutive_known_stop": 3,
        },
        output,
        control=control,
        discovery_runner_factory=lambda _cfg: DiscoveryRunner(
            ExtractionConfig(
                executable=sys.executable,
                executable_args=(str(fake),),
                timeout_seconds=10.0,
            )
        ),
    )
    assert continue_loop is True
    events = [json.loads(line) for line in output.getvalue().splitlines()]
    candidate_ids = [e["candidate"]["tweet_id"] for e in events if e["event"] == "candidate"]
    assert candidate_ids == ["500", "400", "450", "300", "200", "100"]
    assert events[-1]["event"] == "discovery_completed"
    assert events[-1]["candidates_found"] == 6


def test_discovery_max_candidates_caps_emitted_results(tmp_path: Path) -> None:
    fake = _write_fake(tmp_path, "fake-max-cap", FAKE_EARLY_STOP_BOOKMARKS)
    runner = DiscoveryRunner(
        ExtractionConfig(
            executable=sys.executable,
            executable_args=(str(fake),),
            timeout_seconds=10.0,
        )
    )
    candidates = runner.run(
        "https://x.com/i/bookmarks",
        tmp_path / "work-cap",
        stop_policy=DiscoveryStopPolicy(max_candidates=2),
    )
    assert [c.tweet_id for c in candidates] == ["500", "400"]
