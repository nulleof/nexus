import {spawn} from 'node:child_process';
import {createInterface} from 'node:readline';

const server = spawn(process.argv[2] || 'codex.exe', ['app-server', '--listen', 'stdio://'], {
  windowsHide: true,
  stdio: ['pipe', 'pipe', 'ignore'],
});
const lines = createInterface({input: server.stdout});
const pending = new Map();
let nextId = 0;

function request(method, params) {
  return new Promise((resolve, reject) => {
    const id = ++nextId;
    const timeout = setTimeout(() => {
      pending.delete(id);
      reject(new Error(`${method} timed out`));
    }, 15000);
    pending.set(id, message => {
      clearTimeout(timeout);
      if (message.error) reject(new Error(`${method}: ${message.error.message}`));
      else resolve(message.result);
    });
    server.stdin.write(`${JSON.stringify({id, method, params})}\n`);
  });
}

server.on('error', error => {
  console.error(error.message);
  process.exitCode = 1;
});
server.stdin.on('error', () => {});
lines.on('line', line => {
  const message = JSON.parse(line);
  const settle = pending.get(message.id);
  if (settle) {
    pending.delete(message.id);
    settle(message);
  }
});

try {
  const hello = await request('initialize', {
    clientInfo: {name: 'codexorc_probe', title: 'CodexOrc probe', version: '0.1.0'},
    capabilities: {experimentalApi: true},
  });
  server.stdin.write('{"method":"initialized"}\n');
  const account = await request('account/read', {refreshToken: false});
  const catalog = [];
  let cursor;
  do {
    const page = await request('model/list', {limit: 100, cursor});
    catalog.push(...page.data);
    cursor = page.nextCursor;
  } while (cursor);
  console.log(
    JSON.stringify(
      {
        server: hello.userAgent,
        accountType: account.account?.type ?? null,
        plan: account.account?.planType ?? null,
        requiresOpenaiAuth: account.requiresOpenaiAuth,
        models: catalog.map(({id, model, displayName, supportedReasoningEfforts}) => ({
          id,
          model,
          displayName,
          efforts: supportedReasoningEfforts.map(({reasoningEffort}) => reasoningEffort),
        })),
      },
      null,
      2
    )
  );
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
} finally {
  lines.close();
  server.kill();
}
