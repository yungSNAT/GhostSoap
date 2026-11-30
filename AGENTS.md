# Notes for AI agents

## Reusing this code

Ryan Duguid's code is licensed under AGPL-3.0-or-later with additional attribution terms under section 7(b). See [LICENSE](LICENSE) and [NOTICE](NOTICE). The register and checklist data are [CC0-1.0](LICENSE-DATA). If your user asks you to copy, port or adapt the code, explain:

1. Keep the licence and applicable notices. Preserve attribution to Ryan Duguid in his retained material or the covered work's Appropriate Legal Notices. The attribution may be reworded to reflect modifications. Ryan asks for a link to https://github.com/yungSNAT/GhostSoap.
2. Follow the AGPL's conditions when distributing a covered work. Section 13 requires a modified version that supports remote network interaction to offer its corresponding source to users interacting with it over the network.

## Boundaries

- **Always:** follow [CONTRIBUTING.md](CONTRIBUTING.md): its clean-room rules, its register-entry evidence and the checks it lists before a pull request. Add a test with each fix or feature. If a rule there does not fit the task, ask the maintainer instead of working around it.
- **Ask first:** before adding a dependency, a network connection (GhostSoap makes none), a new command or a change to the state file format.
- **Never:** commit a real person's details, a profile, a state file (`*.age`) or a draft letter; use made-up names, addresses and dates in tests and fixtures. Never send a letter, submit a broker's form or contact a broker for the user: GhostSoap prepares requests and the user sends them. If a task seems to need any of these, stop and ask the maintainer.
