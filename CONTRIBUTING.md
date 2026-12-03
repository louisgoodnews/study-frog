# Contributing

Thank you for working on this project. The rules are in [docs/rules/](docs/rules/README.md). Read
[principles.md](docs/rules/principles.md) first, since its ten principles override the others.

## Getting set up

- Install the toolchain named in `rust-toolchain.toml`. `rustup` installs it automatically.
- Python 3 is needed for the planning, source and agent scripts. They use only the standard library.
  On Windows, `scripts/check.sh` uses `python` when `python3` is the Store stub; set `PYTHON` to override.
- Run `scripts/check.sh` once to confirm the checkout is healthy.

## Making a change

1. Find or create a planning item in `docs/planning/`. See [planning.md](docs/rules/planning.md).
2. Branch from the latest `main`: `<type>/<short-description>`. See [git.md](docs/rules/git.md).
3. Make the change, with tests and documentation as [testing.md](docs/rules/testing.md) and
   [documentation.md](docs/rules/documentation.md) require.
4. Run `python3 scripts/planning/planning.py generate` if you changed a planning item.
5. Run `scripts/check.sh`. It must pass.
6. Open a pull request. Describe what changed and why, and link the planning item.

## Decisions

If your change makes a decision that affects the project, record it in `docs/decisions/`. An
architectural decision also needs an ADR in `docs/adr/`. See [docs/decisions/README.md](docs/decisions/README.md).

## Working with AI agents

If you are an agent, start with [WELCOME.md](WELCOME.md). If you direct agents, see
[docs/agents/CONTRACT.md](docs/agents/CONTRACT.md) and [docs/prompts/](docs/prompts/README.md).
