import type { MarkdownRenderer } from 'vitepress'

const defaultTitle = 'title="Copy Code"'

export function iconOnlyCopyButton(md: MarkdownRenderer) {
  const renderFence = md.renderer.rules.fence!
  md.renderer.rules.fence = (tokens, index, options, env, self) => {
    const label = env.relativePath.startsWith('ru/') ? 'Скопировать код' : 'Copy code'
    return renderFence(tokens, index, options, env, self).replace(defaultTitle, `aria-label="${label}"`)
  }
}
