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

const check = (tool, outcome, reasons = []) => ({ kind: 'tool', tool, outcome, reasons, decision: null });

test('s359-1 ac1 checked attempt renders heading and check lines in order', () => {
  const { context } = page();
  const run = { id: 'r1', 'active-attempt': 1, 'active-review': null };
  const attempt = { role: 'implementer', number: 1, checked: true, checks: [
    check('Read', 'safe'), check('Edit', 'unsafe', ['unsafe: 0.90']), check('Bash', 'checking'),
  ], session: { profile: 'claude', backend: 'claude', id: null, key: 'k1', status: 'failed', cursor: 0, reason: null } };
  context.run = run; context.attempt = attempt;
  const panel = vm.runInContext('sessionView(run, attempt, document.createElement("p"))', context);
  assert.deepEqual(find(panel, 'h5').map((n) => n.textContent), ['Checked by your judge']);
  assert.deepEqual(find(panel, 'ul').filter((n) => n.className === 'checks').flatMap((n) => find(n, 'li').map((li) => li.textContent)), [
    'Read · safe', 'Edit · unsafe — unsafe: 0.90 · blocked', 'Bash · checking',
  ]);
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
