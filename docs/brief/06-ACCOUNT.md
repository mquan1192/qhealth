# 06. Account and kept dishes

Plan approved by the owner on 2026-12-28: one QHome account (QId) for all QHome
sites, a switch for each person instead of shared passwords, and favourite
dishes on every device. It is built in two parts.

| Part | What | State |
|---|---|---|
| 1 | Sign-in, hearts on dishes, "Món của tôi". Both passwords and the PIN stay as they are. Off without settings | version 0.1.13 |
| 2 | Medicines and prescriptions by personal permission instead of the two passwords | waits for a `qid-client` that checks permissions of one section |

## Part 1

- **Library.** `vendor/qid-client` does sign-in, sessions (in memory) and the
  checks with the sign-in service every ten minutes. It is copied, never edited
  here; `NGUON.txt` names the commit. This site is open by default: a person
  switched off for it cannot sign in, and still reads the public pages.
- **Settings** come from the environment (`deploy/README.md`), not from
  `health.toml`: an older release refuses unknown keys there, so a roll back
  would fail. No setting: no route, no script, no button.
- **Pages stay the same for everybody** and can be cached. `/auth/qid.js` asks
  who is there and marks `<html>`; CSS shows the buttons; `app.js` fills the
  hearts. Only `/mon-cua-toi`, `/api/me` and `/api/mon-yeu-thich` depend on the
  person, and they are `no-store`.
- **Only dishes** (`/nau-an`, `/mon-an`) have a heart. Medicines, conditions and
  supplements have none and the server refuses them: the account holds no health
  data.
- **Files** (`saved.rs`): one JSON file for each person, named by the SHA-256 of
  the account id, with addresses and times only. Written beside and renamed. A
  file that cannot be read is an error, never replaced by an empty one. One copy
  each night, seven kept.
- **A guest who presses a heart** signs in, comes back to the same page, and the
  dish is kept. The dish waits in `sessionStorage`, not in the address, so a link
  from elsewhere cannot save one.
- **Writes** from another site, other QHome sites included, are refused.
- `QHEALTH_GUEST_LOGIN` is off until the owner opens sign-up.

## Part 2 (not built)

| Section | Guest, or not switched on | Switched on |
|---|---|---|
| `/thuoc` | the four open medicines | all, with `app:health-thuoc` |
| `/don-thuoc` | closed | with `app:health-don`, then the PIN |

- The PIN, the encryption of the vault and the limit of wrong PINs do not change:
  the PIN is a part of the key.
- Search and suggestions follow the same permission. Pages that depend on it send
  `private, no-store`.
- `QHEALTH_MEDICINE_PASSWORD`, `QHEALTH_VAULT_PASSWORD`, their page and their
  limits go away.
- Both sections offer a way to sign in even while guest login is off.
- Losing a permission takes effect within ten minutes.
