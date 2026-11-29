import {loc} from './i18n.js';
// User-facing chat errors. Do not expose raw provider JSON, routes or credentials.
export function chatErrorMessage(error) {
  const text = String(error ?? '');
  if (text === 'NATIVE_CHAT_RESULT_TRANSPORT_UNAVAILABLE')
    return loc(
      'Автоматическая работа заблокирована. Nexus пока не может получить результат из обычного чата ChatGPT.'
    );
  if (text === 'CHATGPT_PLAN_DIRECT_FEASIBILITY_UNVERIFIED')
    return loc('Сначала подтвердите работу ChatGPT Plan Usage в установленном Nexus.');
  if (text === 'NEXUS_CODEX_WINDOWS_RUNTIME_UNAVAILABLE')
    return loc(
      'Codex не смог запустить команду: служба песочницы Windows недоступна. Проверьте состояние песочницы в приложении Codex. Перед повтором проверьте изменения в проекте.'
    );
  if (/NEXUS_RATE_LIMIT|No remaining usable account after quota failures/i.test(text))
    return loc(
      'Провайдер временно ограничил запросы. Точное время восстановления неизвестно. Запрос сохранён — выберите другую доступную модель или повторите позже.'
    );
  if (
    /NEXUS_ACCOUNT_UNAVAILABLE|Account unavailable|No authenticated account|Для выбранной модели нет доступного подключённого аккаунта/i.test(
      text
    )
  )
    return loc(
      'Для выбранной модели сейчас нет доступного аккаунта. Проверьте подключение и ограничения в разделе «Агенты и подключения». Запрос сохранён.'
    );
  if (/Agent idle timeout/i.test(text))
    return loc(
      'Агент не присылал событий 30 минут. Полученная часть ответа сохранена; её можно продолжить. Это тайм-аут соединения, не исчерпание квоты.'
    );
  if (/timed out|timeout/i.test(text))
    return loc('Ответ не получен вовремя. Запрос сохранён — попробуйте повторить позже.');
  if (/Agent stream ended|Agent returned no answer/i.test(text))
    return loc('Агент завершил соединение без полного ответа. Запрос сохранён.');
  // Existing local validation messages are already readable Russian, unlike provider JSON.
  if (/[А-Яа-я]/.test(text) && !/[{}]/.test(text) && text.length < 400) return text;
  return loc(
    'Не удалось получить ответ от агента. Проверьте подключение и попробуйте снова. Запрос сохранён.'
  );
}
