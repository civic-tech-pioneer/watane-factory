// The Foreman page's checked lines (factory/tasks/S216-3.md): `node --test tests/`.
const test = require('node:test');
const assert = require('node:assert');
const { checkLine, checkedNote } = require('../ui/checks.js');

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
