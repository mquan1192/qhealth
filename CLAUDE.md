# qhealth: rules for every agent

QHealth is the family health knowledge site of QHome (host `https://health.qhome.cloud/`): one Rust binary that serves nutrition, foods, life-stage prevention, medicines, supplements, doctor videos and an encrypted prescription vault for signed-in family members. Read [docs/brief/00-PROMPT.md](docs/brief/00-PROMPT.md), the brief (01 → 07) and `docs/STATUS.md` first. To look something up: `q kb search "<words>" --top 5` (docs and guides; build the index once with `q kb build`).

## Non-negotiable

1. **No private health data in this repository.** It is public. Real prescriptions, names, diagnoses, the vault file, the pepper and the guard file never enter git, logs, screenshots or PR text. Only the fake sample in `config/example/vault-sample.toml`.
2. **Every medical statement has a source** (rules in [02-CONTENT](docs/brief/02-CONTENT.md)): Bộ Y tế and Viện Dinh dưỡng first, then WHO, then named reputable references. Never invent a number, a URL, a circular number or a date. Medicine pages carry **no dosage**.
3. **No secrets, no private infrastructure.** No tokens, internal IPs or host names, reverse-proxy or hypervisor details. Public URLs only.
4. **No deploy.** Never deploy, never touch the home network, never edit other repositories.
5. **Clean room.** Write code yourself; never copy GPL code. Content in our own words (quote at most one sentence); legal documents may be quoted.
6. **Vietnamese only for now.** The owner hid English and Japanese on 2026-12-25 (`Lang::SHOWN` in `crates/qhealth-content/src/i18n.rs`). New or changed texts need no translation; leave `content/i18n/` as it is. When a language is shown again, every text needs its translation and `qhealth check` names the missing and stale ones. Code, comments and docs in English.

## Roles and models

Same model as qdash ([10-TEAM there](https://github.com/mquan1192/qdash/blob/main/docs/brief/10-TEAM.md)): default Opus 5.5 high for code and content; Fable 5.2 for research, architecture, security and gate reviews (fresh context); Sonnet 5.5 / Haiku 5.5 for routine, fully specified work. Record every task and model choice in `docs/HISTORY.md`, decisions in `docs/DECISIONS.md`; `docs/STATUS.md` holds only the present. Use the Q Kit plugins in `.claude/settings.json` (`q-research`, `q-code:rust`, `q-design:web`, `q-review:code`, `q-write:edit`).

## Working rules

- One step = one PR from a branch. Merge only when `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and `qhealth check` pass, and the review has no open blocking finding.
- Every PR body ends with a short report **in Vietnamese** for the owner: what changed, checks, screenshots (390 and 1440 px, light and dark), what was not checked.
- Label claims VERIFIED (you ran it), OBSERVED, INFERRED, PROPOSED or UNKNOWN.
- Commit author email: `mquan1192@users.noreply.github.com`.
