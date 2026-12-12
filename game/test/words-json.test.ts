// The table's words as the app reads them (contract/seat/goldens/words.json, CON-42): each word function,
// filled from its entry the way the app fills it, gives what the function gives, for a run of numbers
// that takes every plural form, each value of a closed set and a missing value. No engine, no model.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import { DOMAINS, GOLDENS, pluralForm, wordSources } from "./goldens.ts";

type Entry = { template?: string; none?: string; by?: Record<string, string>; plural?: { arg: number; one: string; few: string; many: string } };

/** What the app does with an entry (nat20-app `Words.fill`). */
function fill(entry: Entry, language: "en" | "ru", values: readonly unknown[]): string | undefined {
  if (entry.by) return entry.by[String(values[0])];
  if (values[0] === undefined && entry.none !== undefined) return entry.none;
  const template = entry.plural ? entry.plural[pluralForm(language, Number(values[entry.plural.arg]))] : entry.template!;
  return values.reduce<string>((out, v, i) => out.split(`{${i}}`).join(String(v)), template);
}

function each(value: unknown, at: string, visit: (fn: (...a: unknown[]) => unknown, at: string) => void): void {
  if (typeof value === "function") visit(value as (...a: unknown[]) => unknown, at);
  else if (value && typeof value === "object") for (const [k, v] of Object.entries(value)) each(v, at ? `${at}.${k}` : k, visit);
}

const json = JSON.parse(readFileSync(path.join(GOLDENS, "words.json"), "utf8")) as Record<string, unknown>;

for (const language of ["en", "ru"] as const) {
  test(`words.json gives the ${language} table's own words for every value`, () => {
    let checked = 0;
    each(wordSources(language), "", (fn, at) => {
      const entry = at.split(".").reduce<unknown>((o, k) => (o as Record<string, unknown>)?.[k], json[language]) as Entry;
      assert.ok(entry, `${at} is in words.json`);
      const runs: unknown[][] = DOMAINS[at]
        ? DOMAINS[at].map((v) => [v])
        : [0, 1, 2, 3, 5, 11, 12, 14, 21, 22, 25, 101, 111].flatMap((n) => [Array(fn.length).fill(n), Array.from({ length: fn.length }, (_, i) => (i === 0 ? n : 7))]);
      if (fn.length === 1 && !DOMAINS[at] && entry.none !== undefined) runs.push([undefined]);
      for (const values of runs) {
        assert.equal(fill(entry, language, values), String(fn(...values)), `${at}(${values.join(", ")})`);
        checked++;
      }
    });
    assert.ok(checked > 100);
  });
}
