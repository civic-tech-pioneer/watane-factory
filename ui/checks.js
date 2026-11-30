// The Foreman page's checked-implementer lines (S216-3): pure text of a judged action.
const STATES = { none: 'allowed to run', deny: 'denied', allow: 'allowed' };

function checkLine(c) {
  let what;
  if (c.kind === 'input') what = 'the brief';
  else if (c.kind === 'breaker') what = 'breaker';
  else if (c.tool) what = c.tool;
  else if (c.call) what = `call ${c.call}`;
  else what = c.on;
  let line = `${what} · ${c.outcome}`;
  if (c.outcome !== 'checking' && c.reasons && c.reasons.length) line += ` — ${c.reasons.join('; ')}`;
  if (c.decision) line += ` · ${STATES[c.decision] || c.decision} by ${c['decided-by']}`;
  if (c.outcome === 'unsafe' || c.outcome === 'unsure' || c.decision === 'deny') line += ' · blocked';
  return line;
}

const checkedNote = () => 'A checked attempt runs under a Claude profile while the host\'s Claude provider is the checked one (harness 10); ' +
  'the judge checks the brief and each tool call before it runs; a denied, unsure or failed check stays blocked and Foreman starts no unchecked session; ' +
  'a verdict is the implementer\'s tool guard, never the review or Alice\'s merge decision.';

if (typeof module !== 'undefined') module.exports = { checkLine, checkedNote };
