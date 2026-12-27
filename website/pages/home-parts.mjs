// The middle of the home page.
import { YELLOW, logo, LOGO } from '../lib/brand.mjs'
import { codeBlock, terminal } from '../lib/code.mjs'
import { escape } from '../lib/html.mjs'
import { INSTALL, REPOSITORY } from '../lib/site.mjs'

const ERROR_RULE = 'Return an error object from src/zones, never throw. The checkout page shows a blank screen on a thrown error.'

export const triggers = seed => {
  const cases = [
    ['runs', 'npm test', '--cmd "npm test"', seed, 'It matches the command pattern of this rule.'],
    ['edits', 'src/zones/rates.js', '--file src/zones/rates.js', ERROR_RULE, 'It matches the file pattern of this rule.'],
    ['meets', 'ZoneTableError', '', seed, 'The rule names this error as a keyword.'],
    ['edits', 'README.md', '--file README.md', null, 'No rule fits, so Oncebit adds nothing and your agent keeps its context.'],
  ]
  return `<section class="when ink" aria-labelledby="when"><div class="in">
<div class="say"><h2 id="when">Rules come back when they fit, not all at once.</h2>
<p class="lead">A long rules file is read in every session, whether it helps or not. A lesson has triggers. Choose what the agent does next:</p>
<form class="try"><fieldset><legend class="hide">What the agent does next</legend>
${cases.map(([verb, what], i) => `<label><input type="radio" name="case" value="${i}"${i ? '' : ' checked'}><span>It ${verb} <code>${escape(what)}</code></span></label>`).join('\n')}
</fieldset></form></div>
<div class="show"><div class="answers">
${cases.map(([, , flag, rule, why], i) => `<div class="answer" data-case="${i}">${terminal(flag ? 'What Oncebit answers' : 'What the hook adds', `${flag ? `$ oncebit query ${flag}` : '# The command failed. The hook knows this error:'}\n${rule ? `› ${rule}` : '(no matches)'}`)}<p>${why}</p></div>`).join('\n')}
</div><div class="stage" data-shape="field" data-tone="ink"></div></div></div></section>`
}

const row = (name, value, kind = '') => `<div${kind && ` class="${kind}"`}><dt>${name}</dt><dd>${value}</dd></div>`

export const facts = `<section class="facts white" aria-labelledby="facts"><div class="in">
<div class="pack"><div class="stage" data-shape="rule" data-tone="white"></div><div class="box">
<div class="label"><p class="title">Oncebit Facts</p>
<dl>
${row('Serving size', '1 rule (about 90 tokens)', 'big')}
${row('Matching rules per edit', '5 at most', 'thick')}
${row('Check before an edit', '8 ms *')}
${row('Check before a command without rules', '3 ms *')}
${row('Program', '2.4 MB', 'thick')}
${row('Network connections', '0')}
${row('Model calls', '0')}
${row('Accounts', '0')}
${row('External libraries', '0')}
</dl>
<p>Not a significant source of lock-in. Rules are plain JSON in your repository.</p>
<p>* Median on an Apple laptop with 695 rules. <a href="${REPOSITORY}/blob/main/VALIDATION.md#how-long-an-agent-waits">How we measured</a></p></div>
<div class="side" aria-hidden="true"><svg aria-hidden="true" viewBox="${LOGO.box}">${logo('#fff', YELLOW)}</svg></div><div class="lid" aria-hidden="true"></div>
</div></div>
<div class="say"><h2 id="facts">Small on purpose.</h2>
<p class="lead">Your agent waits for every hook, so the check has to be short. And your code is yours, so Oncebit sends nothing anywhere.</p>
<ul>
<li><strong>Local.</strong> One small program written in Rust. No server in the background, no database, no key.</li>
<li><strong>Readable.</strong> Open the file, change it in a pull request, or delete it. No tool is needed to read a rule.</li>
<li><strong>Careful.</strong> Logs stay on your computer, and known secrets, paths and addresses are masked. You can switch the logs off.</li>
</ul></div></div></section>`

const AGENTS = [
  ['claude-code', 'Claude Code', 'Rules with each task, edit and command. After a failure the known rule, and a reminder to save a new one.'],
  ['codex', 'Codex', 'Rules with each task, edit and command. Its hooks do not learn that a command failed.'],
  ['cursor', 'Cursor', 'Now called Grok Build. Rules when a session starts. After a failure the known rule, and a reminder to save a new one.'],
  ['gemini-cli', 'Gemini CLI', 'Rules with each task. No reminder after a failure.'],
  ['github-copilot', 'GitHub Copilot', 'Rules at the start and with the first task. After a failure the known rule, and a reminder to save a new one.'],
]

export const agents = site => `<section class="agents white" aria-labelledby="agents"><div class="in">
<div class="say"><h2 id="agents"><span class="row">Keep the agent you use.</span> <span class="row">Keep the rules when you switch.</span></h2>
<p class="lead">All agents read the same file. A rule that Claude Code saved today helps Codex tomorrow.</p>
<ul class="names">
${AGENTS.map(([path, name, text], i) => `<li data-group="${i + 1}"><a href="${site.base}agents/${path}/">${name}</a><p>${text}</p></li>`).join('\n')}
</ul>
<p>In every agent, short instructions also tell it to ask for rules before it starts. Another tool? Use the <a href="${site.base}agents/mcp-server/">MCP server</a>.</p></div>
<div class="stage" data-shape="copies" data-tone="white"></div>
</div></section>`

const MERGE = `$ git merge ana
Auto-merging .oncebit/lessons.json

$ oncebit topics
error-handling  How modules report errors
pricing  Money
test-setup  What the tests need before they run`

export const team = site => `<section class="team yellow" aria-labelledby="team"><div class="in">
<h2 id="team"><span class="row">One person gets bitten.</span> <span class="row">The whole team learns.</span></h2>
<div class="stage" data-shape="merge" data-tone="yellow"></div>
<div class="columns"><div><p class="lead">The rules are part of the repository. They travel with <code>git push</code>, and you review them like code.</p>
<p>Two people often save a rule on the same day. Oncebit includes a merge driver. Set it up once in each clone, and both rules stay without a conflict in JSON. <a href="${site.base}guides/share-agent-memory-with-git/">Share agent memory with Git</a>.</p></div>
${terminal('Two branches, two new rules', MERGE)}</div>
</div></section>`

const command = (name, text) => `<div class="command"><p>${name}</p>${codeBlock('sh', text)}</div>`

const FIRST = `oncebit add "Fetch the tags before a release" \\
  --topic release --topic-summary "Releases" \\
  --cmd "npm version"`

export const install = site => `<section class="install white" aria-labelledby="install"><div class="in">
<h2 id="install">Install it, then teach it one thing.</h2>
<div class="stage" data-shape="line" data-tone="white"></div>
<ol class="steps">
<li><h3>Get the program</h3>
${site.released
    ? `${command('macOS and Linux, with Homebrew', INSTALL.brew)}${command('Windows, with Scoop', INSTALL.scoop)}${command('Every system, with Node.js', INSTALL.npm)}<p>There are also <a href="${site.base}install/">two scripts, pnpm, Yarn and Cargo</a>.</p>`
    : `<p>The first release is close. It brings ready programs for macOS, Linux and Windows, with Homebrew, Scoop and npm. Until then you can build Oncebit from source with Rust 1.85 or newer:</p>${command('Every system with Rust', INSTALL.cargo)}`}</li>
<li><h3>Connect your agent</h3>${command('In the top folder of the project', 'oncebit init')}<p>It finds the agents that the project uses and adds the hooks and a short text to their files. What you wrote stays. See what it does for <a href="${site.base}agents/claude-code/">Claude Code</a>, <a href="${site.base}agents/codex/">Codex</a>, <a href="${site.base}agents/cursor/">Cursor</a>, <a href="${site.base}agents/gemini-cli/">Gemini CLI</a> and <a href="${site.base}agents/github-copilot/">GitHub Copilot</a>.</p></li>
<li><h3>Save the first rule</h3>${command('Something you had to explain twice', FIRST)}<p>The next time <code>npm version</code> comes up, the rule comes back. The instructions also tell your agent to save new rules itself.</p></li>
</ol></div></section>`

const QUESTIONS = site => [
  ['How is this different from CLAUDE.md or AGENTS.md?', `Those files are read in every session, so they should stay short. Oncebit keeps the many small rules out of them and shows one when its file, command or word comes up. <a href="${site.base}guides/claude-md-too-long/">When to move a rule out of CLAUDE.md</a>.`],
  ['Claude Code already has auto memory. Why add this?', `Auto memory is good for your own notes. By default it lives in your home folder, so your team and other agents don’t see it. Lessons live in the repository, go through review and work in five agents. <a href="${site.base}compare/">Compare them</a>.`],
  ['Does the agent see the rule before it edits?', `If it follows the instructions, yes: it asks for the rules first. The hook is the safety net. In Claude Code a hook delivers the rule together with the result of that edit or command, so the agent reads it on its next step.`],
  ['What happens to rules that are out of date?', `<code>oncebit validate</code> names rules whose files are gone and shows the new name after a rename. You retire a rule with one command, and rules that never help move down.`],
  ['Does it send my code anywhere?', 'No. Oncebit has no network code, no account and no telemetry service. Your agent still talks to its own provider, as before.'],
]

export const questions = site => `<section class="questions white" aria-labelledby="questions"><div class="in">
<h2 id="questions">Fair questions</h2>
<div>${QUESTIONS(site).map(([question, answer]) => `<details><summary>${question}</summary><p>${answer}</p></details>`).join('\n')}
<p><a href="${site.base}faq/">More questions and answers</a></p></div></div></section>`
