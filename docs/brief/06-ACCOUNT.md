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
- **Pages say nothing about the person** and the browser may keep them. `/auth/qid.js` asks
  who is there and marks `<html>`; CSS shows the buttons; `app.js` fills the
  hearts. Only `/mon-cua-toi`, `/api/me`, `/api/mon-yeu-thich` and the parts
  below depend on the person, and they are `no-store`.
- **Header** (the same on all QHome sites): a guest sees "Đăng nhập", on phones a
  person; who is signed in sees the first letter of the name, with a panel for
  the name, the email, "Món của tôi" and "Đăng xuất", which is nowhere else.
  Until `/api/me` answers the place is kept empty; the cookie `qid_sso` only
  decides how wide (`data-likely-in`) and proves nothing. Without JavaScript:
  a link to `/mon-cua-toi`, and "Đăng xuất" on the pages themselves.
- **Already signed in at another QHome site** (the cookie `qid_sso`): `/auth/qid.js`
  asks the sign-in service in a hidden frame and the page stays as it is, then
  sends `qid:change`; button and hearts follow that event. A page written for a
  guest (`data-guest-page`: the closed doors, `/mon-cua-toi`) is loaded again
  once. Should the service have no place for the frame, the page goes there and
  comes back, as before 0.1.17; should the frame be blocked, the visitor stays a
  guest and can press "Đăng nhập".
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
- `QHEALTH_GUEST_LOGIN=1` from 0.1.17 on (owner, 2027-01-01); off when it is missing.

## Medicines and prescriptions

| Section | Guest, or not switched on | Switched on |
|---|---|---|
| `/thuoc` | the four open medicines | all, with `app:health-thuoc` |
| `/don-thuoc` | closed | with `app:health-don` |

- `gate.rs` asks `user.may(…)` at every request. Not signed in: a page with the
  way to sign in, also while guest login is off. Not switched on: 403, with the
  account's email. Sign-in service down: 503, closed at once.
- Losing a permission takes effect within ten minutes.
- Since 0.1.16 the prescriptions need no PIN after that (owner, 2027-01-01); the
  encryption changed with it, see [04-VAULT](04-VAULT.md).
- Search and suggestions follow the same permission and send `private, no-store`.
- The two passwords, their page and their limits are gone.

## Checks

Router tests use a stand-in for the account (`gate::tests`, compiled only for
tests). Signing in for real is tried in a browser against the stand-in service of
the sign-in project, which is not in this repository.
