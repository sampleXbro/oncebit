// The home page. The outputs in the terminal windows are real, from Oncebit 0.5.0.
// Each .stage is an empty place for a shape of the 3D scene, see scripts/scene/main.js.
import { codeBlock, terminal } from '../lib/code.mjs'
import { INSTALL, REPOSITORY } from '../lib/site.mjs'
import { agents, facts, install, questions, team, triggers } from './home-parts.mjs'

const RULE = 'Run npm run seed before npm test. Without it the zone table is empty and every price test fails with ZoneTableError.'

const FAILS = `$ npm test
✗ ZoneTableError: zone table is empty`

const SAVED = `$ oncebit add "${RULE}" \\
  --topic test-setup \\
  --topic-summary "What the tests need" \\
  --cmd "\\bnpm (run )?test\\b" \\
  --keyword ZoneTableError
✓ Added lesson: test-setup-run-npm-run-seed-before`

const BACK = `$ oncebit query --cmd "npm test"
› ${RULE}

$ npm run seed && npm test
✓ all tests pass`

export const stage = (shape, tone) => `<div class="stage" data-shape="${shape}" data-tone="${tone}"></div>`
const words = text => text.split(' ').map((word, i) => `<span class="word" style="--i:${i}"><span>${word}</span></span>`).join(' ')

const hero = site => `<section class="hero yellow" aria-labelledby="title"><div class="in">
<div class="say"><h1 id="title">${words('Your coding agent shouldn’t make the same mistake twice.')}</h1>
<p class="lead">Oncebit is a local memory for AI coding agents. It saves each fix as one short rule in your repository. When Claude Code, Codex, Cursor, Gemini CLI or GitHub Copilot comes back to that file, command or error, the rule comes back too.</p>
<p class="go"><a class="button" href="${site.base}install/">Install Oncebit</a> <a class="plain" href="${site.base}how-it-works/">See how it works</a></p>
<div class="quick"><p>${site.released ? 'macOS and Linux, with Homebrew' : 'Before the first release: build it with Rust'}</p>${codeBlock('sh', site.released ? INSTALL.brew : INSTALL.cargo)}</div></div>
${stage('logo', 'yellow')}
</div></section>`

const step = (shape, title, text, window, more = '') => `<div class="step">
<div class="say"><h3>${title}</h3><p>${text}</p>${window}${more}</div>
${stage(shape, 'ink')}</div>`

const story = `<section class="story ink" aria-labelledby="story"><div class="in">
<h2 id="story"><span class="row">One failure. One rule.</span> <span class="row">The next session knows.</span></h2>
${step('fail', 'Monday. A test fails.', 'Nothing in the project says why. Your agent has to find out by itself that a seed script must run first.', terminal('The first session', FAILS))}
${step('rule', 'The fix becomes one rule.', 'The agent saves what it learned, and when it matters: for this command, and for this error.', terminal('A minute later (shortened)', SAVED))}
${step('open', 'Tuesday. It asks first.', 'A new session in a fresh clone knows nothing about Monday. It asks Oncebit before the command, and the tests pass.', terminal('A new session', BACK),
    `<p class="proof">We gave this project to real agents. With Claude Code, both lessons were saved in both rounds, and <strong>4 of 4 new sessions</strong> used them. These are small tests, and <a href="${REPOSITORY}/blob/main/VALIDATION.md#sessions-with-real-agents">the notes also say what went wrong</a>.</p>`)}
</div></section>`

const limits = site => `<section class="limits white" aria-labelledby="limits"><div class="in">
<div class="top-row"><h2 id="limits">A lesson is advice, not a lock.</h2>
${stage('lock', 'white')}</div>
<div class="columns">
<p>Can a test or a lint rule catch the mistake? Then write that, because it catches the mistake every time. A lesson is for the rest: the seed script nobody mentions, the API with the odd date format, the reason why the obvious fix is wrong.</p>
<p>Oncebit never blocks your agent, never writes a rule on its own and never runs anything from a lesson. An agent can still ignore a rule. <a href="${site.base}compare/">See when to use what</a>.</p>
</div></div></section>`

const last = site => `<section class="last yellow" aria-labelledby="last"><div class="in">
<div class="say"><h2 id="last"><span class="row">Bitten today?</span> <span class="row">Write it down once.</span></h2>
<p class="go"><a class="button" href="${site.base}install/">Install Oncebit</a> <a class="plain" href="${REPOSITORY}">Look at the source on GitHub</a></p></div>
${stage('logo', 'yellow')}
</div></section>`

export const home = site => ({
  path: '', name: 'Oncebit', updated: '2026-12-27', dated: true, body: 'front',
  title: 'Stop AI coding agents from repeating mistakes | Oncebit',
  share: 'Your coding agent shouldn’t make the same mistake twice',
  description: 'Oncebit is a free local memory for AI coding agents. Each fix becomes one rule in your repo, and it comes back in Claude Code, Codex, Cursor and more.',
  html: [hero(site), story, triggers(RULE), facts, agents(site), team(site), limits(site), install(site), questions(site), last(site)].join('\n'),
})
