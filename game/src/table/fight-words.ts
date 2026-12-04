// What a fight's narration has already said (AGT-166). The rule in the Narrator's prompt alone
// ("no verb, picture or opening twice in a fight") didn't hold over a fight's forty wakes on terra:
// «падает замертво» six times in one, «кровь» twelve in the next. Each narrate wake in a fight now
// carries the words its own earlier lines repeat.

/** Word stems a fight may say any number of times: grammar, not pictures. */
const PLAIN = new Set([
  "котор", "своей", "своим", "своег", "твоег", "твоей", "твоим", "друго", "этого", "через", "рядом", "снова",
  "тепер", "после", "перед", "между", "тольк", "когда", "сквоз", "будто", "словн", "вмест", "прямо",
  "этот", "была", "было", "были", "свой", "твой", "тебя", "себя", "него", "нему", "даже", "лишь", "уже",
  "where", "their", "there", "which", "other", "again", "still", "while", "about", "throu", "under",
  "befor", "acros", "towar", "with", "from", "into", "that", "this", "then", "they", "have", "over",
  "what", "when", "your", "onto", "upon", "them", "were", "back",
]);

/** A word's stem: its first five letters, so «кровь», «кровью» and «крови» count as one. A word of four letters («рана», "dead") is its own stem. */
const STEM = 5;
const SHORTEST = 4;

/** Two stems are one word when their first four letters agree: «крыса» and «крысу», «волк» and «волка». */
function sameWord(stem: string, name: string): boolean {
  return name.length < SHORTEST ? stem === name : stem.slice(0, SHORTEST) === name.slice(0, SHORTEST);
}

/**
 * The words that came back across a fight's narration lines (at least two lines each), most
 * repeated first, as each was first written. A name may return: a word only ever written with a
 * capital is left out, and so is every word of `names` (the creatures' names in the run's language,
 * such as «волк», which keeps its word by the voice part's one-thing-one-name rule).
 */
export function repeatedWords(lines: readonly string[], names: readonly string[] = [], limit = 15): string[] {
  // A name's words, so «волк» also covers «волка», «волку».
  const named = names.flatMap((n) => n.match(/\p{L}+/gu) ?? []).filter((w) => w.length >= 3).map((w) => w.toLowerCase().slice(0, STEM));
  const seen = new Map<string, { word: string; lines: number; lower: boolean }>();
  for (const line of lines) {
    const inLine = new Set<string>();
    for (const found of line.matchAll(/\p{L}+/gu)) {
      const word = found[0];
      if (word.length < SHORTEST) continue;
      const stem = word.toLowerCase().slice(0, STEM);
      if (PLAIN.has(stem) || named.some((n) => sameWord(stem, n))) continue;
      const entry = seen.get(stem) ?? { word: word.toLowerCase(), lines: 0, lower: false };
      // A capital that opens a sentence says nothing about a name: «Клинок …» three times is a repeated opening.
      const opens = /(^|[.!?…:«"]\s*)$/u.test(line.slice(0, found.index));
      if (opens || word[0] === word[0].toLowerCase()) entry.lower = true;
      if (!inLine.has(stem)) entry.lines += 1;
      inLine.add(stem);
      seen.set(stem, entry);
    }
  }
  return [...seen.values()]
    .filter((e) => e.lines >= 2 && e.lower)
    .sort((a, b) => b.lines - a.lines)
    .slice(0, limit)
    .map((e) => e.word);
}

/** The line a fight's narrate wake carries when its earlier lines repeat words; empty when none do. */
export function usedWordsLine(lines: readonly string[], names: readonly string[] = []): string[] {
  const words = repeatedWords(lines, names);
  return words.length > 0 ? [`Words your lines in this fight have already used more than once: ${words.join(", ")}. Keep the names of people, places and things; find other verbs and other pictures.`] : [];
}
