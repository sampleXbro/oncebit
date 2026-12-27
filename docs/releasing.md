# Release Oncebit

For the person who publishes. You push a tag, and [release.yml](../.github/workflows/release.yml) does the rest: it tests every system, builds the files, signs their origin, publishes them, updates Homebrew and gives the npm packages to npm.

## The names

Each name has one place per file, and `cargo test --test release_files` fails when two places differ.

| Name | Value | Where to change it |
| --- | --- | --- |
| Repository | `https://github.com/sampleXbro/oncebit` | `Cargo.toml`, `install.sh`, `install.ps1` and the documents. The Homebrew and Scoop templates take it from `Cargo.toml`. |
| Homebrew tap | `sampleXbro/homebrew-tap`, so people write `brew install sampleXbro/tap/oncebit` | `TAP` in `release.yml`, and the documents |
| npm packages | `oncebit`, and `@oncebit/<system>-<cpu>` for each of the six systems | `SCOPE` and `SYSTEMS` in `scripts/npm.mjs`, and the documents |
| Rust of the published programs | `RUST_VERSION` | `build.yml` |

| System | Target | Archive |
| --- | --- | --- |
| macOS, Apple chip | `aarch64-apple-darwin` | `.tar.gz` |
| macOS, Intel | `x86_64-apple-darwin` | `.tar.gz` |
| Linux, ARM | `aarch64-unknown-linux-musl` | `.tar.gz`, static |
| Linux, Intel or AMD | `x86_64-unknown-linux-musl` | `.tar.gz`, static |
| Windows, ARM | `aarch64-pc-windows-msvc` | `.zip`, static C runtime |
| Windows, Intel or AMD | `x86_64-pc-windows-msvc` | `.zip`, static C runtime |

A release has 15 files: these six archives, four Homebrew bottles, `install.sh`, `install.ps1`, `oncebit.rb`, `oncebit.json` and `SHA256SUMS`. The seven npm packages are made from the same archives and go only to npm.

## Before the first release

The license (MIT) and the rule for security fixes are decided, see [decisions 24 and 25](decisions.md#24-oncebit-is-free-software-under-the-mit-license-26-december-2026).

1. **Create the repository** `sampleXbro/oncebit` as a public one and push `main`. It must be public, because the signed proof of origin needs that on the free plans, and people download from it without an account.
2. **Create the tap** `sampleXbro/homebrew-tap`, also public, with a README and an empty `Formula/` folder. The name must start with `homebrew-`.
3. **Settings of the repository `oncebit`:**
   - *General > Releases:* **Enable release immutability**. Then nobody can swap a published file or move its tag. It counts only for later releases, so do it first.
   - *Advanced Security:* enable **Private vulnerability reporting**. `SECURITY.md` links to it.
   - *Rules > Rulesets, a branch ruleset for `main`:* require a pull request, require the status check **All checks**, block force pushes and deletions.
   - *Rules > Rulesets, a tag ruleset for `v*`:* restrict who creates, updates and deletes these tags to you.
4. **Create the token for the tap.** Your profile picture > *Settings > Developer settings > Fine-grained tokens*. Resource owner: `sampleXbro`. Repository access: only `homebrew-tap`. Repository permissions: **Contents: Read and write**, nothing else. Choose a date of expiry and note it. Save the token in `oncebit` under *Settings > Secrets and variables > Actions* as `HOMEBREW_TAP_TOKEN`. Without it a release still works, and you copy one file by hand.
5. **Take the names on npm.** Sign in on [npmjs.com](https://www.npmjs.com), look whether the name `oncebit` is free, and create the free organization `oncebit` for the names that start with `@oncebit/`. Switch on two-factor authentication. If one of the names is taken, choose another one before you publish anything: change `SCOPE` in `scripts/npm.mjs`, or the name of the package there and in the documents.
6. **Look at the first run of CI** on `main`. Before it nobody has run Oncebit on Linux, on Windows or on an Intel Mac, and nobody has run `install.ps1`, `brew style` and `brew audit`. Expect to fix something.
7. **Make a dry run:** *Actions > Release > Run workflow* on `main`. It builds and checks everything and publishes nothing. Download the artifacts `files` and `npm` and try them on your computer: `ONCEBIT_DIST=files node --test tests/release/npm.test.mjs`.

## Put the website online

The site is built from [website/](../website/README.md) by [website.yml](../.github/workflows/website.yml). You can do this before the first release: the pages say that the ready programs are not there yet.

1. **Settings > Pages > Source: GitHub Actions.** Then *Actions > Website > Run workflow*. The run after the first push fails until this is set. The site is now at `https://samplexbro.github.io/oncebit/`.
2. **Take an own domain, if you can.** On `samplexbro.github.io/oncebit/` search engines ignore our `robots.txt`, and Google shows the name and the icon of `samplexbro.github.io`. Buy a domain, set it under *Settings > Pages > Custom domain*, switch on **Enforce HTTPS**, and run the workflow again. All addresses follow by themselves. Do it early, because a later move costs places in the search results.
3. **Tell the search engines:** add the site in [Google Search Console](https://search.google.com/search-console) and in [Bing Webmaster Tools](https://www.bing.com/webmasters), and send in `sitemap.xml`.
4. **In the repository** set the website, a description and topics such as `claude-code`, `codex`, `cursor`, `mcp`, `ai-agents` and `agent-memory` (the wheel next to *About*). Under *Settings > General > Social preview* upload `website/public/og.png`.

## Make a release

1. Set `version` in `Cargo.toml` and run `cargo build`, so that `Cargo.lock` follows.
2. In [CHANGELOG.md](../CHANGELOG.md) replace `Unreleased` in the entry of this version with the date, for example `## [0.5.0] - 2027-01-15`. The entry becomes the text of the release.
3. Refresh [VALIDATION.md](../VALIDATION.md). Merge all this into `main` and wait for **All checks**.
4. Tag that commit and push the tag:

   ```sh
   git switch main && git pull
   sh scripts/release.sh check v0.5.0   # prints the version when tag, crate and changelog agree
   git tag -a v0.5.0 -m 'Oncebit 0.5.0'
   git push origin v0.5.0
   ```

5. Watch the run. The last jobs install the release on fresh computers like a user.
6. **Only the first time:** set `RELEASED` in `website/lib/site.mjs` to `true`. In the same change set `updated` in `website/content/install.md`, `website/content/faq.md` and `website/pages/home.mjs` to the day of the release. The website then shows the install commands.
7. Start the next version: a new entry `## [0.6.0] - Unreleased` with the first change that needs one.

## Publish on npm

npm can trust this workflow, so nobody has to keep a token. But it accepts that only for packages that exist. So there are two ways:

**The first version, by hand.** Wait until the release is out. Download the artifact `npm` of its run (`gh run download RUN --name npm --dir npm`). Then, with npm 11.5.1 or newer:

```sh
npm login
sh scripts/release.sh npm npm   # six packages with a program, then `oncebit`
```

If it stops half way, run it again: it skips what is out. Then try it: `npm install --global oncebit && oncebit --version`.

**All later versions, by the workflow.** Prepare this shortly before you push the next tag, because npm drops the setting when no release follows within two days:

1. Tell npm which workflow it can trust, for each of the seven packages. This needs npm 11.15 or newer and your second factor. Choose “skip for 5 minutes” when it asks:

   ```sh
   for name in oncebit @oncebit/darwin-arm64 @oncebit/darwin-x64 @oncebit/linux-arm64 @oncebit/linux-x64 @oncebit/win32-arm64 @oncebit/win32-x64; do
     npm trust github "$name" --repo sampleXbro/oncebit --file release.yml --allow-publish --yes; sleep 2
   done
   ```

2. In the repository set the variable `NPM_PUBLISH` to `true` under *Settings > Secrets and variables > Actions > Variables*. Without it the job prints a reminder and publishes nothing.
3. After that release, open *Settings > Publishing access* of each package and choose “Require two-factor authentication and disallow tokens”.

npm then also shows a signed proof that the packages come from this workflow.

## When a job fails

| Job | What to do |
| --- | --- |
| Tag, version and changelog | Nothing is published. Delete the tag (`git push --delete origin v0.5.0`), fix the cause on `main`, tag again. |
| Build, or files | The same. If only the runner had a problem, *Re-run failed jobs* is enough. |
| Homebrew on Intel | Homebrew wants to end its support for Intel Macs in September 2027. Then remove this row in `build.yml` and the line `big_sur:` in the formula template. |
| Sign, or publish | *Re-run failed jobs*. A half-made draft is replaced. A published release is never touched. |
| Publish on npm | The release is out. *Re-run failed jobs* skips the packages that are on npm already. An error 404 or 403 means that npm does not trust the workflow: look at step 1 of [Publish on npm](#publish-on-npm). |
| Update the Homebrew tap | The release is out. Check the token, then re-run the job. Or copy `oncebit.rb` from the release to `Formula/oncebit.rb` in the tap. |
| Install like a user | The release is out, and something is wrong with it. Find out what, then take it back. |

## Take a release back

You cannot change a published release, and its tag name can never be used again. Do this:

1. Make the last good version the newest one again: `gh release edit v0.4.9 --latest`. From then on `install.sh`, `install.ps1` and Scoop give that version.
2. Revert the last commit in the tap. On npm make the last good version the newest one: `npm dist-tag add oncebit@0.4.9 latest`, and warn about the bad one: `npm deprecate oncebit@0.5.0 "Broken, use 0.4.9"`.
3. Write at the top of the text of the bad release what is wrong with it. The text stays editable.
4. Fix the problem and release the next version. For a security problem publish an advisory too.

Delete a release only when its files are dangerous. People who fixed its version then get an error.

## Homebrew

[The formula](../packaging/homebrew/oncebit.rb.tmpl) offers the program in three forms:

- **Bottles** are what people get. `packaging/homebrew/try.sh` makes them from the archives. One macOS bottle serves every macOS from 11 on, because nothing in it depends on the version.
- **The archives** are the fallback. Homebrew handles an archive like a build and asks for current Command Line Tools, although nothing is compiled. On a Mac with older tools it stops. This is why there are bottles.
- **`--HEAD`** builds `main` with the Rust of Homebrew.

Try it on your computer with `sh scripts/package.sh && sh packaging/homebrew/try.sh dist`. It installs, tests, updates and removes the program in a tap of its own.

## Keep it healthy

- Dependabot proposes new versions of the pinned actions each month. `RUST_VERSION` in `build.yml`, the Alpine version, the TypeScript version in `ci.yml` and the names of the runners you raise by hand.
- The token of the tap expires. The job says so with a failed checkout.
- Not done yet: crates.io (`publish = false`), winget, a Scoop bucket, and certificates of Apple and Microsoft.
