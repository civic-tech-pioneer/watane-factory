// The Foreman page (TECHNICAL 1.1, 1.2): preview and import a pasted snapshot, and the runs.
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

function runView(run) {
  const section = el('section', undefined, 'run');
  section.append(el('h3', `${run.id} · ${run.snapshot.slice} · ${run.state}`));
  section.append(fields(run.snapshot));
  const note = openNote(run.snapshot);
  if (note) section.append(note);
  const start = el('button', 'Start implementer');
  start.type = 'button';
  const answer = el('p', '', 'problem');
  answer.setAttribute('role', 'alert');
  start.addEventListener('click', () => {
    watane.call('foreman.start-implementer', { id: run.id }).then((result) => {
      answer.textContent = result.err ? result.err.message : 'Started.';
    }, (error) => { answer.textContent = error.message; });
  });
  section.append(start, answer);
  return section;
}

function listRuns(runs) {
  $('none').hidden = runs.length > 0;
  $('runs').replaceChildren(...runs.map(runView));
}

const readRuns = () => watane.call('foreman.runs').then(listRuns, show);
clearPreview();
watane.on((message) => { if (message.type === 'changed') readRuns(); });
