import React, {useState} from 'react';
import {loc} from './i18n.js';

export function ProjectBinding({state, primaryUrl, onBound, call, perform, busy}) {
  const [url, setUrl] = useState('');
  const [confirmation, setConfirmation] = useState(null);
  const bound = state.native_project;
  const projectUrl = bound?.url || url;
  const confirmed = confirmation?.projectUrl === projectUrl && confirmation?.primaryUrl === primaryUrl;
  const open = (
    <button onClick={() => perform(() => call('orc_open_project'), false)}>
      {loc('Открыть проект ChatGPT')}
    </button>
  );
  if (bound && state.conversation) {
    return <div className="orc-actions">{open}</div>;
  }
  return (
    <>
      {bound && <div className="orc-actions">{open}</div>}
      <details key={bound ? 'attach' : 'bind'}>
        <summary>
          {bound ? loc('Добавить основной разговор ChatGPT') : loc('Привязать существующий проект ChatGPT')}
        </summary>
        {!bound && (
          <label>
            {loc('Ссылка на проект ChatGPT')}
            <input type="url" value={url} onChange={event => setUrl(event.target.value)} />
          </label>
        )}
        <label className="orc-check">
          <input
            type="checkbox"
            checked={confirmed}
            onChange={event => setConfirmation(event.target.checked ? {projectUrl, primaryUrl} : null)}
          />
          {primaryUrl.trim()
            ? loc('Я проверил проект и основной разговор в ChatGPT')
            : loc('Я проверил проект в ChatGPT')}
        </label>
        <button
          disabled={busy || !projectUrl.trim() || (bound && !primaryUrl.trim()) || !confirmed}
          onClick={() =>
            perform(async () => {
              const result = await call('orc_bind_project', {projectUrl, primaryUrl, confirmed});
              setConfirmation(null);
              onBound(result.conversation || '');
            })
          }
        >
          {loc('Сохранить привязку проекта')}
        </button>
      </details>
    </>
  );
}

export function ProjectContinuation({record, delivery, call, perform, busy}) {
  const [conversationUrl, setUrl] = useState(record.native_url || '');
  const [confirmed, setConfirmed] = useState(record.membership !== 'UNVERIFIED');
  const [extraHigh, setExtraHigh] = useState(record.reasoning !== 'UNVERIFIED');
  const [evidenceSent, setEvidenceSent] = useState(record.submitted_artifacts?.length > 0);
  const [input, setInput] = useState('');
  const [status, setStatus] = useState(null);
  const destination = {deliveryId: delivery.id};
  const conversation = {continuationId: record.id, conversationUrl, confirmed, extraHigh};
  const ready = conversationUrl.trim() && confirmed;
  async function prepare() {
    const retry = delivery.state === 'UNCERTAIN';
    if (retry && !window.confirm(loc('Вы проверили, что эта доставка отсутствует в ChatGPT?'))) return;
    const result = await call('orc_prepare', {...destination, retry});
    await navigator.clipboard.writeText(result.text);
    setStatus('copied');
    await call('orc_open_chat', destination);
  }

  return (
    <details open className="orc-task">
      <summary>
        {loc('Проверка в проекте ChatGPT')} · {record.title}
      </summary>
      <p>
        {record.native_url
          ? loc('Продолжите в сохранённом разговоре проекта.')
          : loc('Откройте или создайте отдельный разговор в привязанном проекте.')}
      </p>
      <div className="orc-actions">
        {delivery.state !== 'ACKNOWLEDGED' && (
          <button disabled={busy} onClick={() => perform(prepare)}>
            {loc('Скопировать запрос и открыть ChatGPT')}
          </button>
        )}
        <button disabled={busy} onClick={() => perform(() => call('orc_open_chat', destination), false)}>
          {record.native_url ? loc('Открыть ChatGPT') : loc('Открыть проект ChatGPT')}
        </button>
        <button
          disabled={busy}
          onClick={() => perform(() => call('orc_open_review_files', destination), false)}
        >
          {loc('Открыть папку вложений')}
        </button>
      </div>
      {status === 'copied' && <p role="status">{loc('Запрос скопирован')}</p>}
      <label>
        {loc('Ссылка на разговор проверки')}
        <input
          type="url"
          value={conversationUrl}
          readOnly={!!record.native_url}
          onChange={event => {
            setUrl(event.target.value);
            setConfirmed(false);
          }}
        />
      </label>
      <label className="orc-check">
        <input type="checkbox" checked={confirmed} onChange={event => setConfirmed(event.target.checked)} />
        {loc('Этот разговор есть в привязанном проекте ChatGPT')}
      </label>
      <label className="orc-check">
        <input type="checkbox" checked={extraHigh} onChange={event => setExtraHigh(event.target.checked)} />
        {loc('Владелец проверил Extra High в ChatGPT')}
      </label>
      <label className="orc-check">
        <input
          type="checkbox"
          checked={evidenceSent}
          onChange={event => setEvidenceSent(event.target.checked)}
        />
        {loc('Я отправил подготовленные вложения в этот разговор')}
      </label>
      <label>
        {loc('Готовый результат проверки из ChatGPT')}
        <textarea
          rows={5}
          value={input}
          onChange={event => setInput(event.target.value)}
          spellCheck={false}
        />
      </label>
      <div className="orc-actions">
        {!record.native_url && (
          <button
            disabled={busy || !ready}
            onClick={() => perform(() => call('orc_confirm_continuation', conversation))}
          >
            {loc('Запомнить разговор проверки')}
          </button>
        )}
        <button
          disabled={busy || !ready || !input.trim()}
          onClick={() =>
            perform(async () => {
              await call('orc_import_project_review', {
                conversationUrl,
                confirmed,
                extraHigh,
                evidenceSent,
                input,
              });
              setInput('');
            })
          }
        >
          {loc('Импортировать проверку и продолжить')}
        </button>
      </div>
    </details>
  );
}

export function ContinuationHistory({records}) {
  if (!records.length) return null;
  return (
    <details>
      <summary>{loc('История разговоров проекта')}</summary>
      <ol className="orc-list">
        {records.map(record => (
          <li key={record.id}>
            {record.title}
            {record.capsule && (
              <span>
                {' '}
                ·{' '}
                {record.reasoning === 'UNVERIFIED'
                  ? loc('Extra High не подтверждён')
                  : loc('Extra High проверен владельцем')}
              </span>
            )}
            {record.native_url && <div className="orc-hint">{record.native_url}</div>}
          </li>
        ))}
      </ol>
    </details>
  );
}
