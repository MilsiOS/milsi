import type { ThemeRegistration } from 'shiki'

const palette = {
  text: '#f1f4fa',
  muted: '#99a3b8',
  keyword: '#ffa467',
  string: '#98e8b5',
  number: '#95c3ff',
  callable: '#d3beff',
  escape: '#ffd97d',
  error: '#ff9090'
}

const color = (foreground: string, scope: string[]) => ({ scope, settings: { foreground } })

export const codeTheme: ThemeRegistration = {
  name: 'milsi',
  type: 'dark',
  colors: { 'editor.foreground': palette.text, 'editor.background': '#00000000' },
  settings: [
    { settings: { foreground: palette.text } },
    color(palette.muted, ['comment', 'punctuation', 'keyword.operator', 'markup.quote']),
    color(palette.keyword, ['keyword', 'storage', 'markup.underline', 'support.function.builtin.shell']),
    color(palette.string, ['string', 'markup.inserted']),
    color(palette.number, ['constant', 'constant.numeric', 'constant.language']),
    color(palette.callable, ['entity.name.function', 'support.function', 'entity.name.tag', 'entity.name.command']),
    color(palette.escape, ['constant.character', 'constant.other.placeholder']),
    color(palette.error, ['invalid', 'markup.deleted'])
  ]
}
