# Contributing

Thanks for helping build this. The project aims to be an ABP-style framework for Rust, so the best contributions
are focused, well-tested, and follow the patterns already in the repo.

## Ways to help

- **Pick a task from [`TODO.md`](./TODO.md).** Each unchecked item is a candidate. Check the issue tracker first.
- **Find issues labelled** `good first issue` (small, well-scoped) or `help wanted` (larger, up for grabs).
- **Report bugs or propose features** using the issue templates.
- **Improve docs.** Typos and unclear steps count.

## Before you start

For anything bigger than a small fix, **open an issue first** and describe the approach. This avoids duplicate
work and gives you a design check before you write code. Say which TODO item it covers.

## Workflow

1. Fork the repo and create a branch from `main`: `git checkout -b feat/short-description`.
2. Make your change. Keep each PR to one logical change.
3. Add or update tests for the behaviour you changed.
4. Run the full check locally:

   ```bash
   cargo fmt --all
   cargo clippy --all-targets --all-features -- -D warnings
   cargo test --all-targets
   ```

5. Update docs: `README.md` (if user-visible), `TODO.md` (tick the item), and `CHANGELOG` if one exists.
6. Open a pull request against `main` and fill in the PR template.

CI must pass before a PR is reviewed. A maintainer reviews every PR; expect questions and requested changes.

## Coding standards

- **Formatting:** `rustfmt` defaults. CI rejects unformatted code.
- **Lints:** clippy with `-D warnings`. Do not add `#[allow(...)]` without a comment explaining why.
- **Errors:** return `AppError` (or the module's error type). Do not `unwrap()` or `expect()` on request or config
  paths. Those are fine in tests.
- **Secrets:** never log passwords, tokens, or connection strings. Use the redaction helpers.
- **Security-sensitive code** (auth, tokens, passwords, tenancy): include tests for the failure cases too.
- **Migrations:** add a new migration file. Never edit one that has already been merged.
- **Public API:** changes to exported items need a note in the PR description, since library users depend on them.
- **Commits:** clear, present-tense messages (`add refresh token rotation`). Squash fixups before review.

## Module guidelines

Each ABP-style module lives in its own crate (once the workspace lands) and should:

- expose a `Module` implementation that registers its services, routes, and permissions;
- ship its own migrations;
- include integration tests that run against a real Postgres;
- document its public types.

## Tests

- **Unit tests** sit next to the code (`#[cfg(test)] mod tests`).
- **Integration tests** for HTTP behaviour should use a real database, not mocks, once the harness is in place.
- Tests must not depend on execution order or leave data behind.

## Code review

- Keep PRs small enough to review in one sitting.
- Respond to review comments in the thread. Mark a thread resolved only after the change is made or you have
  agreed with the reviewer.
- Reviewers may ask for a test, a doc update, or a smaller split. That is normal.

## Licensing

By contributing you agree that your contribution is licensed under the project's [MIT license](./LICENSE).

## Code of conduct

Be respectful and constructive. Assume good intent, critique code rather than people, and keep discussion focused on
the work. Report unacceptable behaviour to the maintainers.

## Security issues

Do not open a public issue for a vulnerability. See [`SECURITY.md`](./SECURITY.md).
