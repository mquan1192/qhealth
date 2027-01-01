# qhealth status

Updated: 2027-01-01. Tasks done: [HISTORY.md](HISTORY.md). Why things are as they are: [DECISIONS.md](DECISIONS.md).

## Now

- Running at the owner's home: 0.1.16, since 2027-01-01 (reported by the operator).
- Merged, to be installed when the owner calls: 0.1.17, the shared header and sign-in without the flash of the sign-in page (T-053). The install sets `QHEALTH_GUEST_LOGIN=1`.

## Open

| What | Who | Note |
|---|---|---|
| Read the emergency page and the medicine pages | a medical professional, asked by the owner | Written from the listed sources, never read by one |
| Read the dish filter by illness and its limits (`/huong-dan/loc-mon-theo-benh`) | a medical professional, asked by the owner | The limits per dish are our own split |
| Try a real iPhone and a real Mac | owner | The engines of Safari and Firefox were tried on Linux on 2026-12-30 (T-048); the keyboard, the notch, long press on the picture and the screen lock need a phone |
| Sign-in with the real service | owner | The medicines were opened with a real account on 2026-12-31 (reported); the prescriptions (the server has no vault file yet), kept dishes on two devices and an account without permission are still to try |
| Vaccination schedule by age | next review | The 2026 guidance of Cục Phòng bệnh on the schedule was not found; the page shows Circular 52/2025 and says so |
| Tables by age of the 2026 nutrition recommendations | when published | See DECISIONS, 2026-12-30 |
| End of the number 115 | watch from 2027-05 | Planned for 2027-08-01 according to the press |
| Hypertension guideline, Decision 3192/QĐ-BYT of 2010 | next review | No replacement found on 2026-12-30 |

`qhealth check` names the guides whose review is overdue (180 days for `bo-y-te` and `khan-cap`, a year for the rest).
