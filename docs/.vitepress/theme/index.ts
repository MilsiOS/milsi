import type { Theme } from 'vitepress'
import DefaultTheme from 'vitepress/theme-without-fonts'

import '@fontsource-variable/onest'
import '@fontsource-variable/martian-mono/standard.css'
import './styles/tokens.css'
import './styles/layout.css'
import './styles/header.css'
import './styles/language-switch.css'
import './styles/navigation.css'
import './styles/article.css'
import './styles/code.css'
import './styles/copy-button.css'
import './styles/search.css'
import Layout from './Layout.vue'

export default {
  extends: DefaultTheme,
  Layout
} satisfies Theme
