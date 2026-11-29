import React, {useEffect, useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {listen} from '@tauri-apps/api/event';
import {CustomSelect} from './custom-select.jsx';
import {loc} from './i18n.js';

function errorMessage(error) {
  const code = String(error);
  if (code === 'CHATGPT_PLAN_CONSENT_DENIED' || code === 'CHATGPT_PLAN_PERMISSION_UNAVAILABLE')
    return loc('ChatGPT не предоставил доступ к плану. Проверьте согласие и выбранный аккаунт.');
  if (code === 'CHATGPT_PLAN_NOT_ELIGIBLE')
    return loc('Для этого аккаунта или рабочего пространства ChatGPT Plan Usage недоступен.');
  if (code === 'CHATGPT_PLAN_REAUTHORIZE') return loc('Войдите через ChatGPT снова.');
  if (code === 'CHATGPT_PLAN_USAGE_LIMIT')
    return loc('Достигнут лимит ChatGPT. Проверьте расход в настройках.');
  return loc('Проверка ChatGPT Plan Usage не завершилась ({0}).', code);
}

export function ChatGptPlanProbe() {
  const [status, setStatus] = useState(null);
  const [busy, setBusy] = useState('');
  const [models, setModels] = useState([]);
  const [model, setModel] = useState('');
  const [output, setOutput] = useState('');
  const [result, setResult] = useState(null);
  const [error, setError] = useState('');
  const [disconnect, setDisconnect] = useState(false);

  useEffect(() => {
    let active = true;
    invoke('chatgpt_plan_status')
      .then(next => active && setStatus(next))
      .catch(error => active && setError(errorMessage(error)));
    const listener = listen('chatgpt-plan-probe-delta', ({payload}) => {
      if (active) setOutput(previous => previous + payload);
    });
    return () => {
      active = false;
      listener.then(unlisten => unlisten()).catch(() => {});
    };
  }, []);

  async function run(action, operation) {
    setBusy(action);
    setError('');
    setDisconnect(false);
    try {
      await operation();
    } catch (error) {
      setError(errorMessage(error));
      const next = await invoke('chatgpt_plan_status').catch(() => null);
      if (next) setStatus(next);
    } finally {
      setBusy('');
    }
  }

  async function loadModels(refresh) {
    setModels([]);
    setModel('');
    const next = await invoke('chatgpt_plan_models', {refresh});
    setModels(next);
    setModel(next[0].slug);
  }

  function authorize() {
    return run('sign-in', async () => {
      setModels([]);
      setModel('');
      const next = await invoke('chatgpt_plan_authorize');
      setStatus(next);
      if (next.plan_granted) await loadModels(false);
      else setError(errorMessage('CHATGPT_PLAN_CONSENT_DENIED'));
    });
  }

  return (
    <section className="orc-plan-probe" aria-label="ChatGPT Plan Usage">
      <h3>ChatGPT Plan Usage</h3>
      <p>
        {loc('Проверка отправляет в OpenAI одну тестовую фразу и использует лимит вашего плана ChatGPT.')}
      </p>
      <p role="status">
        {busy === 'sign-in'
          ? loc('Завершите вход и подтвердите доступ к плану в системном браузере.')
          : status?.plan_granted
            ? loc('Доступ к плану ChatGPT предоставлен.')
            : loc('Доступ к плану ChatGPT не подтверждён.')}
        {status?.email && ` · ${status.email}`}
      </p>
      <div className="orc-actions">
        <button disabled={!!busy || !status} onClick={authorize}>
          {loc('Продолжить с ChatGPT')}
        </button>
        <button
          disabled={!!busy || !status?.plan_granted}
          onClick={() => run('models', () => loadModels(false))}
        >
          {loc('Загрузить модели')}
        </button>
        <button
          disabled={!!busy || !status?.plan_granted}
          onClick={() => run('refresh', () => loadModels(true))}
        >
          {loc('Обновить доступ')}
        </button>
        <button
          onClick={() =>
            invoke('open_external', {url: 'https://chatgpt.com/settings/usage'}).catch(error =>
              setError(errorMessage(error))
            )
          }
        >
          {loc('Управление лимитами')}
        </button>
        {status?.signed_in && (
          <button
            disabled={!!busy}
            onClick={() => {
              if (!disconnect) return setDisconnect(true);
              return run('disconnect', async () => {
                const revoked = await invoke('chatgpt_plan_disconnect');
                setStatus(await invoke('chatgpt_plan_status'));
                setModels([]);
                setModel('');
                setResult(null);
                setOutput('');
                if (!revoked)
                  setError(loc('Вход в Nexus сброшен. Отзыв доступа проверьте в настройках ChatGPT.'));
              });
            }}
          >
            {disconnect ? loc('Подтвердить отключение') : loc('Выйти из ChatGPT')}
          </button>
        )}
      </div>
      {models.length > 0 && (
        <div className="orc-actions">
          <CustomSelect
            aria-label={loc('Модель ChatGPT')}
            value={model}
            onChange={setModel}
            disabled={!!busy}
          >
            {models.map(row => (
              <option key={row.slug} value={row.slug}>
                {row.display_name || row.slug}
              </option>
            ))}
          </CustomSelect>
          <button
            disabled={!!busy || !model}
            onClick={() =>
              run('test', async () => {
                setOutput('');
                setResult(null);
                setResult(await invoke('chatgpt_plan_test', {model}));
              })
            }
          >
            {loc('Отправить тестовый запрос')}
          </button>
        </div>
      )}
      {output && <pre>{output}</pre>}
      {result && (
        <p role="status">
          <code>{result.event}</code> ·{' '}
          {result.reportedModel
            ? loc('Модель в ответе: {0}', result.reportedModel)
            : loc('Модель в ответе не указана. Запрошена {0}.', result.requestedModel)}
        </p>
      )}
      {error && (
        <p role="alert" className="orc-error">
          {error}
        </p>
      )}
    </section>
  );
}
