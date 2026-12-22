import { readFileSync } from 'node:fs'

const manifest = readFileSync(new URL('../../../Cargo.toml', import.meta.url), 'utf8')
const match = manifest.match(/^version = "([^"]+)"/m)

if (!match) {
  throw new Error('Cargo.toml has no package version')
}

export const version = match[1]
