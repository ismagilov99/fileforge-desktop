import { isFileForgeDesktop } from '../platform/native';

interface ToolGuide {
  title: string;
  summary: string;
  purpose: string;
  steps: string[];
  example: string;
  desktopNote?: string;
}

const GUIDES: Record<string, ToolGuide> = {
  images: {
    title: 'Преобразование изображений',
    summary: 'Меняет формат изображения, чтобы файл открывался в нужных программах или занимал меньше места.',
    purpose: 'Подходит, когда нужно преобразовать PNG, JPEG, WebP, GIF, BMP или SVG в PNG, JPEG либо WebP.',
    steps: ['Добавь изображения в рабочую область.', 'Выбери формат результата.', 'При необходимости настрой качество JPEG или WebP.', 'Запусти обработку и сохрани готовые файлы.'],
    example: 'Например, преобразовать фотографии WebP в JPEG для отправки в сервис, который не поддерживает WebP.',
    desktopNote: 'В текущей сборке Desktop выбор файлов и сохранение для этого инструмента отключены до безопасной потоковой обработки и записи.',
  },
  text: {
    title: 'Текст в файл',
    summary: 'Сохраняет введённый текст в отдельный документ выбранного формата.',
    purpose: 'Полезно, когда нужно быстро создать TXT, Markdown, HTML, JSON, CSV или XML без ручного создания документа.',
    steps: ['Введи или вставь текст.', 'Выбери формат.', 'При необходимости укажи имя файла.', 'Создай и сохрани документ.'],
    example: 'Например, сохранить фрагмент кода в TXT или список значений в CSV.',
    desktopNote: 'В текущей сборке Desktop создание и сохранение файлов отключены до безопасного Output Broker.',
  },
  archive: {
    title: 'Архиватор',
    summary: 'Собирает выбранные файлы и папки в ZIP-архив; также позволяет проверить существующий ZIP.',
    purpose: 'Используй, чтобы упаковать набор документов в один архив или проверить целостность уже существующего ZIP.',
    steps: ['Добавь файлы или выбери папку.', 'Проверь состав и порядок элементов.', 'Настрой метод сжатия.', 'Создай архив. Для существующего ZIP открой его и запусти проверку.'],
    example: 'Например, собрать проектные документы в один ZIP или проверить CRC32 уже полученного архива.',
    desktopNote: 'В текущей сборке Desktop просмотр ZIP, создание архива и извлечение временно отключены. Нынешний просмотрщик загружает весь архив в память; он вернётся после потокового нативного чтения, а запись и извлечение — после безопасного Output Broker.',
  },
  merge: {
    title: 'Объединение',
    summary: 'Собирает содержимое нескольких текстовых файлов в один документ в выбранном порядке.',
    purpose: 'Подходит для объединения заметок, логов, фрагментов кода и текстовых записей из ZIP.',
    steps: ['Добавь текстовые файлы или ZIP.', 'Проверь и измени порядок элементов.', 'Выбери кодировку и формат результата.', 'Создай общий документ.'],
    example: 'Например, объединить несколько журналов работы в один TXT-файл.',
    desktopNote: 'В текущей сборке Desktop объединение и сохранение результатов отключены до безопасной потоковой записи.',
  },
  hash: {
    title: 'Проверка SHA-256',
    summary: 'Вычисляет контрольную сумму файла — цифровой отпечаток его содержимого.',
    purpose: 'Нужна, чтобы проверить, что файл не изменился при копировании или совпадает с опубликованной контрольной суммой.',
    steps: ['В Desktop выбери файл через системный диалог.', 'Запусти вычисление SHA-256.', 'Скопируй полученный 64-символьный хеш и сравни его с доверенным значением.'],
    example: 'Если два файла имеют одинаковую SHA-256, это сильный практический признак совпадения содержимого.',
    desktopNote: 'Эта операция доступна в Windows Desktop: файл читается через защищённое разрешение, а путь не передаётся из интерфейса.',
  },
};

function element<K extends keyof HTMLElementTagNameMap>(tag: K, className?: string, text?: string): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

export function initToolHelp(): void {
  const tabs = document.querySelectorAll<HTMLButtonElement>('.tabs .tab[data-tab]');
  if (tabs.length === 0) return;

  const dialog = element('dialog', 'tool-help-dialog');
  dialog.id = 'toolHelpDialog';
  dialog.setAttribute('aria-labelledby', 'toolHelpTitle');
  dialog.setAttribute('aria-describedby', 'toolHelpSummary');
  const inner = element('div', 'tool-help-dialog-inner');
  const header = element('div', 'tool-help-dialog-header');
  const heading = element('h2');
  heading.id = 'toolHelpTitle';
  const close = element('button', 'secondary-button tool-help-close', '×');
  close.type = 'button';
  close.setAttribute('aria-label', 'Закрыть справку');
  close.addEventListener('click', () => {
    if (typeof dialog.close === 'function') dialog.close();
    else dialog.removeAttribute('open');
  });
  header.append(heading, close);
  const summary = element('p', 'tool-help-summary');
  summary.id = 'toolHelpSummary';
  const purposeTitle = element('h3', undefined, 'Для чего нужен');
  const purpose = element('p', 'tool-help-purpose');
  const stepsTitle = element('h3', undefined, 'Как пользоваться');
  const steps = element('ul', 'tool-help-steps');
  const exampleTitle = element('h3', undefined, 'Пример');
  const example = element('p', 'tool-help-example');
  const note = element('p', 'tool-help-note');
  note.hidden = true;
  inner.append(header, summary, purposeTitle, purpose, stepsTitle, steps, exampleTitle, example, note);
  dialog.append(inner);
  dialog.addEventListener('click', (event) => {
    if (event.target === dialog && typeof dialog.close === 'function') dialog.close();
  });
  document.body.append(dialog);

  for (const tab of tabs) {
    const key = tab.dataset['tab'] ?? '';
    const guide = GUIDES[key];
    if (!guide) continue;
    let item = tab.parentElement;
    if (!item?.classList.contains('tool-nav-item')) {
      const wrapper = element('div', 'tool-nav-item');
      wrapper.setAttribute('role', 'presentation');
      tab.before(wrapper);
      wrapper.append(tab);
      item = wrapper;
    }
    let button = item.querySelector<HTMLButtonElement>('.tool-help[data-tool-help]');
    if (!button) {
      button = element('button', 'tool-help', '?');
      button.type = 'button';
      item.append(button);
    } else {
      // The static template provides the visible control; bind behavior here.
      button.replaceChildren(document.createTextNode('?'));
    }
    button.dataset['toolHelp'] = key;
    button.setAttribute('aria-label', `Справка: ${guide.title}`);
    button.setAttribute('aria-haspopup', 'dialog');
    button.setAttribute('aria-controls', dialog.id);
    button.title = `Что делает инструмент «${guide.title}»`;
    button.addEventListener('click', () => {
      heading.textContent = guide.title;
      summary.textContent = guide.summary;
      purpose.textContent = guide.purpose;
      steps.replaceChildren(...guide.steps.map((step) => element('li', undefined, step)));
      example.textContent = guide.example;
      const desktopNote = isFileForgeDesktop() ? guide.desktopNote : undefined;
      note.hidden = !desktopNote;
      note.textContent = desktopNote ?? '';
      if (typeof dialog.showModal === 'function') dialog.showModal();
      else dialog.setAttribute('open', '');
      close.focus();
    });
  }
}
