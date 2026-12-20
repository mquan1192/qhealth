# RQ-03: Doctor YouTube channels for the QHealth video index

Status: research note, written 2026-12-19. Author: research worker. Language: English, Vietnamese titles kept as-is.

Label legend (as in the project rules): VERIFIED = I fetched the page and read it; OBSERVED = seen in a search result snippet or title only; INFERRED = my reasoning; UNKNOWN = could not be established.

## 0. Access limits met during this research (read first)

- VERIFIED: the channel page, /about page and the channel id were readable through the fetch tool (S1, S2).
- VERIFIED: the RSS feed `https://www.youtube.com/feeds/videos.xml?channel_id=UC79E6KatRfXbmdWVWGncsew` is **not readable** by the fetch tool (robots.txt disallow), and `curl` from the build container is refused by the agent proxy (HTTP 403, host not allowed). So I could not read the feed, the /videos list, upload dates, view counts or subscriber counts.
- VERIFIED: individual `watch?v=` pages were redirected to a Google "sorry" (rate-limit/captcha) page, so no video description was read.
- Consequence: the video catalogue in section 2 is built from **search-result titles only** (read status "title only"). **No upload dates are known**; the date column says "n/a". Do not treat the list as the channel's "latest" or "most popular" videos; I have no ordering information.
- The first step of implementation must therefore be to run the RSS fetch from a host that is allowed to reach YouTube (section 6) and replace this catalogue.

## 1. Bác sĩ Trần Văn Phúc channel

| Item | Finding | Status |
|---|---|---|
| Channel name | Bác sĩ Trần Văn Phúc Official | VERIFIED (S1) |
| Handle | @BacsiTranVanPhucOfficial | VERIFIED (S1) |
| Channel id | `UC79E6KatRfXbmdWVWGncsew` | VERIFIED (S1, S2) |
| RSS feed URL | `https://www.youtube.com/feeds/videos.xml?channel_id=UC79E6KatRfXbmdWVWGncsew` (linked from the channel page; not readable by me) | VERIFIED that it is linked; content UNKNOWN |
| Self-description | "Official information channel of Dr. Trần Văn Phúc, who works at Saint Paul Hospital in Hà Nội"; shares health knowledge and tells viewers to see doctors at hospitals for diagnosis and treatment | VERIFIED (S2) |
| Subscribers, total views, video count, join date | Not shown in the text I could read | UNKNOWN (date of check 2026-12-19) |
| Posting frequency | Cannot be measured without the feed. Titles carry series numbers ("Số 99", "Số 101", "Số 104", "Số 109", "Số 114", "Số 124"), which suggests a numbered series of at least ~25 episodes, but this says nothing about dates. | INFERRED, low confidence |

### Who the doctor is (independent sources)

- Dân trí (interview, URL date stamp 2025-10-16): Dr. Trần Văn Phúc works at Bệnh viện Đa khoa Saint Paul (Hà Nội); was named one of Vietnam's "10 thầy thuốc trẻ tiêu biểu" in 2014; trained first in digestive surgery, then urological surgery, later moved to diagnostic imaging; graduated from Hà Nội Medical University; has written health articles for Dân trí since the early 2000s. The article gives no exact degrees. VERIFIED that the article says this (S3).
- Báo Xây dựng (profile): BS. Trần Văn Phúc, born 1973, Hà Nội Medical University cohort 1993-1999, now at the High-Tech and Digestive Diseases Center of Saint Paul General Hospital; calls himself an X-ray / imaging doctor ("bác sĩ XQ hạng 3"); writes for newspapers since 2002; hosts the VTVcab 7 programme "Chuyện khó nói". VERIFIED that the article says this (S4). Note: the article's headline mentions a "tiến sĩ kinh tế", but that refers to a second person profiled in the same piece, not to Dr. Phúc.
- Not found: a medical licence number, a doctorate/specialist degree (CKI/CKII/ThS/TS) or a hospital staff-page listing. UNKNOWN. Do not print "TS" or "CKII" before his name in QHealth.
- Link between the YouTube channel and this doctor: rests on the channel's own About text. Neither news article I read mentions a YouTube channel. So channel ownership is **self-declared, not independently confirmed** (INFERRED: very likely, since the channel uses his name, the hospital and the series hashtag, but UNKNOWN until checked against his hospital or Facebook page).

### Lookalike channels (impersonation / re-upload risk)

Search results show other channels using the same name: `@BSTranVanPhuc73` ("BSTranvanphuc73", its page text also says it is run by Dr. Trần Văn Phúc and carries a "for reference only" disclaimer; VERIFIED text, relation to the official channel UNKNOWN), `UCZVL_PLcvRxow7-Za03o11A` ("BS Trần Phúc", OBSERVED title only, owner UNKNOWN) and `UCb8sH3pbQDiI5trJFE4zL0g` ("DR. TRAN - HỎI ĐÁP Y HỌC", OBSERVED title only, probably a different doctor). Several videos titled "Bác sĩ Phúc ..." appeared without the official hashtag; their uploader channel is UNKNOWN. QHealth must record the **uploader channel id** for every listed video and list only videos from channel ids on an owner-approved allow-list.

### Main topics (from titles only)

Micronutrient supplementation (calcium, magnesium, zinc, vitamin D, B3, B6 and a "7 basic micronutrients" series), hormones (HGH), cancer-causing substances and thyroid cancer, kidney testing, knee joint effusion, gut cleansing, correct water drinking, sleep and micronutrients, myth-busting ("thuốc bổ não", lemon juice), food and health. Dominant theme: micronutrients and supplements.

### Editorial caution on this channel (INFERRED, I did not watch any video)

The most visible theme is supplement dosing. His documented specialty is imaging, not nutrition or endocrinology (S3, S4). Before listing any supplement-dose video, QHealth should compare each claim with Bộ Y tế / Viện Dinh dưỡng Quốc gia reference intakes and label it "one doctor's opinion". Pure education videos (kidney test, joint effusion, cancer-causing agents, drinking water) are lower risk. Nothing here is a finding of wrongdoing.

## 2. Video catalogue

Rules applied: only videos whose title and id I saw in search results; no invention; no dates available (see section 0). Uploader attribution column: "official tag" = title carries `#BacsiTranVanPhucOfficial` (strong sign it is the official channel, still to be confirmed by id); "unverified" = uploader channel not seen. URL pattern `https://www.youtube.com/watch?v=<id>`.

| # | Title | URL | Date | Topic tags | Uploader | Read status |
|---|---|---|---|---|---|---|
| 1 | Thiếu Canxi \| #BacsiTranVanPhucOfficial | https://www.youtube.com/watch?v=WOUKie_9i38 | n/a | supplements, calcium, bone | official tag | title only |
| 2 | Ung thư tuyến giáp #BacsiTranVanPhucOfficial | https://www.youtube.com/watch?v=8HXSUShdMIA | n/a | cancer, thyroid | official tag | title only |
| 3 | Trò chuyện với Bác sĩ Trần Văn Phúc \| #BacsiTranVanPhucOfficial | https://www.youtube.com/watch?v=iBBm8xIn6J4 | n/a | general, interview | official tag | title only |
| 4 | Uống nước đúng cách #BacsiTranVanPhucOfficial | https://www.youtube.com/watch?v=Z6KdKyVze40 | n/a | nutrition, hydration | official tag | title only |
| 5 | CHẤT GÂY UNG THƯ #BacsiTranVanPhucOfficial | https://www.youtube.com/watch?v=NVp0xPeJb7Q | n/a | cancer prevention, nutrition | official tag | title only |
| 6 | Cảnh báo thiếu Magie #BacsiTranVanPhucOfficial | https://www.youtube.com/watch?v=tDGan-oGBHM | n/a | supplements, magnesium | official tag | title only |
| 7 | Số 124: Tràn dịch khớp gối #BacsiTranVanPhucOfficial | https://www.youtube.com/watch?v=v_xHmAzrym4 | n/a | joints, elderly, exercise | official tag | title only |
| 8 | XÉT NGHIỆM QUAN TRỌNG NHẤT ĐỂ BIẾT THẬN TỐT HAY KHÔNG? #BacsiTranVanPhucOfficial | https://www.youtube.com/watch?v=jDksz8YJeD8 | n/a | kidney, screening | official tag | title only |
| 9 | Số 114: Vitamin B3 - Điểm tựa cân bằng nội môi #BacsiTranVanPhucOfficial | https://www.youtube.com/watch?v=OGRBwN4Guhc | n/a | vitamins, supplements | official tag | title only |
| 10 | Làm sạch ruột #bacsitranvanphucofficial | https://www.youtube.com/watch?v=8aMwAF6nXnM | n/a | digestion, gut | official tag | title only |
| 11 | Cách bổ sung Magie chuẩn #BacsiTranVanPhuc | https://www.youtube.com/watch?v=sNCl5Ksg6U4 | n/a | supplements, magnesium | partial tag | title only |
| 12 | Sự thật về món quà sức khỏe mang tên "THUỐC BỔ NÃO" | https://www.youtube.com/watch?v=-W7pq4gqujE | n/a | supplements, brain, myth-busting | unverified | title only |
| 13 | Số 101: Ăn uống và Sức khoẻ: Bệnh từ Miệng mà vào | https://www.youtube.com/watch?v=H3etuuZNclA | n/a | nutrition, food safety | unverified | title only |
| 14 | Tìm hiểu bí quyết Sống khỏe và Sống lâu với bác sĩ Trần Văn Phúc | https://www.youtube.com/watch?v=rhS4YeH7cLc | n/a | longevity, general | unverified | title only |
| 15 | GIẢI MÃ LỜI ĐỒN: UỐNG NƯỚC CỐT CHANH CHỮA BÁCH BỆNH | https://www.youtube.com/watch?v=BK_Hx89Xh38 | n/a | nutrition, myth-busting | unverified | title only |
| 16 | GẶP NHAU CUỐI NĂM | https://www.youtube.com/watch?v=OuMy63SomTs | n/a | general (year-end talk) | unverified | title only |
| 17 | Hướng dẫn Bổ sung 7 vi chất cơ bản hiệu quả cùng bác sĩ Trần Văn Phúc | https://www.youtube.com/watch?v=PtkpJndBQiE | n/a | supplements, micronutrients | unverified | title only |
| 18 | Số 109: Vitamin b6 | https://www.youtube.com/watch?v=1tMUMkesEB4 | n/a | vitamins, supplements | unverified | title only |
| 19 | Số 104: Nội tiết tố HGH - Giám đốc điều hành của toàn bộ cơ thể | https://www.youtube.com/watch?v=rtkuzyFsI8c | n/a | hormones, elderly | unverified | title only |
| 20 | Bác sĩ Phúc hướng dẫn bổ sung Kẽm an toàn | https://www.youtube.com/watch?v=Q4d22Y44Eao | n/a | supplements, zinc | unverified | title only |
| 21 | Bác sĩ Phúc: Những điều không được quên khi bổ sung Canxi - Magie và các vi chất | https://www.youtube.com/watch?v=azM4n4GTgV8 | n/a | supplements, calcium, magnesium | unverified | title only |
| 22 | Hướng dẫn bạn: Bổ sung Canxi - Vi chất được mong đợi nhiều nhất | https://www.youtube.com/watch?v=4dW_jEnXyaI | n/a | supplements, calcium | unverified | title only |
| 23 | Vitamin D: Cách bổ sung và các yếu tố hiệp đồng - Tìm hiểu cùng bác sĩ Trần Văn Phúc | https://www.youtube.com/watch?v=iIbIbD0jrEg | n/a | vitamins, supplements | unverified | title only |
| 24 | Số 99: Bác sĩ Phúc chia sẻ với đồng nghiệp về Sử dụng vi chất thiết yếu | https://www.youtube.com/watch?v=V9pX8BXNB1Q | n/a | supplements, professional audience | unverified | title only |
| 25 | Bác sĩ Trần Văn Phúc tiết lộ cách bổ sung vi chất giúp NGỦ NGON, TRỊ MẤT NGỦ hiệu quả | https://www.youtube.com/watch?v=KJaOJFaBE7Q | n/a | sleep, supplements | unverified (clickbait-style title, see section 4) | title only |
| 26 | Bác sĩ Phúc giải đáp CÂU HỎI QUAN TRỌNG của khán giả về Canxi - Magie | https://www.youtube.com/watch?v=svkk5YiVcKY | n/a | supplements, Q and A | unverified | title only |

Also seen: playlist "Bệnh lí và các biện pháp phòng ngừa" (https://www.youtube.com/playlist?list=PLsrtmwr1o41F4YsJNQltSiXDd7UnSorRN), owner UNKNOWN, matched a search for this doctor; and "Người Cao Tuổi: 10 Thực Phẩm Nên Mua Mỗi Tuần Để Sống Thọ" (https://www.youtube.com/watch?v=lOO6UCKs3Gs), probably a different channel, not counted above. Only 26 videos were seen, not 40; I did not pad the list.

Topic coverage gap: none of the visible titles cover diabetes, blood pressure, children or exercise as a main subject. INFERRED only from a partial title sample.

## 3. Other Vietnamese doctor and hospital channels

"Verified" below means the channel's own About/header text was fetched and read on 2026-12-19; it does not mean I judged every video. Subscriber counts were not shown by the fetch tool for any channel (UNKNOWN).

| Channel | URL | Who | Why trustworthy | Topics |
|---|---|---|---|---|
| Vietnam Ministry of Health (Bộ Y tế) | https://www.youtube.com/channel/UCfUUVsaHvBCaSq44Xh-vx_g | Official channel of the Ministry of Health (own About text, VERIFIED S10) | Government source; policy, guidance, disease alerts | Public health policy, disease prevention, health services, COVID-19 era briefings |
| Trung tâm Truyền thông - GDSK Trung ương, Bộ Y tế | https://www.youtube.com/channel/UCvZjlWIrxsVP5wBbNfuowFA | Central Communication and Health Education Center under the Ministry (VERIFIED S11) | State health-education body | Health news, disease prevention advice from experts |
| Viện Dinh dưỡng Quốc gia | https://www.youtube.com/channel/UC-DNUlCDAz_9LTrxqot4BeQ | National Institute of Nutrition, set up 1980, under the Ministry (VERIFIED S12) | The national authority on Vietnamese nutrient needs, food composition and therapeutic nutrition; ideal source for the QHealth nutrition section | Nutrition by age group (e.g. Vietnamese food pyramid), child nutrition, diet for disease |
| Bệnh viện Bạch Mai | https://www.youtube.com/c/B%E1%BB%87nhVi%E1%BB%87nB%E1%BA%A1chMai1911 (id `UCouAEVtQeC8cmk1p8VBRXxQ`) | Name matches the Bạch Mai Hospital; the page text did not state who operates it (partly verified S13) | Major public tertiary hospital; confirm the account against the hospital website before approving | Hospital news, patient nutrition regimes, disease education (OBSERVED titles) |
| Bạch Mai Y học trực tuyến | https://www.youtube.com/@bachmaiyhoctructuyen (id `UCn0w51pHNPSy6ugY74haw1g`) | Content points to Bạch Mai's training and tele-consult centre, but the page does not name the operator (S14) | Professional e-learning plus some public education; mostly for clinicians | Critical care, internal medicine, clinical cases; some public education |
| Bệnh viện Nhi Trung ương | https://www.youtube.com/@benhviennhitrunguong | Channel name and text describe Vietnam's national paediatric hospital; operator not stated on the page (S15) | National paediatric referral hospital; confirm ownership via hospital website | Children's health, hospital introduction |
| Bệnh viện ĐKQT Vinmec | https://www.youtube.com/channel/UCuqtKp77ZbFRUFLq05-ddkw (handle @VinmecHospital) | Vinmec Healthcare System, a private network founded 2012 (VERIFIED S16) | Large accredited hospital group with a public medical-content library; private, so commercial promotion is possible (check each video) | Consultations by specialty, mother and child, oncology |
| Bệnh Viện Đa Khoa Tâm Anh | https://www.youtube.com/channel/UCpfNT4Shp-UJ8Dbzowm_YRQ (handle @benhviendakhoatamanh) | Tâm Anh hospital system (VERIFIED S17). Specialty sub-channels exist, e.g. "Tiêu hóa Tâm Anh" UCBcJbQO4ixFU_yxu4XK6R2A (OBSERVED title) | Named hospital doctors on screen; private hospital, promotional content mixed in | Digestive, orthopaedics, IVF, ENT, general |
| BỆNH VIỆN ĐA KHOA MEDLATEC | https://www.youtube.com/channel/UCOMskN2D_vfshrGgpL-o55Q | Medlatec hospital/lab group (OBSERVED title and search snippets only, not read) | Established lab and hospital chain; heavy marketing content, so filter | Testing, check-ups |
| V.Medical Channel | https://www.youtube.com/c/VMedicalChannel | Says content is updated by doctors and experts of large hospitals; no names (VERIFIED S18, claim not checked) | Weak: no named doctors on the page | General health tips |
| Bác sĩ tư vấn | https://www.youtube.com/c/BacsituvanVn | Content team of doctors and pharmacists, one named former GP, collaborators from named hospitals (VERIFIED S19) | Caution: its own description says it covers "health-protection products", i.e. likely product promotion. Put on a watch list, not the allow list | Health articles, products |

Named individual doctors with other credentials: the search showed a channel "Bác sĩ-Tiến sĩ Nguyễn Trọng Hưng" (https://www.youtube.com/channel/UCZN07gbIRDayBEbfxrwVR8A) as a title only; I could not verify credentials, so it is not recommended yet. A secondary roundup article (Điện máy xanh, "Top 5 kênh YouTube về chăm sóc sức khỏe đáng tin cậy", S20) exists, but I could not open it (robots), and a retailer's list is not a credential source anyway.

Recommendation: seed the allow-list with the three Ministry/Institute channels (Bộ Y tế, Trung tâm Truyền thông GDSK, Viện Dinh dưỡng Quốc gia), then Bạch Mai, Nhi Trung ương, Vinmec and Tâm Anh; list Dr. Phúc's channel as "individual doctor, opinion" with the cautions in section 1. The owner decides on the individual channel.

## 4. Quality rules: trustworthy vs advertising

A video is listable only if all "must" rules pass. Reviewer records the result in the catalogue entry (checked_by, checked_on).

Must:
1. **Identity**: the speaker is named on screen or in the description with a verifiable role (hospital page, news profile, or licence lookup where public). Anonymous "chuyên gia" fails.
2. **Uploader**: the uploader channel id is on the allow-list (anti-impersonation, anti-re-upload).
3. **Evidence**: claims match the Ministry of Health, Viện Dinh dưỡng QG, WHO or a named guideline; opinions not backed by guidelines are labelled as opinion or not listed.
4. **Scope**: the speaker talks within their field (an imaging doctor on supplement megadoses is a flag, section 1).
5. **No sales link**: no product, no discount code, no "inbox/Zalo to buy", no affiliate link in video, description or pinned comment.
6. **Disclaimer**: advises seeing a doctor; no personal dosing without a visit.

Red flags (any one means reject or manual review):
- Miracle or absolute words: "chữa khỏi hoàn toàn", "chữa bách bệnh", "100%", "không cần đi khám", "bác sĩ không muốn bạn biết".
- Fear plus product: alarmist title followed by a supplement ("thiếu X là nguy hiểm, dùng sản phẩm Y").
- Advice to stop prescribed medicine (insulin, antihypertensives, chemotherapy).
- Testimonial patients as proof; before/after images; claims of curing cancer, diabetes, kidney failure.
- Doctor image or name used by a third party in a product ad (deepfake or reused clip); a channel copying a doctor's name.
- Medical title not matching the person (fake "TS", "GS", "chuyên gia hàng đầu").
- Clickbait titles in capitals promising a result ("TRỊ MẤT NGỦ hiệu quả"), which need human review even when the doctor is real.
- Dosages far above the reference intake / upper limit without saying who may take them.
- Comments disabled, or description full of affiliate links.
- Very recent channel with many unrelated topics (health, finance, spirituality).

Legal context for advertising (UNKNOWN until read): Vietnamese advertising law (Luật Quảng cáo and Nghị định 181/2013/NĐ-CP, merged text in 2024) restricts what drug and supplement ads may say and who may appear in them. I found the documents in search (S21) but could not open them. A Vietnamese lawyer should confirm before QHealth publishes any product-related content. QHealth itself should not list ads at all.

## 5. Reuse and law

Not legal advice; the owner should have a lawyer confirm before launch.

**Embedding.** VERIFIED (S22): YouTube's support page describes the embedded player and the privacy-enhanced mode, and lets uploaders turn "Allow embedding" off. VERIFIED (S23, YouTube API required-minimum-functionality page): do not modify the player or put overlays over it; minimum 200x200 px (480x270 recommended for 16:9); do not trigger actions on mouse-over; the embed must send an HTTP Referer (a missing Referer gives "error 153" per S22). So embedding a public, embeddable video with the official iframe is allowed; downloading, re-hosting, or ripping audio is not (S24 forbids downloading or caching video content without YouTube approval). I could not read the Terms of Service page itself (robots), so the ToS conclusion rests on the Google developer and help pages, not the ToS text.

**Summarising.** The video's copyright stays with the creator. A short summary written in our own words is an ordinary editorial act, but (INFERRED, not a legal opinion) it must not follow the transcript's structure and wording, and must not reproduce long sections. Do not copy auto-generated captions. Vietnamese copyright law on quotation is UNKNOWN (not read). Safe practice: 2 to 4 sentences, original wording, always a link to the original, plus a note "summary by QHealth editors, not by the doctor".

**Attribution.** Show on every entry: video title as published, channel name and a link to the channel, upload date, "Source: YouTube", the QHealth review date and the label "summary by QHealth". S24 (YouTube developer policies, III.F.2) asks that pages showing YouTube content make the source clear; do not suggest the content is from QHealth or endorsed by the doctor. Add a visible statement that listing is not endorsement and that content is not a substitute for a doctor's visit.

**Stored data.** If we use the Data API, YouTube metadata such as channel counts may be stored for at most 30 days before refresh (S24). Titles from the RSS feed are not covered by that policy text I read, but to stay safe refresh at least every 30 days and remove a listing when the video disappears. Do not show our own invented like or view counts.

**Privacy.** Recommended: **click-to-load thumbnail** that loads nothing from Google until the visitor clicks, then replaces it with an iframe on `https://www.youtube-nocookie.com/embed/<id>`. Reasons: (1) no request to Google on page view, which fits a health site where watching a video about a disease is itself sensitive; (2) S22 says privacy-enhanced mode keeps views out of recommendations and uses non-personalised ads, but it does not state whether cookies are set, so the "no cookie" claim is not guaranteed; (3) a plain thumbnail needs us to host or hotlink the thumbnail image. Hotlinking `i.ytimg.com` also contacts Google, so use a locally cached copy only if the owner confirms that thumbnail caching is acceptable; otherwise show a text-only card with a play button. Keep the Referer header working (do not set `Referrer-Policy: no-referrer` on the page; use `strict-origin-when-cross-origin`), or the embed shows error 153. Add a one-line notice next to the play button: "Playing loads YouTube (Google)." Consent text for the privacy policy needs lawyer review (Vietnam's personal-data decree applies, content UNKNOWN to me).

## 6. How to keep the catalogue fresh

| | RSS feed per channel | YouTube Data API v3 |
|---|---|---|
| Key | None | Google Cloud project and API key |
| Content | Latest 15 videos per channel (S25, secondary source); title, link, published date | Full uploads list via the uploads playlist, descriptions, duration, tags |
| Cost | Free, no quota | Default 10,000 units per day; `playlistItems.list` and `videos.list` cost 1 unit each (VERIFIED S26) |
| Risk | Unofficial for scraping use; format could change; I could not read it from this environment | Official, documented; stored data must be refreshed within 30 days (S24) |

Recommendation: **RSS feed for the nightly or 6-hourly background job**, because the catalogue is hand-curated and small (a few channels), only new items matter, and no key or quota has to be kept secret in a public repository. In Rust: `reqwest` (rustls) plus a feed parser such as `feed-rs`, a per-channel ETag/If-Modified-Since cache, jittered schedule (once every 6 hours is plenty), and a hard rule that new items are saved as "pending review" and never auto-published (quality rules in section 4). Fall back to the Data API (`playlistItems.list` on the channel's uploads playlist, which is the channel id with `UC` replaced by `UU`; INFERRED convention, verify) only for the one-time backfill of older videos and for descriptions, which the feed does not give in full. Whatever job is chosen must run from a host that can reach YouTube; this session's proxy cannot.

## 7. Not verified, and sources

Not verified: upload dates; subscriber, view and video counts; posting rate; the identity link between the channel and the doctor beyond the channel's own text; descriptions and content of every video; correctness of any medical claim; Vietnamese advertising and copyright law text; whether the Medlatec, Nguyễn Trọng Hưng and Bạch Mai channel accounts are official.

| ID | URL | Publisher | Date | Read or snippet |
|---|---|---|---|---|
| S1 | https://www.youtube.com/@BacsiTranVanPhucOfficial | YouTube, the channel | fetched 2026-12-19 | read (header text only) |
| S2 | https://www.youtube.com/@BacsiTranVanPhucOfficial/about?cbrd=1 | YouTube, the channel | fetched 2026-12-19 | read |
| S3 | https://dantri.com.vn/thoi-su/bac-si-tran-van-phuc-un-tac-o-benh-vien-dang-so-hon-un-tac-giao-thong-20251016062142309.htm | Dân trí | 2025-10-16 (from URL) | read |
| S4 | https://baoxaydung.vn/khi-bac-si-tien-si-kinh-te-dam-me-viet-bao-192556392.htm | Báo Xây dựng | date not seen | read |
| S5 | https://www.youtube.com/@BSTranVanPhuc73 | YouTube, the channel | fetched 2026-12-19 | read (header text only) |
| S6 | https://www.youtube.com/feeds/videos.xml?channel_id=UC79E6KatRfXbmdWVWGncsew | YouTube | n/a | NOT readable (robots, proxy 403) |
| S7 | Web search result sets for video titles (queries on the doctor's name, hashtag, vi chất, ung thư, thận) | search engine | 2026-12-19 | snippet (titles and URLs only) |
| S8 | https://www.youtube.com/@BacsiTranVanPhucOfficial/videos | YouTube | 2026-12-19 | read, but shows no video list to the fetch tool |
| S9 | https://www.youtube.com/watch?v=-W7pq4gqujE and H3etuuZNclA, WOUKie_9i38 | YouTube | n/a | NOT readable (captcha/rate limit) |
| S10 | https://www.youtube.com/channel/UCfUUVsaHvBCaSq44Xh-vx_g | YouTube, Bộ Y tế | 2026-12-19 | read (header) |
| S11 | https://www.youtube.com/channel/UCvZjlWIrxsVP5wBbNfuowFA/posts | YouTube, TT Truyền thông GDSK TW | 2026-12-19 | read (header) |
| S12 | https://www.youtube.com/channel/UC-DNUlCDAz_9LTrxqot4BeQ | YouTube, Viện Dinh dưỡng QG | 2026-12-19 | read (header) |
| S13 | https://www.youtube.com/c/B%E1%BB%87nhVi%E1%BB%87nB%E1%BA%A1chMai1911 | YouTube, Bệnh viện Bạch Mai | 2026-12-19 | read (id only) |
| S14 | https://www.youtube.com/@bachmaiyhoctructuyen | YouTube | 2026-12-19 | read (header) |
| S15 | https://www.youtube.com/@benhviennhitrunguong | YouTube | 2026-12-19 | read (header) |
| S16 | https://www.youtube.com/channel/UCuqtKp77ZbFRUFLq05-ddkw/about | YouTube, Vinmec | 2026-12-19 | read |
| S17 | https://www.youtube.com/channel/UCpfNT4Shp-UJ8Dbzowm_YRQ | YouTube, Tâm Anh (stored copy dated 2026-09-29) | 2026-09-29 | read (header) |
| S18 | https://www.youtube.com/c/VMedicalChannel | YouTube | 2026-12-19 | read (header) |
| S19 | https://www.youtube.com/c/BacsituvanVn/videos | YouTube | 2026-12-19 | read (header) |
| S20 | https://www.dienmayxanh.com/kinh-nghiem-hay/top-kenh-youtube-ve-cham-soc-suc-khoe-dang-tin-1354113 | Điện máy xanh (retailer) | date not seen | snippet only (robots) |
| S21 | https://thuvienphapluat.vn/van-ban/Thuong-mai/Nghi-dinh-181-2013-ND-CP-huong-dan-Luat-quang-cao-213649.aspx | Thư viện pháp luật | 2013 (decree) | snippet only (fetch failed) |
| S22 | https://support.google.com/youtube/answer/171780 | Google / YouTube Help | stored copy 2026-12-18 | read |
| S23 | https://developers.google.com/youtube/terms/required-minimum-functionality | Google | stored copy 2026-12-19 | read |
| S24 | https://developers.google.com/youtube/terms/developer-policies | Google | stored copy 2026-12-18 | read |
| S25 | https://blog.gingerbeardman.com/2023/01/09/working-around-the-youtube-channel-rss-limit | personal blog (secondary) | 2023-01-09 | read; the 15-video limit is a secondary claim |
| S26 | https://developers.google.com/youtube/v3/determine_quota_cost | Google | stored copy 2026-12-19 | read |
| S27 | https://www.youtube.com/t/terms | YouTube Terms of Service | n/a | NOT readable (robots) |
| S28 | https://www.youtube.com/channel/UCOMskN2D_vfshrGgpL-o55Q ; .../UCZN07gbIRDayBEbfxrwVR8A ; .../UCZVL_PLcvRxow7-Za03o11A ; .../UCb8sH3pbQDiI5trJFE4zL0g ; .../UCBcJbQO4ixFU_yxu4XK6R2A | YouTube | n/a | snippet only |
