# Manual Tests: Status

## Book

`docs/mdbook`, the book whose `book.toml` is `docs/mdbook/book.toml`. Not the legacy book in `docs/`.

## Platforms

Windows.

## Features

- Status: `sshepherd status`.

## Test plan

- Status: one test, Report A Running Agent. `sshepherd status` reports a running agent that starts at boot.

## The existing pages

The pages under `docs/mdbook/src/manual-testing/` were written without following the mdbook skills.
Rewrite every one of them, and `docs/mdbook/src/SUMMARY.md`, to follow the skills.

Keep what the current `01-prepare-to-test/README.md` asks of the tester before the first test:
- the release build;
- the `sshepherd` alias;
- the agent running and starting at boot.

Put it where the skills say it belongs.

`docs/mdbook/book.toml` changes only where the mdbook skills require it.

## sshepherd's AGENTS.md

Its rule to show the exact change and wait for a yes before editing a file governs interactive sessions with the user.
This run is unattended, so that rule does not apply to it. Every other rule in it does.

## Deviations from the mdbook skills

None.
