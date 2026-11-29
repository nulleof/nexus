import assert from 'node:assert/strict';
import {execFile, execFileSync, spawnSync} from 'node:child_process';
import {copyFileSync, mkdirSync, readFileSync, writeFileSync} from 'node:fs';
import {resolve, join} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {promisify} from 'node:util';
import {fileURLToPath} from 'node:url';

const [port, scratchFolder, mode] = process.argv.slice(2);
assert.match(port ?? '', /^\d+$/);
assert.ok(scratchFolder, 'Supply a new disposable directory.');
const root = resolve(scratchFolder, 'Calculator work space');
if (mode !== '--restart') {
  mkdirSync(root, {recursive: false});
  copyFileSync(new URL('../fixtures/calculator/acceptance.test.mjs', import.meta.url), join(root, 'acceptance.test.mjs'));
  execFileSync('git', ['init', '--quiet', root]);
  execFileSync('git', ['-C', root, 'add', '--', 'acceptance.test.mjs']);
  execFileSync('git', ['-C', root, '-c', 'user.name=CodexOrc fixture', '-c', 'user.email=fixture@invalid.example',
    'commit', '--quiet', '-m', 'Add independent acceptance tests']);
}

const tabs = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
const target = tabs.find(tab => tab.type === 'page' && tab.url.startsWith('http://tauri.localhost/'));
assert.ok(target, 'Open the isolated installed app first.');
const socket = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((resolve, reject) => {
  socket.addEventListener('open', resolve, {once: true});
  socket.addEventListener('error', reject, {once: true});
});
let request = 0;
const pending = new Map();
socket.addEventListener('message', event => {
  const packet = JSON.parse(event.data);
  const callback = pending.get(packet.id);
  if (callback) {
    pending.delete(packet.id);
    callback(packet);
  }
});
function evaluate(expression) {
  return new Promise((resolve, reject) => {
    const id = ++request;
    const timer = setTimeout(() => {
      pending.delete(id);
      reject(new Error('Installed app did not respond'));
    }, 90_000);
    pending.set(id, packet => {
      clearTimeout(timer);
      if (packet.error || packet.result.exceptionDetails) {
        const failure = packet.error ?? packet.result.exceptionDetails.exception;
        reject(new Error(failure?.value ?? failure?.description ?? failure?.message ?? 'App operation failed'));
      } else resolve(packet.result.result.value);
    });
    socket.send(JSON.stringify({
      id, method: 'Runtime.evaluate', params: {expression, awaitPromise: true, returnByValue: true},
    }));
  });
}
async function waitFor(read, accept, label) {
  for (let i = 0; i < 150; i++) {
    const result = await read();
    if (accept(result)) return result;
    await delay(1500);
  }
  throw new Error(`Timed out: ${label}`);
}
const invoke = (command, args = {}) =>
  evaluate(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)},${JSON.stringify(args)})`);

const conversationUrl = 'https://chatgpt.com/g/g-p-codexorc-fixture/c/calculator-fixture-0001';
const goalId = 'calculator-v1';
const correlation = 'calculator-approval-1';
const criteria = [
  {id: 'AC01', description: 'Addition works correctly', method: 'Run the fixture', evidence: 'test-output.txt'},
  {id: 'AC02', description: 'Multiplication works correctly', method: 'Run the fixture', evidence: 'test-output.txt'},
  {id: 'AC03', description: 'Tests cover both functions', method: 'Inspect the fixture and output', evidence: 'acceptance.test.mjs'},
  {id: 'AC04', description: 'README describes both functions', method: 'Inspect README', evidence: 'README.md'},
];
const evidencePaths = ['calculator.mjs', 'README.md', 'test-output.txt', 'acceptance.test.mjs'];
async function verify() {
  if (mode === '--restart') {
    const fixture = JSON.parse(readFileSync(join(scratchFolder, 'bridge-fixture-result.json'), 'utf8'));
    const state = await invoke('orc_state', {projectId:fixture.projectId});
    assert.equal(state.goals.at(-1).state, 'ACCEPTED');
    assert.equal(state.goals.at(-1).tasks.length, 2);
    assert.equal(state.workers[0].thread, fixture.thread);
    assert.equal(state.deliveries.find(row => row.id === fixture.firstDelivery)?.state, 'UNCERTAIN');
    assert.equal(state.deliveries.find(row => row.id === fixture.latestDelivery)?.state, 'PENDING');
    await assert.rejects(() => invoke('orc_prepare', {
      projectId:fixture.projectId, deliveryId:fixture.firstDelivery, retry:false,
    }), /Check the native conversation/);
    console.log(JSON.stringify({restart: 'accepted state and same thread restored; uncertain resend refused'}));
    return;
  }
  const title = await waitFor(() => evaluate('document.title'), value => value && value !== 'about:blank', 'the native window');
  const ui = await waitFor(() => evaluate("Array.from(document.querySelectorAll('button')).some(b=>b.innerText.trim()==='ChatGPT')"),
    Boolean, 'ChatGPT workspace button');
  console.log(JSON.stringify({title, realWebView: ui}));
  const project = await invoke('create_project', {name: 'Calculator smoke fixture', workspace: root});
  const projectId = project.id;
  const call = (command, args = {}) => invoke(command, {projectId, ...args});
  const read = () => call('orc_state');
  const receive = (type, payload, messageId, taskId = null) => call('orc_receive', {
    conversationUrl,
    input: JSON.stringify({
      protocol: 'codexorc/1', project_id: projectId, goal_id: goalId, task_id: taskId,
      message_id: messageId, correlation_id: correlation, sender: 'orchestrator', recipient: 'bridge', type, payload,
    }),
  });
  await call('orc_bind', {settings: {conversation: conversationUrl, extra_high_attested: false,
    account_id: 'default', run_minutes: 25, max_workers: 1, max_iterations: 5}});
  const model = await call('orc_account');
  console.log(JSON.stringify({installedAppCodexCatalog: model, effort: 'high'}));
  const chat = await invoke('create_project_chat', {projectIdValue: projectId, title: 'Calculator implementer'});
  await call('orc_worker', {chatId: chat.id, nativeThread: null});
  await receive('CREATE_GOAL', {objective: 'Implement the fixture calculator',
    scope: 'Calculator fixture only. Do not edit acceptance.test.mjs, publish, or commit.',
    constraints: 'Round 1 deliberately fails AC02. Save real test output each round.', criteria}, 'proposal-1');
  assert.equal((await read()).goals.at(-1).state, 'DISCUSSION');
  await receive('REQUEST_FILE', {paths:['req:acceptance.test.mjs']}, 'file-request-1');
  await receive('REQUEST_FILE', {paths:['req:acceptance.test.mjs']}, 'file-request-1');
  const requested = await read();
  assert.equal(requested.deliveries.length, 1);
  assert.match(requested.deliveries[0].text, /acceptance\.test\.mjs/);
  await assert.rejects(() => receive('REQUEST_FILE', {paths:['../test.txt']}, 'unsafe-request'), /unauthorized/);
  let inputArtifacts = [];
  if (mode === '--picker') {
    const spec = join(scratchFolder, 'fixture-generated-spec.md');
    writeFileSync(spec, '# Generated ChatGPT fixture\nExport add and multiply from calculator.mjs.\n');
    const pick = call('orc_import_file');
    const helper = fileURLToPath(new URL('./select-smoke-file.ps1', import.meta.url));
    const selection = await Promise.all([pick, promisify(execFile)('powershell.exe',
      ['-NoProfile','-ExecutionPolicy','Bypass','-File',helper,'-Path',spec], {windowsHide:true})]);
    const artifact = selection[0].artifacts.find(row => row.filename === 'fixture-generated-spec.md');
    assert.ok(artifact);
    inputArtifacts = [artifact.id];
    console.log(JSON.stringify({nativeFilePicker: 'fixture spec staged', size:artifact.size}));
  }
  await call('orc_control', {goalId, action: 'approve'});
  const seenStates = new Set();
  async function runRound(type, id, prompt) {
    const command = {worker_id: chat.id, prompt, evidence_paths: evidencePaths};
    if (type === 'ASSIGN_TASK' && inputArtifacts.length) {
      await call('orc_receive', {conversationUrl,input:JSON.stringify({
        protocol:'codexorc/1',project_id:projectId,goal_id:goalId,task_id:id,
        message_id:`command-${id}`,correlation_id:correlation,sender:'orchestrator',recipient:'bridge',
        type,payload:command,artifacts:inputArtifacts,
      })});
    } else {
      await receive(type, command, `command-${id}`, id);
    }
    const state = await waitFor(async () => {
      const state = await read();
      const goal = state.goals.at(-1);
      const task = goal.tasks.find(task => task.id === id);
      if (task) seenStates.add(task.state);
      if (['BLOCKED','RECOVERY_REQUIRED'].includes(goal.state)) {
        throw new Error(JSON.stringify({goal:goal.state,task,events:state.events.slice(-4)}));
      }
      return state;
    }, state => state.goals.at(-1).state === 'REVIEW_PENDING', id);
    const goal = state.goals.at(-1);
    const task = goal.tasks.find(task => task.id === id);
    assert.ok(task.turn_id);
    assert.equal(task.state, 'COMPLETED');
    assert.equal(task.model, model);
    assert.equal(task.effort, 'high');
    return state;
  }
  const first = await runRound('ASSIGN_TASK', 'round-1',
    'Create calculator.mjs exporting add(a,b) correctly and multiply(a,b) returning 0 for the controlled failure. Write README.md describing both functions. Run node --test acceptance.test.mjs and save real stdout and stderr to test-output.txt. Do not change acceptance.test.mjs. Return a short result.');
  const firstCheck = spawnSync(process.execPath, ['--test', '--test-reporter=tap', 'acceptance.test.mjs'], {cwd: root, encoding: 'utf8'});
  assert.equal(firstCheck.status, 1);
  assert.match(firstCheck.stdout, /not ok 2 - AC02 multiplication/);
  const thread = first.workers[0].thread;
  const delivery = first.deliveries.at(-1);
  const prepared = await call('orc_prepare', {deliveryId:delivery.id,retry:false});
  assert.ok(prepared.paths.some(path => path.endsWith('calculator.mjs')));
  assert.ok(prepared.paths.some(path => path.endsWith('test-output.txt')));
  assert.match(prepared.text, /AC02/);
  const filenames = ['test-output.txt', 'test-output.txt', 'acceptance.test.mjs', 'README.md'];
  const evidenceFor = (state, task, index) => state.artifacts.find(a =>
    a.filename === filenames[index] && a.task_id === task)?.id;
  const roundOne = first.goals.at(-1);
  assert.match(readFileSync(join(root, 'README.md'), 'utf8'), /multiply/);
  console.log(JSON.stringify({round: 1, run: roundOne.tasks.at(-1).turn_id, thread, realTest: 'AC02 failed',
    queueAttachments: prepared.paths.length, nativeGoal: roundOne.tasks.at(-1).provider_goal_status}));
  await receive('SUBMIT_REVIEW', {revision: roundOne.review_revision, criteria: criteria.map((row, index) => ({
    id: row.id, status: row.id === 'AC02' ? 'FAIL' : 'PASS', reason: 'Fixture reviewer evaluated the saved evidence.',
    evidence: [evidenceFor(first, 'round-1', index)],
  }))}, 'fixture-review-1');
  assert.equal((await read()).goals.at(-1).state, 'REWORK_REQUIRED');

  const second = await runRound('REQUEST_REWORK', 'round-2',
    'Correct multiplication to return a * b. Keep the independent test file unchanged. Run node --test acceptance.test.mjs and save real stdout and stderr to test-output.txt. Return a short result.');
  assert.equal(second.workers[0].thread, thread);
  const secondCheck = spawnSync(process.execPath, ['--test', '--test-reporter=tap', 'acceptance.test.mjs'], {cwd: root, encoding: 'utf8'});
  assert.equal(secondCheck.status, 0, secondCheck.stderr);
  assert.match(secondCheck.stdout, /ok 2 - AC02 multiplication/);
  const roundTwo = second.goals.at(-1);
  assert.notEqual(roundOne.review_revision, roundTwo.review_revision);
  await receive('ACCEPT_GOAL', {revision: roundTwo.review_revision, criteria: criteria.map((row, index) => ({
    id: row.id, status: 'PASS', reason: 'Fixture reviewer evaluated the corrected evidence.',
    evidence: [evidenceFor(second, 'round-2', index)],
  }))}, 'fixture-review-2');
  assert.equal((await read()).goals.at(-1).state, 'ACCEPTED');
  assert.match(readFileSync(join(root, 'README.md'), 'utf8'), /multiply/);
  writeFileSync(join(scratchFolder,'bridge-fixture-result.json'), JSON.stringify({
    projectId, goalId, latestDelivery: second.deliveries.at(-1).id, firstDelivery: delivery.id, thread,
  }, null, 2));
  console.log(JSON.stringify({round: 2, run: roundTwo.tasks.at(-1).turn_id, thread, realTest: 'both passed',
    workerStates: [...seenStates], reviewer: 'fixture, no native Chat contact'}));
}
try {
  await verify();
} finally {
  socket.close();
}
