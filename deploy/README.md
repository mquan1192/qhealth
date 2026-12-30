# Installing QHealth on a QHome web host

This follows the QHome site contract. Site id `health`, host
`health.qhome.cloud`, public since 2026-12-22, listening on `127.0.0.1:8095`.
Medicines and prescriptions ask for a password (see "The two passwords"). Nothing here is specific to one machine; the operator
keeps the real files.

## Layout

| Path | What | Owner, mode |
|---|---|---|
| `/opt/health/releases/<tag>/` | an unpacked release archive | root, read-only |
| `/opt/health/releases/<tag>/recipes/` | the recipe photos, read by the server; must stay beside the `qhealth` file of the same release (it does not start without them) | root, read-only |
| `/opt/health/current` | symlink to the running release | root |
| `/etc/qhome/health.toml` | configuration (from `config/qhealth.toml` in the archive) | root, 0644 |
| `/etc/qhome/health.env` | `QHEALTH_VAULT_PEPPER=<64 hex>`, the vault's server secret; `QHEALTH_MEDICINE_PASSWORD=<text>`, the password of `/thuoc`; `QHEALTH_VAULT_PASSWORD=<text>`, the password asked for before the PIN on `/don-thuoc`; the settings of "Sign-in with the QHome account" | root, 0600 |
| `/var/lib/health/vault.qhv` | the sealed prescription vault | health, 0600 |
| `/var/lib/health/vault-guard.json` | failure counter, written by the server | health, 0600 |
| `/var/lib/health/accounts/` | dishes kept by signed-in people, and seven nightly copies | health, 0700 |

Keep `health.env` out of the backups that hold `vault.qhv`: the vault opens
only with both the PIN and the pepper.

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
# The vault, sealed on a trusted machine with the same pepper:
#   qhealth vault seal --in plain.toml --out vault.qhv --pepper health.env
systemctl daemon-reload && systemctl enable --now qhealth.service
install -m 0600 -o health -g health vault.qhv /var/lib/health/vault.qhv
curl -fsS http://127.0.0.1:8095/healthz      # ok
```

The vault file is read on every unlock, so replacing it needs no restart.

## The two passwords

- `QHEALTH_MEDICINE_PASSWORD`: `/thuoc` and its search results. Four pages stay
  open without it: paracetamol, ibuprofen, aspirin and oresol.
- `QHEALTH_VAULT_PASSWORD`: `/don-thuoc`, asked for before the PIN.

A part stays closed until its password is set (the log says which one is
missing). To set or change one, as root (the text is not shown and does not
land in the shell history); put the name of the variable in the first line:

```sh
name=QHEALTH_VAULT_PASSWORD   # or QHEALTH_MEDICINE_PASSWORD
f=/etc/qhome/health.env
[ -e "$f" ] || install -m 0600 -o root -g root /dev/null "$f"
read -rsp 'Password: ' p; echo
sed -i "/^$name=/d" "$f"
printf '%s=%s\n' "$name" "$p" >> "$f"; unset p
systemctl restart qhealth
```

Use letters and digits. A restart asks every visitor again. Wrong passwords
are limited to 5 per address and 50 in all within 15 minutes, for each part;
the address is `CF-Connecting-IP`, believed only from a proxy on this machine.
Choose two different passwords, neither of them the PIN. The medicine password
is a light lock for passers-by. The vault password keeps strangers away from
the PIN form, so that they cannot lock the family out by guessing PINs; the
prescriptions themselves are protected by the PIN and the pepper.

## Sign-in with the QHome account

Off until the three settings below are in `/etc/qhome/health.env`; without them
the site behaves as before. With them, a signed-in person can keep dishes in
"Món của tôi" and find them on every device. The two passwords and the PIN do
not change: signing in opens neither medicines nor prescriptions.

| Variable | What |
|---|---|
| `QID_CLIENT_ID`, `QID_CLIENT_SECRET` | the client of this site at `https://id.qhome.cloud` |
| `QID_REDIRECT_URL` | `<public_origin>/auth/callback`; the server does not start with another value |
| `QID_IDP_HINT` | id of the Google provider there; goes straight to Google |
| `QHEALTH_GUEST_LOGIN` | `1` shows "Đăng nhập" and the hearts to guests; `0` or missing hides them. A signed-in person always sees the hearts |
| `QHEALTH_ACCOUNT_DIR` | optional, default `/var/lib/health/accounts` |

- The server needs outgoing HTTPS to `id.qhome.cloud` and the CA certificates of
  the system (`ca-certificates`).
- If the sign-in service is down, every public page stays open.
- Kept dishes: `accounts/saved/<hash>.json`, one file for each person, holding
  only addresses of dishes and times. No name, no email. A copy is made each
  night after 03:00 (Vietnam) in `accounts/backup/<date>/`, seven are kept. A
  person who erases the list is gone from the copies after seven nights.
- To restore: stop the service, copy the files of one night back to
  `accounts/saved/` (owner `health`, 0600), start it.
- To switch it off: remove the `QID_…` lines and restart. The files stay.

## Upgrade and roll back

```sh
# upgrade: unpack into releases/<new tag>, then
ln -sfn /opt/health/releases/<new tag> /opt/health/current && systemctl restart qhealth
# roll back: point the link at the previous tag
ln -sfn /opt/health/releases/<old tag> /opt/health/current && systemctl restart qhealth
```

## Checks

- `GET /healthz` answers 200 `ok` once the content is loaded (the server
  listens only after that).
- The site sends its own CSP, HSTS, nosniff and Referrer-Policy headers.
- The vault cookie is `__Host-qh_vault`: no `Domain`, `Secure`, `Path=/`.
- Wrong PINs are counted in the guard file for the whole site, so the limit
  does not depend on the client address.
- The server calls only the sign-in service, and only when sign-in is set up: no
  AI service, no analytics. Doctor videos load
  from YouTube only in the visitor's browser, after a click.
- Peak memory measured 2026-12-20: about 7 MB idle, 29 MB after serving every
  page, 92 MB during an unlock (Argon2id uses 64 MiB). `MemoryMax=192M`.
  2026-12-25: 50 MB at most while a recipe picture is drawn (one at a time).
