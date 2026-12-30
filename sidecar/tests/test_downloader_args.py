"""Batch E: downloader arguments are validated and never handed to a shell."""

import json
import os
import subprocess
import sys
from pathlib import Path

import pytest

from xarchive_downloader.extraction import (
    DownloadRunner,
    ExtractionConfig,
    build_discovery_command,
    build_download_command,
    build_extraction_command,
)


def test_executable_args_are_passed_as_argv_not_shell():
    config = ExtractionConfig(
        executable="gallery-dl",
        executable_args=("--timeout", "30", "--proxy-all", "127.0.0.1:9"),
    )
    command = build_extraction_command(config, "https://x.com/tweet/1")
    # executable_args travel as discrete argv entries; nothing is joined with a shell.
    assert command == [
        "gallery-dl",
        "--timeout",
        "30",
        "--proxy-all",
        "127.0.0.1:9",
        "--config-ignore",
        "--no-input",
        "--no-download",
        "--write-info-json",
        "--dump-json",
        "-o",
        "output.jsonl=true",
        "-o",
        "extractor.twitter.text-tweets=true",
        "https://x.com/tweet/1",
    ]


def test_cookies_file_takes_precedence_over_cookies_from_browser(tmp_path):
    cookie_path = tmp_path / "cookies.txt"
    config = ExtractionConfig(
        executable="gallery-dl",
        browser="edge",
        cookies_file=cookie_path,
    )
    command = build_extraction_command(config, "https://x.com/alice/media")
    assert "--cookies" in command
    assert str(cookie_path) in command
    assert "--cookies-from-browser" not in command


def test_discovery_command_omits_dump_json_so_gallery_dl_runs_download_job():
    config = ExtractionConfig(executable="gallery-dl", browser="edge")
    command = build_discovery_command(config, "https://x.com/798145343h")
    assert "--dump-json" not in command
    assert "--write-info-json" not in command
    assert "--no-download" in command
    assert "-P" in command
    assert command[command.index("-P") + 1] == "metadata"
    assert "event=post" in command
    assert "filename={tweet_id}.info.json" in command
    assert "--cookies-from-browser" in command
    assert "edge" in command
    assert command[-1] == "https://x.com/798145343h"


def test_user_args_remain_task_scoped_argv_entries(tmp_path):
    user_args = ("--limit-rate", "2M", "value with spaces; $HOME")
    config = ExtractionConfig(executable="gallery-dl")
    command = build_download_command(
        config, "https://x.com/tweet/1", tmp_path / "staging", user_args
    )
    start = command.index("--limit-rate")
    assert command[start : start + len(user_args)] == list(user_args)
    assert command[-1] == "https://x.com/tweet/1"
    assert all(argument not in command for argument in ("|", ">", "&&"))


def test_fake_process_receives_gallery_dl_argv_as_ordered_unicode_entries(tmp_path):
    executable = tmp_path / "fake-gallery-dl.py"
    argv_file = tmp_path / "argv.json"
    executable.write_text(
        "import json, os, sys\n"
        "with open(os.environ['XARCHIVE_TEST_ARGV'], 'w', encoding='utf-8') as stream:\n"
        "    json.dump(sys.argv[1:], stream, ensure_ascii=False)\n",
        encoding="utf-8",
    )
    # Use the current Python executable as the fake child: argv after the script
    # is observed exactly as a process receives it, without shell tokenization.
    user_args = ("--max-tries", "7", "值 with spaces; $HOME")
    command = [
        sys.executable,
        str(executable),
        *build_download_command(
            ExtractionConfig(executable="gallery-dl"),
            "https://x.com/tweet/1",
            tmp_path / "staging",
            user_args,
        )[1:],
    ]
    environment = os.environ.copy()
    environment["XARCHIVE_TEST_ARGV"] = str(argv_file)
    subprocess.run(command, env=environment, check=True, shell=False)

    actual = json.loads(argv_file.read_text(encoding="utf-8"))
    start = actual.index("--max-tries")
    assert actual[start : start + len(user_args)] == list(user_args)
    assert actual.index("--directory") > start
    assert actual[-1] == "https://x.com/tweet/1"


def test_download_runner_spawn_receives_task_args_as_distinct_argv_entries(
    tmp_path, monkeypatch
):
    executable = tmp_path / "fake-gallery-dl.py"
    argv_file = tmp_path / "argv.json"
    executable.write_text(
        "import json, os, sys\n"
        "with open(os.environ['XARCHIVE_TEST_ARGV'], 'w', encoding='utf-8') as stream:\n"
        "    json.dump(sys.argv[1:], stream, ensure_ascii=False)\n",
        encoding="utf-8",
    )
    argv_path = str(argv_file)
    monkeypatch.setenv("XARCHIVE_TEST_ARGV", argv_path)
    # Give the runner a Python interpreter as its executable while retaining the
    # production build_download_command -> _run_process -> Popen path.
    config = ExtractionConfig(
        executable=sys.executable,
        executable_args=(str(executable),),
    )
    user_args = ("--max-tries", "7", "值 with spaces; $HOME")
    runner = DownloadRunner(config)

    def fake_metadata(self, staging_dir, url):
        del self
        from xarchive_downloader.protocol_v2 import ExtractionResult

        (staging_dir / "01.jpg").write_bytes(b"media")
        return ExtractionResult(
            tweet_id="1",
            url=url,
            tweet_type="post",
            user_id="9000",
        )

    monkeypatch.setattr(DownloadRunner, "_read_extraction", fake_metadata)
    staging = tmp_path / "runner-staging"
    runner.run(
        "https://x.com/alice/status/1",
        staging,
        user_args=user_args,
    )

    actual = json.loads(argv_file.read_text(encoding="utf-8"))
    assert actual[: len(user_args)] == list(user_args)
    assert actual[len(user_args) : len(user_args) + 2] == ["--config-ignore", "--no-input"]
    assert actual.index("--directory") > len(user_args)
    assert actual[-1] == "https://x.com/alice/status/1"


def test_user_args_cannot_displace_application_owned_download_destination(tmp_path):
    # Rejecting application-owned options is the Rust policy boundary's job. This
    # is defence in depth: the application flag is emitted after the task
    # entries, so a task-supplied --directory stays an earlier duplicate value
    # rather than replacing the staging destination.
    staging = tmp_path / "staging"
    config = ExtractionConfig(executable="gallery-dl")
    command = build_download_command(
        config,
        "https://x.com/tweet/1",
        staging,
        ("--directory", "/attacker"),
    )
    first = command.index("--directory")
    second = command.index("--directory", first + 1)
    assert command[first + 1] == "/attacker"
    assert command[second + 1] == str(staging)


def test_user_args_do_not_change_extraction_command():
    config = ExtractionConfig(executable="gallery-dl")
    command = build_extraction_command(config, "https://x.com/tweet/1")
    assert "--limit-rate" not in command


def test_download_command_does_not_use_shell_metacharacters(tmp_path):
    staging = tmp_path / "staging"
    config = ExtractionConfig(
        executable="gallery-dl",
        executable_args=("--directory", str(staging)),
    )
    command = build_download_command(config, "https://x.com/tweet/1", staging)
    assert "|" not in command
    assert ">" not in command
    assert "&&" not in command
