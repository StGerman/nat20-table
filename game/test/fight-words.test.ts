import assert from "node:assert/strict";
import { test } from "node:test";
import { repeatedWords, usedWordsLine } from "../src/table/fight-words.ts";

test("a fight's repeated words are counted by stem across lines, names and grammar left out", () => {
  const lines = [
    "Секира Торвы рассекает волка, и он падает замертво.",
    "Твой меч рассекает бок второго волка; кровь проступает сквозь шерсть.",
    "Стрела вонзается в Торву, кровью пропитывается рубаха, и Торва оседает рядом с тобой.",
    "Гоблин падает замертво рядом с поленницей.",
  ];
  assert.deepEqual(repeatedWords(lines, ["волк 1", "волк 2", "Торва"]).sort(), ["замертво", "кровь", "рассекает", "падает"].sort());
  assert.ok(repeatedWords(lines).includes("волка"), "without the names, a creature counts");
  assert.ok(!repeatedWords(lines).includes("торвы"), "a name may return");
  assert.ok(!repeatedWords(lines).includes("рядом"), "grammar may return");
  assert.deepEqual(repeatedWords(["Волк рычит, волк рычит."]), [], "a word twice in one line is one line");
  assert.deepEqual(usedWordsLine(["Первая строка."]), []);
  assert.deepEqual(repeatedWords(["Клинок Брена входит в бок.", "Клинок гоблина скользит."], ["Брен", "гоблин 1"]), ["клинок"], "an opening word counts, names don't");
  assert.deepEqual(repeatedWords(["Крыса вцепляется в сапог.", "Торва отшвыривает крысу."], ["крыса 1", "Торва"]), [], "a five-letter name covers its forms");
  assert.deepEqual(repeatedWords(["Неглубокая рана на плече.", "Рана на руке."]).sort(), ["рана"], "a four-letter word counts");
  assert.deepEqual(repeatedWords(["Кровь проступает.", "На ткани капли крови."]), ["кровь"], "a word's forms count as one");
  assert.deepEqual(repeatedWords(["Рана на плече.", "Раны затягиваются."]), ["рана"]);
  assert.deepEqual(repeatedWords(["Торва перерубает древко.", "Волк перекатывается в грязи."], ["Торва", "волк 1"]), [], "a prefix alone is not a word");
  assert.match(usedWordsLine(lines)[0], /^Words your lines in this fight have already used more than once: .*замертво/);
});
