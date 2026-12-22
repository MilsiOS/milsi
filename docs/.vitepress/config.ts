import { defineConfig } from 'vitepress'

import { codeTheme } from './config/code-theme'
import { iconOnlyCopyButton } from './config/copy-button'
import { en } from './config/locales/en'
import { ru, ruSearch } from './config/locales/ru'
import { repository } from './config/repository'
import { version } from './config/version'
import milsi from './languages/milsi.json'
import output from './languages/output.json'

const base = '/milsi/'

export default defineConfig({
  base,
  title: 'Milsi',
  titleTemplate: ':title | Milsi',
  cleanUrls: true,
  appearance: 'force-light',
  sitemap: { hostname: `https://milsios.github.io${base}` },
  head: [
    ['link', { rel: 'icon', type: 'image/svg+xml', href: `${base}favicon.svg` }],
    ['meta', { name: 'color-scheme', content: 'light' }]
  ],
  markdown: {
    theme: codeTheme,
    languages: [milsi, output] as never,
    config: iconOnlyCopyButton
  },
  locales: { root: en, ru },
  themeConfig: {
    version,
    repository,
    siteTitle: 'milsi',
    search: {
      provider: 'local',
      options: { locales: { ru: { translations: ruSearch } } }
    }
  }
})
