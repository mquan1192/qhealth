# 06. Account and kept dishes

Plan approved by the owner on 2026-12-28: one QHome account (QId) for all QHome
sites, a switch for each person instead of shared passwords, and favourite
dishes on every device. Both parts are in version 0.1.14
(0.1.13 was never tagged: its library left people without a page while the sign-in service was down).

## Sign-in and kept dishes

- **Library.** `vendor/qid-client` does sign-in, sessions (in memory) and the
  checks with the sign-in service every ten minutes. It is copied, never edited
  here; `NGUON.txt` names the commit. This site is open by default: a person
  switched off for it cannot sign in, and still reads the public pages.
- **Settings** come from the environment (`deploy/README.md`), not from
  `health.toml`: an older release refuses unknown keys there, so a roll back
  would fail. No setting: no route, no script,
  no button, and the two parts below are closed.
- **Pages stay the same for everybody** and can be cached. `/auth/qid.js` asks
  who is there and marks `<html>`; CSS shows the buttons; `app.js` fills the
  hearts. Only `/mon-cua-toi`, `/api/me`, `/api/mon-yeu-thich` and the parts
  below depend on the person, and they are `no-store`.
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

## Medicines and prescriptions

| Section | Guest, or not switched on | Switched on |
|---|---|---|
| `/thuoc` | the four open medicines | all, with `app:health-thuoc` |
| `/don-thuoc` | closed | with `app:health-don`, then the PIN |

- `gate.rs` asks `user.may(…)` at every request. Not signed in: a page with the
  way to sign in, also while guest login is off. Not switched on: 403, with the
  account's email. Sign-in service down: 503, closed at once.
- Losing a permission takes effect within ten minutes.
- The PIN, the encryption of the vault and the limit of wrong PINs did not
  change: the PIN is a part of the key. A vault sealed for an older version opens.
- An open vault belongs to the account that opened it.
- Search and suggestions follow the same permission and send `private, no-store`.
- The two passwords, their page and their limits are gone.

## Checks

Router tests use a stand-in for the account (`gate::tests`, compiled only for
tests). Signing in for real is tried in a browser against the stand-in service of
the sign-in project, which is not in this repository.
