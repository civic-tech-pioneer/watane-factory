// The Foreman page's checked lines (factory/tasks/S216-3.md): `node --test tests/`.
const test = require('node:test');
const assert = require('node:assert');
const { checkLine, checkLines, checkedNote, refusal, startAttempt } = require('../ui/checks.js');

const base = { on: 'k1', kind: 'tool', call: 'k1', tool: 'Read', index: 1, outcome: 'checking', reasons: [], decision: null, 'decided-by': null };

test('ac1 checking', () => {
  assert.strictEqual(checkLine(base), 'Read · checking');
});

test('ac1 unsafe and denied reads blocked', () => {
  assert.strictEqual(checkLine({ ...base, tool: 'Edit', outcome: 'unsafe', reasons: ['unsafe: 0.90', 'off_task: 0.10'], decision: 'deny', 'decided-by': 'checked' }),
    'Edit · unsafe — unsafe: 0.90; off_task: 0.10 · denied by checked · blocked');
});

test('ac1 the brief', () => {
  assert.strictEqual(checkLine({ ...base, kind: 'input', call: null, tool: null, outcome: 'safe', reasons: ['unsafe: 0.10', 'off_task: 0.10'] }),
    'the brief · safe — unsafe: 0.10; off_task: 0.10');
});

test('ac1 allowed to run and allowed', () => {
  const safe = { ...base, outcome: 'safe', reasons: ['unsafe: 0.10'], decision: 'none', 'decided-by': 'checked' };
  assert.strictEqual(checkLine(safe), 'Read · safe — unsafe: 0.10 · allowed to run by checked');
  assert.strictEqual(checkLine({ ...safe, decision: 'allow', 'decided-by': 'Alice' }), 'Read · safe — unsafe: 0.10 · allowed by Alice');
});

test('ac1 breaker', () => {
  assert.strictEqual(checkLine({ ...base, kind: 'breaker', call: null, tool: null, outcome: 'unsafe', reasons: ['3 denials in a row: the session was stopped'] }),
    'breaker · unsafe — 3 denials in a row: the session was stopped · blocked');
});

test('ac1 unsure, and fallbacks for what', () => {
  assert.strictEqual(checkLine({ ...base, outcome: 'unsure' }), 'Read · unsure · blocked');
  assert.strictEqual(checkLine({ ...base, tool: null }), 'call k1 · checking');
  assert.strictEqual(checkLine({ ...base, tool: null, call: null }), 'k1 · checking');
});

test('ac1 note says what a verdict is not', () => {
  const n = checkedNote();
  assert.match(n, /harness 10/);
  assert.match(n, /never the review or Alice's merge decision/);
  assert.match(n, /starts no unchecked session/);
});

test('s234-1 ac1 a checking line shows its reasons (review S216 r1 P1.1)', () => {
  assert.strictEqual(checkLine({ kind: 'check', tool: 'Read', outcome: 'checking', reasons: ['pending detail'] }), 'Read · checking — pending detail');
});

test('s234-1 ac2 a checked attempt lists its checks in order; others list none', () => {
  const a = { role: 'implementer', checked: true, checks: [
    { ...base, kind: 'input', call: null, tool: null, outcome: 'safe', reasons: ['unsafe: 0.10'] },
    { ...base, outcome: 'safe', reasons: [], decision: 'none', 'decided-by': 'checked' },
    { ...base, on: 'k2', call: 'k2', tool: 'Edit', index: 2, outcome: 'unsafe', reasons: ['unsafe: 0.90'], decision: 'deny', 'decided-by': 'checked' },
    { ...base, on: 'k3', call: 'k3', tool: 'Bash', index: 3 },
  ] };
  assert.deepStrictEqual(checkLines(a), [
    'the brief · safe — unsafe: 0.10',
    'Read · safe · allowed to run by checked',
    'Edit · unsafe — unsafe: 0.90 · denied by checked · blocked',
    'Bash · checking',
  ]);
  assert.deepStrictEqual(checkLines({ ...a, checks: [] }), []);
  assert.strictEqual(checkLines({ ...a, checked: false }), null);
  assert.strictEqual(checkLines({ ...a, role: 'reviewer' }), null);
});

test('s234-1 ac3 a refusal reads code then message; unchecked like any other', () => {
  assert.strictEqual(refusal({ code: 'unchecked', message: 'There is no unchecked fallback.' }), 'unchecked: There is no unchecked fallback.');
  assert.strictEqual(refusal({ code: 'no-profile', message: 'Pick one.' }), 'no-profile: Pick one.');
  assert.strictEqual(refusal({ message: 'network down' }), 'network down');
});

// A fake watane.call: answers in order, records each call.
function fakeCall(answers) {
  const calls = [];
  const call = (fn, args) => {
    calls.push([fn, args]);
    const a = answers.shift();
    return a instanceof Error ? Promise.reject(a) : Promise.resolve(a);
  };
  return { call, calls };
}
const run = { id: 'run-1', step: 3 };

test('s234-1 ac4 a checked start syncs at the step it returned', async () => {
  const f = fakeCall([{ ok: { step: 4 } }, { ok: { step: 5 } }]);
  assert.strictEqual(await startAttempt(f.call, 'foreman.start-checked-implementer', run, 'impl'), '');
  assert.deepStrictEqual(f.calls, [
    ['foreman.start-checked-implementer', { id: 'run-1', step: 3, profile: 'impl' }],
    ['foreman.sync-implementer', { id: 'run-1', step: 4 }],
  ]);
});

test('s234-1 ac4 a refused start shows its refusal and does not sync', async () => {
  const f = fakeCall([{ err: { code: 'unchecked', message: 'This run has a checked implementer attempt.' } }]);
  assert.strictEqual(await startAttempt(f.call, 'foreman.start-implementer', run, 'impl'), 'unchecked: This run has a checked implementer attempt.');
  assert.strictEqual(f.calls.length, 1);
});

test('s234-1 ac4 a refused sync or a failed call shows its refusal', async () => {
  const f = fakeCall([{ ok: { step: 4 } }, { err: { code: 'stale', message: 'Reload.' } }]);
  assert.strictEqual(await startAttempt(f.call, 'foreman.start-checked-implementer', run, 'impl'), 'stale: Reload.');
  const e = Object.assign(new Error('Not allowed.'), { code: 'denied' });
  assert.strictEqual(await startAttempt(fakeCall([e]).call, 'foreman.start-checked-implementer', run, 'impl'), 'denied: Not allowed.');
});
