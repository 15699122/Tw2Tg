"""U8 packaged entrypoint contract: the Sidecar only starts the v2 worker.

The protocol v1 worker, its `download` command, and the gallery-dl media
download adapter were removed in U8. These tests pin the launcher and the
frozen-artifact entry contract so a legacy worker cannot come back unnoticed.
"""

from __future__ import annotations

import importlib.util
import json
import subprocess
import sys
import tempfile
from pathlib import Path, PurePath

import xarchive_downloader

# `PurePath` follows the host flavour, so a POSIX path is not absolute on
# Windows. Derive a host-absolute staging directory instead of hard-coding one.
STAGING_DIR = str(Path(tempfile.gettempdir()) / "job-1")
assert PurePath(STAGING_DIR).is_absolute()
from xarchive_downloader import build_argument_parser, main
from xarchive_downloader.protocol_v2 import REQUIRED_V2_CAPABILITIES


def test_package_exposes_the_v2_worker_entrypoint() -> None:
    assert callable(main)
    assert callable(xarchive_downloader.run_v2_worker)


def test_legacy_worker_surface_is_gone() -> None:
    for removed in ("DownloadControl", "handle_command", "run_worker", "GalleryDlRunner"):
        assert not hasattr(xarchive_downloader, removed), f"{removed} must be removed in U8"
    assert importlib.util.find_spec("xarchive_downloader.gallery") is None


def test_argument_parser_defaults_to_path_gallery_dl() -> None:
    parser = build_argument_parser()
    assert parser.parse_args([]).gallery_dl == "gallery-dl"
    assert parser.parse_args(["--gallery-dl", "custom-gallery-dl"]).gallery_dl == (
        "custom-gallery-dl"
    )


def test_main_starts_the_v2_worker_with_the_configured_executable(monkeypatch) -> None:
    captured: dict[str, object] = {}

    def fake_run_v2_worker(**kwargs: object) -> None:
        captured.update(kwargs)

    monkeypatch.setattr(xarchive_downloader, "run_v2_worker", fake_run_v2_worker)
    main(["--gallery-dl", "custom-gallery-dl"])

    assert captured["gallery_dl_executable"] == "custom-gallery-dl"
    assert captured["proxy"] is None
    assert captured["timeout_seconds"] == 300.0
    assert captured["discovery_timeout_seconds"] == 3600.0


def test_argument_parser_accepts_network_and_timeout_options() -> None:
    parser = build_argument_parser()
    args = parser.parse_args(
        ["--proxy", "http://127.0.0.1:8080", "--timeout-seconds", "60", "--discovery-timeout-seconds", "120"]
    )
    assert args.proxy == "http://127.0.0.1:8080"
    assert args.timeout_seconds == 60.0
    assert args.discovery_timeout_seconds == 120.0


def test_module_entrypoint_completes_v2_handshake_and_rejects_legacy_command() -> None:
    commands = "\n".join(
        json.dumps(command)
        for command in (
            {
                "protocol_version": 2,
                "request_id": "entrypoint-hello",
                "cmd": "hello",
                "job_id": "system",
            },
            {
                "protocol_version": 1,
                "request_id": "entrypoint-v1",
                "cmd": "download",
                "job_id": "job-1",
                "url": "https://x.com/a/status/1",
                "staging_dir": STAGING_DIR,
            },
            {
                "protocol_version": 2,
                "request_id": "entrypoint-shutdown",
                "cmd": "shutdown",
                "job_id": "system",
            },
        )
    )
    completed = subprocess.run(
        [sys.executable, "-m", "xarchive_downloader", "--gallery-dl", "fake-gallery-dl"],
        input=f"{commands}\n",
        capture_output=True,
        text=True,
        timeout=60,
        check=False,
    )

    assert completed.returncode == 0, completed.stderr
    events = [json.loads(line) for line in completed.stdout.splitlines() if line.strip()]
    assert events[0]["event"] == "ready"
    assert events[0]["protocol_version"] == 2
    assert set(events[0]["capabilities"]) == set(REQUIRED_V2_CAPABILITIES)
    assert events[1]["event"] == "failed"
    assert events[1]["error_code"] == "INVALID_COMMAND"


def test_pyinstaller_entrypoint_uses_absolute_import_and_spec_references_it() -> None:
    sidecar_root = Path(__file__).resolve().parents[1]
    spec_path = sidecar_root / "pyinstaller" / "xarchive-downloader.spec"
    entry_path = sidecar_root / "pyinstaller" / "entrypoint_v2.py"
    spec_text = spec_path.read_text(encoding="utf-8")
    assert "entrypoint_v2.py" in spec_text
    assert "__main__.py" not in spec_text
    assert "Path(SPECPATH).parent" in spec_text
    assert "Path(SPECPATH).parent.parent" not in spec_text

    help_run = subprocess.run(
        [sys.executable, str(entry_path), "--help"],
        capture_output=True,
        text=True,
        timeout=30,
        check=False,
    )
    assert help_run.returncode == 0, help_run.stderr
    assert "XArchive Sidecar protocol v2 worker" in help_run.stdout

    commands = "\n".join(
        json.dumps(command)
        for command in (
            {
                "protocol_version": 2,
                "request_id": "pyinstaller-smoke-hello",
                "cmd": "hello",
                "job_id": "system",
            },
            {
                "protocol_version": 2,
                "request_id": "pyinstaller-smoke-shutdown",
                "cmd": "shutdown",
                "job_id": "system",
            },
        )
    )
    smoke_run = subprocess.run(
        [sys.executable, str(entry_path), "--gallery-dl", "fake-gallery-dl"],
        input=f"{commands}\n",
        capture_output=True,
        text=True,
        timeout=30,
        check=False,
    )
    assert smoke_run.returncode == 0, smoke_run.stderr
    events = [json.loads(line) for line in smoke_run.stdout.splitlines() if line.strip()]
    assert events[0]["event"] == "ready"
    assert events[0]["protocol_version"] == 2
    assert set(events[0]["capabilities"]) == set(REQUIRED_V2_CAPABILITIES)