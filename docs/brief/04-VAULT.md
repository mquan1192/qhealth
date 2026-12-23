# 04. The prescription vault (`/don-thuoc`)

Goal: the family's sample prescriptions, readable from any device after entering a 6-digit PIN, without the data ever being public.

## Threats and answers

| Threat | Answer |
|---|---|
| The public repository leaks data | Real data never enters git. The repo has only `config/example/vault-sample.toml` (fake). `.gitignore` blocks `*.qhv`, `vault-plain*.toml`, `/data/`. |
| Someone guesses the PIN online (1,000,000 combinations) | One global, persistent counter (`guard_file`, re-read on every attempt): each attempt is written as a failure **before** the key derivation and cleared on success; 3 free failures, then locks of 1, 2, 4 … minutes up to 24 h; attempts run one at a time in their own task (a second concurrent attempt gets 429), so an aborted request is still counted and cannot pile up key derivations. About 15 guesses on day one, then about one a day. Tested in `guard::tests`. |
| The vault file is stolen (backup, disk) | Key = HKDF-SHA256(Argon2id(PIN, salt; 64 MiB, t=3), salt = **pepper**). The pepper is a 32-byte file outside the data directory and its backups: without it the file cannot be brute-forced offline. XChaCha20-Poly1305; the header is authenticated (AAD). |
| A stranger reaches the PIN form | A password first (`QHEALTH_VAULT_PASSWORD`, `gate.rs`): without its cookie neither the form nor a posted PIN is looked at, so strangers cannot use up the family's PIN attempts. Not set: the vault stays closed. |
| Prescriptions left on an unattended screen | The page script removes them from the page and ends the session after the idle time without a touch, key or scroll, and at the latest after the maximum; it reads the clock again when the page comes back from sleep. Without script the page reloads itself after the idle time. |
| Session theft | 256-bit random session id in memory only; cookie `__Host-qh_vault`, `HttpOnly`, `Secure`, `SameSite=Strict`; idle 10 min, max 30 min; "Khoá lại" ends it. |
| Cross-site form posts | `Sec-Fetch-Site: same-origin` or a matching `Origin` required on POST. |
| Caching and indexing | `Cache-Control: no-store`, `X-Robots-Tag: noindex`, `robots.txt` disallows `/don-thuoc`. |
| Lock-out by a guesser (denial of service) | Only somebody who knows the vault password can still do it; the operator runs `qhealth vault reset-guard`. `/don-thuoc`, `/en/don-thuoc` and `/ja/don-thuoc` go behind Cloudflare Access (operator side, owner decision 2026-12-20) so strangers never reach the form; see deploy/README.md. |

## Operator workflow (on a trusted machine)

```sh
qhealth vault pepper --out /etc/qhome/health.env --env          # once; chmod 600, never in backups of the vault
cp config/example/vault-sample.toml ~/vault-plain.toml          # edit with the real data
qhealth vault seal --in ~/vault-plain.toml --out vault.qhv --pepper /etc/qhome/health.env
shred -u ~/vault-plain.toml                                     # delete the plain copy
qhealth vault open --in vault.qhv --pepper /etc/qhome/health.env --out ~/vault-plain.toml   # to edit later (0600)
```

The PIN is asked on standard input without echo (or taken from `QHEALTH_PIN` for scripts; avoid setting it inline, it lands in shell history). Replacing `vault.qhv` on the server and `qhealth vault reset-guard` both take effect on the next attempt, without a restart. A broken guard file closes the vault only; public pages keep working.

## Law (RQ-02 § 3)

Health status is sensitive personal data under Law 91/2025/QH15 and Decree 356/2025/NĐ-CP (in force 1/1/2026). Store only what is needed (no ID or insurance numbers), get each adult's consent (a parent's for a child), and give each person a way to see, correct and delete their records. The vault is a record of past prescriptions, not a template for self-treatment.
