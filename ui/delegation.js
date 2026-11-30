// The Foreman page's delegation lines (S208-2): pure text of a delegation's children and refused calls.
const counters = (d) => `${d.live} live of ${d.total} started`;

const limits = () => 'Limits: the kernel admits a child only on the planning profile\'s delegates, on OpenAI on the same model, ' +
  'at depth 1, while fewer than its subagent-limits.live children run (1 to 20, default 4); each child\'s caps are at most the planning ' +
  'session\'s (harness 9.7). The mod cannot read a profile\'s values; a refusal names the limit it hit.';

function childLine(c) {
  let line = `${c.session} · ${c.profile === null ? 'profile not listed yet' : c.profile} · ${c.status} · ${c.live ? 'live' : 'done'}`;
  if (c.seconds !== null && c.seconds !== undefined) line += ` · ${c.seconds} s`;
  if (c.tools !== null && c.tools !== undefined) line += ` · ${c.tools} tools`;
  if (c.tokens !== null && c.tokens !== undefined) line += ` · ${c.tokens} tokens`;
  return line;
}

function refusalLine(r) {
  const what = r.code === 'refused' ? `refused at admission: ${r.code}` : `ended ${r.code}`;
  const rows = r.refusals.length ? `: ${r.refusals.join('; ')}` : '';
  return `Call ${r.call} (transcript index ${r.index}) ${what}${rows}. The planning session keeps running.`;
}

if (typeof module !== 'undefined') module.exports = { counters, limits, childLine, refusalLine };
