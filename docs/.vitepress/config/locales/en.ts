import { editPattern } from '../repository'

export const en = {
  label: 'English',
  lang: 'en',
  description: 'Documentation for Milsi, a small interpreted general-purpose language with a Rust-like syntax.',
  themeConfig: {
    nav: [
      { text: 'Guide', link: '/', activeMatch: '^/(guide/|$)' },
      { text: 'Language', link: '/language/programs', activeMatch: '^/language/' },
      { text: 'Reference', link: '/reference/built-ins', activeMatch: '^/reference/' }
    ],
    sidebar: [
      {
        text: 'Get started',
        items: [
          { text: 'Introduction', link: '/' },
          { text: 'Installation', link: '/guide/installation' },
          { text: 'Quickstart', link: '/guide/quickstart' },
          { text: 'Editor support', link: '/guide/editor' }
        ]
      },
      {
        text: 'Language',
        items: [
          { text: 'Programs', link: '/language/programs' },
          { text: 'Variables', link: '/language/variables' },
          { text: 'Types', link: '/language/types' },
          { text: 'Operators', link: '/language/operators' },
          { text: 'Strings and printing', link: '/language/strings' },
          { text: 'Arrays', link: '/language/arrays' },
          { text: 'Control flow', link: '/language/control-flow' },
          { text: 'Functions', link: '/language/functions' },
          { text: 'Reading input', link: '/language/input' }
        ]
      },
      {
        text: 'Reference',
        items: [
          { text: 'Built-in functions', link: '/reference/built-ins' },
          { text: 'Command line', link: '/reference/cli' },
          { text: 'milsi.yaml', link: '/reference/manifest' },
          { text: 'Error messages', link: '/reference/errors' },
          { text: 'Installer options', link: '/reference/installers' },
          { text: 'Limits', link: '/reference/limits' }
        ]
      }
    ],
    outline: { level: [2, 3] as [number, number], label: 'On this page' },
    editLink: { pattern: editPattern, text: 'Edit this page' },
    languageSwitchLabel: 'Переключить на русский',
    repositoryLabel: 'Milsi on GitHub',
    notFound: {
      title: 'Page not found',
      quote: 'There is no page at this address. It may have moved.',
      linkText: 'Go to the introduction'
    }
  }
}
