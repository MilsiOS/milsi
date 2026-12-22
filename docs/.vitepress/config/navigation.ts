import type { DefaultTheme } from 'vitepress'

export const nav: DefaultTheme.NavItem[] = [
  { text: 'Guide', link: '/', activeMatch: '^/(guide/|$)' },
  { text: 'Language', link: '/language/programs', activeMatch: '^/language/' },
  { text: 'Reference', link: '/reference/built-ins', activeMatch: '^/reference/' }
]

export const sidebar: DefaultTheme.SidebarItem[] = [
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
]
