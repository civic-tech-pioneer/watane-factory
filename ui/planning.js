// The Planning page (TECHNICAL 1.1, 1.2): the draft, the dispatch, the exported snapshots and the
// result Alice records for each: a merged run of Foreman and its receipt.
const $ = (id) => document.getElementById(id);
const problem = $('problem');
const TEXT = ['project', 'plan-revision', 'slice', 'base', 'branch', 'scope'];
const show = (error) => { problem.textContent = error.message || String(error); };

function decisionRow(decision) {
  const li = document.createElement('li');
  const status = document.createElement('select');
  for (const value of ['open', 'settled']) {
    const option = document.createElement('option');
    option.value = value; option.textContent = value;
    status.append(option);
  }
  status.value = decision.status;
  status.className = 'status';
  const text = document.createElement('input');
  text.className = 'text'; text.value = decision.text; text.setAttribute('aria-label', 'Decision');
  const remove = document.createElement('button');
  remove.type = 'button'; remove.textContent = 'Remove';
  remove.addEventListener('click', () => { li.remove(); save(); });
  li.append(status, ' ', text, ' ', remove);
  return li;
}

function collect() {
  const draft = { version: 1 };
  for (const id of TEXT) draft[id] = $(id).value;
  draft.acceptance = $('acceptance').value.split('\n').filter((line) => line.trim() !== '');
  draft.decisions = [...$('decisions').children].map((li) => ({
    status: li.querySelector('.status').value, text: li.querySelector('.text').value,
  }));
  return draft;
}

function fill(draft) {
  for (const id of TEXT) $(id).value = draft[id];
  $('acceptance').value = draft.acceptance.join('\n');
  $('decisions').replaceChildren(...draft.decisions.map(decisionRow));
}

const save = () => watane.call('planning.save-draft', { draft: collect() }).catch(show);

function copy(text, button) {
  const label = (words) => { button.textContent = words; setTimeout(() => { button.textContent = 'Copy'; }, 2000); };
  // Without the Clipboard API, copy the selected text; if that fails too, leave it selected and say so.
  const fallback = () => {
    button.previousSibling.select();
    let copied = false;
    try { copied = document.execCommand('copy'); } catch (_) { copied = false; }
    label(copied ? 'Copied' : 'Selected: press Ctrl+C or Cmd+C');
  };
  if (navigator.clipboard) navigator.clipboard.writeText(text).then(() => label('Copied'), fallback);
  else fallback();
}

// A dispatched snapshot's result: done with its run and receipt, or the merged runs of the same
// slice for Alice to select.
function resultView(d, merged) {
  const box = document.createElement('div');
  box.className = 'result';
  const line = (text, className) => {
    const p = document.createElement('p');
    p.textContent = text;
    if (className) p.className = className;
    box.append(p);
  };
  if (d.result) {
    const m = d.result.receipt;
    line(`Done: ${d.result.run} merged.`, 'done');
    line(`PR ${m.repository} #${m.number} · approved head ${m['approved-head']} · merge commit ${m['merge-commit']} · observed ${m['observed-at']}`);
    return box;
  }
  const slice = (() => { try { return JSON.parse(d.text).slice; } catch (_) { return null; } })();
  const runs = merged.filter((r) => r.snapshot.slice === slice);
  if (runs.length === 0) { line('No merged run of this slice in Foreman yet.'); return box; }
  const select = document.createElement('select');
  select.setAttribute('aria-label', `Merged run for snapshot ${d.number}`);
  for (const r of runs) {
    const option = document.createElement('option');
    option.value = r.id;
    option.textContent = `${r.id}: PR #${r.merge.number}, merge commit ${r.merge['merge-commit']}`;
    select.append(option);
  }
  const record = document.createElement('button');
  record.type = 'button'; record.textContent = 'Record result';
  const answer = document.createElement('span');
  answer.className = 'problem';
  record.addEventListener('click', () => {
    watane.call('planning.record-result', { number: d.number, run: select.value }).then((result) => {
      if (result.err) answer.textContent = result.err.message;
      else readDispatches();
    }, (error) => { answer.textContent = error.message; });
  });
  box.append(select, ' ', record, ' ', answer);
  return box;
}

function listDispatches([list, runs]) {
  const merged = runs.filter((r) => r.state === 'merged');
  $('none').hidden = list.length > 0;
  $('dispatches').replaceChildren(...list.map((d) => {
    const li = document.createElement('li');
    li.value = d.number;
    const area = document.createElement('textarea');
    area.readOnly = true; area.rows = 10; area.value = d.text; area.className = 'num';
    area.setAttribute('aria-label', `Snapshot ${d.number}`);
    const button = document.createElement('button');
    button.type = 'button'; button.textContent = 'Copy';
    button.addEventListener('click', () => copy(d.text, button));
    li.append(area, button, resultView(d, merged));
    return li;
  }));
}

const readDispatches = () => Promise.all([watane.call('planning.dispatches'), watane.call('foreman.runs')])
  .then(listDispatches, show);

$('draft').addEventListener('input', () => { problem.textContent = ''; save(); });
$('add-decision').addEventListener('click', () => {
  $('decisions').append(decisionRow({ status: 'open', text: '' }));
  save();
});
$('dispatch').addEventListener('click', () => {
  save()
    .then(() => watane.call('planning.dispatch'))
    .then((result) => {
      if (result.err) { show(result.err); return; }
      problem.textContent = '';
      readDispatches();
    }, show);
});

watane.call('planning.draft').then(fill, show);
watane.on((message) => { if (message.type === 'changed') readDispatches(); });
