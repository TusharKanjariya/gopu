# Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by
[SignPath Foundation](https://signpath.org/).

Gopu's Windows installer and the programs in it (`Gopu.exe`, `gopu-mcp.exe`) are signed once SignPath Foundation
accepts the project. Releases before that, up to 0.2.3, are unsigned; check those against `SHA256SUMS.txt` on the
release page.

## What gets signed

Only files built by this repository's [release workflow](.github/workflows/release.yml) on GitHub Actions, from a
tagged commit on `master`. Nothing built on a personal machine is signed, and no third-party binaries are signed under
this certificate.

## Team roles

| Role | Who |
|---|---|
| Committers and reviewers | [Tushar Kanjariya](https://github.com/TusharKanjariya) |
| Approvers (each signing request is approved by hand) | [Tushar Kanjariya](https://github.com/TusharKanjariya) |

Every change from outside the team goes through a reviewed pull request. All team members use multi-factor
authentication on GitHub and SignPath.

## Privacy

Gopu does not send any information to other networked systems unless the user asks it to, except where listed here:

- **Your model.** When you tap the Gopu key or ask a question, the text needed for it goes to the model provider you
  chose in Settings (Groq, OpenAI, Anthropic, OpenRouter), or to Ollama on your own PC. Nothing is sent otherwise.
- **Update check.** Once a day Gopu reads `latest.json` from this repository's GitHub releases to see if there is a
  new version. It sends nothing about you. Turn it off in Settings.

Memory, people pages, style rules and settings stay on your PC. There is no account and no analytics. See
[Privacy](README.md#privacy) for details.
