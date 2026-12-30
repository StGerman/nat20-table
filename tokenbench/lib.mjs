import { encode } from '@toon-format/toon';
import { TRON } from '@tron-format/tron';
export const fmt = {
  json: s => JSON.stringify(s),
  toon: s => encode(s),
  tron: s => TRON.stringify(s),
  text: s => text(s),
};
const yes = (b, w) => (b ? w : '');
function text(s) {
  const L = [];
  L.push(`${s.name} (${s.handle}), ${s.species} ${s.class} level ${s.level}, side ${s.side}. Proficiency bonus ${s.proficiency_bonus}.`);
  L.push('Abilities, score, modifier and save bonus: ' + s.abilities.map(a => `${a.ability} ${a.score}, ${a.modifier}, ${a.save_bonus}${yes(a.save_proficient, ' (proficient)')}`).join('; ') + '.');
  L.push('Skills, bonus: ' + s.skills.map(k => `${k.skill} ${k.bonus}${k.proficiency === 'none' ? '' : ` (${k.proficiency})`}`).join(', ') + '.');
  L.push(`AC ${s.ac}, speed ${s.speed_ft} ft, initiative ${s.initiative_bonus}, passive perception ${s.passive_perception}. HP ${s.hp} of ${s.hp_max}, temporary ${s.temp_hp}. State: ${s.life_state}, exhaustion ${s.exhaustion}, death saves ${s.death_saves.successes} successes, ${s.death_saves.failures} failures.`);
  L.push('Hit dice left: ' + s.hit_dice.map(d => `${d.remaining} of ${d.max} d${d.die}`).join(', ') + '.');
  if (s.spell_slots.length) L.push('Spell slots left: ' + s.spell_slots.map(d => `level ${d.level}: ${d.remaining} of ${d.max}`).join(', ') + '.');
  if (s.spellcasting.length) L.push('Spellcasting: ' + s.spellcasting.map(c => Object.entries(c).map(([k, v]) => `${k} ${typeof v === 'object' ? JSON.stringify(v) : v}`).join(', ')).join('; ') + '.');
  for (const p of s.spells) L.push(`Spell ${p.name}, level ${p.level}, ${p.prepared ? 'prepared' : 'not prepared'}${yes(p.concentration, ', concentration')}: ${p.summary}`);
  for (const r of s.resources) L.push(`${r.name}: ${r.remaining} of ${r.max} left, back after a ${r.recharge}${r.short_rest_regain ? `, ${r.short_rest_regain} after a short rest` : ''}.`);
  if (s.conditions.length) L.push('Conditions: ' + s.conditions.map(c => JSON.stringify(c)).join(', '));
  if (s.effects.length) L.push('Effects: ' + s.effects.map(c => JSON.stringify(c)).join(', '));
  L.push('Carries: ' + (s.equipment.map(e => `${e.name} x${e.quantity}${yes(e.equipped, ' (equipped)')}${e.mastery ? ` [mastery ${e.mastery.name}: ${e.mastery.summary}]` : ''}`).join(', ') || 'nothing') + '.');
  for (const f of s.features) L.push(`Feature ${f.name}: ${f.summary}`);
  if (s.tools.length) L.push('Tools: ' + s.tools.map(t => t.name).join(', ') + '.');
  const c = s.purse.coins;
  L.push(`Purse: ${Object.entries(c).map(([k, v]) => `${v} ${k}`).join(', ')}. XP ${s.xp.points}, next level at ${s.xp.next_level}.`);
  return L.join('\n');
}
export const body = (key, developer, user, extra = {}) => ({
  model: 'gpt-6.2-sol', store: false, stream: true, include: ['reasoning.encrypted_content'],
  prompt_cache_key: key, reasoning: { effort: 'low' },
  input: [
    { type: 'message', role: 'developer', content: [].concat(developer).map(part) },
    { type: 'message', role: 'user', content: [].concat(user).map(part) },
  ], ...extra,
});
const part = p => (typeof p === 'string' ? { type: 'input_text', text: p } : { type: 'input_text', ...p });
