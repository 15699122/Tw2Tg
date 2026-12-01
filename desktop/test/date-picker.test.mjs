import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const source = readFileSync(new URL("../src/components/ui/date-picker.jsx", import.meta.url), "utf8");

test("DatePicker uses pure design tokens without native date inputs or blue links", () => {
  assert.match(source, /formatIsoDate/);
  assert.match(source, /parseIsoDate/);
  assert.match(source, /buildCalendarCells/);
  assert.match(source, /isDateDisabled/);
  assert.match(source, /placeholder = "YYYY-MM-DD"/);
  assert.doesNotMatch(source, /type="date"/);
});

test("BatchesPage uses DatePicker and mono-input for handle/URL fields", () => {
  const batches = readFileSync(new URL("../src/pages/batches-page.jsx", import.meta.url), "utf8");
  assert.match(batches, /<DatePicker id="batch-since"/);
  assert.match(batches, /<DatePicker id="batch-until"/);
  assert.doesNotMatch(batches, /type="date"/);
  assert.match(batches, /id="batch-username"[\s\S]*className="mono-input"/);
  assert.match(batches, /id="batch-profile-url"[\s\S]*className="mono-input"/);
});
