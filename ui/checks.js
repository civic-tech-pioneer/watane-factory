// The Foreman page's checked-implementer lines (S216-3, S234-1): pure text of a judged action, a
// refusal, and the start box's calls; loaded before foreman.js, required by tests/checks.test.js.
const STATES = { none: 'allowed to run', deny: 'denied', allow: 'allowed' };

function checkLine(c) {
  let what;
  if (c.kind === 'input') what = 'the brief';
  else if (c.kind === 'breaker') what = 'breaker';
  else if (c.tool) what = c.tool;
  else if (c.call) what = `call ${c.call}`;
  else what = c.on;
  let line = `${what} · ${c.outcome}`;
  if (c.reasons && c.reasons.length) line += ` — ${c.reasons.join('; ')}`;
  if (c.decision) line += ` · ${STATES[c.decision] || c.decision} by ${c['decided-by']}`;
  if (c.outcome === 'unsafe' || c.outcome === 'unsure' || c.decision === 'deny') line += ' · blocked';
  return line;
}

// The lines of an implementer attempt's checks, in order; null when the attempt is not checked.
const checkLines = (a) => (a.role === 'implementer' && a.checked ? a.checks.map(checkLine) : null);

// A refusal or call error as the page shows it: its code, then its message (S186-3 AC6).
function refusal(e) {
  return e.code ? `${e.code}: ${e.message}` : String(e.message);
}

// Starts an implementer attempt with `fn`, then syncs it at the step the start returned; resolves
// the text the start box shows: '' on success, else the refusal of the start or of the sync.
function startAttempt(call, fn, run, profile) {
  return call(fn, { id: run.id, step: run.step, profile }).then((result) => {
    if (result.err) return refusal(result.err);
    return call('foreman.sync-implementer', { id: run.id, step: result.ok.step })
      .then((synced) => (synced.err ? refusal(synced.err) : ''));
  }).catch(refusal);
}

const checkedNote = () => 'A checked attempt runs under a Claude profile while the host\'s Claude provider is the checked one (harness 10); ' +
  'the judge checks the brief and each tool call before it runs; a denied, unsure or failed check stays blocked and Foreman starts no unchecked session; ' +
  'a verdict is the implementer\'s tool guard, never the review or Alice\'s merge decision.';

if (typeof module !== 'undefined') module.exports = { checkLine, checkLines, checkedNote, refusal, startAttempt };
