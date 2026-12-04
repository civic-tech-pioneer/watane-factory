// Render the real Foreman page script with a small DOM and fake host calls.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const { checkLines, checkedNote, refusal, startAttempt } = require('../ui/checks.js');
const { counters, limits, childLine, refusalLine } = require('../ui/delegation.js');
const { reviewLabel } = require('../ui/review-label.js');

class Element {
  constructor(tag) { this.tag = tag; this.children = []; this.listeners = {}; this.dataset = {}; this._text = ''; }
  set textContent(value) { this._text = String(value); this.children = []; }
  get textContent() { return this._text + this.children.map((c) => typeof c === 'string' ? c : c.textContent).join(''); }
  append(...items) { this.children.push(...items); }
  replaceChildren(...items) { this.children = items; this._text = ''; }
  setAttribute(name, value) { this[name] = value; }
  addEventListener(event, handler) { this.listeners[event] = handler; }
  click() { assert.ok(this.listeners.click, `${this.textContent} has a click handler`); this.listeners.click(); }
}
const find = (root, tag) => root.children.flatMap((c) => typeof c === 'string' ? [] :
  [...(c.tag === tag ? [c] : []), ...find(c, tag)]);
const source = fs.readFileSync(path.join(__dirname, '../ui/foreman.js'), 'utf8');

function page() {
  const ids = new Map();
  const calls = [];
  const document = {
    createElement: (tag) => new Element(tag),
    getElementById: (id) => { if (!ids.has(id)) ids.set(id, new Element('div')); return ids.get(id); },
    querySelectorAll: () => [],
  };
  const watane = { on: () => {}, call: (fn, args) => {
    calls.push([fn, args]);
    return Promise.resolve(fn === 'foreman.runs' || fn.endsWith('-profiles') ? [] : { ok: { step: 8 } });
  } };
  const context = vm.createContext({ document, watane, Node: Element, checkLines, checkedNote, refusal,
    startAttempt, counters, limits, childLine, refusalLine, reviewLabel, setTimeout, clearTimeout, window: {} });
  vm.runInContext(source, context, { filename: 'ui/foreman.js' });
  return { context, calls };
}

// Records shaped as `foreman.runs` returns them (wit/world.wit `tool-check`, `attempt`, `run`).
const check = (index, tool, outcome, reasons = []) => ({ on: `c${index}`, kind: 'check', call: `call-${index}`,
  tool, index, outcome, reasons, decision: null, 'decided-by': null });
const session = (status) => ({ profile: 'claude', key: 'k1', id: 's1', backend: 'claude', cursor: 3, status,
  asks: [], reason: null });
const checkedAttempt = (status) => ({ number: 1, role: 'implementer', backend: 'claude', evidence: null, review: null,
  session: session(status), excerpts: [], checked: true, checks: [
    check(1, 'Read', 'safe'), check(2, 'Edit', 'unsafe', ['unsafe: 0.90']), check(3, 'Bash', 'checking'),
  ] });
const LINES = ['Read · safe', 'Edit · unsafe — unsafe: 0.90 · blocked', 'Bash · checking'];
const checkLinesIn = (root) => find(root, 'ul').filter((n) => n.className === 'checks')
  .flatMap((n) => find(n, 'li').map((li) => li.textContent));
// Headings in page order: where each part of a run card sits.
const headings = (root) => (typeof root === 'string' ? [] : [
  ...(/^h[345]$/.test(root.tag) ? [root.textContent] : []), ...root.children.flatMap(headings)]);
const buildingRun = (status) => ({ id: 'r1', state: 'building', step: 9, checkout: '/tmp/checkout', text: '',
  snapshot: { version: 1, project: 'https://github.com/o/r', slice: 'S363', 'plan-revision': 'abc', base: 'main',
    branch: 'slice/S363', scope: 'tests', acceptance: ['AC1'], decisions: [] },
  attempts: [checkedAttempt(status)], 'active-attempt': 1, evidence: [], 'active-evidence': null,
  'active-review': null, merge: null, reason: null, delegations: [] });

test('s359-1 ac1 checked attempt renders heading and check lines in order', () => {
  const { context } = page();
  const run = { id: 'r1', 'active-attempt': 1, 'active-review': null };
  const attempt = { ...checkedAttempt('failed'), session: { ...session('failed'), id: null } };
  context.run = run; context.attempt = attempt;
  const panel = vm.runInContext('sessionView(run, attempt, document.createElement("p"))', context);
  const dd = find(panel, 'dd').map((n) => n.textContent);
  assert.equal(dd[find(panel, 'dt').findIndex((n) => n.textContent === 'Backend')], 'expected claude, actual claude');
  assert.deepEqual(find(panel, 'h5').map((n) => n.textContent), ['Checked by your judge']);
  assert.deepEqual(checkLinesIn(panel), LINES);
});

test('s359-1 ac2 both start buttons render and call their own start function', async () => {
  const { context, calls } = page();
  context.run = { id: 'r1', step: 7, state: 'dispatched', checkout: '/tmp/checkout', 'active-attempt': null,
    snapshot: { project: 'https://github.com/o/r', branch: 'slice/S359' } };
  vm.runInContext('profiles = [{name: "claude", model: null}]', context);
  const panel = vm.runInContext('startView(run, document.createElement("p"))', context);
  const buttons = find(panel, 'button');
  assert.deepEqual(buttons.map((b) => b.textContent), ['Start the implementer', 'Start a checked implementer']);
  buttons[0].click();
  buttons[1].click();
  await new Promise((resolve) => setImmediate(resolve));
  assert.deepEqual(calls.filter(([fn]) => fn.startsWith('foreman.start-')), [
    ['foreman.start-implementer', { id: 'r1', step: 7, profile: 'claude' }],
    ['foreman.start-checked-implementer', { id: 'r1', step: 7, profile: 'claude' }],
  ]);
});

test('s363-1 ac2 runView shows the checks panel in its attempt and the start box after a failed checked attempt', () => {
  const { context } = page();
  vm.runInContext('profiles = [{name: "claude", model: null}]', context);
  context.run = buildingRun('failed');
  const card = vm.runInContext('runView(run)', context);
  assert.deepEqual(headings(card).slice(1), ['Brief', 'Dedicated checkout', 'Attempts', 'Checked by your judge',
    'Transcript', 'Implementer session', 'Delegation', 'Evidence revisions']);
  const attempts = card.children.find((c) => typeof c !== 'string' && headings(c)[0] === 'Attempts');
  const item = find(attempts, 'li').find((li) => li.textContent.startsWith('#1 · implementer · claude · active'));
  assert.ok(item, 'the active checked attempt is listed');
  assert.deepEqual(checkLinesIn(item), LINES);
  const start = card.children.find((c) => typeof c !== 'string' && c.className === 'start');
  assert.ok(card.children.indexOf(start) > card.children.indexOf(attempts), 'the start box comes after Attempts');
  assert.deepEqual(find(start, 'button').map((b) => b.textContent), ['Start the implementer', 'Start a checked implementer']);
});

test('s363-1 ac3 runView shows the checks panel and no start box while the checked attempt runs', () => {
  const { context } = page();
  vm.runInContext('profiles = [{name: "claude", model: null}]', context);
  context.run = buildingRun('running');
  const card = vm.runInContext('runView(run)', context);
  assert.deepEqual(checkLinesIn(card), LINES);
  assert.ok(!headings(card).includes('Implementer session'));
  assert.ok(!card.children.some((c) => typeof c !== 'string' && c.className === 'start'));
});
