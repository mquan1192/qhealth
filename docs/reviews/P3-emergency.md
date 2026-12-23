# P3 notes: the emergency page and the blood pressure goals

- **Verdict: PASS WITH FIXES.** No blocker. Three major findings, fixed in the same PR.
- Date: 2026-12-23. Written by Opus 5.6 against the pages below. Read once in a fresh context (Fable 5.2, read-only, sources not opened again). **No medical professional and no medical translator has read them.**
- Scope: `content/guides/khan-cap.md`, the last part of `tang-huyet-ap-nen-an-gi.md`, in three languages.

## Which source backs what

| Part | Source |
|---|---|
| Stroke | CDC (signs, note the time, call, do not drive); St John Ambulance (nothing to eat or drink) |
| Chest pain | St John Ambulance |
| Not breathing | Decision 636/QĐ-BYT (hand position, 5–6 cm, 100–120 a minute, 30:2); Resuscitation Council UK (speakerphone, abnormal breathing, compressions without a break) |
| Choking | American Heart Association 2025 (5 and 5, babies); Mayo Clinic (pregnancy); St John Ambulance (see a doctor afterwards) |
| Seizures | St John Ambulance; Vinmec |
| Anaphylaxis | Circular 51/2017/TT-BYT; Resuscitation Council UK (adrenaline pen, sitting up) |
| Burns | WHO fact sheet |
| Poisoning | St John Ambulance; phone number from the page of Bach Mai Hospital, which gives no hours |
| Bleeding, drowning | Resuscitation Council UK; St John Ambulance (object in the wound); Vinmec (do not hold upside down) |
| Thoughts of self-harm | WHO questions and answers |
| Numbers 113 and 115 | Soha, a newspaper; the circular it reports on was not read |

## Findings of the review

| Severity | Finding | Fix |
|---|---|---|
| major | The 115 card came up for harmless questions (growth hormone, interview, emergency contraception, "blood pressure 115/75") | Such phrases listed in `OTHER`; the bare number no longer counts |
| major | Common urgent questions got no card ("bị nghẹn", "bị giật điện", "quá liều") | Added, with tests |
| major | English and Japanese did not say that 115 is the number in Vietnam | Said on the card, the button and the first block |
| minor | "tự tử" led to a page that says nothing about it | A short part from WHO |
| minor | After a reload the open vault counted its longest time from the start again | The server sends the seconds that are left |
| minor | Somebody alone with a choking person; an object stuck in a wound | Both added |
| minor | 50 wrong passwords close the form for everybody for 15 minutes | Accepted: rule 15a of the QHome contract; visitors who are in stay in |

## Our own wording, more cautious than the source

- Aspirin: St John Ambulance names a dose. The page gives none, sends the reader to the 115 operator and rules aspirin out in a suspected stroke or bleeding.
- Tourniquet: Resuscitation Council UK gives the steps. The page sends the reader to the operator.
- "Do not let them walk around" in chest pain, "do not wait for allergy tablets", "remember the time and amount" in poisoning, "keep the address where the family sees it", a small child with a burn should see a doctor.

## Blood pressure

Decision 5904/QĐ-BYT (2019) is for commune health stations and sets lower goals than Decision 3192/QĐ-BYT (2010). Both are shown. No text was found that repeals the 2010 one.

## Not checked

- The parts of Decision 636/QĐ-BYT on burns, bleeding and poisoning (only the part on resuscitation was read).
- Whether 115 is answered in every province during the change to 113.
