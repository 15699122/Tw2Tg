"""Phase 13B bookmarks backfill discovery tests (`max_new_candidates` & `SOURCE_EXHAUSTED`)."""

from __future__ import annotations

import io
import json
import stat
import sys
from pathlib import Path

from xarchive_downloader.extraction import (
    DiscoveryRunner,
    DiscoveryStopPolicy,
    ExtractionConfig,
)
from xarchive_downloader.protocol_v2 import validate_command
from xarchive_downloader.worker_v2 import handle_v2_command


def _write_fake_bookmarks(tmp_path: Path, name: str, count: int) -> Path:
    script = tmp_path / name
    script.write_text(
        f"""#!/usr/bin/env python3
import json
for i in range(1, {count + 1}):
    tid = str(2000000000000000000 - i)
    meta = {{
        "tweet_id": tid,
        "date": "2026-12-20T00:00:00Z",
        "content": f"bookmark {{i}}",
        "author": {{"id": 9001, "name": "alice", "nick": "Alice"}},
        "user": {{"id": 9001, "name": "alice", "nick": "Alice"}},
    }}
    print(json.dumps([2, meta]), flush=True)
""",
        encoding="utf-8",
    )
    script.chmod(script.stat().st_mode | stat.S_IXUSR)
    return script


def test_backfill_max_new_candidates_skips_first_26_known_and_captures_next_26(
    tmp_path: Path,
) -> None:
    """Out of 80 bookmarks where the first 26 are known, `max_new_candidates=26`
    with `consecutive_known_stop=None` skips past the first 26, captures #27..#52,
    and stops cleanly with `stop_reason == 'MAX_NEW_CANDIDATES'`."""
    fake = _write_fake_bookmarks(tmp_path, "fake-80-bookmarks.py", 80)
    known_ids = frozenset(str(2000000000000000000 - i) for i in range(1, 27))
    expected_new_ids = [str(2000000000000000000 - i) for i in range(27, 53)]

    runner = DiscoveryRunner(
        ExtractionConfig(
            executable=sys.executable,
            executable_args=(str(fake),),
            timeout_seconds=15.0,
        )
    )
    candidates = runner.run(
        "https://x.com/i/bookmarks",
        tmp_path / "work-backfill-1",
        stop_policy=DiscoveryStopPolicy(
            known_tweet_ids=known_ids,
            consecutive_known_stop=None,
            max_candidates=200,
            max_new_candidates=26,
        ),
    )

    assert len(candidates) == 52
    emitted_new = [c.tweet_id for c in candidates if c.tweet_id not in known_ids]
    assert emitted_new == expected_new_ids
    assert runner.last_stats is not None
    assert runner.last_stats.stop_reason == "MAX_NEW_CANDIDATES"
    assert runner.last_stats.emitted_candidates == 52


def test_backfill_reaches_natural_end_reports_source_exhausted(tmp_path: Path) -> None:
    """When fewer than `max_new_candidates` unknown bookmarks remain, discovery
    finishes naturally and reports `stop_reason == 'SOURCE_EXHAUSTED'`."""
    fake = _write_fake_bookmarks(tmp_path, "fake-60-bookmarks.py", 60)
    known_ids = frozenset(str(2000000000000000000 - i) for i in range(1, 53))
    expected_tail = [str(2000000000000000000 - i) for i in range(53, 61)]

    runner = DiscoveryRunner(
        ExtractionConfig(
            executable=sys.executable,
            executable_args=(str(fake),),
            timeout_seconds=15.0,
        )
    )
    candidates = runner.run(
        "https://x.com/i/bookmarks",
        tmp_path / "work-backfill-end",
        stop_policy=DiscoveryStopPolicy(
            known_tweet_ids=known_ids,
            consecutive_known_stop=None,
            max_candidates=200,
            max_new_candidates=26,
        ),
    )

    assert len(candidates) == 60
    emitted_new = [c.tweet_id for c in candidates if c.tweet_id not in known_ids]
    assert emitted_new == expected_tail
    assert runner.last_stats is not None
    assert runner.last_stats.stop_reason == "SOURCE_EXHAUSTED"


def test_worker_v2_discover_max_new_candidates_disables_default_consecutive_stop(
    tmp_path: Path,
) -> None:
    """When `max_new_candidates` is sent without `consecutive_known_stop`,
    worker_v2 must NOT default `consecutive_known_stop` to 5."""
    fake = _write_fake_bookmarks(tmp_path, "fake-worker-80.py", 80)
    known_ids = [str(2000000000000000000 - i) for i in range(1, 27)]
    out = io.StringIO()

    def factory(cfg: ExtractionConfig) -> DiscoveryRunner:
        return DiscoveryRunner(
            ExtractionConfig(
                executable=sys.executable,
                executable_args=(str(fake),),
                timeout_seconds=15.0,
            )
        )

    keep_going = handle_v2_command(
        {
            "protocol_version": 2,
            "request_id": "req-backfill-1",
            "cmd": "discover",
            "job_id": "watch-bookmarks-backfill",
            "url": "https://x.com/i/bookmarks",
            "known_tweet_ids": known_ids,
            "max_candidates": 200,
            "max_new_candidates": 26,
        },
        output=out,
        discovery_runner_factory=factory,
    )
    assert keep_going is True
    events = [json.loads(line) for line in out.getvalue().splitlines() if line.strip()]
    completed = events[-1]
    assert completed["event"] == "discovery_completed"
    assert completed["candidates_found"] == 52
    assert completed["discovery_stats"]["stop_reason"] == "MAX_NEW_CANDIDATES"


def test_protocol_v2_validate_max_new_candidates_bounds_and_command_scope() -> None:
    base = {
        "protocol_version": 2,
        "request_id": "req-1",
        "cmd": "discover",
        "job_id": "watch-bookmarks",
        "url": "https://x.com/i/bookmarks",
    }
    assert validate_command({**base, "max_new_candidates": 26}) is None
    assert validate_command({**base, "max_new_candidates": 0}) is not None
    assert validate_command({**base, "max_new_candidates": 10_001}) is not None
    assert validate_command({**base, "max_new_candidates": True}) is not None
    assert (
        validate_command(
            {
                "protocol_version": 2,
                "request_id": "req-2",
                "cmd": "hello",
                "job_id": "system",
                "max_new_candidates": 10,
            }
        )
        is not None
    )
