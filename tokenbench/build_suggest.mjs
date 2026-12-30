// node build_suggest.mjs <run folder> <out.jsonl>: 20 saved questions, each in four formats.
import fs from 'fs';
import { fmt, body } from './lib.mjs';
const [run, out] = process.argv.slice(2);
const dev = fs.readFileSync(new URL('./suggest.txt', import.meta.url), 'utf8').trim();
const asked = fs.readFileSync(`${run}/inputs.jsonl`, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l))
  .filter(x => x.seat.startsWith('suggest:') && x.ask);
const n = 20, picked = Array.from({ length: n }, (_, i) => asked[Math.floor((i * asked.length) / n)]);
const A = 'The character sheet:\n', B = '\nWhere the character is, and what they see';
const mark = { prompt_cache_breakpoint: { mode: 'explicit' } };
const rows = [];
for (const f of ['json', 'toon', 'tron', 'text']) picked.forEach((x, i) => {
  const a = x.text.indexOf(A) + A.length, b = x.text.indexOf(B);
  const sheet = JSON.parse(x.text.slice(a, b));
  const user = [{ text: x.text.slice(0, a) + fmt[f](sheet), ...mark }, x.text.slice(b)];
  rows.push(JSON.stringify({ name: `suggest/${x.ask}/${f}`, body: body(`bench-suggest-${f}`, { text: dev, ...mark }, user) }));
});
fs.writeFileSync(out, rows.join('\n') + '\n');
console.log(rows.length, 'bodies');
