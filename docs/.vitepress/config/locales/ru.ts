import { editPattern } from '../repository'

export const ru = {
  label: 'Русский',
  lang: 'ru',
  description: 'Документация Milsi — небольшого интерпретируемого языка общего назначения с синтаксисом, похожим на Rust.',
  themeConfig: {
    nav: [
      { text: 'Руководство', link: '/ru/', activeMatch: '^/ru/(guide/|$)' },
      { text: 'Язык', link: '/ru/language/programs', activeMatch: '^/ru/language/' },
      { text: 'Справочник', link: '/ru/reference/built-ins', activeMatch: '^/ru/reference/' }
    ],
    sidebar: [
      {
        text: 'Начало работы',
        items: [
          { text: 'Введение', link: '/ru/' },
          { text: 'Установка', link: '/ru/guide/installation' },
          { text: 'Быстрый старт', link: '/ru/guide/quickstart' },
          { text: 'Поддержка редакторов', link: '/ru/guide/editor' }
        ]
      },
      {
        text: 'Язык',
        items: [
          { text: 'Программы', link: '/ru/language/programs' },
          { text: 'Переменные', link: '/ru/language/variables' },
          { text: 'Типы', link: '/ru/language/types' },
          { text: 'Операторы', link: '/ru/language/operators' },
          { text: 'Строки и вывод', link: '/ru/language/strings' },
          { text: 'Массивы', link: '/ru/language/arrays' },
          { text: 'Условия и циклы', link: '/ru/language/control-flow' },
          { text: 'Функции', link: '/ru/language/functions' },
          { text: 'Чтение ввода', link: '/ru/language/input' }
        ]
      },
      {
        text: 'Справочник',
        items: [
          { text: 'Встроенные функции', link: '/ru/reference/built-ins' },
          { text: 'Командная строка', link: '/ru/reference/cli' },
          { text: 'milsi.yaml', link: '/ru/reference/manifest' },
          { text: 'Сообщения об ошибках', link: '/ru/reference/errors' },
          { text: 'Параметры установщика', link: '/ru/reference/installers' },
          { text: 'Ограничения', link: '/ru/reference/limits' }
        ]
      }
    ],
    outline: { level: [2, 3] as [number, number], label: 'На этой странице' },
    docFooter: { prev: 'Предыдущая страница', next: 'Следующая страница' },
    sidebarMenuLabel: 'Меню',
    returnToTopLabel: 'Наверх',
    skipToContentLabel: 'Перейти к тексту',
    editLink: { pattern: editPattern, text: 'Изменить эту страницу' },
    languageSwitchLabel: 'Switch to English',
    repositoryLabel: 'Milsi на GitHub',
    notFound: {
      title: 'Страница не найдена',
      quote: 'По этому адресу ничего нет. Возможно, страницу перенесли.',
      linkLabel: 'Перейти к введению',
      linkText: 'Перейти к введению'
    }
  }
}

export const ruSearch = {
  button: { buttonText: 'Поиск', buttonAriaLabel: 'Поиск' },
  modal: {
    displayDetails: 'Показать подробный список',
    resetButtonTitle: 'Очистить поиск',
    backButtonTitle: 'Закрыть поиск',
    noResultsText: 'Ничего не найдено для',
    footer: {
      selectText: 'открыть',
      selectKeyAriaLabel: 'Enter',
      navigateText: 'выбрать',
      navigateUpKeyAriaLabel: 'Стрелка вверх',
      navigateDownKeyAriaLabel: 'Стрелка вниз',
      closeText: 'закрыть',
      closeKeyAriaLabel: 'Escape'
    }
  }
}
