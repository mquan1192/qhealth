# Installing QHealth on a QHome web host

This follows the QHome site contract. Site id `health`, host
`health.qhome.cloud`, public since 2026-12-22, listening on `127.0.0.1:8095`.
Medicines and prescriptions open only to people who are switched on (see
"Sign-in with the QHome account"). Nothing here is specific to one machine; the operator
keeps the real files.

## Layout

| Path | What | Owner, mode |
|---|---|---|
| `/opt/health/releases/<tag>/` | an unpacked release archive | root, read-only |
| `/opt/health/releases/<tag>/recipes/` | the recipe photos, read by the server; must stay beside the `qhealth` file of the same release (it does not start without them) | root, read-only |
| `/opt/health/current` | symlink to the running release | root |
| `/etc/qhome/health.toml` | configuration (from `config/qhealth.toml` in the archive) | root, 0644 |
| `/etc/qhome/health.env` | `QHEALTH_VAULT_PEPPER=<64 hex>`, the vault's server secret; the settings of "Sign-in with the QHome account" | root, 0600 |
| `/var/lib/health/vault.qhv` | the sealed prescription vault | health, 0600 |
| `/var/lib/health/accounts/` | dishes kept by signed-in people, and seven nightly copies | health, 0700 |

Keep `health.env` out of the backups that hold `vault.qhv`: whoever has both can
read the prescriptions. `vault-guard.json`, left from versions with a PIN, is not
used any more; keep it until no roll back to 0.1.15 is planned.

## First install

```sh
useradd --system --home-dir /var/lib/health --shell /usr/sbin/nologin health
tag=v0.1.2
mkdir -p /opt/health/releases/$tag
sha256sum -c SHA256SUMS                       # next to the downloaded archive
gh attestation verify qhealth-x86_64-linux.tar.gz --repo mquan1192/qhealth   # optional
tar -xzf qhealth-x86_64-linux.tar.gz -C /opt/health/releases/$tag --strip-components=1
ln -sfn /opt/health/releases/$tag /opt/health/current
install -m 0644 /opt/health/current/config/qhealth.toml /etc/qhome/health.toml
install -m 0644 /opt/health/current/deploy/qhealth.service /etc/systemd/system/
# The pepper, made once on a trusted machine and never replaced:
#   qhealth vault pepper --out health.env --env
install -m 0600 -o root -g root health.env /etc/qhome/health.env
# The vault (optional, may come later), sealed with the same pepper:
#   qhealth vault seal --in plain.toml --out vault.qhv --pepper health.env
systemctl daemon-reload && systemctl enable --now qhealth.service
install -m 0600 -o health -g health vault.qhv /var/lib/health/vault.qhv
curl -fsS http://127.0.0.1:8095/healthz      # ok
```

The vault file is read at every view, so replacing it needs no restart. Until it
is there, `/don-thuoc` says that there are no prescriptions. How to write and
change it: `docs/brief/04-VAULT.md`.

## Sign-in with the QHome account

Since 0.1.14 the medicines and the prescriptions open by personal permission; the
two passwords of older versions are gone. **Without the settings below both parts
stay closed for everybody**, the owner included, and nobody can keep dishes. All
other pages work without them.

| Part | Who gets in |
|---|---|
| `/thuoc` and its search results | people with the switch `app:health-thuoc`; paracetamol, ibuprofen, aspirin and oresol are open to everybody |
| `/don-thuoc` | people with the switch `app:health-don`; no PIN since 0.1.16 |
| "Món của tôi" | everybody who is signed in |

Before installing 0.1.14, in this order:

1. The sign-in service runs a version that has the client `health` and both
   switches, and its privacy page names the kept dishes.
2. Both switches are on for the people who need them.
3. The settings below are in `/etc/qhome/health.env`.

Keep `QHEALTH_MEDICINE_PASSWORD` and `QHEALTH_VAULT_PASSWORD` in that file until no
roll back to 0.1.12 is planned: this version does not read them, 0.1.12 needs them.

| Variable | What |
|---|---|
| `QID_CLIENT_ID`, `QID_CLIENT_SECRET` | the client of this site at `https://id.qhome.cloud` |
| `QID_REDIRECT_URL` | `<public_origin>/auth/callback`; the server does not start with another value |
| `QID_IDP_HINT` | id of the Google provider there; goes straight to Google |
| `QID_SILENT` | `off` stops the hidden frame that signs in who is signed in at another QHome site; the page then goes to the service and back. Missing is on |
| `QHEALTH_GUEST_LOGIN` | `1` shows "Đăng nhập" and the hearts to guests, as it should from 0.1.17 on; `0` or missing hides them. A signed-in person always sees the hearts |
| `QHEALTH_ACCOUNT_DIR` | optional, default `/var/lib/health/accounts` |

- The server needs outgoing HTTPS to `id.qhome.cloud` and the CA certificates of
  the system (`ca-certificates`).
- Turning a switch off takes effect within ten minutes. If the sign-in service is
  down, both parts close at once and every public page stays open, also for people
  who are signed in at another QHome site.
- Kept dishes: `accounts/saved/<hash>.json`, one file for each person, holding
  only addresses of dishes and times. No name, no email. A copy is made each
  night after 03:00 (Vietnam) in `accounts/backup/<date>/`, seven are kept. A
  person who erases the list is gone from the copies after seven nights.
- To restore: stop the service, copy the files of one night back to
  `accounts/saved/` (owner `health`, 0600), start it.
- Without the `QID_…` lines sign-in is off and both parts are closed. The files stay.

## Upgrade and roll back

```sh
# upgrade: unpack into releases/<new tag>, then
ln -sfn /opt/health/releases/<new tag> /opt/health/current && systemctl restart qhealth
# roll back: point the link at the previous tag
ln -sfn /opt/health/releases/<old tag> /opt/health/current && systemctl restart qhealth
```

From 0.1.16 back to 0.1.15 or older: keep `guard_file` in `health.toml` (older
versions need it), and expect `/don-thuoc` to stay closed, because they cannot read
the new vault file.

## Checks

- `GET /healthz` answers 200 `ok` once the content is loaded (the server
  listens only after that).
- The site sends its own CSP, HSTS, nosniff and Referrer-Policy headers.
- The server calls only the sign-in service, and only when sign-in is set up: no
  AI service, no analytics. Doctor videos load
  from YouTube only in the visitor's browser, after a click.
- Peak memory measured 2026-12-20: about 7 MB idle, 29 MB after serving every
  page. `MemoryMax=192M`.
  2026-12-25: 50 MB at most while a recipe picture is drawn (one at a time).
