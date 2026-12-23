import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const libraryPage = readFileSync(new URL("../src/pages/library-page.tsx", import.meta.url), "utf8");
const contextPanel = readFileSync(new URL("../src/components/library-context-panel.tsx", import.meta.url), "utf8");
const rulesPanel = readFileSync(new URL("../src/components/auto-tag-rules-panel.tsx", import.meta.url), "utf8");
const lightbox = readFileSync(new URL("../src/components/library-lightbox.tsx", import.meta.url), "utf8");
const styleCss = readFileSync(new URL("../src/style.css", import.meta.url), "utf8");
const tauriConf = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"));
const cargoToml = readFileSync(new URL("../src-tauri/Cargo.toml", import.meta.url), "utf8");

test("library page wires context, multi-tag filters, batch tag edits, and rules panel", () => {
  for (const cmd of [
    "list_archived_library",
    "get_archived_tweet_detail",
    "get_archived_tweet_context",
    "list_library_tags",
    "add_library_tags",
    "remove_library_tag",
    "list_auto_tag_rules",
  ]) {
    assert.ok(libraryPage.includes(cmd), `library-page.tsx missing invoke(${cmd})`);
  }
  assert.match(libraryPage, /tags:\s*nextSelectedTags\.length\s*\?\s*nextSelectedTags\s*:\s*null/);
  assert.match(libraryPage, /<LibraryContextPanel/);
  assert.match(libraryPage, /<AutoTagRulesPanel/);
  assert.match(libraryPage, /<LibraryStorageCard/);
  assert.match(libraryPage, /<LibraryLightbox/);
});

test("library storage card wires stats, preview, and confirmed purge commands", () => {
  const storageCard = readFileSync(new URL("../src/components/library-storage-card.tsx", import.meta.url), "utf8");
  const backend = readFileSync(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8");
  for (const cmd of [
    "get_library_storage_stats",
    "preview_library_purge",
    "execute_library_purge",
  ]) {
    assert.ok(storageCard.includes(`"${cmd}"`), `library-storage-card.jsx missing ${cmd}`);
    assert.ok(backend.includes(`commands::library::${cmd}`), `lib.rs missing ${cmd}`);
  }
  assert.match(storageCard, /await ask\(/);
  assert.match(storageCard, /useState\(30\)/);
});

test("context panel renders thread ancestors, replies, quoted tweet navigation, and inline tags", () => {
  assert.match(contextPanel, /context\.ancestors/);
  assert.match(contextPanel, /context\.missing_ancestor_id/);
  assert.match(contextPanel, /context\.quoted/);
  assert.match(contextPanel, /context\.replies/);
  assert.match(contextPanel, /onSelectTweet|onSelect=\{onSelectTweet\}/);
  assert.match(contextPanel, /onOpenLightbox/);
  assert.match(contextPanel, /onAddTag/);
  assert.match(contextPanel, /onRemoveTag/);
});

test("auto-tag rules panel supports all rule kinds, preview, toggle, delete, and reapply", () => {
  for (const kind of ["username", "text_contains", "text_regex", "media_type"]) {
    assert.ok(rulesPanel.includes(`"${kind}"`), `missing rule kind ${kind}`);
  }
  for (const cmd of [
    "add_auto_tag_rule",
    "preview_auto_tag_rule",
    "set_auto_tag_rule_enabled",
    "delete_auto_tag_rule",
    "reapply_auto_tag_rules",
  ]) {
    assert.ok(rulesPanel.includes(cmd), `auto-tag-rules-panel.jsx missing invoke(${cmd})`);
  }
});

test("lightbox supports image/video playback and Escape/ArrowLeft/ArrowRight keyboard shortcuts", () => {
  assert.match(lightbox, /event\.key === "Escape"/);
  assert.match(lightbox, /event\.key === "ArrowLeft"/);
  assert.match(lightbox, /event\.key === "ArrowRight"/);
  assert.match(lightbox, /<video[\s\S]*controls/);
  assert.match(lightbox, /convertFileSrc/);
});

test("tauri asset protocol and library CSS tokens are configured for local media preview", () => {
  assert.match(cargoToml, /protocol-asset/);
  assert.equal(tauriConf.app.security.assetProtocol?.enable, true);
  assert.deepEqual(tauriConf.app.security.assetProtocol?.scope, []);
  assert.match(tauriConf.app.security.csp, /img-src[^;]*asset:[^;]*http:\/\/asset\.localhost/);
  assert.match(tauriConf.app.security.csp, /media-src[^;]*asset:[^;]*http:\/\/asset\.localhost/);
  for (const selector of [
    ".library-lightbox-backdrop",
    ".library-context-node",
    ".library-tag-chip",
    ".library-grid",
  ]) {
    assert.ok(styleCss.includes(selector), `style.css missing ${selector}`);
  }
});
