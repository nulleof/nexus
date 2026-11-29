import assert from 'node:assert/strict';
import {execFile, execFileSync, spawnSync} from 'node:child_process';
import {copyFileSync, mkdirSync, readFileSync, symlinkSync, watchFile, writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {resolve, join} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {promisify} from 'node:util';
import {fileURLToPath} from 'node:url';

const [port, scratchFolder, mode] = process.argv.slice(2);
assert.match(port ?? '', /^\d+$/);
assert.ok(scratchFolder, 'Supply a new disposable directory.');
const root = resolve(scratchFolder, 'Calculator work space');
if (!['--restart', '--incoming', '--project-restart'].includes(mode) && !mode?.startsWith('--windows-')) {
  mkdirSync(root, {recursive: false});
  copyFileSync(
    new URL('../fixtures/calculator/acceptance.test.mjs', import.meta.url),
    join(root, 'acceptance.test.mjs')
  );
  execFileSync('git', ['init', '--quiet', root]);
  execFileSync('git', ['-C', root, 'add', '--', 'acceptance.test.mjs']);
  execFileSync('git', [
    '-C',
    root,
    '-c',
    'user.name=Nexus fixture',
    '-c',
    'user.email=fixture@invalid.example',
    'commit',
    '--quiet',
    '-m',
    'Add independent acceptance tests',
  ]);
}

let target;
for (let attempt = 0; attempt < 30 && !target; attempt++) {
  try {
    const tabs = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
    target = tabs.find(tab => tab.type === 'page' && tab.url.startsWith('http://tauri.localhost/'));
  } catch (error) {
    if (!(error instanceof TypeError)) throw error;
  }
  if (!target) await delay(400);
}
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
function evaluate(expression, timeoutMs = 90_000) {
  return new Promise((resolve, reject) => {
    const id = ++request;
    const timer = setTimeout(() => {
      pending.delete(id);
      reject(new Error('Installed app did not respond'));
    }, timeoutMs);
    pending.set(id, packet => {
      clearTimeout(timer);
      if (packet.error || packet.result.exceptionDetails) {
        const failure = packet.error ?? packet.result.exceptionDetails.exception;
        reject(
          new Error(failure?.value ?? failure?.description ?? failure?.message ?? 'App operation failed')
        );
      } else resolve(packet.result.result.value);
    });
    socket.send(
      JSON.stringify({
        id,
        method: 'Runtime.evaluate',
        params: {expression, awaitPromise: true, returnByValue: true},
      })
    );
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
const invoke = (command, args = {}, timeoutMs) =>
  evaluate(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)},${JSON.stringify(args)})`, timeoutMs);

const conversationUrl = 'https://chatgpt.com/g/g-p-nexus-fixture/c/calculator-fixture-0001';
const goalId = 'calculator-v1';
const correlation = 'calculator-approval-1';
const criteria = [
  {
    id: 'AC01',
    description: 'Addition works correctly',
    method: 'Run the fixture',
    evidence: 'test-output.txt',
  },
  {
    id: 'AC02',
    description: 'Multiplication works correctly',
    method: 'Run the fixture',
    evidence: 'test-output.txt',
  },
  {
    id: 'AC03',
    description: 'Tests cover both functions',
    method: 'Inspect the fixture and output',
    evidence: 'acceptance.test.mjs',
  },
  {
    id: 'AC04',
    description: 'README describes both functions',
    method: 'Inspect README',
    evidence: 'README.md',
  },
];
const evidencePaths = ['calculator.mjs', 'README.md', 'test-output.txt', 'acceptance.test.mjs'];

async function verifyPlanRouting() {
  mkdirSync(root, {recursive: true});
  execFileSync('git', ['init', '--quiet', root]);
  const project = await invoke('create_project', {name: 'Product routing fixture', workspace: root});
  const chat = await invoke('create_project_chat', {projectIdValue: project.id, title: 'Restored conversation'});
  const send = {
    chatId: chat.id,
    text: 'Synthetic product discussion',
    strategy: 'balanced',
    modelChoice: 'codex/gpt-6.2-sol',
    reasoningMode: 'auto',
    executionMode: 'auto',
  };
  const blocker = 'NATIVE_CHAT_RESULT_TRANSPORT_UNAVAILABLE';
  const expected = {provider: 'NATIVE_CHATGPT', blocker};
  for (const bound of [false, true]) {
    if (bound)
      await invoke('orc_bind_project', {
        projectId: project.id,
        projectUrl: 'https://chatgpt.com/g/g-p-nexus-test/project',
        confirmed: true,
      });
    assert.deepEqual(await invoke('orc_conversation_route', {projectId: project.id}), expected);
    assert.deepEqual(await invoke('orc_conversation_route', {projectId: project.id, chatId: chat.id}), expected);
    for (const modelChoice of ['auto', send.modelChoice])
      await assert.rejects(invoke('unified_chat_send', {...send, modelChoice}), new RegExp(blocker));
    await assert.rejects(invoke('regenerate_chat_answer', {chatId: chat.id, messageId: 'unused'}), new RegExp(blocker));
    assert.equal((await invoke('chat_message_page', {chatId: chat.id, limit: 20})).messages.length, 0);
  }
  const worker = await invoke('create_project_chat', {projectIdValue: project.id, title: 'Explicit Codex worker'});
  await invoke('orc_worker', {projectId: project.id, chatId: worker.id});
  assert.deepEqual(await invoke('orc_conversation_route', {projectId: project.id, chatId: worker.id}), {provider: 'CODEX_WORKER'});
  const status = await invoke('chatgpt_plan_status');
  assert.equal(status.signed_in, false);
  assert.equal(status.plan_granted, false);
  await assert.rejects(invoke('chatgpt_plan_models', {refresh: false}), /CHATGPT_PLAN_REAUTHORIZE/);
  await evaluate(`Array.from(document.querySelectorAll('button')).find(button => button.textContent.trim() === 'ChatGPT').click()`);
  await waitFor(
    () => evaluate(`document.querySelector('.orc-plan-probe button')?.disabled === false`),
    Boolean,
    'ChatGPT Plan Usage sign-in control'
  );
  console.log('Windows product route: bound and unbound product chats reject Auto, manual Codex and regeneration before dispatch. Explicit worker route and signed-out Plan Usage screen verified.');
}

async function verifyWindowsBrowser() {
  const restarting = mode === '--windows-browser-restart';
  const status = () => invoke('browser_tools_status');
  const initial = await status();
  assert.equal(initial.node, true, 'Installed app must find Node.js');
  assert.equal(initial.chrome, true, 'Installed app must find Google Chrome');
  assert.equal(initial.installed, restarting, 'Restart must reuse the verified installation');
  const registryPort = Number(process.argv[5]);
  let rejectRequests = !restarting;
  let requests = 0;
  const registry = createServer((request, response) => {
    requests++;
    if (rejectRequests) return response.writeHead(503).end('Controlled npm registry failure');
    const target = new URL('https://registry.npmjs.org');
    target.pathname = request.url;
    response.writeHead(302, {location: target.href}).end();
  });
  const page = createServer((_request, response) => {
    response.writeHead(200, {'Content-Type': 'text/html'}).end('<title>Nexus Browser Smoke</title><p>Local fixture</p>');
  });
  try {
    await new Promise((resolve, reject) => registry.once('error', reject).listen(registryPort, '127.0.0.1', resolve));
    await new Promise((resolve, reject) => page.once('error', reject).listen(0, '127.0.0.1', resolve));
    if (!restarting) {
      await assert.rejects(invoke('install_browser_tools'), /npm|503/i);
      assert.ok(requests > 0, 'Installed app must reach the controlled registry');
      assert.equal((await status()).installed, false);
      rejectRequests = false;
    }
    const installed = await invoke('install_browser_tools', {}, 630_000);
    assert.equal(installed.installed, true);
    assert.equal(installed.installedVersion, '0.0.85');
    if (restarting) assert.equal(requests, 0, 'Restart must skip npm');
    const workspace = resolve(scratchFolder, `Browser test repository ${process.pid}`);
    mkdirSync(workspace, {recursive: true});
    execFileSync('git', ['init', '--quiet', workspace]);
    const project = await invoke('create_project', {name: 'Browser fixture', workspace});
    const {id: chatId} = await invoke('create_project_chat', {projectIdValue: project.id, title: 'Browser smoke'});
    const current = () => invoke('browser_pane_state', {chatId});
    await invoke('browser_pane_open', {chatId, view: 'full'});
    const url = `http://127.0.0.1:${page.address().port}/controlled-test`;
    await invoke('browser_pane_input', {chatId, action: {type: 'navigate', url}});
    await waitFor(current, state => state.running && state.tabs.some(tab => tab.url === url && tab.title === 'Nexus Browser Smoke'), 'controlled page navigation');
    await invoke('save_chat_browser', {chatId, mode: 'off'});
    await waitFor(current, state => !state.running && state.saved, 'browser shutdown and saved tabs');
    console.log(`Windows Agent Browser: ${restarting ? 'restarted without npm' : 'recovered after controlled npm failure'}, loaded Playwright 0.0.85, navigated installed Chrome and shut down with saved tabs.`);
  } finally {
    registry.closeAllConnections();
    registry.close();
    page.closeAllConnections();
    page.close();
  }
}

async function verifyWindowsProvider() {
  const registryPort = process.argv[5];
  let registry,
    policy = "fail",
    requests = 0;
  if (registryPort) {
    assert.match(registryPort, /^\d+$/);
    registry = createServer((request, response) => {
      requests++;
      if (policy === "hold") return;
      if (policy === "fail") {
        response.writeHead(503).end("Injected registry failure");
        return;
      }
      const target = new URL("https://registry.npmjs.org");
      target.pathname = request.url;
      response.writeHead(302, { location: target.href }).end();
    });
    await new Promise((resolve, reject) => {
      registry.once("error", reject);
      registry.listen(Number(registryPort), "127.0.0.1", resolve);
    });
  }
  const card = `Array.from(document.querySelectorAll('.catalog-agent')).find(
    article => article.querySelector('h3')?.textContent === 'OpenAI Codex')`;
  const button = `(${card})?.querySelector('.catalog-agent-top button')`;
  const status = async () =>
    (await invoke("install_status")).find((item) => item.id === "codex");
  const accounts = async () =>
    (await invoke("list_accounts")).filter(
      (account) => account.provider === "codex",
    );
  async function connect() {
    const clicked = await evaluate(`(() => {
      const button = ${button};
      if (!button || button.disabled) return false;
      button.click();
      return true;
    })()`);
    assert.equal(clicked, true, "The OpenAI Codex catalog action is available");
  }
  async function journal() {
    return (
      (await evaluate(
        `(${card})?.querySelector('.connection-install-log')?.textContent`,
      )) ?? ""
    );
  }
  try {
    const initial = (await invoke("agents")).find(
      (agent) => agent.id === "codex",
    );
    assert.equal(initial.installed, mode === "--windows-provider-existing");
    assert.deepEqual(await accounts(), []);
    await evaluate(
      `document.querySelector('header button[title*="Agents and connections"], header button[title*="Агенты и подключения"]')?.click()`,
    );
    await waitFor(
      () => evaluate(`Boolean(${button})`),
      Boolean,
      "OpenAI Codex catalog card",
    );
    await connect();
    if (mode === "--windows-provider-no-npm") {
      const failed = await waitFor(
        status,
        (item) => item?.phase === "failed",
        "missing npm",
      );
      assert.match(failed.message, /npm.cmd was not found/);
      console.log(JSON.stringify({ missingNpm: failed.message }));
      return;
    }
    if (registry) {
      const failed = await waitFor(
        status,
        (item) => item?.phase === "failed",
        "failed npm install",
      );
      assert.match(failed.message, /npm exited/);
      const firstJournal = await journal();
      assert.match(firstJournal, /v24\.11\.1/);
      assert.match(firstJournal, /Program Files[\\/]nodejs[\\/]npm\.cmd/);
      assert.match(firstJournal, /Configured npm global prefix/);
      assert.match(firstJournal, /503/);
      policy = "hold";
      const before = requests;
      await connect();
      await waitFor(
        () => requests,
        (count) => count > before,
        "new npm request before cancellation",
      );
      await evaluate(`(() => {
        const details = (${card})?.querySelector('.connection-install-log');
        const cancel = details?.querySelector('button');
        if (!cancel) throw new Error('The installer cancellation action is missing');
        details.open = true;
        cancel.click();
      })()`);
      const cancelled = await waitFor(
        status,
        (item) => item?.phase === "cancelled",
        "cancelled npm install",
      );
      assert.match(cancelled.message, /cancelled/i);
      policy = "official";
      await connect();
      const installed = await waitFor(
        status,
        (item) => ["installed", "failed"].includes(item?.phase),
        "npm retry",
      );
      assert.equal(installed.phase, "installed", installed.message);
      console.log(
        JSON.stringify({
          retry: installed.phase,
          failed: failed.message,
          cancelled: cancelled.phase,
        }),
      );
    }
    const profile = (
      await waitFor(
        accounts,
        (items) => items.length === 1,
        "connected Codex account",
      )
    )[0];
    assert.match(profile.id, /^codex-current-/);
    const checked = await invoke("check_account", { id: profile.id });
    assert.equal(checked.status, "ready");
    if (mode === "--windows-provider-existing")
      assert.equal(await status(), undefined, "No install job was started");
    const discovered = (await invoke("agents")).find((item) => item.id === "codex");
    assert.equal(discovered.installed, true);
    console.log(
      JSON.stringify({
        initiallyInstalled: initial.installed,
        executable: discovered.path,
        officialSignIn: checked.status,
      }),
    );
  } finally {
    registry?.closeAllConnections();
    registry?.close();
  }
}

async function verify() {
  if (mode === '--windows-plan-routing') return verifyPlanRouting();
  if (mode === '--windows-browser' || mode === '--windows-browser-restart') return verifyWindowsBrowser();
  if (mode?.startsWith('--windows-provider')) return verifyWindowsProvider();
  if (mode === '--project-restart') {
    const fixture = JSON.parse(readFileSync(join(scratchFolder, 'bridge-fixture-result.json'), 'utf8'));
    const state = await invoke('orc_state', {projectId: fixture.projectId});
    assert.equal(state.goals.at(-1).state, 'ACCEPTED');
    assert.equal(state.native_project.key, 'g-p-nexus-fixture');
    assert.equal(state.workers[0].thread, fixture.thread);
    const taskSettings = state.goals.at(-1).tasks.map(task => {
      const settings = task.attempt_settings.at(-1);
      assert.deepEqual(settings, {attempt: task.attempts, model: task.model, effort: task.effort});
      return settings;
    });
    assert.equal(taskSettings.length, 2);
    assert.deepEqual(
      state.conversations.map(record => record.id),
      fixture.conversationIds
    );
    assert.equal(state.conversations[2].previous_id, state.conversations[1].id);
    assert.deepEqual(
      state.goals.at(-1).reviews.map(review => review.conversation_id),
      fixture.conversationIds.slice(1)
    );
    assert.equal(state.deliveries.filter(row => row.continuation_id).length, 2);
    await evaluate(
      `localStorage.setItem('nexus-active-project',${JSON.stringify(fixture.projectId)}); setTimeout(() => location.reload(), 100); true`
    );
    await delay(1000);
    await waitFor(
      () =>
        evaluate(
          "[...document.querySelectorAll('.topright button')].some(button => button.textContent.trim() === 'ChatGPT')"
        ),
      Boolean,
      'installed ChatGPT workspace button'
    );
    await evaluate(
      "[...document.querySelectorAll('.topright button')].find(button => button.textContent.trim() === 'ChatGPT').click()"
    );
    await waitFor(
      () =>
        evaluate(
          "document.querySelector('.orc-dialog[open]')?.textContent.includes('calculator-review-0002')"
        ),
      Boolean,
      'visible Nexus project history'
    );
    console.log(JSON.stringify({projectChainRestored: true, reviewCount: 2, duplicateDeliveries: 0, taskSettings}));
    return;
  }
  if (mode === '--incoming') {
    const projects = await invoke('list_projects');
    const project = projects.find(item => item.workspace.endsWith(root));
    assert.ok(project, 'Run the picker fixture first.');
    const projectId = project.id;
    const read = () => invoke('orc_state', {projectId});
    const old = await read();
    const artifact = old.artifacts.find(row => row.filename === 'fixture-generated-spec.md');
    assert.ok(artifact);
    await invoke('orc_control', {projectId, goalId, action: 'approve'});
    await invoke('orc_receive', {
      projectId,
      conversationUrl,
      input: JSON.stringify({
        protocol: 'nexus-chatgpt/1',
        message_id: 'read-imported-file',
        project_id: projectId,
        goal_id: goalId,
        task_id: 'generated-spec-check',
        sender: 'orchestrator',
        recipient: 'bridge',
        correlation_id: correlation,
        type: 'ASSIGN_TASK',
        artifacts: [artifact.id],
        payload: {
          worker_id: old.workers[0].id,
          prompt:
            'Read the imported Markdown file from the given path. Output its first heading verbatim. This is a read-only transport check. Do not edit files.',
        },
      }),
    });
    const state = await waitFor(
      async () => {
        const state = await read();
        const goal = state.goals.at(-1);
        if (['BLOCKED', 'RECOVERY_REQUIRED'].includes(goal.state))
          throw new Error(JSON.stringify(goal.tasks.at(-1)));
        return state;
      },
      state => state.goals.at(-1).state === 'REVIEW_PENDING',
      'Codex read the imported file'
    );
    const last = state.deliveries.at(-1);
    const review = await invoke('orc_prepare', {projectId, deliveryId: last.id, retry: false});
    const text = readFileSync(review.paths[0], 'utf8');
    assert.match(text, /Generated ChatGPT fixture/);
    console.log(
      JSON.stringify({incoming: 'native picker staged a byte-identical fixture; real GPT-6.2 Sol read it'})
    );
    return;
  }
  if (mode === '--restart') {
    const fixture = JSON.parse(readFileSync(join(scratchFolder, 'bridge-fixture-result.json'), 'utf8'));
    const state = await invoke('orc_state', {projectId: fixture.projectId});
    assert.equal(state.goals.at(-1).state, 'ACCEPTED');
    assert.equal(state.goals.at(-1).tasks.length, 2);
    assert.equal(state.workers[0].thread, fixture.thread);
    assert.equal(state.deliveries.find(row => row.id === fixture.firstDelivery)?.state, 'UNCERTAIN');
    assert.equal(state.deliveries.find(row => row.id === fixture.latestDelivery)?.state, 'PENDING');
    await assert.rejects(
      () =>
        invoke('orc_prepare', {
          projectId: fixture.projectId,
          deliveryId: fixture.firstDelivery,
          retry: false,
        }),
      /Check the native conversation/
    );
    console.log(
      JSON.stringify({restart: 'accepted state and same thread restored; uncertain resend refused'})
    );
    const outside = join(scratchFolder, 'outside-fixture-repository');
    mkdirSync(outside);
    writeFileSync(join(outside, 'sample.txt'), 'Fixture content outside the authorized checkout');
    symlinkSync(outside, join(root, 'fixture-junction'), 'junction');
    await assert.rejects(
      () =>
        invoke('orc_receive', {
          projectId: fixture.projectId,
          conversationUrl,
          input: JSON.stringify({
            protocol: 'nexus-chatgpt/1',
            message_id: 'junction-validation',
            project_id: fixture.projectId,
            sender: 'orchestrator',
            recipient: 'bridge',
            correlation_id: 'file-validation',
            type: 'REQUEST_FILE',
            payload: {paths: ['fixture-junction/sample.txt']},
          }),
        }),
      /Links and junctions/
    );
    const isolated = await invoke('create_project_chat', {
      projectIdValue: fixture.projectId,
      title: 'Isolated worktree',
    });
    await invoke('chat_worktree_enable', {chatId: isolated.id});
    const workers = await invoke('orc_worker', {
      projectId: fixture.projectId,
      chatId: isolated.id,
      nativeThread: null,
    });
    assert.equal(workers.workers.length, 2);
    assert.notEqual(workers.workers[0].workspace, workers.workers[1].workspace);
    console.log(JSON.stringify({windowsJunctionRejected: true, distinctWorkerWorktrees: true}));
    await invoke('orc_bind', {
      projectId: fixture.projectId,
      settings: {
        conversation: conversationUrl,
        extra_high_attested: false,
        account_id: 'default',
        run_minutes: 10,
        max_workers: 2,
        max_iterations: 3,
      },
    });
    const controlGoal = 'runtime-controls';
    const envelope = (type, payload, messageId, taskId = null) => ({
      protocol: 'nexus-chatgpt/1',
      message_id: messageId,
      project_id: fixture.projectId,
      goal_id: controlGoal,
      task_id: taskId,
      sender: 'orchestrator',
      recipient: 'bridge',
      correlation_id: 'runtime-control-approval',
      type,
      payload,
    });
    const submit = input =>
      invoke('orc_receive', {projectId: fixture.projectId, conversationUrl, input: JSON.stringify(input)});
    await submit(
      envelope(
        'CREATE_GOAL',
        {
          objective: 'Verify concurrent isolated workers and interruption',
          scope: 'Read-only checks limited to the two disposable calculator worktrees.',
          write_paths: [],
          criteria: [
            {
              id: 'R01',
              description: 'Both workers can run',
              method: 'Observe correlated turn IDs',
              evidence: 'turn events',
            },
          ],
        },
        'runtime-controls-proposal'
      )
    );
    await invoke('orc_control', {projectId: fixture.projectId, goalId: controlGoal, action: 'approve'});
    await submit(
      workers.workers.map((worker, index) =>
        envelope(
          'ASSIGN_TASK',
          {
            worker_id: worker.id,
            prompt:
              'In your assigned fixture worktree, run one harmless local PowerShell command Start-Sleep -Seconds 25, then report that the check ended. Do not write files, use a network tool, or leave a background process.',
          },
          `isolation-message-${index}`,
          `isolation-task-${index}`
        )
      )
    );
    const current = async () => {
      const latest = (await invoke('orc_state', {projectId: fixture.projectId})).goals.at(-1);
      if (['BLOCKED', 'RECOVERY_REQUIRED'].includes(latest.state)) {
        throw new Error(JSON.stringify(latest.tasks.map(({id, state, error}) => ({id, state, error}))));
      }
      return latest;
    };
    await waitFor(
      current,
      goal => goal.tasks.length === 2 && goal.tasks.every(task => task.turn_id && task.state === 'RUNNING'),
      'overlapping turns in distinct worktrees'
    );
    await invoke('orc_interrupt', {projectId: fixture.projectId, workerId: workers.workers[1].id});
    const cancelled = await waitFor(
      current,
      goal => goal.tasks[1].state === 'INTERRUPTED' && goal.tasks[0].state === 'COMPLETED',
      'Codex interruption with the other worker continuing'
    );
    assert.match(cancelled.tasks[1].error, /Codex confirmed interruption/);
    console.log(
      JSON.stringify({
        concurrentRealWorkers: true,
        providerConfirmedInterruption: true,
        otherWorkerCompleted: true,
      })
    );
    return;
  }
  const title = await waitFor(
    () => evaluate('document.title'),
    value => value && value !== 'about:blank',
    'the native window'
  );
  const ui = await waitFor(
    () => evaluate("Array.from(document.querySelectorAll('button')).some(b=>b.innerText.trim()==='ChatGPT')"),
    Boolean,
    'ChatGPT workspace button'
  );
  console.log(JSON.stringify({title, realWebView: ui}));
  const project = await invoke('create_project', {name: 'Calculator smoke fixture', workspace: root});
  const projectId = project.id;
  const call = (command, args = {}) => invoke(command, {projectId, ...args});
  const read = () => call('orc_state');
  const scopeViolation = mode === '--project-scope-violation';
  const harnessRunsTests = mode === '--project-host-tests' || scopeViolation;
  const projectMode = mode === '--project' || harnessRunsTests;
  const reviewUrl = round => `https://chatgpt.com/g/g-p-nexus-fixture/c/calculator-review-000${round}`;
  function projectReview(snapshot, round, payload, conversationUrl = reviewUrl(round)) {
    const record = snapshot.conversations.at(-1);
    return call('orc_import_project_review', {
      conversationUrl,
      confirmed: true,
      extraHigh: false,
      input: JSON.stringify({capsule_id: record.id, project_id: projectId, goal_id: goalId, ...payload}),
    });
  }
  const receive = (type, payload, messageId, taskId = null) =>
    call('orc_receive', {
      conversationUrl,
      input: JSON.stringify({
        protocol: 'nexus-chatgpt/1',
        project_id: projectId,
        goal_id: goalId,
        task_id: taskId,
        message_id: messageId,
        correlation_id: correlation,
        sender: 'orchestrator',
        recipient: 'bridge',
        type,
        payload,
      }),
    });
  if (projectMode) {
    const unbound = await call('orc_bind', {
      settings: {routing_mode: 'STANDALONE_NEW', extra_high_attested: false, account_id: 'default',
        run_minutes: 25, max_workers: 1, max_iterations: 5},
    });
    assert.equal(unbound.routing_mode, 'STANDALONE_NEW');
    assert.equal(unbound.native_project, null);
    assert.equal(unbound.conversation, null);
    const projectUrl = 'https://chatgpt.com/g/g-p-nexus-fixture/project';
    const bound = await call('orc_bind_project', {projectUrl, confirmed: true});
    assert.equal(bound.native_project.url, projectUrl);
    assert.equal(bound.conversation, null);
    assert.ok(bound.active_conversation);
    assert.equal(bound.workers.length, 0);
    console.log(JSON.stringify({projectOnlyBinding: true, logicalConversation: bound.active_conversation}));
    await call('orc_bind_project', {
      projectUrl,
      primaryUrl: conversationUrl,
      confirmed: true,
    });
    assert.deepEqual(await call('orc_continuation_capabilities'), {
      strategy: 'ASSISTED_PROJECT',
      autonomous: false,
      blocked_reason: 'NATIVE_CHAT_RESULT_TRANSPORT_UNAVAILABLE',
      routing_mode: 'STANDALONE_NEW',
    });
  }
  await call('orc_bind', {
    settings: {
      conversation: conversationUrl,
      extra_high_attested: false,
      account_id: 'default',
      run_minutes: 25,
      max_workers: 1,
      max_iterations: 5,
    },
  });
  const catalogCheck = await call('orc_account');
  assert.match(catalogCheck, /\S+ · \S+/);
  console.log(JSON.stringify({installedAppCodexCatalog: catalogCheck}));
  const chat = await invoke('create_project_chat', {
    projectIdValue: projectId,
    title: 'Calculator implementer',
  });
  await call('orc_worker', {chatId: chat.id, nativeThread: null});
  await receive(
    'CREATE_GOAL',
    {
      objective: 'Implement the fixture calculator',
      scope: 'Calculator fixture only. Do not edit acceptance.test.mjs, publish, or commit.',
      write_paths: ['calculator.mjs', 'README.md', 'test-output.txt'],
      constraints: 'Round 1 deliberately fails AC02. Save real test output each round.',
      criteria,
    },
    'proposal-1'
  );
  assert.equal((await read()).goals.at(-1).state, 'DISCUSSION');
  await receive('REQUEST_FILE', {paths: ['req:acceptance.test.mjs']}, 'file-request-1');
  await receive('REQUEST_FILE', {paths: ['req:acceptance.test.mjs']}, 'file-request-1');
  const requested = await read();
  assert.equal(requested.deliveries.length, 1);
  assert.match(requested.deliveries[0].text, /acceptance\.test\.mjs/);
  await assert.rejects(
    () => receive('REQUEST_FILE', {paths: ['../test.txt']}, 'unsafe-request'),
    /unauthorized/
  );
  let inputArtifacts = [];
  if (mode === '--picker') {
    const spec = join(scratchFolder, 'fixture-generated-spec.md');
    writeFileSync(spec, '# Generated ChatGPT fixture\nExport add and multiply from calculator.mjs.\n');
    const pick = call('orc_import_file');
    const helper = fileURLToPath(new URL('./select-smoke-file.ps1', import.meta.url));
    const selection = await Promise.all([
      pick,
      promisify(execFile)(
        'pwsh.exe',
        ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', helper, '-Path', spec],
        {windowsHide: true}
      ),
    ]);
    const artifact = selection[0].artifacts.find(row => row.filename === 'fixture-generated-spec.md');
    assert.ok(artifact);
    inputArtifacts = [artifact.id];
    console.log(JSON.stringify({nativeFilePicker: 'fixture spec staged', size: artifact.size}));
  }
  await call('orc_control', {goalId, action: 'approve'});
  const seenStates = new Set();
  async function runRound(type, id, prompt) {
    const command = {worker_id: chat.id, prompt, evidence_paths: evidencePaths};
    if (type === 'ASSIGN_TASK' && inputArtifacts.length) {
      await call('orc_receive', {
        conversationUrl,
        input: JSON.stringify({
          protocol: 'nexus-chatgpt/1',
          project_id: projectId,
          goal_id: goalId,
          task_id: id,
          message_id: `command-${id}`,
          correlation_id: correlation,
          sender: 'orchestrator',
          recipient: 'bridge',
          type,
          payload: command,
          artifacts: inputArtifacts,
        }),
      });
    } else if (type) {
      await receive(type, command, `command-${id}`, id);
    }
    const state = await waitFor(
      async () => {
        const state = await read();
        const goal = state.goals.at(-1);
        const task = goal.tasks.find(task => task.id === id);
        if (task) seenStates.add(task.state);
        if (['BLOCKED', 'RECOVERY_REQUIRED'].includes(goal.state) || (goal.state === 'HUMAN_REQUIRED' && !scopeViolation)) {
          throw new Error(JSON.stringify({goal: goal.state, task, events: state.events.slice(-4)}));
        }
        return state;
      },
      state => state.goals.at(-1).state === (scopeViolation ? 'HUMAN_REQUIRED' : 'REVIEW_PENDING'),
      id
    );
    const goal = state.goals.at(-1);
    const task = goal.tasks.find(task => task.id === id);
    assert.ok(task.turn_id);
    if (scopeViolation) {
      assert.equal(task.state, 'ERROR');
      assert.match(task.error, /outside-scope\.txt/);
      assert.equal(goal.review_revision, null);
      assert.equal(state.deliveries.filter(item => item.continuation_id).length, 0);
      assert.equal(task.artifacts.length, 0);
      console.log(JSON.stringify({outOfScopeHold: true, task: task.id, turn: task.turn_id, model: task.model, effort: task.effort}));
      return state;
    }
    assert.equal(task.state, 'COMPLETED');
    assert.ok(task.model && task.effort, 'The provider-confirmed model and reasoning must be recorded');
    assert.deepEqual(task.attempt_settings.at(-1), {
      attempt: task.attempts,
      model: task.model,
      effort: task.effort,
    });
    console.log(JSON.stringify({task: id, model: task.model, effort: task.effort}));
    return state;
  }
  function checkCalculator() {
    return spawnSync(process.execPath, ['--test', '--test-reporter=tap', 'acceptance.test.mjs'], {
      cwd: root,
      encoding: 'utf8',
    });
  }
  function captureEvidence() {
    if (!harnessRunsTests) return;
    watchFile(join(root, 'calculator.mjs'), {interval: 100, persistent: false}, current => {
      if (!current.isFile()) return;
      if (scopeViolation) {
        writeFileSync(join(root, 'outside-scope.txt'), 'Injected by the isolated scope test harness.');
      }
      const result = checkCalculator();
      writeFileSync(
        join(root, 'test-output.txt'),
        `Independent Windows fixture runner (Node), exit ${result.status}\n${result.stdout}${result.stderr}`
      );
    });
  }
  const testInstruction = harnessRunsTests
    ? 'Apply the source changes directly. The independent fixture runner runs the tests and saves the real output in test-output.txt.'
    : 'Run node --test acceptance.test.mjs and save real stdout and stderr to test-output.txt.';
  captureEvidence();
  const first = await runRound(
    'ASSIGN_TASK',
    'round-1',
    `Create calculator.mjs exporting add(a,b) correctly and multiply(a,b) returning 0 for the controlled failure. Write README.md describing both functions. ${testInstruction} Do not change acceptance.test.mjs. Return a short result.`
  );
  if (scopeViolation) return;
  const firstCheck = checkCalculator();
  assert.equal(firstCheck.status, 1);
  assert.match(firstCheck.stdout, /not ok 2 - AC02 multiplication/);
  const thread = first.workers[0].thread;
  const delivery = first.deliveries.at(-1);
  const prepared = await call('orc_prepare', {deliveryId: delivery.id, retry: false});
  assert.ok(prepared.paths.some(path => path.endsWith('calculator.mjs')));
  assert.ok(prepared.paths.some(path => path.endsWith('test-output.txt')));
  assert.match(prepared.text, /AC02/);
  const filenames = ['test-output.txt', 'test-output.txt', 'acceptance.test.mjs', 'README.md'];
  const evidenceFor = (state, task, index) =>
    state.artifacts.find(a => a.filename === filenames[index] && a.task_id === task)?.id;
  const roundOne = first.goals.at(-1);
  if (projectMode) {
    const review = first.conversations.at(-1);
    assert.equal(review.native_url, null);
    assert.deepEqual(review.capsule.approved_contract, roundOne.contract);
    assert.equal(review.capsule.implementation_revision, roundOne.review_revision);
    assert.equal(new Set(prepared.paths.map(path => resolve(path, '..'))).size, 1);
    await call('orc_open_review_files', {deliveryId: delivery.id});
  }
  assert.match(readFileSync(join(root, 'README.md'), 'utf8'), /multiply/);
  console.log(
    JSON.stringify({
      round: 1,
      run: roundOne.tasks.at(-1).turn_id,
      thread,
      realTest: 'AC02 failed',
      queueAttachments: prepared.paths.length,
      nativeGoal: roundOne.tasks.at(-1).provider_goal_status,
    })
  );
  const firstReview = {
    revision: roundOne.review_revision,
    criteria: criteria.map((row, index) => ({
      id: row.id,
      status: row.id === 'AC02' ? 'FAIL' : 'PASS',
      reason: 'Fixture reviewer evaluated the saved evidence.',
      evidence: [evidenceFor(first, 'round-1', index)],
    })),
  };
  const correction = `Correct multiplication to return a * b. Keep the independent test file unchanged. ${testInstruction} Return a short result.`;
  let reworkId = 'round-2';
  if (projectMode) {
    firstReview.correction = {worker_id: chat.id, prompt: correction, evidence_paths: evidencePaths};
    await assert.rejects(
      () =>
        projectReview(
          first,
          1,
          firstReview,
          'https://chatgpt.com/g/g-p-wrong-project/c/calculator-review-0001'
        ),
      /different ChatGPT project/
    );
    const resumed = await projectReview(first, 1, firstReview);
    reworkId = resumed.goals.at(-1).tasks.at(-1).id;
    await projectReview(first, 1, firstReview);
    assert.equal((await read()).goals.at(-1).tasks.length, 2);
  } else {
    await receive('SUBMIT_REVIEW', firstReview, 'fixture-review-1');
    assert.equal((await read()).goals.at(-1).state, 'REWORK_REQUIRED');
  }
  const second = await runRound(projectMode ? null : 'REQUEST_REWORK', reworkId, correction);
  assert.equal(second.workers[0].thread, thread);
  const secondCheck = spawnSync(process.execPath, ['--test', '--test-reporter=tap', 'acceptance.test.mjs'], {
    cwd: root,
    encoding: 'utf8',
  });
  assert.equal(secondCheck.status, 0, secondCheck.stderr);
  assert.match(secondCheck.stdout, /ok 2 - AC02 multiplication/);
  const roundTwo = second.goals.at(-1);
  assert.notEqual(roundOne.review_revision, roundTwo.review_revision);
  const finalReview = {
    revision: roundTwo.review_revision,
    criteria: criteria.map((row, index) => ({
      id: row.id,
      status: 'PASS',
      reason: 'Fixture reviewer evaluated the corrected evidence.',
      evidence: [evidenceFor(second, reworkId, index)],
    })),
  };
  if (projectMode) {
    assert.deepEqual(roundTwo.contract, roundOne.contract);
    assert.equal(second.conversations[2].previous_id, second.conversations[1].id);
    assert.equal(
      second.conversations[2].capsule.previous_review.criteria.find(row => row.id === 'AC02').status,
      'FAIL'
    );
    await assert.rejects(
      () => projectReview(second, 2, {...finalReview, revision: roundOne.review_revision}),
      /implementation revision/
    );
    await projectReview(second, 2, finalReview);
  } else {
    await receive('ACCEPT_GOAL', finalReview, 'fixture-review-2');
  }
  const accepted = await read();
  assert.equal(accepted.goals.at(-1).state, 'ACCEPTED');
  if (projectMode) {
    assert.deepEqual(
      accepted.conversations.slice(1).map(record => record.native_url),
      [reviewUrl(1), reviewUrl(2)]
    );
    assert.ok(accepted.conversations.slice(1).every(record => record.reasoning === 'UNVERIFIED'));
    console.log(
      JSON.stringify({
        assistedProject: true,
        sameNativeProjectKey: true,
        collectedEvidence: prepared.paths.length,
        exactContract: true,
        differentReviewLinks: true,
        reviewEffort: 'UNVERIFIED',
        noDuplicateRework: true,
      })
    );
  }
  assert.match(readFileSync(join(root, 'README.md'), 'utf8'), /multiply/);
  execFileSync('git', ['-C', root, 'add', '--', 'calculator.mjs', 'README.md']);
  execFileSync('git', [
    '-C',
    root,
    '-c',
    'user.name=Nexus fixture',
    '-c',
    'user.email=fixture@invalid.example',
    'commit',
    '--quiet',
    '-m',
    'Accept verified calculator fixture',
  ]);
  writeFileSync(
    join(scratchFolder, 'bridge-fixture-result.json'),
    JSON.stringify(
      {
        projectId,
        goalId,
        latestDelivery: second.deliveries.at(-1).id,
        firstDelivery: delivery.id,
        thread,
        conversationIds: accepted.conversations.map(record => record.id),
      },
      null,
      2
    )
  );
  console.log(
    JSON.stringify({
      round: 2,
      run: roundTwo.tasks.at(-1).turn_id,
      thread,
      realTest: 'both passed',
      workerStates: [...seenStates],
      reviewer: 'fixture, no native Chat contact',
    })
  );
}
try {
  await waitFor(() => evaluate("typeof window.__TAURI_INTERNALS__?.invoke === 'function'"), Boolean, 'Tauri IPC');
  await verify();
} finally {
  socket.close();
}
