// The Foreman page's delegation lines (factory/tasks/S208-2.md): `node --test tests/`.
const test = require('node:test');
const assert = require('node:assert');
const { counters, limits, childLine, refusalLine } = require('../ui/delegation.js');

test('ac2 counters reads live of total', () => {
  assert.strictEqual(counters({ live: 1, total: 3 }), '1 live of 3 started');
  assert.strictEqual(counters({ live: 0, total: 0 }), '0 live of 0 started');
});

test('ac2 limits names what binds a child', () => {
  assert.strictEqual(limits(), 'Limits: the kernel admits a child only on the planning profile\'s delegates, on OpenAI on the same model, ' +
    'at depth 1, while fewer than its subagent-limits.live children run (1 to 20, default 4); each child\'s caps are at most the planning ' +
    'session\'s (harness 9.7). The mod cannot read a profile\'s values; a refusal names the limit it hit.');
});

const child = { session: 'c1', call: 'k1', index: 4, profile: 'fore', status: 'running', live: true,
  seconds: 12, tools: 3, tokens: 900, result: null, reason: null };

test('ac2 a live child with all counters', () => {
  assert.strictEqual(childLine(child), 'c1 · fore · running · live · 12 s · 3 tools · 900 tokens');
});

test('ac2 a done child with missing counters', () => {
  assert.strictEqual(childLine({ ...child, status: 'usable', live: false, seconds: null, tools: null, tokens: null }), 'c1 · fore · usable · done');
  assert.strictEqual(childLine({ ...child, live: false, seconds: 0, tools: null, tokens: 5 }), 'c1 · fore · running · done · 0 s · 5 tokens');
});

test('ac2 a child whose profile is not listed yet', () => {
  assert.strictEqual(childLine({ ...child, profile: null }), 'c1 · profile not listed yet · running · live · 12 s · 3 tools · 900 tokens');
});

test('ac2 a refusal with and without rows', () => {
  const r = { call: 'k2', index: 7, code: 'refused', refusals: ['depth: 2 > 1', 'model differs'] };
  assert.strictEqual(refusalLine(r), 'Call k2 (transcript index 7) refused at admission: refused: depth: 2 > 1; model differs. The planning session keeps running.');
  assert.strictEqual(refusalLine({ ...r, refusals: [] }), 'Call k2 (transcript index 7) refused at admission: refused: . The planning session keeps running.');
});

test('ac2 another code reads as ended', () => {
  assert.strictEqual(refusalLine({ call: 'k3', index: 9, code: 'failed', refusals: ['x'] }),
    'Call k3 (transcript index 9) ended failed: x. The planning session keeps running.');
});
