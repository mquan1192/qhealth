# Installing QHealth on a QHome web host

This follows the QHome site contract. Site id `health`, host
`qhealth.qhome.cloud`, public since 2026-12-22 except `/don-thuoc` (see
"Cloudflare Access"), listening on `127.0.0.1:8095`. Nothing here is specific to one machine; the operator
keeps the real files.

## Layout

| Path | What | Owner, mode |
|---|---|---|
| `/opt/health/releases/<tag>/` | an unpacked release archive | root, read-only |
| `/opt/health/current` | symlink to the running release | root |
| `/etc/qhome/health.toml` | configuration (from `config/qhealth.toml` in the archive) | root, 0644 |
| `/etc/qhome/health.env` | `QHEALTH_VAULT_PEPPER=<64 hex>`, the vault's server secret; `QHEALTH_MEDICINE_PASSWORD=<text>`, the password of `/thuoc` | root, 0600 |
| `/var/lib/health/vault.qhv` | the sealed prescription vault | health, 0600 |
| `/var/lib/health/vault-guard.json` | failure counter, written by the server | health, 0600 |

Keep `health.env` out of the backups that hold `vault.qhv`: the vault opens
only with both the PIN and the pepper.

## First install

```sh
useradd --system --home-dir /var/lib/health --shell /usr/sbin/nologin health
tag=v0.1.1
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

## The password of the medicine pages

`/thuoc` and its search results stay closed until a password is set, and ask
for it afterwards. To set or change it, as root (the text is not shown and
does not land in the shell history):

```sh
f=/etc/qhome/health.env
[ -e "$f" ] || install -m 0600 -o root -g root /dev/null "$f"
read -rsp 'Password: ' p; echo
sed -i '/^QHEALTH_MEDICINE_PASSWORD=/d' "$f"
printf 'QHEALTH_MEDICINE_PASSWORD=%s\n' "$p" >> "$f"; unset p
systemctl restart qhealth
```

Use letters and digits. A restart asks every visitor again. This is a light
lock for passers-by, not a protection for private data: use another number
than the PIN of the vault.

## Cloudflare Access

The site is public; only the prescription vault stays behind Access. One
self-hosted application with these three destinations (each covers the paths
below it):

- `qhealth.qhome.cloud/don-thuoc`
- `qhealth.qhome.cloud/en/don-thuoc`
- `qhealth.qhome.cloud/ja/don-thuoc`

They hold every route of the vault in `crates/qhealth/src/app.rs`: `GET
/don-thuoc` (the only one that shows prescriptions), `POST
/don-thuoc/mo-khoa`, `POST /don-thuoc/khoa`. No JSON endpoint returns vault
data. Create the application before the host name goes public.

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
- No call leaves the host: no AI service, no analytics. Doctor videos load
  from YouTube only in the visitor's browser, after a click.
- Peak memory measured 2026-12-20: about 7 MB idle, 29 MB after serving every
  page, 92 MB during an unlock (Argon2id uses 64 MiB). `MemoryMax=192M`.
