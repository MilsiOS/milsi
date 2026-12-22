import { defineConfig } from 'vitepress'

import { codeTheme } from './config/code-theme'
import { nav, sidebar } from './config/navigation'
import { version } from './config/version'
import milsi from './languages/milsi.json'
import output from './languages/output.json'

const base = '/milsi/'
const repository = 'https://github.com/MilsiOS/milsi'

export default defineConfig({
  base,
  lang: 'en',
  title: 'Milsi',
  titleTemplate: ':title | Milsi',
  description: 'Documentation for Milsi, a small scripting language with a Rust-like syntax.',
  cleanUrls: true,
  appearance: 'force-dark',
  sitemap: { hostname: `https://milsios.github.io${base}` },
  head: [
    ['link', { rel: 'icon', type: 'image/svg+xml', href: `${base}favicon.svg` }],
    ['meta', { name: 'color-scheme', content: 'dark' }]
  ],
  markdown: {
    theme: codeTheme,
    languages: [milsi, output] as never
  },
  themeConfig: {
    version,
    repository,
    siteTitle: 'milsi',
    nav,
    sidebar,
    outline: { level: [2, 3], label: 'On this page' },
    search: { provider: 'local' },
    notFound: {
      title: 'Page not found',
      quote: 'There is no page at this address. It may have moved.',
      linkText: 'Go to the introduction'
    },
    editLink: {
      pattern: `${repository}/edit/main/docs/:path`,
      text: 'Edit this page'
    }
  }
})
