// The Foreman page (TECHNICAL 1.1, 1.2): preview and import a pasted snapshot, and take each run
// through its checkout, the stand-in attempt, checking with Alice's evidence, the stand-in review
// with the verdict she confirms, Ready for Alice and her merge receipt, or abandon.
const $ = (id) => document.getElementById(id);
const problem = $('problem');
const show = (error) => { problem.textContent = error.message || String(error); };
let previewed = null; // the text whose preview succeeded; Import works only for it

function el(tag, text, className) {
  const node = document.createElement(tag);
  if (text !== undefined) node.textContent = text;
  if (className) node.className = className;
  return node;
}

// The eight fields of a snapshot, as a definition list.
function fields(s) {
  const dl = el('dl', undefined, 'fields');
  const row = (name, value) => dl.append(el('dt', name), value instanceof Node ? value : el('dd', value));
  row('Project', s.project);
  row('Plan revision', s['plan-revision']);
  row('Slice', s.slice);
  row('Base', s.base);
  row('Branch', s.branch);
  row('Scope', s.scope);
  const acceptance = el('dd');
  const ol = el('ol');
  for (const c of s.acceptance) ol.append(el('li', c));
  acceptance.append(ol);
  row('Acceptance', acceptance);
  const decisions = el('dd');
  if (s.decisions.length === 0) decisions.textContent = 'None.';
  const ul = el('ul');
  for (const d of s.decisions) {
    const li = el('li');
    li.append(el('span', d.status, `status ${d.status}`), ' ', el('span', d.text));
    ul.append(li);
  }
  decisions.append(ul);
  row('Decisions', decisions);
  return dl;
}

function openNote(s) {
  const open = s.decisions.filter((d) => d.status === 'open').length;
  if (open === 0) return null;
  return el('p', `${open === 1 ? '1 decision is' : `${open} decisions are`} open. ` +
    'Settle them in Planning, then dispatch and import a new snapshot.', 'open-note');
}

function clearPreview() {
  previewed = null;
  $('preview-box').hidden = true;
  $('import').disabled = true;
}

$('paste').addEventListener('input', () => { problem.textContent = ''; clearPreview(); });

$('preview').addEventListener('click', () => {
  const text = $('paste').value;
  clearPreview();
  watane.call('foreman.preview', { text }).then((result) => {
    if (result.err) { show(result.err); return; }
    problem.textContent = '';
    const note = openNote(result.ok);
    $('preview-fields').replaceChildren(fields(result.ok), ...(note ? [note] : []));
    $('preview-box').hidden = false;
    previewed = text;
    $('import').disabled = false;
  }, show);
});

$('import').addEventListener('click', () => {
  if (previewed === null || previewed !== $('paste').value) { clearPreview(); return; }
  watane.call('foreman.import', { text: previewed }).then((result) => {
    if (result.err) { show(result.err); return; }
    clearPreview();
    $('paste').value = '';
    readRuns();
  }, show);
});

// What Alice typed in each run's forms, by run id: kept across the re-render after `changed`.
const drafts = {};

function draftOf(run) {
  if (!drafts[run.id]) {
    const s = run.snapshot;
    drafts[run.id] = {
      path: run.checkout || '',
      repository: s.project, number: '', target: 'main',
      sourceRepository: s.project, source: s.branch, head: '', diff: '',
      checks: [], none: false,
      verdict: 'approve', findings: [],
      receiptNumber: '', approvedHead: '', mergeCommit: '',
    };
  }
  return drafts[run.id];
}

function input(draft, key, attrs = {}) {
  const node = el(attrs.multiline ? 'textarea' : 'input');
  if (attrs.multiline) node.rows = 6; else node.type = attrs.type || 'text';
  node.value = draft[key];
  node.addEventListener('input', () => { draft[key] = node.value; });
  return node;
}

function labelled(text, control) {
  const label = el('label', text);
  label.append(control);
  return label;
}

function button(text, onClick, className) {
  const b = el('button', text, className);
  b.type = 'button';
  b.addEventListener('click', onClick);
  return b;
}

// Calls an action of the run at the step the page showed; a refusal shows by the run.
function act(run, answer, fn, args = {}) {
  answer.textContent = '';
  watane.call(`foreman.${fn}`, { id: run.id, step: run.step, ...args }).then((result) => {
    if (result.err) answer.textContent = result.err.message;
    else readRuns();
  }, (error) => { answer.textContent = error.message; });
}

function checkoutView(run, answer) {
  const box = el('section', undefined, 'checkout');
  box.append(el('h4', 'Dedicated checkout'));
  const s = run.snapshot;
  if (run.state !== 'dispatched') {
    box.append(el('p', run.checkout || 'None confirmed.', 'path'));
    return box;
  }
  const draft = draftOf(run);
  if (run.checkout) box.append(el('p', `Confirmed: ${run.checkout}`, 'path'));
  box.append(el('p', `It must hold ${s.project} at base ${s.base}, on branch ${s.branch}.`));
  box.append(labelled('Absolute path', input(draft, 'path')));
  box.append(button('Confirm this checkout', () => act(run, answer, 'confirm-checkout', { path: draft.path })));
  return box;
}

const headOf = (run, revision) => {
  const e = run.evidence.find((x) => x.revision === revision);
  return e ? e.observation.head : '?';
};

function findingsList(findings) {
  const ul = el('ul', undefined, 'findings');
  for (const f of findings) {
    const li = el('li');
    li.append(el('span', f.location === null ? 'whole slice' : f.location, 'location'), ` ${f.reason}`);
    ul.append(li);
  }
  return ul;
}

function attemptsView(run) {
  const box = el('section');
  box.append(el('h4', 'Attempts'));
  if (run.attempts.length === 0) { box.append(el('p', 'None yet.')); return box; }
  const ul = el('ul');
  for (const a of run.attempts) {
    const label = a.backend === 'stand-in' ? 'stand-in (test and dev only, no session)' : a.backend;
    const active = a.number === run['active-attempt'] || a.number === run['active-review'];
    const li = el('li');
    let text = `#${a.number} · ${a.role} · ${label}`;
    if (a.evidence !== null) text += ` · evidence revision ${a.evidence}, head ${headOf(run, a.evidence)}`;
    li.append(el('span', text + (active ? ' · active' : '')));
    if (a.review) {
      const v = a.review.verdict;
      li.append(' ', el('span', v === 'approve' ? 'approved' : 'changes requested', `status ${v}`));
      if (a.review.findings.length > 0) li.append(findingsList(a.review.findings));
    } else if (a.role === 'reviewer' && !active) {
      li.append(' ', el('span', 'stopped: no verdict', 'status stopped'));
    }
    ul.append(li);
  }
  box.append(ul);
  return box;
}

// The active review attempt: what it reviewed, and the verdict and findings Alice transcribes.
function reviewForm(run, answer) {
  const draft = draftOf(run);
  const attempt = run.attempts.find((a) => a.number === run['active-review']);
  if (draft.reviewOf !== attempt.number) { // a fresh attempt starts with an empty transcription
    Object.assign(draft, { reviewOf: attempt.number, verdict: 'approve', findings: [] });
  }
  const form = el('section', undefined, 'review-form');
  const vendor = attempt.backend === 'stand-in' ? 'stand-in (test and dev only)' : attempt.backend;
  form.append(el('h4', `Review attempt #${attempt.number}`));
  const dl = el('dl', undefined, 'fields');
  dl.append(el('dt', 'Evidence revision'), el('dd', String(attempt.evidence)),
    el('dt', 'Head'), el('dd', headOf(run, attempt.evidence)),
    el('dt', 'Reviewing vendor'), el('dd', vendor));
  form.append(dl);
  const verdict = el('select');
  for (const [value, text] of [['approve', 'approve'], ['request-changes', 'request changes']]) {
    const option = el('option', text);
    option.value = value;
    verdict.append(option);
  }
  verdict.value = draft.verdict;
  verdict.addEventListener('change', () => { draft.verdict = verdict.value; });
  form.append(labelled('Verdict', verdict));
  const box = el('fieldset');
  box.append(el('legend', 'Findings'));
  const rows = el('div');
  const draw = () => {
    rows.replaceChildren(...draft.findings.map((f, i) => {
      const row = el('div', undefined, 'check-row');
      const field = (key, placeholder) => {
        const node = el('input');
        node.placeholder = placeholder;
        node.value = f[key];
        node.addEventListener('input', () => { f[key] = node.value; });
        return node;
      };
      row.append(field('location', 'location (blank: whole slice)'), field('reason', 'reason'),
        button('Remove', () => { draft.findings.splice(i, 1); draw(); }));
      return row;
    }));
  };
  draw();
  box.append(rows, button('Add a finding', () => { draft.findings.push({ location: '', reason: '' }); draw(); }));
  form.append(box);
  form.append(button('Confirm verdict and findings', () => {
    const findings = draft.findings.map((f) => ({
      location: f.location.trim() === '' ? null : f.location, reason: f.reason,
    }));
    const summary = findings.map((f) => `- ${f.location === null ? 'whole slice' : f.location}: ${f.reason}`).join('\n');
    if (!window.confirm(`Confirm that the response of attempt #${attempt.number} gives this verdict and these findings?\n\n` +
      `${draft.verdict}\n${summary || '(no findings)'}`)) return;
    act(run, answer, 'confirm-review', { attempt: attempt.number, review: { verdict: draft.verdict, findings } });
  }));
  return form;
}

// Ready for Alice: the head-guarded merge she runs in her repository tools, and her receipt.
function mergeForm(run, answer) {
  const draft = draftOf(run);
  const e = run.evidence.find((x) => x.revision === run['active-evidence']);
  const o = e.observation;
  const repo = o.repository.replace('https://github.com/', '');
  const form = el('section', undefined, 'merge-form');
  form.append(el('h4', 'Ready for Alice'));
  form.append(el('p', `Evidence revision ${e.revision} passes its checks and attempt #${run['active-review']} approved it. ` +
    'Recheck the head in the repository, then merge with an action guarded by that head, for example:'));
  form.append(el('pre', `gh pr merge ${o.number} --repo ${repo} --match-head-commit ${o.head}`));
  form.append(el('p', 'Foreman does not merge. Once the repository reports the PR merged, record the receipt from the merged PR.'));
  const number = input(draft, 'receiptNumber', { type: 'number' });
  form.append(
    labelled('PR number', number),
    labelled('Approved head (full commit ID)', input(draft, 'approvedHead')),
    labelled('Merge commit (full commit ID)', input(draft, 'mergeCommit')),
  );
  form.append(button('Record the merge receipt', () => {
    const n = Number(draft.receiptNumber);
    if (draft.receiptNumber.trim() === '' || !Number.isInteger(n)) {
      answer.textContent = '`number` must be the approved PR number';
      return;
    }
    if (!window.confirm(`Does ${o.repository} report PR #${n} merged at head ${draft.approvedHead}?`)) return;
    act(run, answer, 'record-merge', {
      receipt: {
        repository: o.repository, number: n, 'approved-head': draft.approvedHead,
        'merge-commit': draft.mergeCommit, 'observed-at': new Date().toISOString(),
      },
    });
  }));
  return form;
}

function receiptView(m) {
  const box = el('section', undefined, 'receipt');
  box.append(el('h4', 'Merge receipt'));
  const dl = el('dl', undefined, 'fields');
  dl.append(el('dt', 'PR'), el('dd', `${m.repository} #${m.number}`),
    el('dt', 'Approved head'), el('dd', m['approved-head']),
    el('dt', 'Merge commit'), el('dd', m['merge-commit']),
    el('dt', 'Observed'), el('dd', m['observed-at']));
  box.append(dl);
  return box;
}

const OUTCOMES = [['', 'pending (no result)'], ['pass', 'pass'], ['fail', 'fail']];

function checksEditor(draft) {
  const box = el('fieldset');
  box.append(el('legend', 'Required checks'));
  const rows = el('div');
  const draw = () => {
    rows.replaceChildren(...draft.checks.map((c, i) => {
      const row = el('div', undefined, 'check-row');
      const field = (key, placeholder) => {
        const node = el('input');
        node.placeholder = placeholder;
        node.value = c[key];
        node.addEventListener('input', () => { c[key] = node.value; });
        return node;
      };
      const outcome = el('select');
      for (const [value, text] of OUTCOMES) {
        const option = el('option', text);
        option.value = value;
        outcome.append(option);
      }
      outcome.value = c.outcome;
      outcome.addEventListener('change', () => { c.outcome = outcome.value; });
      row.append(field('name', 'name'), outcome, field('reference', 'command or CI run'),
        field('summary', 'short result'),
        button('Remove', () => { draft.checks.splice(i, 1); draw(); }));
      return row;
    }));
  };
  draw();
  const none = el('input');
  none.type = 'checkbox';
  none.checked = draft.none;
  none.addEventListener('change', () => { draft.none = none.checked; });
  const noneLabel = el('label', undefined, 'inline');
  noneLabel.append(none, ' The project requires no checks (an explicitly empty set)');
  box.append(rows, button('Add a check', () => {
    draft.checks.push({ name: '', outcome: '', reference: '', summary: '' });
    draw();
  }), noneLabel);
  return box;
}

function evidenceForm(run, answer) {
  const draft = draftOf(run);
  const form = el(run.state === 'checking' ? 'section' : 'details', undefined, 'evidence-form');
  form.append(el(run.state === 'checking' ? 'h4' : 'summary', run.state === 'checking'
    ? 'Record the PR, its head, diff and checks'
    : 'Record a changed observation (the run goes back to checking)'));
  const number = input(draft, 'number', { type: 'number' });
  number.min = '1';
  form.append(
    labelled('Repository', input(draft, 'repository')),
    labelled('PR number', number),
    labelled('Target branch', input(draft, 'target')),
    labelled('Source repository', input(draft, 'sourceRepository')),
    labelled('Source branch', input(draft, 'source')),
    labelled('Head (full commit ID)', input(draft, 'head')),
    labelled('Diff', input(draft, 'diff', { multiline: true })),
    checksEditor(draft),
  );
  form.append(button('Record evidence', () => {
    const n = Number(draft.number);
    if (draft.number.trim() === '' || !Number.isInteger(n)) {
      answer.textContent = '`number` must be a positive PR number';
      return;
    }
    act(run, answer, 'record-evidence', {
      evidence: {
        observation: {
          repository: draft.repository, number: n, target: draft.target,
          'source-repository': draft.sourceRepository, source: draft.source,
          head: draft.head, 'observed-at': new Date().toISOString(),
        },
        diff: draft.diff,
        checks: draft.checks.map((c) => ({
          name: c.name, outcome: c.outcome || null, reference: c.reference, summary: c.summary,
        })),
        'no-required-checks': draft.none,
      },
    });
  }));
  return form;
}

function evidenceView(run) {
  const box = el('section');
  box.append(el('h4', 'Evidence revisions'));
  if (run.evidence.length === 0) { box.append(el('p', 'None yet.')); return box; }
  for (const e of run.evidence) {
    const active = e.revision === run['active-evidence'];
    const item = el('div', undefined, `evidence${active ? ' active' : ''}`);
    const o = e.observation;
    item.append(el('h5', `Revision ${e.revision}${active ? ' · active' : ''} · checks ${e.status}`));
    const dl = el('dl', undefined, 'fields');
    const row = (name, value) => dl.append(el('dt', name), el('dd', value));
    row('PR', `${o.repository} #${o.number}: ${o.source} → ${o.target}`);
    row('Source repository', o['source-repository']);
    row('Head', o.head);
    row('Observed', o['observed-at']);
    item.append(dl);
    if (e.checks.length === 0) item.append(el('p', 'No required checks (confirmed).'));
    else {
      const ul = el('ul');
      for (const c of e.checks) {
        const outcome = c.outcome || 'pending';
        const li = el('li');
        li.append(el('span', outcome, `status ${outcome}`), ` ${c.name}`,
          c.reference ? ` · ${c.reference}` : '', c.summary ? ` · ${c.summary}` : '');
        ul.append(li);
      }
      item.append(ul);
    }
    const diff = el('details');
    diff.append(el('summary', `Diff (${e.diff.length} characters)`), el('pre', e.diff));
    item.append(diff);
    box.append(item);
  }
  return box;
}

function runView(run) {
  const section = el('section', undefined, 'run');
  section.append(el('h3', `${run.id} · ${run.snapshot.slice} · ${run.state}`));
  const answer = el('p', '', 'problem');
  answer.setAttribute('role', 'alert');
  if (run.reason) section.append(el('p', run.reason, 'reason'));
  section.append(el('h4', 'Brief'), fields(run.snapshot));
  section.append(checkoutView(run, answer), attemptsView(run));
  const actions = el('div', undefined, 'actions');
  if (run.state === 'dispatched' || run.state === 'building') {
    actions.append(button('Stand-in implementer attempt (test and dev only; replaced by JF1-2b)',
      () => act(run, answer, 'stand-in-attempt'), 'stand-in'));
  }
  if (run.state === 'building') {
    actions.append(button('Advance to checking', () => act(run, answer, 'advance-to-checking')));
  }
  if (run.state === 'checking') {
    actions.append(button('Return to building', () => act(run, answer, 'return-to-building')));
  }
  const active = run.evidence.find((e) => e.revision === run['active-evidence']);
  if (['checking', 'reviewing', 'ready'].includes(run.state) && active && active.status === 'passing') {
    const label = run.state === 'checking' ? 'Stand-in review' : 'Fresh stand-in review (supersedes the current attempt)';
    actions.append(button(`${label} (test and dev only; replaced by JF1-3b)`,
      () => act(run, answer, 'stand-in-review'), 'stand-in'));
  }
  if (run.state !== 'abandoned' && run.state !== 'merged') {
    actions.append(button('Abandon run', () => {
      if (window.confirm(`Abandon ${run.id}? It cannot be resumed; its records are kept.`)) {
        act(run, answer, 'abandon');
      }
    }));
  }
  section.append(actions, answer);
  if (run.state === 'reviewing') section.append(reviewForm(run, answer));
  if (run.state === 'ready') section.append(mergeForm(run, answer));
  if (run.merge) section.append(receiptView(run.merge));
  if (['checking', 'reviewing', 'ready'].includes(run.state)) section.append(evidenceForm(run, answer));
  section.append(evidenceView(run));
  return section;
}

function listRuns(runs) {
  $('none').hidden = runs.length > 0;
  $('runs').replaceChildren(...runs.map(runView));
}

const readRuns = () => watane.call('foreman.runs').then(listRuns, show);
clearPreview();
watane.on((message) => { if (message.type === 'changed') readRuns(); });
