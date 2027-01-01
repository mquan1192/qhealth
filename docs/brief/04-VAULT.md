# 04. The prescription vault (`/don-thuoc`)

Goal: the family's sample prescriptions, readable from any device by signing in, without the data ever being public.

Until 0.1.15 a 6-digit PIN came after the sign-in. The owner dropped it on 2027-01-01: signing in is enough. The switch `app:health-don` stays, so signing in opens the page only to people the owner switched on.

## Threats and answers

| Threat | Answer |
|---|---|
| The public repository leaks data | Real data never enters git. The repo has only `config/example/vault-sample.toml` (fake). `.gitignore` blocks `*.qhv`, `vault-plain*.toml`, `/data/`. |
| A stranger opens the page | Sign-in with the QHome account and the switch `app:health-don`, asked at every view (`gate.rs`). Sign-in not set up, or the service down: closed. A switch that is turned off counts within ten minutes. |
| The vault file is stolen (backup, disk) | Key = HKDF-SHA256 of the **pepper**, 32 random bytes in a file outside the data directory and its backups. Without it the file cannot be read or guessed. XChaCha20-Poly1305; the header is authenticated (AAD). |
| The file **and** the pepper are stolen | The vault is open. The PIN did not change much here: 1,000,000 PINs can be tried offline. Keep the two in different backups. |
| Somebody uses a family member's account, or a device that is signed in | The vault is open to them: this is what was given up with the PIN. The Google account behind the sign-in needs two-step verification, the phone a screen lock. The owner can turn the switch off. |
| Prescriptions left on an unattended screen | The page script removes them after the idle time (`idle_minutes`, 10) without a touch, key or scroll; it reads the clock again when the page comes back from sleep. "Xem lại" asks the server again. Without script the page stays as it is. |
| The next person in the same browser | "Đăng xuất" is in the account panel of the header (on the page without JavaScript). A page brought back by the "back" button is hidden and asked for again. |
| Caching and indexing | `Cache-Control: private, no-store`, `X-Robots-Tag: noindex`, `robots.txt` disallows `/don-thuoc`. |
| Logs | Only the kind of an error; never decrypted text, never who looked. |

## Operator workflow (on the server, or a trusted machine with the same pepper)

```sh
qhealth vault pepper --out /etc/qhome/health.env --env          # only if the server has none; never in backups of the vault
cp config/example/vault-sample.toml /dev/shm/don.toml           # memory, not disk; edit with the real data
qhealth vault seal --in /dev/shm/don.toml --out /dev/shm/vault.qhv --pepper /etc/qhome/health.env
install -m 0600 -o health -g health /dev/shm/vault.qhv /var/lib/health/vault.qhv
rm /dev/shm/don.toml /dev/shm/vault.qhv
qhealth vault open --in /var/lib/health/vault.qhv --pepper /etc/qhome/health.env --out /dev/shm/don.toml   # to edit later
```

- The file is read at every view: a new one needs no restart. It must belong to the user `health`.
- `vault open` writes to a **new** file (0600) and never prints the prescriptions.
- A vault made with a PIN (file version 1, up to 0.1.15) is refused, and the log says so. Open it with the older program and seal it again. An older program refuses a new file in the same way, so after a roll back `/don-thuoc` stays closed until the vault is sealed again with that version.

## Law (RQ-02 § 3)

Health status is sensitive personal data under Law 91/2025/QH15 and Decree 356/2025/NĐ-CP (in force 1/1/2026). Store only what is needed (no ID or insurance numbers), get each adult's consent (a parent's for a child), and give each person a way to see, correct and delete their records. Everybody with the switch sees the prescriptions of the whole family. The vault is a record of past prescriptions, not a template for self-treatment.
