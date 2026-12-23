import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  DEFAULT_TELEGRAM_API_BASE,
  telegramActions,
  telegramSettingsInput,
  telegramUploadLimitLabel,
  validateTelegramApiBase,
} from "../src/lib/telegram-state.ts";

test("settings input contains only writable non-secret fields", () => {
  const input = telegramSettingsInput({ enabled: true, chat_id: "123", token: "must-not-pass", bot_token_present: true, revision: 90, capability: {} });
  assert.equal(input.enabled, true);
  for (const key of ["token", "bot_token_present", "revision", "capability", "migration_pending"]) assert.equal(key in input, false);
});
test("runtime-owned migration and capability flags cannot be set by the settings form", () => {
  const input = telegramSettingsInput({ enabled: false, migration_pending: false, capability: { cloud: true } });
  assert.equal(input.enabled, false);
  for (const key of ["migration_pending", "capability"]) assert.equal(key in input, false);
});
test("unknown, confirmed and inflight outcomes cannot be automatically retried or cleanly cancelled", () => {
  assert.deepEqual(telegramActions("UNKNOWN"), { cancel: false, review: true });
  for (const state of ["SENT", "IN_FLIGHT", "FAILED_PERMANENT", "CANCELLED"]) assert.equal(telegramActions(state).cancel, false);
  for (const state of ["QUEUED", "RETRY_WAIT"]) assert.equal(telegramActions(state).cancel, true);
});
test("settings and task surfaces wire registered commands without persistent token storage", () => {
  const settings = readFileSync(new URL("../src/components/telegram-settings.tsx", import.meta.url), "utf8");
  const jobs = readFileSync(new URL("../src/components/telegram-job-state.tsx", import.meta.url), "utf8");
  const backend = readFileSync(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8");
  for (const command of ["get_telegram_settings", "save_telegram_settings", "migrate_telegram_endpoint", "replace_telegram_credential", "delete_telegram_credential", "confirm_telegram_resume", "start_telegram_sender", "stop_telegram_sender", "inspect_telegram_connection"]) {
    assert.ok(settings.includes(`"${command}"`), `settings: ${command}`);
    assert.ok(backend.includes(`commands::telegram::${command}`), `backend: ${command}`);
  }
  // Cancellation belongs to the task surface, not the settings surface.
  for (const command of ["get_telegram_job_state", "cancel_telegram_send", "review_telegram_unknown"]) {
    assert.ok(jobs.includes(`"${command}"`), `jobs: ${command}`);
    assert.ok(backend.includes(`commands::telegram::${command}`), `backend: ${command}`);
  }
  assert.match(settings, /type="password"/);
  assert.match(settings, /setToken\(""\)/);
  assert.doesNotMatch(settings, /localStorage|sessionStorage|console\.|emitFrontendEvent/);
  assert.match(jobs, /get_telegram_job_state/);
  assert.match(jobs, /clearInterval/);
});

test("endpoint migration requires explicit confirmation and surfaces the paused state", () => {
  const settings = readFileSync(new URL("../src/components/telegram-settings.tsx", import.meta.url), "utf8");
  assert.match(settings, /migrate_telegram_endpoint/);
  assert.match(settings, /confirmed: true/);
  assert.match(settings, /await ask\(/);
  assert.doesNotMatch(settings, /window\.confirm/);
  assert.match(settings, /migration_pending/);
  // The pause is owned by the backend; the form must not offer a silent switch.
  assert.doesNotMatch(settings, /onClick=\{\(\) => action\("save_telegram_settings"[^}]*endpoint_mode/);
});

test("validateTelegramApiBase enforces cloud HTTPS and local loopback policies", () => {
  assert.deepEqual(validateTelegramApiBase("cloud", "   "), {
    ok: true,
    normalized: DEFAULT_TELEGRAM_API_BASE,
    error: null,
  });
  assert.equal(validateTelegramApiBase("cloud", "https://api.telegram.org").ok, true);
  assert.equal(validateTelegramApiBase("cloud", "http://api.telegram.org").ok, false);
  assert.equal(validateTelegramApiBase("cloud", "https://user:pass@api.telegram.org").ok, false);
  assert.equal(validateTelegramApiBase("cloud", "https://api.telegram.org?token=abc").ok, false);
  assert.equal(validateTelegramApiBase("cloud", "https://api.telegram.org#frag").ok, false);
  assert.equal(validateTelegramApiBase("cloud", "https://api.telegram.org/extra").ok, false);

  assert.equal(validateTelegramApiBase("local", "").ok, false);
  assert.equal(validateTelegramApiBase("local", "http://127.0.0.1:8081").ok, true);
  assert.equal(validateTelegramApiBase("local", "http://localhost:8081").ok, true);
  assert.equal(validateTelegramApiBase("local", "http://[::1]:8081").ok, true);
  assert.equal(validateTelegramApiBase("local", "http://127.0.0.1").ok, false);
  assert.equal(validateTelegramApiBase("local", "http://93.184.216.34:8081").ok, false);
  assert.equal(validateTelegramApiBase("local", "http://user:pass@127.0.0.1:8081").ok, false);
});

test("telegramUploadLimitLabel formats cloud and local limits", () => {
  assert.equal(telegramUploadLimitLabel("cloud", 0), "50 MB");
  assert.equal(telegramUploadLimitLabel("local", 0), "2000 MB");
  assert.equal(telegramUploadLimitLabel("local", 2000 * 1024 * 1024), "2000 MB");
});