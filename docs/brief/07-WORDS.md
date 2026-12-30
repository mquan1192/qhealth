# 07. Words: one spelling for one thing

The site writes each of these one way. `crates/qhealth-content/tests/spelling.rs` reads the content, the templates and the interface texts and fails on the others. Search is not affected: it ignores tone placement, and other spellings live in `aliases` and `keywords`.

| Write | Not | Why |
|---|---|---|
| hóa, khóa, khỏe, hòa, xóa, hủy, tùy, thủy | hoá, khoá, khoẻ, hoà, xoá, huỷ, tuỳ, thuỷ | the tone mark goes on the first vowel when nothing follows; `quý`, `quỳ`, `hoàn`, `thoái` are not cases of this |
| virus | vi rút, vi-rút | the form most readers search |
| acid | axit | matches medicine labels |
| gút | gout | plain name; `gout` stays a search word |
| i-ốt | iod | what the salt bag says; the medicine keeps its name, Povidon iod |
| típ 1, típ 2 | type 2, tuýp 2, týp 2 | as Bộ Y tế prints it |
| vắc xin | vaccine, vắc-xin | as Bộ Y tế prints it |
| 115 hoặc 113 | 115 alone | the emergency number is changing; the numbers are in `emergency.rs`, write `{sos}` in interface texts |

Not checked, because the words are not ours: titles and publishers in `content/sources/`, video titles, `aliases`, `keywords`, `refs`, slugs, quotes between “ ” and `content/i18n/`.
