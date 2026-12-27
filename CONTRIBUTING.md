# Contributing to Oncebit

Thank you for your help. Bug reports, small fixes and better texts are all welcome. For a larger change please open an issue first, so nobody works in vain.

## Set up

You need Git, stable Rust 1.85 or newer, and Node.js 22 or newer for some of the tests. There is nothing to download, because the crate has no dependencies.

```sh
git clone https://github.com/sampleXbro/oncebit
cd oncebit
./scripts/check.sh
```

`check.sh` runs every check that works on your computer and says what it skipped. On Windows run it in Git Bash.

## Make a change

1. Read [AGENTS.md](AGENTS.md). It is short, for people and agents alike: where each part lives and what must not break.
2. Write a test that fails, then the code.
3. Run `./scripts/check.sh`.
4. Add a line to [CHANGELOG.md](CHANGELOG.md) if a user can see the change, and update the page that describes it.
5. Open a pull request against `main`. The check **All checks** must be green. It runs on macOS, Linux and Windows, with Intel and ARM processors.

Some rules save you a second round:

- **Projects must keep working.** A command, an option, an exit code or a file that a release has is never dropped. A change of one of them needs a [decision](docs/decisions.md).
- **Oncebit knows no other program.** It must work alone, so nothing in the code, the texts or the tests may depend on a host program ([decision 31](docs/decisions.md#31-oncebit-stands-alone-27-december-2026)).
- No new dependency and no `unsafe`.
- Source files have at most 200 lines. Keep the style of the file: the code is not formatted by rustfmt, so please do not run it over whole files.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org), for example `fix(hook): keep the order of equal rules`.

Your contribution is published under the [MIT License](LICENSE).

## Report a bug

Open an [issue](https://github.com/sampleXbro/oncebit/issues) with the output of `oncebit --version`, your system, what you did and what you expected. Lessons may hold private details of your project, so please shorten them. For a security problem see [SECURITY.md](SECURITY.md).
