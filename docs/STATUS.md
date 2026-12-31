# qhealth status

Updated: 2026-12-31. Tasks done: [HISTORY.md](HISTORY.md). Why things are as they are: [DECISIONS.md](DECISIONS.md).

## Now

- Running at the owner's home: 0.1.12, since 2026-12-29.
- On main, waiting for its tag and the install: 0.1.14 (sign-in, kept dishes, medicines and prescriptions by personal permission; the fixes of the audit of 0.1.12, T-045; the second look at the dishes, T-046; Safari and Firefox, T-048; the diabetes guidance of 2026, T-049; dishes by illness, T-047). 0.1.13 was never tagged. The sign-in service has to be ready first, see `deploy/README.md`.

## Open

| What | Who | Note |
|---|---|---|
| Read the emergency page and the medicine pages | a medical professional, asked by the owner | Written from the listed sources, never read by one |
| Read the dish filter by illness and its limits (`/huong-dan/loc-mon-theo-benh`) | a medical professional, asked by the owner | The limits per dish are our own split |
| Try a real iPhone and a real Mac | owner | The engines of Safari and Firefox were tried on Linux on 2026-12-30 (T-048); the keyboard, the notch, long press on the picture and the screen lock need a phone |
| Sign-in with the real service | after 0.1.14 is installed | Tried with a stand-in service only |
| Vaccination schedule by age | next review | The 2026 guidance of Cục Phòng bệnh on the schedule was not found; the page shows Circular 52/2025 and says so |
| Tables by age of the 2026 nutrition recommendations | when published | See DECISIONS, 2026-12-30 |
| End of the number 115 | watch from 2027-05 | Planned for 2027-08-01 according to the press |
| Hypertension guideline, Decision 3192/QĐ-BYT of 2010 | next review | No replacement found on 2026-12-30 |

`qhealth check` names the guides whose review is overdue (180 days for `bo-y-te` and `khan-cap`, a year for the rest).
