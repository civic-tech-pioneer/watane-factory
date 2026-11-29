// The Foreman page's review line (factory/tasks/S194-1.md, S192-2 AC2, #37): `node --test tests/`.
const test = require('node:test');
const assert = require('node:assert');
const { reviewLabel } = require('../ui/review-label.js');

const finding = { reason: 'r', location: null };

test('an approved review with findings reads approved, with no count', () => {
  assert.deepStrictEqual(reviewLabel({ verdict: 'approve', findings: [finding] }), { text: 'approved', status: 'approve' });
  assert.deepStrictEqual(reviewLabel({ verdict: 'approve', findings: [finding, finding] }), { text: 'approved', status: 'approve' });
});

test('an approved review without findings reads approved', () => {
  assert.deepStrictEqual(reviewLabel({ verdict: 'approve', findings: [] }), { text: 'approved', status: 'approve' });
});

test('a request for changes keeps its count', () => {
  assert.deepStrictEqual(reviewLabel({ verdict: 'request-changes', findings: [finding] }),
    { text: 'changes requested (1 finding)', status: 'request-changes' });
  assert.deepStrictEqual(reviewLabel({ verdict: 'request-changes', findings: [finding, finding] }),
    { text: 'changes requested (2 findings)', status: 'request-changes' });
});
