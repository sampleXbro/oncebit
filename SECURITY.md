# Security

## Report a problem

Please do not open a public issue. Use the private form: **[Report a vulnerability](https://github.com/sampleXbro/oncebit/security/advisories/new)**. Only the maintainers see it. Tell us the version, your system, the steps and what an attacker gains.

We publish the fix together with an advisory.

## Supported versions

Only the newest release gets fixes. An update needs no change in your projects.

## What Oncebit promises

- A cloned project may come from a stranger. Oncebit never runs text from a lesson, and writes nothing through a link that leads out of the Git checkout. A hostile pattern in a lesson cannot hang it.
- It uses no network and sends no data. Its logs stay on your computer and out of Git.
- A rule from a stranger is still text that your agent reads. Review `.oncebit/lessons.json` like code. Oncebit marks each recalled rule as content of the project, but it cannot judge whether a rule is good.

A way around one of the first two points is a vulnerability. The [manual](docs/lessons.md#safety) says more.

## Check what you install

The install scripts compare the SHA-256 of the archive with the list of the same release. This finds damaged files, but not a stolen release. The signed proof of origin does: `gh attestation verify FILE --repo sampleXbro/oncebit`. The npm packages have such a proof too, and `npm audit signatures` checks it.
