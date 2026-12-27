// What all pages know: addresses, names and facts. Each fact has its source in VALIDATION.md or docs/lessons.md.
import { readFileSync } from 'node:fs'

const root = new URL('../../', import.meta.url)
export const repositoryFile = name => readFileSync(new URL(name, root), 'utf8')

const cargo = repositoryFile('Cargo.toml')
const setting = name => cargo.match(new RegExp(`^${name} = "(.*)"$`, 'm'))[1]

export const REPOSITORY = setting('repository')
export const VERSION = setting('version')
/** Where GitHub Pages serves the site until it has its own domain. */
export const DEFAULT_URL = 'https://samplexbro.github.io/oncebit/'
/** Set it to true with the first release. Before that nothing can be downloaded, and the pages say so. */
export const RELEASED = false

export const NAV = [['docs/', 'Docs'], ['agents/', 'Agents'], ['guides/', 'Guides'], ['compare/', 'Compare'], ['install/', 'Install']]

export const FOOTER = [
  ['Use it', [['install/', 'Install'], ['docs/', 'Manual'], ['docs/commands/', 'Commands'], ['docs/library/', 'For your own tool'], ['how-it-works/', 'How it works'], ['changelog/', 'Changelog']]],
  ['Agents', [['agents/claude-code/', 'Claude Code'], ['agents/codex/', 'Codex'], ['agents/cursor/', 'Cursor'], ['agents/gemini-cli/', 'Gemini CLI'], ['agents/github-copilot/', 'GitHub Copilot'], ['agents/mcp-server/', 'Any MCP client']]],
  ['Guides', [['guides/claude-code-keeps-making-the-same-mistake/', 'Claude Code repeats mistakes'], ['guides/claude-md-too-long/', 'CLAUDE.md is too long'], ['guides/agents-md-or-claude-md/', 'AGENTS.md or CLAUDE.md?'], ['guides/share-agent-memory-with-git/', 'Share agent memory with Git'], ['guides/lessons-md-to-triggers/', 'From lessons.md to triggers'], ['compare/', 'Compare'], ['faq/', 'Questions']]],
]

export const INSTALL = {
  brew: 'brew install sampleXbro/tap/oncebit',
  npm: 'npm install --global oncebit',
  sh: `curl -fsSL ${REPOSITORY}/releases/latest/download/install.sh | sh`,
  powershell: `irm ${REPOSITORY}/releases/latest/download/install.ps1 | iex`,
  scoop: `scoop install ${REPOSITORY}/releases/latest/download/oncebit.json`,
  cargo: `cargo install --locked --git ${REPOSITORY}`,
}
