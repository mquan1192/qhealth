# D1 review: dishes and illnesses

- **Verdict: PASS WITH FIXES.** One blocker, six major and nine minor findings; the blocker and all major ones are fixed in the same PR.
- Date: 2026-12-30. Reviewer: fresh context, read-only. Fixes by the author.
- Scope: `fit.rs`, the filter and dish page, `loc-mon-theo-benh`, `tieu-duong-nen-an-gi`.
- The fixes were not checked by a second independent reader. No medical professional has read these pages.

| ID | Finding | Fix |
|---|---|---|
| B1 | Salt "within" for dishes whose salted yolk, salted butter or lạp xưởng is counted as a milder food | Such dishes are "not enough data"; test |
| M1 | The diabetes list held fried dough, buns and mooncake: oil lowers the share of carbohydrate | No fried dishes, no bread and cakes; the guide says very few dishes pass |
| M2 | "No offal, stock, shellfish, alcohol" printed above uncounted rice wine | Uncounted names are matched; anything unknown leaves the check open |
| M3 | Dry pulses compared with a limit for soaked ones | Must pass at 2.5 times the dry weight |
| M4 | Prepared parts were listed | Left out by tag and slug |
| M5 | Searches without accents lost words of the dish ("canh bi dao") | Only whole phrases next to the illness are dropped; tests |
| M6 | The wording suggested that guidelines rate single dishes | List, dish page and guide say the split is ours |

Minor ones fixed: estimates may also be too high, text for an empty list, examples in the guide, seasoning and fish species for gout, more of Decision 4031, sugar of sponge cake, food colouring, names of uncounted ingredients, this record.

Not verified by the reviewer: the page of Nghệ An hospital (150 g of meat, fish and pulses a day) could not be opened, and the number of Decision 4031 comes from the news of kcb.vn, as the PDF leaves it blank.
