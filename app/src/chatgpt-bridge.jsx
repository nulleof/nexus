import React, {useEffect, useRef, useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {listen} from '@tauri-apps/api/event';
import {X} from 'lucide-react';
import {CustomSelect} from './custom-select.jsx';
import {PermissionCard} from './permission-card.jsx';
import {QuestionCard} from './chat-extras.jsx';
import {ContinuationHistory, ProjectBinding, ProjectContinuation} from './chatgpt-continuation.jsx';
import {ChatGptPlanProbe} from './chatgpt-plan-probe.jsx';
import {loc} from './i18n.js';
import './chatgpt-bridge.css';

const initialSettings = {
  conversation: '',
  extra_high_attested: false,
  account_id: 'default',
  reasoning_mode: 'auto',
  max_workers: 1,
  max_iterations: 5,
  run_minutes: 60,
};

const statuses = {
  DISCUSSION: loc('Обсуждение'),
  APPROVED: loc('Цель утверждена'),
  QUEUED: loc('В очереди'),
  IMPLEMENTING: loc('Выполнение'),
  REVIEW_PENDING: loc('Ожидает проверки'),
  REWORK_REQUIRED: loc('Требуются исправления'),
  ACCEPTED: loc('Принято'),
  HUMAN_REQUIRED: loc('Нужна проверка владельца'),
  BLOCKED: loc('Заблокировано'),
  PAUSED: loc('Приостановлено'),
  CANCELLED: loc('Отменено'),
  RECOVERY_REQUIRED: loc('Требуется восстановление'),
  RUNNING: loc('Выполнение'),
  COMPLETED: loc('Завершено'),
  INTERRUPTED: loc('Прервано'),
  ERROR: loc('Ошибка'),
};

export const windowsCodexOnly = /Windows/i.test(globalThis.navigator?.userAgent || '');

export function ChatGptBridge({project, chats, accounts, onClose, onWorker, onChats}) {
  const dialog = useRef(null);
  const [state, setState] = useState(null);
  const [capabilities, setCapabilities] = useState(null);
  const [settings, setSettings] = useState(initialSettings);
  const [input, setInput] = useState('');
  const [sourceConfirmed, setSourceConfirmed] = useState(false);
  const [selected, select] = useState('');
  const [nativeThread, setNativeThread] = useState('');
  const [workerName, setWorkerName] = useState('');
  const [worktree, setWorktree] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [accountResult, setAccountResult] = useState('');
  const [streams, setStreams] = useState({});
  const [progress, setProgress] = useState({});
  const [permissions, setPermissions] = useState({});
  const [questions, setQuestions] = useState({});
  const [prepared, setPrepared] = useState({});
  const projectId = project?.id;
  const available = !!projectId && !project.system;
  const workerIds = new Set(state?.workers.map(w => w.id));
  const goal = state?.goals.at(-1);
  const decisions = goal?.reviews.at(-1)?.criteria || [];
  const continuation =
    goal?.state === 'REVIEW_PENDING' &&
    state?.conversations?.find(
      record => record.id === state.active_conversation && record.goal_id === goal.id && record.capsule
    );
  const reviewDelivery =
    continuation && state.deliveries.find(item => item.continuation_id === continuation.id);
  const outbox = state?.deliveries.filter(item => !item.continuation_id) || [];

  function call(command, args = {}) {
    return invoke(command, {projectId, ...args});
  }

  async function load() {
    const next = await call('orc_state');
    setState(next);
    return next;
  }

  useEffect(() => {
    dialog.current.showModal();
  }, []);

  useEffect(() => {
    if (!available) return;
    let alive = true;
    const refresh = () =>
      invoke('orc_state', {projectId})
        .then(next => {
          if (alive) setState(next);
          return next;
        })
        .catch(e => alive && setError(String(e)));
    refresh().then(next => {
      if (!alive || !next) return;
      setSettings(
        Object.fromEntries(Object.keys(initialSettings).map(key => [key, next[key] ?? initialSettings[key]]))
      );
    });
    invoke('orc_continuation_capabilities', {projectId})
      .then(next => alive && setCapabilities(next))
      .catch(e => alive && setError(String(e)));
    function listenMap(event, set, value) {
      return listen(event, ({payload}) => {
        if (alive) set(old => ({...old, [payload.chatId]: value(payload)}));
      });
    }
    const listeners = [
      listen('chatgpt-bridge-updated', ({payload}) => payload.projectId === projectId && refresh()),
      listen(
        'chatgpt-bridge-error',
        ({payload}) => payload.projectId === projectId && setError(payload.error)
      ),
      listenMap('chat-text', setStreams, payload => payload.text),
      listenMap('chat-progress', setProgress, payload => payload.stage),
      listenMap('chat-permission', setPermissions, payload => payload),
      listenMap('chat-permission-closed', setPermissions, () => null),
      listenMap('chat-question', setQuestions, payload => payload),
      listenMap('chat-question-closed', setQuestions, () => null),
    ];
    invoke('orc_pending', {projectId})
      .then(pending => {
        if (!alive) return;
        setPermissions(Object.fromEntries(pending.permissions.map(request => [request.chatId, request])));
        setQuestions(Object.fromEntries(pending.questions.map(request => [request.chatId, request])));
      })
      .catch(() => {});
    return () => {
      alive = false;
      listeners.forEach(handle => handle.then(unlisten => unlisten()).catch(() => {}));
    };
  }, [projectId, available]);

  async function perform(action, refresh = true) {
    setBusy(true);
    setError('');
    try {
      await action();
      if (refresh) await load();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }

  const saveSettings = () => perform(() => call('orc_bind', {settings}));
  const control = action => perform(() => call('orc_control', {goalId: goal.id, action}));
  async function createWorker() {
    const chat = await invoke('create_project_chat', {projectIdValue: projectId, title: workerName.trim()});
    if (worktree) await invoke('chat_worktree_enable', {chatId: chat.id});
    await call('orc_worker', {chatId: chat.id, nativeThread: null});
    setWorkerName('');
    onChats();
  }
  async function receive() {
    await call('orc_receive', {input, conversationUrl: state.conversation});
    setInput('');
    setSourceConfirmed(false);
  }

  function copy(text) {
    return perform(() => navigator.clipboard.writeText(text), false);
  }

  const field = (key, label, type, min, max) => (
    <label>
      {label}
      <input
        type={type}
        min={min}
        max={max}
        value={settings[key]}
        onChange={e =>
          setSettings(old => ({...old, [key]: type === 'number' ? Number(e.target.value) : e.target.value}))
        }
      />
    </label>
  );

  return (
    <dialog ref={dialog} role="dialog" className="orc-dialog" onCancel={onClose} aria-labelledby="orc-title">
      <div className="orc-heading">
        <div>
          <h2 id="orc-title">ChatGPT</h2>
          <p>
            {project?.name} · {loc('Ручная передача через ChatGPT')}
          </p>
        </div>
        <button type="button" title={loc('Закрыть')} aria-label={loc('Закрыть')} onClick={onClose}>
          <X size={18} />
        </button>
      </div>
      {!available && <p>{loc('Создайте или выберите локальный проект на боковой панели.')}</p>}
      {available && capabilities?.blocked_reason === 'NATIVE_CHAT_RESULT_TRANSPORT_UNAVAILABLE' && (
        <p role="status">
          {loc(
            'Автоматическая работа заблокирована. Nexus пока не может получить результат из обычного чата ChatGPT.'
          )}
        </p>
      )}
      {windowsCodexOnly && <ChatGptPlanProbe />}
      {error && (
        <p role="alert" className="orc-error">
          {error}
        </p>
      )}
      {available && state && (
        <div className="orc-grid">
          <section>
            <h3>{loc('Привязка ChatGPT')}</h3>
            {field('conversation', loc('Ссылка на разговор ChatGPT (необязательно для проекта)'), 'url')}
            <ProjectBinding
              state={state}
              primaryUrl={settings.conversation}
              busy={busy}
              call={call}
              perform={perform}
              onBound={conversation => setSettings(old => ({...old, conversation}))}
            />
            <label className="orc-check">
              <input
                type="checkbox"
                checked={settings.extra_high_attested}
                onChange={e => setSettings(old => ({...old, extra_high_attested: e.target.checked}))}
              />
              {loc('Владелец проверил Extra High в ChatGPT')}
            </label>
            <label>
              {loc('Аккаунт Codex')}
              <CustomSelect
                value={settings.account_id}
                onChange={account_id => setSettings(old => ({...old, account_id}))}
              >
                <option value="default">{loc('Текущий вход в Codex')}</option>
                {accounts
                  .filter(a => a.provider === 'codex')
                  .map(a => (
                    <option key={a.id} value={a.id}>
                      {a.name}
                    </option>
                  ))}
              </CustomSelect>
            </label>
            <label>
              {loc('Глубина рассуждений агента')}
              <CustomSelect
                value={settings.reasoning_mode}
                onChange={reasoning_mode => setSettings(old => ({...old, reasoning_mode}))}
              >
                <option value="auto">{loc('Авто')}</option>
                <option value="fast">{loc('Быстро')}</option>
                <option value="normal">{loc('Обычно')}</option>
                <option value="deep">{loc('Глубоко')}</option>
              </CustomSelect>
            </label>
            <div className="orc-limits">
              {field('max_workers', loc('Параллельные агенты'), 'number', 1, 8)}
              {field('max_iterations', loc('Раунды проверки'), 'number', 1, 20)}
              {field('run_minutes', loc('Лимит времени, мин'), 'number', 1, 1440)}
            </div>
            <div className="orc-actions">
              <button disabled={busy} onClick={saveSettings}>
                {loc('Сохранить')}
              </button>
              <button
                disabled={busy}
                onClick={() => perform(async () => setAccountResult(await call('orc_account')), false)}
              >
                {loc('Проверить модель Codex')}
              </button>
              <button
                disabled={!state.conversation}
                onClick={() => perform(() => call('orc_open_chat'), false)}
              >
                {loc('Открыть ChatGPT')}
              </button>
            </div>
            {accountResult && <p>{accountResult}</p>}
            <p className="orc-hint">
              {loc('ID проекта')} <code>{projectId}</code>
            </p>
          </section>

          <section>
            <h3>{loc('Агенты Codex')}</h3>
            <ul className="orc-list">
              {state.workers.map(worker => (
                <li key={worker.id}>
                  <button onClick={() => onWorker(worker.id)}>{worker.name}</button> <code>{worker.id}</code>
                  {worker.thread && (
                    <div className="orc-hint" title={worker.workspace}>
                      {worker.thread}
                    </div>
                  )}
                </li>
              ))}
            </ul>
            <div className="orc-actions">
              <input
                value={workerName}
                placeholder={loc('Имя нового агента')}
                aria-label={loc('Имя нового агента')}
                onChange={e => setWorkerName(e.target.value)}
              />
              <button disabled={busy || !workerName.trim()} onClick={() => perform(createWorker)}>
                {loc('Создать')}
              </button>
            </div>
            <label className="orc-check">
              <input type="checkbox" checked={worktree} onChange={e => setWorktree(e.target.checked)} />
              {loc('Отдельная рабочая копия')}
            </label>
            {chats.some(c => !workerIds.has(c.id)) && (
              <>
                <CustomSelect value={selected} onChange={select}>
                  <option value="">{loc('Выберите чат')}</option>
                  {chats
                    .filter(c => !workerIds.has(c.id))
                    .map(c => (
                      <option key={c.id} value={c.id}>
                        {c.title}
                      </option>
                    ))}
                </CustomSelect>
                <input
                  value={nativeThread}
                  onChange={e => setNativeThread(e.target.value)}
                  placeholder={loc('ID существующего потока Codex')}
                  aria-label={loc('ID существующего потока Codex')}
                />
                <button
                  disabled={busy || !selected}
                  onClick={() =>
                    perform(async () => {
                      await call('orc_worker', {chatId: selected, nativeThread: nativeThread.trim() || null});
                      select('');
                      setNativeThread('');
                    })
                  }
                >
                  {loc('Привязать агента')}
                </button>
              </>
            )}
          </section>

          <section>
            <h3>{loc('Импорт из ChatGPT')}</h3>
            <textarea
              rows={7}
              spellCheck={false}
              value={input}
              placeholder="nexus-chatgpt/1 JSON"
              aria-label={loc('Завершённая команда ChatGPT')}
              onChange={e => setInput(e.target.value)}
            />
            <label className="orc-check">
              <input
                type="checkbox"
                checked={sourceConfirmed}
                onChange={e => setSourceConfirmed(e.target.checked)}
              />
              {loc('Ответ завершён и скопирован из привязанного чата')}
            </label>
            <div className="orc-actions">
              <button
                disabled={busy || !state.conversation || !input.trim() || !sourceConfirmed}
                onClick={() => perform(receive)}
              >
                {loc('Импортировать команду')}
              </button>
              <button
                disabled={busy || !state.conversation}
                onClick={() => perform(() => call('orc_import_file'))}
              >
                {loc('Импортировать файл ChatGPT')}
              </button>
            </div>
          </section>

          <section>
            <h3>{loc('Цель и приёмка')}</h3>
            {!goal && <p>{statuses.DISCUSSION}</p>}
            {goal && (
              <>
                <p>
                  <strong>{goal.contract.objective}</strong>
                </p>
                <p>
                  {goal.id} · {statuses[goal.state] || goal.state} · {loc('Раунд {0}', goal.iteration)}
                </p>
                <p className="orc-hint">{goal.contract.scope}</p>
                {!goal.contract.write_paths && (
                  <p className="orc-hint">{loc('Нужен список файлов, разрешённых для изменения')}</p>
                )}
                {goal.contract.write_paths?.length === 0 && (
                  <p className="orc-hint">{loc('Изменение файлов запрещено')}</p>
                )}
                {!!goal.contract.write_paths?.length && (
                  <ul className="orc-list" aria-label={loc('Файлы, разрешённые для изменения')}>
                    {goal.contract.write_paths.map(path => (
                      <li key={path}>
                        <code>{path}</code>
                      </li>
                    ))}
                  </ul>
                )}
                {goal.contract.constraints && <p className="orc-hint">{goal.contract.constraints}</p>}
                <ul className="orc-list">
                  {goal.contract.criteria.map(criterion => {
                    const decision = decisions.find(row => row.id === criterion.id);
                    return (
                      <li key={criterion.id}>
                        <strong>
                          {criterion.id} · {criterion.description}
                        </strong>
                        <div>
                          {criterion.method} · {criterion.evidence}
                        </div>
                        {decision && (
                          <div className="orc-hint">
                            {decision.status} · {decision.reason}
                          </div>
                        )}
                      </li>
                    );
                  })}
                </ul>
                <div className="orc-actions">
                  {goal.state === 'DISCUSSION' && (
                    <button disabled={busy || !goal.contract.write_paths} onClick={() => control('approve')}>
                      {loc('Утвердить цель')}
                    </button>
                  )}
                  {['APPROVED', 'QUEUED', 'IMPLEMENTING'].includes(goal.state) && (
                    <button disabled={busy} onClick={() => control('pause')}>
                      {loc('Пауза')}
                    </button>
                  )}
                  {goal.state === 'PAUSED' && (
                    <button disabled={busy} onClick={() => control('resume')}>
                      {loc('Продолжить')}
                    </button>
                  )}
                  {goal.tasks.some(task => task.state === 'RUNNING') && (
                    <button disabled={busy} onClick={() => control('stop')}>
                      {loc('Остановить агентов')}
                    </button>
                  )}
                  {!['ACCEPTED', 'CANCELLED'].includes(goal.state) && (
                    <button
                      disabled={busy}
                      onClick={() => window.confirm(loc('Отменить текущую цель?')) && control('cancel')}
                    >
                      {loc('Отменить цель')}
                    </button>
                  )}
                </div>
                {goal.tasks.map(task => (
                  <details
                    key={task.id}
                    open={task.state === 'RUNNING' || task.state === 'RECOVERY_REQUIRED'}
                    className="orc-task"
                  >
                    <summary>
                      {task.id} · {statuses[task.state] || task.state}
                    </summary>
                    {task.model && (
                      <p>
                        {task.model} · {task.effort} · {task.provider_goal_status} · {task.tokens ?? '—'}{' '}
                        tokens
                      </p>
                    )}
                    {task.attempt_settings
                      ?.filter(row => !task.model || row.attempt !== task.attempts)
                      .map(row => (
                        <p className="orc-hint" key={row.attempt}>
                          #{row.attempt} · {row.model} · {row.effort}
                        </p>
                      ))}
                    {task.turn_id && <code>{task.turn_id}</code>}
                    {task.error && <p role="status">{task.error}</p>}
                    {task.state === 'RUNNING' && (
                      <>
                        {progress[task.spec.worker_id] && <p>{progress[task.spec.worker_id]}</p>}
                        {streams[task.spec.worker_id] && (
                          <pre className="orc-stream">{streams[task.spec.worker_id]}</pre>
                        )}
                        <button
                          disabled={busy}
                          onClick={() =>
                            perform(() => call('orc_interrupt', {workerId: task.spec.worker_id}))
                          }
                        >
                          {loc('Прервать')}
                        </button>
                      </>
                    )}
                    {task.state === 'RECOVERY_REQUIRED' && (
                      <button
                        disabled={busy}
                        onClick={() => perform(() => call('orc_reconcile', {taskId: task.id}))}
                      >
                        {loc('Проверить состояние в Codex')}
                      </button>
                    )}
                    {['PAUSED', 'BLOCKED'].includes(goal.state) &&
                      ['INTERRUPTED', 'ERROR'].includes(task.state) &&
                      task.attempts < 3 && (
                        <button
                          disabled={busy}
                          onClick={() => perform(() => call('orc_retry_task', {taskId: task.id}))}
                        >
                          {loc('Повторить')}
                        </button>
                      )}
                  </details>
                ))}
              </>
            )}
            {Object.values(permissions)
              .filter(p => p && workerIds.has(p.chatId))
              .map(p => (
                <PermissionCard
                  key={p.id}
                  request={{...p, rememberLabel: null}}
                  onAnswer={allow =>
                    invoke('answer_agent_permission', {chatId: p.chatId, id: p.id, allow, remember: false})
                  }
                />
              ))}
            {Object.values(questions)
              .filter(q => q && workerIds.has(q.chatId))
              .map(q => (
                <QuestionCard
                  key={q.id}
                  questions={q.questions}
                  onSubmit={answers => invoke('answer_agent_question', {chatId: q.chatId, id: q.id, answers})}
                  onCancel={() => invoke('answer_agent_question', {chatId: q.chatId, id: q.id, answers: {}})}
                />
              ))}
          </section>

          <section>
            <h3>{loc('Очередь для ChatGPT')}</h3>
            {reviewDelivery && (
              <ProjectContinuation
                key={continuation.id}
                record={continuation}
                delivery={reviewDelivery}
                call={call}
                perform={perform}
                busy={busy}
              />
            )}
            {!outbox.length && !reviewDelivery && <p>{loc('Нет сообщений для передачи')}</p>}
            {outbox
              .slice()
              .reverse()
              .map(delivery => (
                <details key={delivery.id} className="orc-task">
                  <summary>
                    {new Date(delivery.at * 1000).toLocaleString()} · {delivery.state}
                  </summary>
                  <pre className="orc-stream">{delivery.text}</pre>
                  <ul className="orc-list">
                    {delivery.artifacts.map(id => {
                      const artifact = state.artifacts.find(item => item.id === id);
                      return (
                        artifact && (
                          <li key={id}>
                            <button
                              onClick={() => perform(() => call('orc_reveal', {artifactId: id}), false)}
                            >
                              {artifact.filename}
                            </button>
                          </li>
                        )
                      );
                    })}
                  </ul>
                  <div className="orc-actions">
                    <button
                      onClick={() => perform(() => call('orc_open_chat', {deliveryId: delivery.id}), false)}
                    >
                      {loc('Открыть ChatGPT')}
                    </button>
                    {delivery.state !== 'ACKNOWLEDGED' && (
                      <button
                        disabled={busy}
                        onClick={() =>
                          perform(async () => {
                            const retry = delivery.state === 'UNCERTAIN';
                            if (
                              retry &&
                              !window.confirm(loc('Вы проверили, что эта доставка отсутствует в ChatGPT?'))
                            )
                              return;
                            const result = await call('orc_prepare', {deliveryId: delivery.id, retry});
                            setPrepared(old => ({...old, [delivery.id]: result}));
                            await navigator.clipboard.writeText(result.text);
                          })
                        }
                      >
                        {loc('Подготовить и скопировать')}
                      </button>
                    )}
                    {['PREPARED', 'UNCERTAIN'].includes(delivery.state) && (
                      <button
                        disabled={busy}
                        onClick={() => perform(() => call('orc_ack', {deliveryId: delivery.id}))}
                      >
                        {loc('Подтвердить доставку')}
                      </button>
                    )}
                  </div>
                  {prepared[delivery.id]?.paths.map(path => (
                    <div key={path} className="orc-attachment">
                      <code>{path}</code>
                      <button onClick={() => copy(path)}>{loc('Скопировать')}</button>
                    </div>
                  ))}
                </details>
              ))}
          </section>

          <section>
            <h3>{loc('Файлы и история')}</h3>
            <ContinuationHistory records={state.conversations || []} />
            <ul className="orc-list">
              {state.artifacts
                .slice()
                .reverse()
                .map(artifact => (
                  <li key={artifact.id}>
                    <button
                      onClick={() => perform(() => call('orc_reveal', {artifactId: artifact.id}), false)}
                    >
                      {artifact.filename}
                    </button>
                    <button onClick={() => copy(artifact.id)} title={loc('Скопировать ID файла')}>
                      <code>{artifact.id}</code>
                    </button>
                  </li>
                ))}
            </ul>
            <ol className="orc-list">
              {state.events
                .slice(-40)
                .reverse()
                .map(event => (
                  <li key={event.id}>
                    <time>{new Date(event.at * 1000).toLocaleString()}</time> · {event.kind} · {event.detail}
                  </li>
                ))}
            </ol>
          </section>
        </div>
      )}
    </dialog>
  );
}
