// The Foreman page (TECHNICAL 1.1, 1.2): preview and import a pasted snapshot, and take each run
// through its checkout, the implementer session (JF1-2b), checking with Alice's evidence, the independent
// OpenAI review session (JF1-3b) with the verdict she confirms, Ready for Alice and her merge receipt, or abandon.
const $ = (id) => document.getElementById(id);
const problem = $('problem');
const show = (error) => { problem.textContent = error && error.code ? refusal(error) : (error && error.message) || String(error); };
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
      planProfile: '', childProfile: '', round: '',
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

// A refusal or call error as the page shows it: its code, then its message (S186-3 AC6).
function refusal(e) {
  return e.code ? `${e.code}: ${e.message}` : String(e.message);
}

// Calls an action of the run at the step the page showed; a refusal shows by the run.
function act(run, answer, fn, args = {}) {
  answer.textContent = '';
  watane.call(`foreman.${fn}`, { id: run.id, step: run.step, ...args }).then((result) => {
    if (result.err) answer.textContent = refusal(result.err);
    else readRuns();
  }, (error) => { answer.textContent = refusal(error); });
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

// A merged or abandoned run has nothing active (#24); its last pointers only name what it ended on.
const ended = (run) => run.state === 'merged' || run.state === 'abandoned';

function attemptsView(run, answer) {
  const box = el('section');
  box.append(el('h4', 'Attempts'));
  if (run.attempts.length === 0) { box.append(el('p', 'None yet.')); return box; }
  const ul = el('ul');
  for (const a of run.attempts) {
    const label = a.backend === 'stand-in' ? 'stand-in (S174, no session)' : a.backend;
    const active = !ended(run) && (a.number === run['active-attempt'] || a.number === run['active-review']);
    const li = el('li');
    let text = `#${a.number} · ${a.role} · ${label}`;
    if (a.evidence !== null) text += ` · evidence revision ${a.evidence}, head ${headOf(run, a.evidence)}`;
    li.append(el('span', text + (active ? ' · active' : '')));
    if (a.role === 'reviewer' && a.session) li.append(reviewInputView(run, a));
    if (a.review) {
      const v = a.review.verdict;
      li.append(' ', el('span', v === 'approve' ? 'approved' : 'changes requested', `status ${v}`));
      if (a.review.findings.length > 0) li.append(findingsList(a.review.findings));
    } else if (a.role === 'reviewer' && !active) {
      li.append(' ', el('span', 'stopped: no verdict', 'status stopped'));
    }
    if (a.session) li.append(sessionView(run, a, answer));
    else if (a.role === 'reviewer') li.append(el('p', 'No session: this attempt cannot be confirmed; start a fresh review.', 'reason'));
    if (a.role === 'reviewer') li.append(excerptsView(run, a, answer));
    ul.append(li);
  }
  box.append(ul);
  return box;
}

// Why the verdict cannot be confirmed yet, or null when the reply is usable, every excerpt is sent
// and the transcript holds a reply of the reviewer (the backend's checks, in its order).
function unusableReason(run, attempt) {
  const s = attempt.session;
  if (!s) return 'This attempt has no review session: start a fresh review.';
  if (s.status !== 'usable') return `The review session is ${s.status}: the verdict can be confirmed once its reply is usable.`;
  if (s.backend !== 'openai') return `The session ran on ${s.backend === null ? 'an unknown backend' : s.backend}, not openai.`;
  if (attempt.excerpts.some((x) => !x.sent)) return 'An excerpt is not sent yet: sync the review first.';
  const t = transcriptOf(run, attempt.number);
  if (t.entries.some(replyText)) return null;
  if (s.cursor === 0 || t.shown >= s.cursor) {
    return `Review attempt #${attempt.number} completed without a reply: its transcript holds no message of the ` +
      'reviewer with text, so there is nothing to confirm. Start a fresh review, or record new evidence.';
  }
  return 'Reading the transcript for the reviewer\'s reply...';
}

// A message entry of the kernel's reviewer role, exactly 'agent' (tool, system, user: no reply), with
// some non-empty text: a reply.
function replyText(raw) {
  let e;
  try { e = JSON.parse(raw); } catch (_) { return false; }
  if (!e || e.kind !== 'message' || !e.body || typeof e.body !== 'object') return false;
  const body = e.body;
  if (body.role !== 'agent' || !Array.isArray(body.content)) return false;
  return body.content.some((c) => c && c.type === 'text' && typeof c.text === 'string' && c.text.trim() !== '');
}

const activeReview = (run) => {
  const a = run.attempts.find((x) => x.number === run['active-review']);
  return a && a.role === 'reviewer' && a.session ? a : null;
};

// The exact input of a review attempt, read on request (stores nothing).
function reviewInputView(run, a) {
  const box = el('details', undefined, 'review-input');
  box.append(el('summary', 'Input the reviewer received'));
  const out = el('pre', 'Reading...');
  let loaded = false;
  box.addEventListener('toggle', () => {
    if (!box.open || loaded) return;
    watane.call('foreman.review-input', { id: run.id, attempt: a.number }).then((result) => {
      if (result.err) { out.textContent = `${result.err.code}: ${result.err.message}`; return; }
      loaded = true;
      out.textContent = result.ok;
    }, (error) => { out.textContent = refusal(error); });
  });
  box.append(out);
  return box;
}

// Sent and unsent excerpts of a review attempt; the active one under way takes a new excerpt.
function excerptsView(run, a, answer) {
  const box = el('div', undefined, 'excerpts');
  if (a.excerpts.length > 0) {
    box.append(el('h5', 'Excerpts'));
    const ul = el('ul');
    a.excerpts.forEach((x, k) => {
      const li = el('li');
      li.append(el('span', x.sent ? 'sent' : 'unsent', x.sent ? 'status pass' : 'status pending'),
        ` #${k + 1} (head ${x.head}) `, el('span', x.text, 'excerpt-text'));
      ul.append(li);
    });
    box.append(ul);
  }
  const s = a.session;
  if (run.state === 'reviewing' && a.number === run['active-review'] && s && s.id !== null &&
    ['running', 'waiting', 'usable'].includes(s.status)) {
    const draft = draftOf(run);
    if (draft.excerptOf !== a.number) {
      Object.assign(draft, { excerptOf: a.number, excerptHead: headOf(run, a.evidence), excerptText: '' });
    }
    const form = el('div', undefined, 'excerpt-form');
    form.append(labelled('Head of the excerpt', input(draft, 'excerptHead')),
      labelled('Excerpt', input(draft, 'excerptText', { multiline: true })));
    form.append(button('Add the excerpt', () => {
      answer.textContent = '';
      watane.call('foreman.add-excerpt', {
        id: run.id, step: run.step, attempt: a.number, head: draft.excerptHead, text: draft.excerptText,
      }).then((result) => {
        if (result.err) { answer.textContent = refusal(result.err); return; }
        draft.excerptText = '';
        return watane.call('foreman.sync-review', { id: run.id, step: result.ok.step }).then((synced) => {
          if (synced.err) answer.textContent = refusal(synced.err);
        });
      }).then(readRuns, (error) => { answer.textContent = refusal(error); readRuns(); });
    }));
    box.append(form);
  }
  return box;
}

// The page's checks of a transcribed review, in the logic's order and words (evidence.rs
// `check_review`), so a dialog opens only for input the logic can take; the logic checks it again.
const bytes = (text) => new TextEncoder().encode(text).length;
const invalidField = (field, why) => `invalid-field: \`${field}\` ${why}`;
function reviewProblem(verdict, findings) {
  if (findings.length > 100) return invalidField('findings', `holds ${findings.length} findings; the limit is 100`);
  if (verdict === 'request-changes' && findings.length === 0) {
    return invalidField('findings', 'is empty: a request for changes names at least one finding');
  }
  for (const [i, f] of findings.entries()) {
    const at = (field) => `findings[${i + 1}].${field}`;
    if (f.location !== null && bytes(f.location) > 1000) return invalidField(at('location'), 'is longer than 1000 bytes');
    if (f.reason.trim() === '') return invalidField(at('reason'), 'must not be empty');
    if (bytes(f.reason) > 4000) return invalidField(at('reason'), 'is longer than 4000 bytes');
  }
  return null;
}

// The page's checks of a merge receipt against the approved revision (evidence.rs `check_receipt`).
const objectId = (id) => /^([0-9a-fA-F]{40}|[0-9a-fA-F]{64})$/.test(id);
function receiptProblem(run, e, number, head, merge) {
  const o = e.observation;
  if (number !== o.number) return invalidField('number', `must be the approved PR, #${o.number}`);
  const full = 'must be a full commit object ID (40 or 64 hexadecimal digits)';
  if (!objectId(head)) return invalidField('approved-head', full);
  if (head.toLowerCase() !== o.head) {
    return invalidField('approved-head', `must be the head approved at evidence revision ${e.revision}, ${o.head}: ` +
      'record a new observation for another head');
  }
  if (!objectId(merge)) return invalidField('merge-commit', full);
  const digits = run.snapshot.base.length;
  if (merge.length !== digits) {
    return invalidField('merge-commit', `must use the run's object format (${digits} hexadecimal digits, as \`base\`)`);
  }
  return null;
}

// The active review attempt: what it reviewed, and the verdict and findings Alice transcribes.
function reviewForm(run, answer) {
  const draft = draftOf(run);
  const attempt = run.attempts.find((a) => a.number === run['active-review']);
  if (draft.reviewOf !== attempt.number) { // a fresh attempt starts with an empty transcription
    Object.assign(draft, { reviewOf: attempt.number, verdict: 'approve', findings: [] });
  }
  const form = el('section', undefined, 'review-form');
  const s = attempt.session;
  const vendor = !s ? `${attempt.backend} (no session)`
    : `expected ${attempt.backend}, actual ${s.backend === null ? 'not known yet' : s.backend}`;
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
  const why = unusableReason(run, attempt);
  const fieldsBox = el('fieldset');
  fieldsBox.disabled = why !== null;
  if (why !== null) form.append(el('p', why, 'reason'));
  form.append(fieldsBox);
  fieldsBox.append(labelled('Verdict', verdict));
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
  fieldsBox.append(box);
  fieldsBox.append(button('Confirm verdict and findings', () => {
    const findings = draft.findings.map((f) => ({
      location: f.location.trim() === '' ? null : f.location, reason: f.reason,
    }));
    const invalid = reviewProblem(draft.verdict, findings);
    if (invalid) { answer.textContent = invalid; return; }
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
    const invalid = receiptProblem(run, e, n, draft.approvedHead, draft.mergeCommit);
    if (invalid) { answer.textContent = invalid; return; }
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

// The review attempts started on one evidence revision, each with its outcome (#24).
function revisionReviews(run, revision) {
  const reviews = run.attempts.filter((a) => a.role === 'reviewer' && a.evidence === revision);
  const box = el('div', undefined, 'revision-reviews');
  box.append(el('h6', 'Reviews'));
  if (reviews.length === 0) { box.append(el('p', 'Not reviewed.')); return box; }
  const ul = el('ul');
  for (const a of reviews) {
    const li = el('li');
    if (a.review) {
      const { text, status } = reviewLabel(a.review);
      li.append(`#${a.number} `, el('span', text, `status ${status}`));
    } else if (!ended(run) && a.number === run['active-review']) {
      li.append(`#${a.number} `, el('span', 'under way', 'status pending'));
    } else {
      li.append(`#${a.number} `, el('span', 'stopped: no verdict', 'status stopped'));
    }
    ul.append(li);
  }
  box.append(ul);
  return box;
}

function evidenceView(run) {
  const box = el('section');
  box.append(el('h4', 'Evidence revisions'));
  if (run.evidence.length === 0) { box.append(el('p', 'None yet.')); return box; }
  for (const e of run.evidence) {
    const current = e.revision === run['active-evidence'];
    const label = !current || run.state === 'abandoned' ? '' : run.state === 'merged' ? ' · merged' : ' · active';
    const item = el('div', undefined, `evidence${label ? ' active' : ''}`);
    const o = e.observation;
    item.append(el('h5', `Revision ${e.revision}${label} · checks ${e.status}`));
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
    item.append(revisionReviews(run, e.revision));
    const diff = el('details');
    diff.append(el('summary', `Diff (${e.diff.length} characters)`), el('pre', e.diff));
    item.append(diff);
    box.append(item);
  }
  return box;
}

const LIVE = ['starting', 'running', 'waiting'];
const activeSession = (run) => {
  const a = run.attempts.find((x) => x.number === run['active-attempt']);
  return a && a.role === 'implementer' && a.session ? a : null;
};

// Transcript entries shown so far, by run id and attempt: appended by index, never re-read from 0.
const transcripts = {};
const transcriptOf = (run, attempt) => {
  const key = `${run.id}/${attempt}`;
  if (!transcripts[key]) transcripts[key] = { entries: [], shown: 0 };
  return transcripts[key];
};

// One transcript entry as plain text, by kind; an entry that does not parse shows as it came.
function entryText(raw) {
  let e;
  try { e = JSON.parse(raw); } catch (_) { return String(raw); }
  if (e === null || typeof e !== 'object') return String(raw);
  const body = e.body && typeof e.body === 'object' ? e.body : {};
  const kind = String(e.kind);
  if (kind === 'message') {
    const text = Array.isArray(body.content)
      ? body.content.filter((c) => c && c.type === 'text').map((c) => String(c.text)).join('')
      : '';
    return `${body.role === 'user' ? 'user' : 'agent'}: ${text}`;
  }
  if (kind === 'tool') return `tool: ${body.title === undefined ? body.toolCallId : body.title} [${body.status}]`;
  if (kind === 'ask') {
    return body.decision === undefined
      ? `ask ${body.id}: ${askWhat(body)}`
      : `ask ${body.id}: ${askWhat(body)}: ${typeof body.decision === 'string' ? body.decision : JSON.stringify(body.decision)}`;
  }
  if (kind === 'turn') return `turn: ${JSON.stringify(body)}`;
  return `${kind}: ${JSON.stringify(body)}`;
}

// What an ask asks (the kernel's ask entry, harness 9.4): the tool's title and the path it names.
function askWhat(body) {
  const call = body.toolCall && typeof body.toolCall === 'object' ? body.toolCall : {};
  const title = call.title !== undefined ? String(call.title) : (call.kind !== undefined ? String(call.kind) : 'a tool');
  return body.path === undefined ? title : `${title} ${String(body.path)}`;
}

// The open ask's entry in the transcript read so far, newest first: what Alice answers.
function openAsk(t, id) {
  for (let n = t.entries.length - 1; n >= 0; n--) {
    let e;
    try { e = JSON.parse(t.entries[n]); } catch (_) { continue; }
    if (e && e.kind === 'ask' && e.body && String(e.body.id) === String(id)) return e.body;
  }
  return null;
}

function entryIndex(raw) {
  try { const i = JSON.parse(raw).i; return Number.isInteger(i) ? i : null; } catch (_) { return null; }
}

function sessionView(run, a, answer) {
  const s = a.session;
  const box = el('div', undefined, 'session');
  const dl = el('dl', undefined, 'fields');
  const row = (name, value) => dl.append(el('dt', name), el('dd', value));
  row('Profile', s.profile);
  row('Backend', `expected ${a.backend}, actual ${s.backend === null ? 'not known yet' : s.backend}`);
  row('Session id', s.id === null ? 'not known yet' : s.id);
  row('Request key', s.key);
  row('Status', s.status);
  row('Cursor', String(s.cursor));
  if (s.reason) row('Reason', s.reason);
  box.append(dl);
  if (a.role === 'implementer' && a.checked) {
    box.append(el('h5', 'Checked by your judge'));
    const list = el('ul', undefined, 'checks');
    for (const c of a.checks) list.append(el('li', checkLine(c)));
    box.append(list);
  }
  const reviewer = a.role === 'reviewer';
  if (a.number !== (reviewer ? run['active-review'] : run['active-attempt'])) return box;
  const live = LIVE.includes(s.status);
  const actions = el('div', undefined, 'actions');
  if (s.status === 'starting') {
    actions.append(button(`Reconcile the start (key ${s.key})`,
      () => act(run, answer, reviewer ? 'sync-review' : 'sync-implementer')));
  }
  if (s.status === 'running' || s.status === 'waiting') {
    if (reviewer) actions.append(button('Stop reviewer', () => act(run, answer, 'stop-review')));
    else {
      actions.append(button('Interrupt', () => act(run, answer, 'interrupt-implementer')),
        button('Stop', () => act(run, answer, 'stop-implementer')));
    }
  }
  box.append(actions);
  if (s.status === 'waiting' && reviewer) {
    box.append(el('p', 'The reviewer asks for a tool its profile should not have: stop it.', 'reason'));
  } else if (s.status === 'waiting') {
    const t = transcriptOf(run, a.number);
    for (const id of s.asks) {
      const body = openAsk(t, id);
      const ask = el('p', `Open tool ask ${id}${body ? `: ${askWhat(body)}` : ''} `, 'ask');
      ask.append(button('Allow', () => act(run, answer, 'answer-ask', { attempt: a.number, ask: id, allow: true })),
        ' ', button('Deny', () => act(run, answer, 'answer-ask', { attempt: a.number, ask: id, allow: false })));
      box.append(ask);
    }
  }
  if (s.id !== null) {
    const t = transcriptOf(run, a.number);
    const log = el('div', undefined, 'transcript');
    log.dataset.key = `${run.id}/${a.number}`;
    log.append(el('h5', live ? 'Transcript (live)' : 'Transcript'));
    for (const entry of t.entries) log.append(el('p', entryText(entry), 'entry'));
    if (t.entries.length === 0) log.append(el('p', 'No entries yet.'));
    box.append(log);
  }
  return box;
}

const reading = new Set();
// Reads the active session's transcript after the last index shown, in pages, and appends it.
async function readTranscript(run, a) {
  const key = `${run.id}/${a.number}`;
  if (reading.has(key)) return;
  reading.add(key);
  const t = transcriptOf(run, a.number);
  let grew = false;
  try {
    for (;;) {
      const result = await watane.call('foreman.transcript', { id: run.id, attempt: a.number, after: t.shown });
      if (result.err) { show(result.err); break; }
      const page = result.ok;
      if (page.entries.length === 0) break;
      for (const raw of page.entries) {
        t.entries.push(raw);
        const i = entryIndex(raw);
        t.shown = i !== null && i > t.shown ? i : t.shown + 1;
      }
      grew = true;
      if (t.shown >= page.last) break;
    }
  } catch (error) { show(error); }
  reading.delete(key);
  // The verdict form waits on the reply in the transcript: draw it again once one is read.
  if (grew && run.state === 'reviewing' && a.number === run['active-review'] && t.entries.some(replyText)) readRuns();
  if (grew) for (const log of document.querySelectorAll('.transcript')) {
    if (log.dataset.key !== key) continue;
    log.replaceChildren(el('h5', LIVE.includes(a.session.status) ? 'Transcript (live)' : 'Transcript'), ...t.entries.map((x) => el('p', entryText(x), 'entry')));
  }
}

// Past building the session has stopped: its transcript is read once, not polled.
const SETTLED = ['checking', 'reviewing', 'ready'];
// While any run's active session is starting, running or waiting: every 2 s sync each such run,
// then read the runs once; with none live the timer stops.
let pollTimer = null;
function pollSessions(runs) {
  clearTimeout(pollTimer);
  pollTimer = null;
  const live = [];
  for (const run of runs) {
    const a = activeSession(run);
    if (a && a.session.id !== null) {
      if (run.state === 'building') readTranscript(run, a);
      else if (SETTLED.includes(run.state)) { // S176-3 AC7: after a reload, read once by index
        const t = transcriptOf(run, a.number);
        if (!t.read) { t.read = true; readTranscript(run, a); }
      }
    }
    if (run.state === 'building' && a && LIVE.includes(a.session.status)) live.push([run, 'sync-implementer']);
    const r = activeReview(run);
    if (r && r.session.id !== null) {
      const t = transcriptOf(run, r.number);
      if (run.state === 'reviewing' && LIVE.includes(r.session.status)) readTranscript(run, r);
      else if (!t.read) { t.read = true; readTranscript(run, r); } // after a reload: read once by index
    }
    if (run.state === 'reviewing' && r && LIVE.includes(r.session.status)) live.push([run, 'sync-review']);
  }
  if (live.length === 0) return;
  pollTimer = setTimeout(() => {
    Promise.all(live.map(([run, fn]) => watane.call(`foreman.${fn}`, { id: run.id, step: run.step })
      .then((result) => { if (result.err && result.err.code !== 'stale') show(result.err); }, show)))
      .then(readRuns);
  }, 2000);
}

let profiles = [];
let reviewerProfiles = [];
const NO_REVIEW_PROFILE_TEXT = 'No OpenAI profile is authorized for the factory mod: allow one for it in the agent\'s profile manager, then pick it here.';

// Start review: from passing evidence at Checking, Reviewing or Ready, with no live review session.
function startReviewView(run, answer) {
  const r = activeReview(run);
  const box = el('section', undefined, 'start-review');
  box.append(el('h4', 'Independent review (OpenAI)'));
  if (r && LIVE.includes(r.session.status)) {
    box.append(el('p', `The active review session is ${r.session.status}: sync or stop it before a fresh review.`, 'reason'));
    return box;
  }
  if (reviewerProfiles.length === 0) {
    box.append(el('p', NO_REVIEW_PROFILE_TEXT, 'reason'));
    return box;
  }
  const draft = draftOf(run);
  if (!reviewerProfiles.some((p) => p.name === draft.reviewProfile)) draft.reviewProfile = reviewerProfiles[0].name;
  const select = el('select');
  for (const p of reviewerProfiles) {
    const option = el('option', p.model === null ? p.name : `${p.name} (${p.model})`);
    option.value = p.name;
    select.append(option);
  }
  select.value = draft.reviewProfile;
  select.addEventListener('change', () => { draft.reviewProfile = select.value; });
  box.append(labelled('OpenAI profile', select));
  box.append(button(run.state === 'checking' ? 'Start review' : 'Fresh review (supersedes the current attempt)', () => {
    answer.textContent = '';
    watane.call('foreman.start-review', { id: run.id, step: run.step, profile: draft.reviewProfile }).then((result) => {
      if (result.err) { answer.textContent = refusal(result.err); return; }
      return watane.call('foreman.sync-review', { id: run.id, step: result.ok.step }).then((synced) => {
        if (synced.err) answer.textContent = refusal(synced.err);
      });
    }).then(readRuns, (error) => { answer.textContent = refusal(error); readRuns(); });
  }));
  return box;
}

// Start: the profile picker at dispatched (checkout confirmed) and at building without a live attempt.
function startView(run, answer) {
  const box = el('section', undefined, 'start');
  const blocked = run.state === 'building' && run['active-attempt'] !== null &&
    !['failed', 'lost', 'stopped', 'usable'].includes((activeSession(run) || { session: { status: 'starting' } }).session.status);
  if (blocked) return null;
  if (run.state === 'dispatched' && run.checkout === null) return null;
  box.append(el('h4', 'Implementer session'));
  if (profiles.length === 0) {
    box.append(el('p', run.reason || NO_PROFILE_TEXT, 'reason'));
    return box;
  }
  const draft = draftOf(run);
  if (!profiles.some((p) => p.name === draft.profile)) draft.profile = profiles[0].name;
  const select = el('select');
  for (const p of profiles) {
    const option = el('option', p.model === null ? p.name : `${p.name} (${p.model})`);
    option.value = p.name;
    select.append(option);
  }
  select.value = draft.profile;
  select.addEventListener('change', () => { draft.profile = select.value; });
  box.append(labelled('Claude profile', select));
  const starter = (fn) => () => {
    answer.textContent = '';
    watane.call(fn, { id: run.id, step: run.step, profile: draft.profile }).then((result) => {
      if (result.err) { answer.textContent = refusal(result.err); return; }
      return watane.call('foreman.sync-implementer', { id: run.id, step: result.ok.step }).then((synced) => {
        if (synced.err) answer.textContent = refusal(synced.err);
      });
    }).then(readRuns, (error) => { answer.textContent = refusal(error); readRuns(); });
  };
  box.append(button('Start the implementer', starter('foreman.start-implementer')),
    ' ', button('Start a checked implementer', starter('foreman.start-checked-implementer')),
    el('p', checkedNote(), 'note'));
  return box;
}
const NO_PROFILE_TEXT = 'No Claude profile is authorized for the factory mod: allow one for it in the agent\'s profile manager, then pick it here.';

// The delegated round (S208-2): Alice starts a planning session that delegates to foreman children.
let planningProfiles = [];
function transcriptButton(run, d, session, out) {
  return button('Transcript', () => {
    out.textContent = '';
    watane.call('foreman.delegation-transcript', { id: run.id, delegation: d.number, session, after: 0 }).then((result) => {
      out.textContent = result.err ? refusal(result.err) : result.ok.entries.map(entryText).join('\n');
    }, (error) => { out.textContent = refusal(error); });
  });
}

function delegationView(run, answer) {
  const box = el('section', undefined, 'delegation');
  box.append(el('h4', 'Delegation'), el('p', limits(), 'reason'));
  const latest = run.delegations[run.delegations.length - 1];
  const draft = draftOf(run);
  const terminal = ['merged', 'abandoned'].includes(run.state);
  // A delegated round starts before checking (S208-1 AC2); earlier rounds stay visible below.
  const canStart = ['dispatched', 'building'].includes(run.state);
  if (canStart && planningProfiles.length === 0) {
    box.append(el('p', 'No OpenAI profile is authorized for the factory mod: allow one for it in the agent\'s profile manager, then pick it here.', 'reason'));
  } else if (canStart) {
    if (!planningProfiles.some((p) => p.name === draft.planProfile)) draft.planProfile = planningProfiles[0].name;
    const select = el('select');
    for (const p of planningProfiles) {
      const option = el('option', p.model === null ? p.name : `${p.name} (${p.model})`);
      option.value = p.name;
      select.append(option);
    }
    select.value = draft.planProfile;
    select.addEventListener('change', () => { draft.planProfile = select.value; });
    box.append(labelled('Planning profile (OpenAI)', select), labelled('Child profile', input(draft, 'childProfile')),
      labelled('Bounded round', input(draft, 'round', { multiline: true })));
    box.append(button('Start delegation', () => act(run, answer, 'start-delegation',
      { profile: draft.planProfile, 'child-profile': draft.childProfile, round: draft.round })));
  }
  if (!terminal && latest && (LIVE.includes(latest.session.status) || latest.live > 0)) {
    box.append(button('Sync delegation', () => act(run, answer, 'sync-delegation')));
  }
  if (!terminal && latest && ['running', 'waiting'].includes(latest.session.status)) {
    box.append(button('Stop delegation', () => act(run, answer, 'stop-delegation')));
  }
  for (const d of run.delegations) {
    const item = el('div', undefined, 'delegation-item');
    const root = d.session;
    item.append(el('h5', `Delegation #${d.number} · planning session ${root.id === null ? 'not started' : root.id} · `
      + `${root.status} · ${counters(d)}`));
    if (root.reason) item.append(el('p', root.reason, 'reason'));
    item.append(el('p', `Child profile: ${d['child-profile']}`), el('p', `Round: ${d.round}`, 'path'));
    const out = el('pre', '', 'transcript');
    if (root.id !== null) item.append(transcriptButton(run, d, root.id, out));
    const ul = el('ul');
    for (const c of d.children) {
      const li = el('li', childLine(c));
      if (c.result !== null) li.append(el('p', `Result: ${c.result}`));
      if (c.reason !== null) li.append(el('p', c.reason, 'reason'));
      li.append(transcriptButton(run, d, c.session, out));
      ul.append(li);
    }
    item.append(ul);
    for (const r of d.refusals) item.append(el('p', refusalLine(r), 'reason'));
    item.append(out);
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
  section.append(checkoutView(run, answer), attemptsView(run, answer));
  const actions = el('div', undefined, 'actions');
  if (run.state === 'dispatched' || run.state === 'building') {
    const start = startView(run, answer);
    if (start) section.append(start);
  }
  const current = activeSession(run);
  if (run.state === 'building' && current && ['usable', 'stopped'].includes(current.session.status)) {
    actions.append(button('Advance to checking', () => act(run, answer, 'advance-to-checking')));
  }
  if (run.state === 'checking') {
    actions.append(button('Return to building', () => act(run, answer, 'return-to-building')));
  }
  const active = run.evidence.find((e) => e.revision === run['active-evidence']);
  if (run.state !== 'abandoned' && run.state !== 'merged' &&
    !(current && LIVE.includes(current.session.status))) {
    actions.append(button('Abandon run', () => {
      if (window.confirm(`Abandon ${run.id}? It cannot be resumed; its records are kept.`)) {
        act(run, answer, 'abandon');
      }
    }));
  }
  section.append(actions, answer, delegationView(run, answer));
  if (['checking', 'reviewing', 'ready'].includes(run.state) && active && active.status === 'passing') {
    section.append(startReviewView(run, answer));
  }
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
  pollSessions(runs);
}

const readRuns = () => Promise.all([watane.call('foreman.runs'), watane.call('foreman.implementer-profiles')
  .catch(() => profiles), watane.call('foreman.reviewer-profiles').catch(() => reviewerProfiles),
  watane.call('foreman.planning-profiles').catch(() => planningProfiles)])
  .then(([runs, list, reviewers, planners]) => { profiles = list; reviewerProfiles = reviewers; planningProfiles = planners; listRuns(runs); }, show);
clearPreview();
watane.on((message) => { if (message.type === 'changed') readRuns(); });
