// The Planning page (TECHNICAL 1.1): the draft, the dispatch and the exported snapshots.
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

function listDispatches(list) {
  $('none').hidden = list.length > 0;
  $('dispatches').replaceChildren(...list.map((d) => {
    const li = document.createElement('li');
    li.value = d.number;
    const area = document.createElement('textarea');
    area.readOnly = true; area.rows = 10; area.value = d.text;
    area.setAttribute('aria-label', `Snapshot ${d.number}`);
    const button = document.createElement('button');
    button.type = 'button'; button.textContent = 'Copy';
    button.addEventListener('click', () => copy(d.text, button));
    li.append(area, button);
    return li;
  }));
}

const readDispatches = () => watane.call('planning.dispatches').then(listDispatches, show);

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
