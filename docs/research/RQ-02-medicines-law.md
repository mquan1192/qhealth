# RQ-02: Medicines, supplements and the law for a Vietnamese family health website

Research date: 2026-12-19. Scope: QHealth, a public Vietnamese health-knowledge site with a private PIN-locked area for the family's own prescriptions.

## 0. Method and how to read this file

- Query angles: (1) Vietnamese medicine references and lists, (2) prescription and non-prescription rules, (3) supplement regulation and advertising, (4) internet-content licensing, (5) personal-data law, (6) open international sources and their licences, (7) evidence summaries for supplements.
- Labels: **Fact [S#]** = stated by the source with that ID in section 6. **Assumption** = not confirmed by a source read in this session. **Recommendation** = our proposal. In tables, a cell with [S#] is a Fact.
- Reading caveat: every page was read through a fetch tool that returns a summary with short quotes, and long legal texts were cut at about 100,000 characters. Vietnamese strings in quotation marks are as that tool returned them. Check each against the official text (vbpl.vn, chinhphu.vn) before it is used as a legal quotation.
- This file is research, not legal advice. Section 5 lists what is not verified.

## 1. Authoritative sources for medicine information

### 1.1 Vietnam

**Dược thư Quốc gia Việt Nam (Vietnamese National Drug Formulary)**

- Fact [S1]: the latest edition found is the third, "Dược thư Quốc gia Việt Nam 2022", issued by Decision 3445/QĐ-BYT of the Ministry of Health, signed 23 December 2022.
- Fact [S1]: it holds 743 medicine monographs and 25 general-guidance monographs. Article 2 of the decision calls it "tài liệu chính thức của Bộ Y tế" for safe, rational and effective use of medicines.
- Fact [S1]: the page read shows no copyright notice for the formulary and does not name the publisher or the number of volumes.
- Fact [S11], [S12]: Vietnamese law names the formulary as a basis for drug information and for the content of drug advertising, next to the approved label and package insert and Ministry of Health guidance. If they conflict, the approved label and insert control (Decree 163/2025/NĐ-CP, Article 103.1) [S12].
- Assumption: the formulary is a published book whose copyright sits with the Ministry of Health or its compilers. Private sites reproduce it online, but that does not prove permission.
- Recommendation: use it as the main Vietnamese reference. Cite it, restate facts in our own words, and do not copy monographs. Ask the Ministry's formulary centre in writing before any bulk reuse.

**Cục Quản lý Dược (Drug Administration of Vietnam, DAV) registration lookup**

- Fact [S2]: the official lookup is `https://dichvucong.dav.gov.vn/congbothuoc/index`. Search is by medicine name, manufacturer, registrant or registration number.
- Fact [S2]: a result shows name, registration number (số đăng ký), dosage form, active ingredient, strength, registrant, manufacturer and the approved instructions and label (HDSD / mẫu nhãn).
- Recommendation: treat the approved insert from this lookup as the reference for any product-level statement, including prescription status. Link to the lookup; do not mirror the database.

**Non-prescription medicines (thuốc không kê đơn)**

- Fact [S3]: Circular 07/2017/TT-BYT (3 May 2017, in force from 1 July 2017) issued the list of non-prescription medicines and replaced Circular 23/2014/TT-BYT. Its Article 4 made the list the basis for classifying a medicine as prescription or non-prescription.
- Fact [S36], [S4]: Circular 12/2025/TT-BYT (16 May 2025) on registration of medicines set principles, criteria and methods for classifying non-prescription medicines at registration.
- Fact [S4]: a pharmacy site (updated 11 May 2026) states that the 07/2017 list content expired on 1 July 2025 when Circular 12/2025 took effect, and that the old list is still needed to look up medicines registered earlier.
- Fact [S5]: Circular 32/2026/TT-BYT (29 July 2026, in force from 1 October 2026) on registration of medicines replaces Circular 12/2025/TT-BYT.
- Fact [S6]: Article 1(1)(c) of Circular 32/2026 covers "nguyên tắc, tiêu chí phân loại thuốc không kê đơn". Article 15.3 classifies a generic by its originator product licensed in Vietnam, then by a reference country, then by a same-ingredient product registered in Vietnam, and otherwise by the expert council. No list appendix was seen in the part read.
- Fact [S10], [S12]: the Pharmacy Law (Article 79.2(a), 2016 wording) and Decree 163/2025 (Article 110.1(đ)) still refer to a "Danh mục thuốc không kê đơn".
- Assumption: today the status is decided per product (ingredient, strength, dosage form) at registration, and the fixed 2017 list is no longer the live source. The repeal clause was not read; see section 5.

**Prescription rules (kê đơn thuốc)**

- Fact [S7]: the current circular is 26/2025/TT-BYT (30 June 2025, in force from 1 July 2025), on prescriptions and prescribing of chemical and biological medicines in outpatient care. It replaced Circulars 52/2017, 18/2018, 04/2022 and 27/2021/TT-BYT.
- Fact [S7]: a prescription carries the facility's name, address and phone, a prescription code, the prescriber's signature, the patient's name, sex, date of birth, residence, diagnosis, medicines and advice. It carries the personal identification number and health-insurance number when available. For a child under 72 months it adds age in months, weight and the name of the person bringing the child.
- Fact [S7]: the patient must collect the medicines within 5 days of the prescription date. The standard limit is 30 days of supply. Conditions on the Appendix VII list allow up to 90 days.
- Fact [S7]: electronic prescribing was due before 1 October 2025 for hospitals and before 1 January 2026 for other facilities.
- Fact [S8]: traditional-medicine prescriptions have a separate circular, 55/2025/TT-BYT (title seen in search results only).
- Fact [S9]: the Pharmacy Law, Article 6.5(h), prohibits "Bán lẻ thuốc kê đơn mà không có đơn thuốc".

**National essential medicines list (danh mục thuốc thiết yếu)**

- Fact [S8]: Circular 19/2018/TT-BYT of 30 August 2018 issued the list (snippet only; the full page failed to load).
- Fact [S37]: five 2026 Ministry of Health files that searches returned for this topic are other documents (domestic-supply list, risk classification, repeal circular, free-medicine programmes, narcotics in devices).
- Assumption: Circular 19/2018 is still the current list. No replacement was found.

### 1.2 Open international sources

| Source | Content | Licence / reuse terms | Good for |
|---|---|---|---|
| openFDA (open.fda.gov) | FDA data through APIs, including drug labelling | Public domain under CC0 unless noted; use "generally unrestricted"; no attribution required; do not imply endorsement; GMDN device terms are excluded [S27] | Structured English label data (interactions, warnings) as a cross-check |
| DailyMed (NLM) | Labelling submitted to FDA by companies | The page read states no reuse terms. It says labelling "may not have been verified by FDA" and "NLM does not review any SPL content prior to publication" [S28] | Reading the current US label of an ingredient. Not a source of Vietnamese dosing |
| NIH Office of Dietary Supplements (ODS) fact sheets | Consumer and professional fact sheets, English and Spanish | No copyright or public-domain statement found on the three ODS pages read [S30]. Assumption: US federal work, free to reuse with credit | Vitamins and minerals: intake, deficiency, upper limits, interactions, evidence |
| WHO Model List of Essential Medicines | 24th list, published 5 September 2025 | CC BY-NC-SA 3.0 IGO [S31]: credit WHO, non-commercial, adaptations under the same licence | Showing that a medicine is "essential" at world level |
| MedlinePlus (NLM) | Health topics, medical tests, genetics; drug and supplement monographs; encyclopedia | Public domain: health topic summaries, medical test information, genetics summaries, recipes, NLM-credited illustrations. Copyrighted, written permission needed: A.D.A.M. encyclopedia, ASHP drug monographs, Natural Medicines herb and supplement monographs. Credit line: "Source: MedlinePlus, National Library of Medicine". No framing of pages [S29] | Plain-language disease and test summaries. Do not copy its drug or supplement monographs |
| USPSTF recommendation statements | Graded prevention recommendations | May be reproduced and displayed unchanged; adaptations need a no-endorsement disclaimer; no sale or for-profit use without written permission; cite the page [S32] | "Should a healthy adult take X to prevent Y" |
| Cochrane reviews | Systematic reviews | Licence page not read. Assumption: abstracts are copyrighted | Cite and summarise in our own words |

- Recommendation: Vietnamese sources decide what is legal and approved in Vietnam (registration, prescription status, approved insert). International sources supply evidence and safety background. Never present a US label dose as the Vietnamese dose.
- Recommendation: keep site content under a content licence separate from the code licence. A page adapted from WHO text must carry CC BY-NC-SA 3.0 IGO, so prefer citing the fact and linking.

## 2. Vitamins and supplements

### 2.1 How Vietnam regulates thực phẩm bảo vệ sức khỏe

- Fact [S16]: Decree 15/2018/NĐ-CP, Article 3.1, defines thực phẩm bảo vệ sức khỏe (health supplement, dietary supplement) as products "được dùng để bổ sung thêm vào chế độ ăn uống hàng ngày".
- Fact [S16]: Article 6 requires registration of the product declaration for health supplements, medical-nutrition foods, foods for special dietary uses and nutrition products for children up to 36 months.
- Fact [S16]: Article 26 requires registration of advertising content for health supplements, medical-nutrition foods and foods for special dietary uses. Article 27.1: "Trước khi quảng cáo, tổ chức, cá nhân có sản phẩm quảng cáo phải đăng ký nội dung quảng cáo".
- Fact [S16], [S17]: Article 27.2 bans the use of "hình ảnh, thiết bị, trang phục, tên, thư tín của các đơn vị, cơ sở y tế, bác sỹ, dược sỹ" in these advertisements. The Ministry repeated this in Official Letter 2310/BYT-ATTP of 17 April 2025 [S17].
- Fact [S16], [S17], [S18]: the mandatory warning for health-supplement advertising is "Thực phẩm này không phải là thuốc và không có tác dụng thay thế thuốc chữa bệnh" (Decree 15/2018, Article 27.3(a)).
- Fact [S18]: Decree 342/2025/NĐ-CP, guiding the Advertising Law, requires a health-supplement advertisement to show the phrase "Thực phẩm bảo vệ sức khỏe", the product's functions, health warnings and the same disclaimer. On radio or television spots under 15 seconds the disclaimer need not be read aloud but must appear.
- Fact [S9]: the Pharmacy Law, Article 6.15, prohibits information, advertising or marketing that claims disease-treatment effects for products that are not medicines, except medical devices.
- Fact [S15], [S14]: Decree 46/2026/NĐ-CP (26 January 2026) was issued to replace Decree 15/2018. Resolution 09/2026/NQ-CP (4 February 2026) suspended it. Resolution 15/2026/NQ-CP (6 April 2026) replaced that resolution and suspends Decree 46/2026 and Resolution 66.13/2026/NQ-CP "until the Law on Amendments to the Law on Food Safety and its elaborating Decrees take effect". Decree 15/2018 and its guiding documents remain effective during the suspension.
- Assumption: Decree 15/2018 is the operative text on 2026-12-19. No source read shows that the amended Food Safety Law has been passed.

### 2.2 Evidence summaries we can rely on

- Fact [S32]: USPSTF, final statement of 21 June 2022, community-dwelling non-pregnant adults. It recommends against beta carotene or vitamin E supplements to prevent cardiovascular disease or cancer (Grade D). Evidence is insufficient for multivitamins (Grade I) and for other single or paired nutrients (Grade I).
- Fact [S33]: USPSTF draft of 17 December 2024, community-dwelling postmenopausal women and men aged 60 or older. It recommends against vitamin D with or without calcium for primary prevention of fractures (Grade D) and against vitamin D for prevention of falls (Grade D). It excludes people with osteoporosis, a history of osteoporotic fracture, vitamin D deficiency or malabsorption. The page read on 2026-12-19 still shows a draft.
- Fact [S34]: Cochrane review CD003177 (29 February 2020), 86 trials, 162,796 participants. Long-chain omega-3: all-cause mortality RR 0.97 (95% CI 0.93 to 1.01, high certainty); cardiovascular events RR 0.96 (0.92 to 1.01, high certainty); coronary heart disease events RR 0.91 (0.85 to 0.97, low certainty); triglycerides lower by about 15% (high certainty).
- Fact [S30]: ODS states it "does not test, analyze, or rate dietary supplements" and cannot give personal medical advice.
- Recommendation: each supplement page states the strength of evidence in plain words (strong, mixed, insufficient, evidence of harm) with the source and its date. Each page says who the evidence does not cover (pregnancy, children, people with a diagnosed deficiency).

### 2.3 Supplements Vietnamese families commonly use

- Assumption: the selection below is editorial. No ranked usage data was found. The one Vietnamese study read (197 residents, Hanoi, data from 2022) measured attitudes only [S38].
- Fact [S30]: the ODS list read shows fact sheets for vitamins A, B6, B12, C, D, E, K, folate, calcium, iron, magnesium, iodine, selenium, omega-3, probiotics, multivitamin/mineral, biotin and choline. For melatonin, ginkgo, ginseng, glucosamine, coenzyme Q10, turmeric and lutein it points to other bodies (NCCIH, NCI, MedlinePlus). The zinc entry was cut off. Collagen was not found.

| # | Supplement (Vietnamese name) | Best open evidence source | Note |
|---|---|---|---|
| 1 | Vitamin D, D3, D3+K2 | ODS vitamin D [S30]; USPSTF draft [S33] | Infant and elderly use need a clinician |
| 2 | Calcium (canxi) | ODS calcium [S30]; USPSTF draft [S33] | |
| 3 | Vitamin C | ODS vitamin C [S30] | |
| 4 | Multivitamin/mineral (vitamin tổng hợp) | ODS MVMS [S30]; USPSTF 2022 [S32] | Grade I for prevention |
| 5 | B vitamins (B1, B6, B12) | ODS B6, B12 [S30] | |
| 6 | Folate / folic acid (acid folic) | ODS folate [S30]; USPSTF folic acid statement (not read) | Pregnancy page |
| 7 | Iron (sắt) | ODS iron [S30] | Overdose risk in children: Assumption, confirm in ODS |
| 8 | Zinc (kẽm) | ODS zinc (not confirmed, list cut off) | |
| 9 | Omega-3, fish oil, DHA (dầu cá) | ODS omega-3 [S30]; Cochrane [S34] | |
| 10 | Vitamin A | ODS vitamin A [S30] | |
| 11 | Vitamin E | ODS vitamin E [S30]; USPSTF 2022 [S32] | Grade D for prevention |
| 12 | Magnesium, Mg-B6 (magie) | ODS magnesium [S30] | |
| 13 | Probiotics (men vi sinh) | ODS probiotics [S30] | |
| 14 | Iodine (iốt) | ODS iodine [S30] | |
| 15 | Vitamin K, K2 | ODS vitamin K [S30] | Interaction with anticoagulants: Assumption, confirm in ODS |
| 16 | Glucosamine, chondroitin | NCCIH (pointed to by ODS) [S30] | |
| 17 | Ginkgo (hoạt huyết dưỡng não) | NCCIH [S30] | |
| 18 | Ginseng (sâm) | NCCIH [S30] | |
| 19 | Turmeric, curcumin (nghệ) | NCCIH [S30] | |
| 20 | Melatonin | NCCIH [S30] | |
| 21 | Coenzyme Q10 | NCCIH / NCI [S30] | |
| 22 | Lutein (bổ mắt) | MedlinePlus [S30] | MedlinePlus supplement monographs are copyrighted [S29]; link only |
| 23 | Collagen | None found in ODS [S30] | Search Cochrane or PubMed reviews; say so if evidence is thin |
| 24 | Local products: đông trùng hạ thảo, sữa ong chúa, tảo xoắn, "bổ gan", lysine | No open authoritative source identified | Publish only with a cited review; otherwise mark "chưa đủ bằng chứng" |

## 3. Legal constraints for a Vietnamese health website

### 3.1 Medicine information versus medicine advertising

- Fact [S9]: the Pharmacy Law is Law 105/2016/QH13 (in force 1 January 2017), amended by Law 28/2018/QH14, Law 44/2024/QH15 (passed 21 November 2024, in force 1 July 2025) and three 2025 laws. The consolidated text is 76/VBHN-VPQH (2026).
- Fact [S11]: Article 76 describes drug information as guiding rational, safe and effective use "cho người hành nghề khám bệnh, chữa bệnh và người sử dụng thuốc". Its bases are the national formulary, the approved package insert and Ministry guidance. Whoever provides drug information answers for it (secondary source, 2023).
- Fact [S10]: Article 79 (2016 wording, secondary source). Drug advertising must follow content confirmed by the Ministry of Health. A medicine may be advertised only if it is on the non-prescription list, is not restricted or for use under medical supervision, and holds a valid registration in Vietnam. Prescription medicines therefore cannot be advertised to the public.
- Fact [S9]: Article 6.10 prohibits advertising a medicine before its content is confirmed or with different content. Article 6.11 prohibits unlawful promotion of medicines.
- Fact [S12]: Decree 163/2025/NĐ-CP, Chapter VII (Articles 103 to 111), governs advertising content. An advertisement must carry the phrase "Đọc kỹ hướng dẫn sử dụng trước khi dùng" (Article 103.2(k)). Article 104 bans claims such as "thuốc này hoàn toàn vô hại", words such as "điều trị tận gốc", "an toàn" and "khỏi hẳn", use of health workers' names or images, and indications including tuberculosis, cancer, diabetes, insomnia and viral hepatitis. Confirmation takes 15 days at the Ministry (Article 108).
- Fact [S13]: Law 54/2026/QH16 amends six laws including the Pharmacy Law, generally from 1 March 2027. It moves confirmation of drug advertising to the provincial health authority within "15 ngày làm việc", and adds rules on selling medicines through e-commerce and livestream (Articles 6.19 and 32.1(a) as amended).
- Assumption: a non-commercial page that describes an active ingredient from cited references, names no brand to promote, sells nothing and takes no sponsorship is information, not advertising. No source read draws this line for private sites.
- Recommendation: organise medicine pages by active ingredient. Show brand names only as neutral lookup aids, with no ranking, price, shop link or affiliate link.

### 3.2 Internet-content rules (Decree 147/2024/NĐ-CP)

- Fact [S22]: Decree 147/2024/NĐ-CP was issued 9 November 2024, took effect 25 December 2024 and superseded Decree 72/2013/NĐ-CP.
- Fact [S21]: Article 20 lists website types: electronic newspapers and magazines, tổng hợp (aggregated-information) sites, internal sites, personal sites, specialised-service sites, social networks and portals.
- Fact [S20]: Article 3 definitions. Clause 17: thông tin tổng hợp is information already published by the Vietnamese press and on websites of Party and State bodies (paraphrase). Clause 20: a tổng hợp site is a site of an agency, organisation or enterprise that provides such information. Clause 22: "Trang thông tin điện tử cá nhân là trang thông tin điện tử do cá nhân thiết lập" to provide and exchange that individual's own information. Clause 23: specialised-service sites provide services in fields such as education and health.
- Fact [S19]: Article 24.2 exempts specialised-service sites, personal sites, internal sites, State portals and internal forums from licensing. Article 24.3: when such a site provides thông tin tổng hợp, "phải có Giấy phép thiết lập trang thông tin điện tử tổng hợp".
- Fact [S19]: Article 25.3(a) gives a tổng hợp licence only to an agency, organisation or enterprise established under Vietnamese law.
- Fact [S20]: Article 9.11 requires a ".vn" domain and servers in Vietnam for newspapers, social networks, tổng hợp sites and State portals. Personal sites are not on that list. The decree refers to Article 8 of the Cybersecurity Law for prohibited content.
- Assumption: QHealth, set up by an individual and publishing that individual's own writing with citations and links, is a personal site and needs no licence. If it reposts or aggregates press articles it becomes a tổng hợp site, which an individual cannot license.
- Assumption: QHealth offers no consultation, prescription or sale, so it is not a specialised health-service site and needs no health-service licence.

### 3.3 Standard disclaimers

- Fact [S1]: the pharmacy site read states that its content is for reference only.
- Fact [S30]: ODS tells readers "Do not self-diagnose any health condition" and to work with their health-care provider.
- Assumption: Vietnamese health sites commonly state that content is for reference and does not replace diagnosis or treatment. No provision was found that mandates a disclaimer for a non-commercial information site.

### 3.4 Personal-data law for the PIN-locked prescriptions

- Fact [S23]: the Personal Data Protection Law is Law 91/2025/QH15, in force from 1 January 2026 (Article 38.1). Its scope covers Vietnamese agencies, organisations and individuals (Article 1.2). No exemption for personal or family processing was visible in the part read.
- Fact [S23]: Article 2.3 defines sensitive personal data as data tied to an individual's privacy and leaves the list to the Government. Article 9 requires voluntary, informed consent; "Sự im lặng hoặc không phản hồi không được coi là sự đồng ý". Article 7 prohibits buying and selling personal data. Article 26 requires consent to collect or process health information. Article 38.3 relieves household businesses and micro-enterprises of Article 21.
- Fact [S24], [S25]: Decree 356/2025/NĐ-CP (31 December 2025, in force 1 January 2026) replaces Decree 13/2023/NĐ-CP. Its Article 4 lists "Tình trạng sức khỏe" as sensitive personal data, with biometric and genetic data. Sensitive data needs access limits, defined procedures and security measures. The subject must be told the data is sensitive when consent is asked (Article 6), and the controller keeps proof of consent.
- Fact [S26]: Decree 330/2026/NĐ-CP (19 August 2026) sets administrative fines, for example up to 50 million VND for processing without valid consent and 50 to 70 million VND for continuing after consent is withdrawn (law-firm summary; it does not say whether these figures are for organisations or individuals).
- Fact [S7]: a prescription holds name, date of birth, residence, personal identification number, insurance number and diagnosis.
- Assumption: the diagnosis and medicines on a prescription are health-status data, so a stored prescription is sensitive personal data under [S24].
- Assumption: the law reaches a private family archive on a public server. Plan as if it does.

## 4. Recommendations for QHealth

### 4.1 Pages to build

1. Recommendation: **Hoạt chất (active ingredient) pages**: what it is, drug class, prescription status badge, main warnings and interactions in plain words, link to the DAV lookup, sources with dates.
2. Recommendation: **"Cách tra cứu thuốc"**: how to use the DAV lookup and read a label (registration number, Rx mark, expiry).
3. Recommendation: **"Thuốc kê đơn và không kê đơn"**: what the two classes mean, that pharmacies may not sell prescription medicines without a prescription [S9], and the 5-day and 30/90-day rules [S7].
4. Recommendation: **Supplement pages** for section 2.3: what it is, evidence rating, who should not take it, interactions, sources. Each carries the supplement notice from 4.3.
5. Recommendation: **"Tủ thuốc gia đình"**: storage, expiry and disposal, by category, with no brand recommendations.
6. Recommendation: **"Nguồn và giấy phép"**: every source, its licence and the last-checked date.
7. Recommendation: **Private area "Đơn thuốc đã kê"**: a record of past prescriptions, not templates for self-treatment.

### 4.2 Never publish

- Recommendation: dosage instructions without a cited source and date. For prescription medicines publish no dose at all; say "theo đơn của bác sĩ". Publish no paediatric dose from our own calculation.
- Recommendation: advice aimed at one person's case, or wording that tells readers to start, stop or switch a medicine.
- Recommendation: claims that a supplement treats, cures or prevents a disease [S9], [S16].
- Recommendation: the words "an toàn", "khỏi hẳn", "điều trị tận gốc", "hoàn toàn vô hại" about any product [S12].
- Recommendation: a doctor's or pharmacist's name, image or channel next to a named supplement product [S16], [S17].
- Recommendation: brand rankings, prices, shop links, affiliate links, sponsored content or testimonials.
- Recommendation: text copied from ASHP, A.D.A.M. or Natural Medicines monographs [S29], from the national formulary, or from press articles [S19], [S20].
- Recommendation: any real prescription, name, identification number, diagnosis or photo of a family member in the public site, the public repository, logs, backups pushed to public storage or analytics.
- Recommendation: guidance on self-treating with antibiotics, corticosteroids, or narcotic and psychotropic medicines.

### 4.3 Disclaimer text (draft, Vietnamese)

Site-wide footer and top of every medicine page:

> Thông tin trên QHealth chỉ nhằm mục đích tham khảo và phổ biến kiến thức sức khỏe, không phải là lời khuyên y khoa, chẩn đoán hay hướng dẫn điều trị cho bất kỳ ai. Không tự ý dùng, ngừng hoặc thay đổi liều thuốc dựa trên nội dung của trang; hãy hỏi bác sĩ hoặc dược sĩ và đọc kỹ tờ hướng dẫn sử dụng trước khi dùng. Trường hợp khẩn cấp, hãy gọi 115 hoặc đến cơ sở y tế gần nhất.

Supplement pages add:

> Thực phẩm bảo vệ sức khỏe không phải là thuốc và không có tác dụng thay thế thuốc chữa bệnh.

- Assumption: 115 is the emergency medical number; confirm before launch.
- Recommendation: show the "last reviewed" date and the sources under each disclaimer.

### 4.4 Labelling prescription-only medicines

- Recommendation: three badges, set per product form (ingredient + strength + dosage form), never per ingredient alone:
  - **"Thuốc kê đơn (Rx)"** with the line "Chỉ dùng khi có đơn của bác sĩ. Nhà thuốc không được bán nếu không có đơn."
  - **"Thuốc không kê đơn (OTC)"** with the line "Đọc kỹ hướng dẫn sử dụng trước khi dùng. Hỏi dược sĩ nếu dùng cho trẻ em, phụ nữ có thai hoặc người có bệnh nền."
  - **"Chưa xác định"** with the line "Xem nhãn thuốc hoặc hỏi dược sĩ."
- Recommendation: take the status from the product's approved label or DAV record [S2]. Store the source and check date with each badge. Default to "Chưa xác định".
- Recommendation: on prescription pages hide dose fields, and show indication class, warnings and "what to ask your doctor".
- Assumption: Vietnamese labels mark prescription medicines with "Rx" and "Thuốc kê đơn" under the labelling circular 01/2018/TT-BYT (cited inside [S6], not read).

### 4.5 Private prescription area

- Recommendation: get explicit consent from each adult whose prescriptions are stored, and from a parent or guardian for a child. Record it [S23], [S24].
- Recommendation: a 6-digit PIN has only 1,000,000 combinations. Add server-side rate limiting and lockout, a slow password hash, encryption at rest, session expiry, `noindex`, and no caching of private pages.
- Recommendation: keep the data and its backups outside the public repository. Store the minimum: drop identification and insurance numbers unless needed.
- Recommendation: give each person a way to view, correct and delete their records.

## 5. Not verified / conflicts

1. **Non-prescription list.** [S4] says the 07/2017 list expired on 1 July 2025; [S36] does not say so; the law [S10] and Decree 163 [S12] still refer to a list. The repeal clauses of Circulars 12/2025 and 32/2026 were not reached.
2. **Decree 15/2018 versus Decree 46/2026.** [S15] reports suspension to 15 April 2026 under Resolution 09/2026. [S14] reports an open-ended suspension under Resolution 15/2026. Whether the amended Food Safety Law has passed is unknown.
3. **Pharmacy Law Articles 76 to 79.** Read only from secondary pages with 2016 wording [S10], [S11]. The official consolidated text [S9] was cut before Article 76. Changes made by Law 44/2024 to these articles are unknown.
4. **Who confirms drug advertising.** The Ministry now [S10], [S12]; the provincial health authority from 1 March 2027 [S13].
5. **Law 54/2026/QH16.** The passage date was not shown [S13].
6. **Decree 163/2025.** The page read gives 29 June 2025 and effect from 1 July 2025 but names the wrong issuing body [S12]; confirm the date.
7. **Essential medicines list.** Circular 19/2018 is known from a snippet only; its current status is unconfirmed.
8. **Circular 26/2025.** Later amendments were not checked. The 5-day rule and the 90-day appendix are from a partial read [S7].
9. **National formulary.** Publisher, volumes, copyright holder and reuse terms are unknown. Whether a fourth edition is planned is unknown.
10. **Licences not found.** ODS, DailyMed, NCCIH and Cochrane reuse terms were not found on the pages read. The NLM licence page redirected to an archive and was not read.
11. **USPSTF vitamin D.** Still a draft on the page read [S33]; the final statement may differ.
12. **Supplement usage.** No ranked data for Vietnamese families was found; the list in 2.3 is editorial.
13. **Decree 147.** Whether an individual's health-knowledge site counts as a personal site is our reading. The full wording of Article 3.17 and penalties for an unlicensed tổng hợp site were not read.
14. **Personal-data law.** A personal or household exemption was not found, and the law page was cut after Article 19 although the reader reported Articles 26, 38 and 39. Rules on children's data, breach notification and fines for individuals were not read.
15. **Advertising Law.** Law 75/2025/QH15 and the full Decree 342/2025 were not read [S35]; only one news article on food advertising content was read [S18].
16. **Prescription label wording.** Circular 01/2018/TT-BYT was not read.
17. **Emergency number 115** and the "standard disclaimer" practice are unsourced.

## 6. Sources

Read = page fetched and summarised by the fetch tool. Partial = text cut before the end. Snippet = search-result title or excerpt only. All accessed 2026-12-19.

| ID | Publisher | Title / content | URL | Date | Read |
|---|---|---|---|---|---|
| S1 | Trung Tâm Thuốc (pharmacy site) | Decision 3445/QĐ-BYT and foreword, Dược thư 2022 | https://trungtamthuoc.com/tin-hoat-chat/quyet-dinh-ban-hanh-va-loi-noi-dau-duoc-thu-quoc-gia-viet-nam-2022-lan-xuat-ban-thu-ba | 2022-12-23 (decision) | Read |
| S2 | Luật sư Việt Nam (lsvn.vn) | Ministry guidance on looking up licensed medicines | https://lsvn.vn/bo-y-te-huong-dan-cach-tra-cuu-thuoc-duoc-cap-phep-luu-hanh-a156717.html | 2025-04-22 | Read |
| S3 | Thư Viện Pháp Luật | Circular 07/2017/TT-BYT | https://thuvienphapluat.vn/van-ban/the-thao-y-te/thong-tu-07-2017-tt-byt-danh-muc-thuoc-khong-ke-don-331815.aspx | 2017-05-03 | Partial |
| S4 | Trung Tâm Thuốc | Non-prescription list article | https://trungtamthuoc.com/bai-viet/danh-muc-thuoc-khong-ke-don | 2026-05-11 | Partial |
| S5 | Thanh Tra (thanhtra.com.vn) | Criteria for non-prescription classification, Circular 32/2026 | https://thanhtra.com.vn/e-magazine-74A0456B2/bai-1-nhung-tieu-chi-chat-che-trong-phan-loai-thuoc-khong-ke-don-1bf3d4540.html | 2026-09-22 | Read |
| S6 | Thư Viện Pháp Luật | Circular 32/2026/TT-BYT | https://thuvienphapluat.vn/van-ban/The-thao-Y-te/Circular-32-2026-TT-BYT-prescribing-marketing-authorization-of-drugs-722126.aspx?tab=1 | 2026-07-29 | Partial |
| S7 | LuatVietnam | Circular 26/2025/TT-BYT | https://luatvietnam.vn/y-te/thong-tu-26-2025-tt-byt-quy-dinh-ke-don-thuoc-hoa-duoc-sinh-pham-tai-co-so-kham-chua-benh-404246-d1.html | 2025-06-30 | Partial |
| S8 | Search results (thuvienphapluat, caselaw.vn, luatvietnam) | Circular 19/2018/TT-BYT; Circular 55/2025/TT-BYT | https://thuvienphapluat.vn/van-ban/the-thao-y-te/thong-tu-19-2018-tt-byt-danh-muc-thuoc-thiet-yeu-393919.aspx | 2018-08-30 | Snippet |
| S9 | Government portal (chinhphu.vn) | Consolidated Pharmacy Law 76/VBHN-VPQH | https://datafiles.chinhphu.vn/cpp/files/vbpq/2026/3/76-vbhn-vpqh.pdf | 2026 | Partial (to Article 47a) |
| S10 | hethongphapluat.com | Pharmacy Law 2016, Article 79 | https://hethongphapluat.com/luat-duoc-2016/dieu-79 | 2016 text | Read |
| S11 | Luật Hoàng Anh | What is drug information (Article 76) | https://luathoanganh.vn/y-te-duoc/thong-tin-thuoc-la-gi-lha12412.html | 2023-01-31 | Read |
| S12 | hethongphapluat.com | Decree 163/2025/NĐ-CP, Chapter VII | https://hethongphapluat.com/nghi-dinh-163-2025-nd-cp-huong-dan-va-bien-phap-de-to-chuc-thi-hanh-luat-duoc/chuong-7 | 2025-06-29 | Read |
| S13 | Government portal | Law 54/2026/QH16 amending six health-related laws | https://datafiles.chinhphu.vn/cpp/files/vbpq/2026/12/luatso54luatsdbs6luatveyte_final.signed.pdf | 2026 | Read |
| S14 | Thư Viện Pháp Luật | Resolution 15/2026/NQ-CP | https://thuvienphapluat.vn/van-ban/Bo-may-hanh-chinh/Resolution-15-2026-NQ-CP-suspension-of-effect-of-Decree-46-2026-ND-CP-700751.aspx | 2026-04-06 | Read |
| S15 | Thư Viện Pháp Luật | Is Decree 15/2018 still in force | https://thuvienphapluat.vn/phap-luat-nha-dat/nghi-dinh-15-2018-nd-cp-con-hieu-luc-khong-15154.html | 2026-02-05 | Read |
| S16 | Luật Minh Khuê | Decree 15/2018/NĐ-CP | https://luatminhkhue.vn/van-ban/nghi-dinh-15-2018-nd-cp.aspx | 2018-02-02 | Partial |
| S17 | Luật sư Việt Nam | Official Letter 2310/BYT-ATTP on health workers in food advertising | https://lsvn.vn/bac-si-duoc-si-nhan-vien-y-te-khong-duoc-tham-gia-quang-cao-thuc-pham-thuc-pham-chuc-nang-a156624.html | 2025-04-20 | Read |
| S18 | Luật sư Việt Nam | Mandatory content of food advertising, Decree 342/2025 | https://lsvn.vn/thong-tin-bat-buoc-doi-voi-noi-dung-quang-cao-thuc-pham-a167947.html | 2026-01-13 | Read |
| S19 | Thư Viện Pháp Luật | Which websites need no licence (Decree 147, Articles 24, 25) | https://thuvienphapluat.vn/hoi-dap-phap-luat/tu-25122024-trang-thong-tin-dien-tu-nao-khong-phai-cap-phep-138039788.html | not recorded | Read |
| S20 | Ministry of Justice (vbpl.moj.gov.vn) | Decree 147/2024/NĐ-CP text | https://vbpl.moj.gov.vn/TW/Lists/vbpq/Attachments/171689/147_2024_ND-CP_m_480755.doc | 2024-11-09 | Partial |
| S21 | Thư Viện Pháp Luật | Website classification (Decree 147, Article 20) | https://thuvienphapluat.vn/hoi-dap-phap-luat/website-co-phai-la-trang-thong-tin-dien-tu-phan-loai-trang-thong-tin-dien-tu-tu-ngay-25122024-138038200.html | not recorded | Read |
| S22 | KPMG Vietnam | Legal update on Decree 147 | https://assets.kpmg.com/content/dam/kpmg/vn/pdf/Legal-Update/2025/02/decree-147-on-internet-services-en.pdf | 2025-02 | Read |
| S23 | Thư Viện Pháp Luật | Law 91/2025/QH15 | https://thuvienphapluat.vn/van-ban/Bo-may-hanh-chinh/Luat-Bao-ve-du-lieu-ca-nhan-2025-so-91-2025-QH15-625628.aspx | 2025 | Partial |
| S24 | LuatVietnam | Health information is sensitive personal data (Decree 356/2025) | https://luatvietnam.vn/tin-van-ban-moi/thong-tin-ve-suc-khoe-la-du-lieu-ca-nhan-nhay-cam-186-106394-article.html | 2026-01-08 | Read |
| S25 | PwC Vietnam | New rules on personal data protection | https://www.pwc.com/vn/vn/publications/2026/20260128-new-rules-personal-data-protection.pdf | 2026-01-28 | Read |
| S26 | EY Vietnam | Decree 330/2026/NĐ-CP sanctions | https://www.ey.com/content/dam/ey-unified-site/ey-com/vi-vn/technical/tax/documents/ey-vn-decree-330-providing-sanctions-for-personal-data-protection.pdf | 2026 | Read |
| S27 | US FDA | openFDA data licensing | https://open.fda.gov/license | n.d. | Read |
| S28 | US NLM | DailyMed overview | https://dailymed.nlm.nih.gov/dailymed/about-dailymed.cfm | n.d. | Read |
| S29 | US NLM | MedlinePlus copyright page | https://medlineplus.gov/copyright.html | 2026-11-23 | Read |
| S30 | NIH ODS | Disclaimer; fact sheet list; FAQ | https://ods.od.nih.gov/About/Disclaimer.aspx ; https://ods.od.nih.gov/factsheets/list-all/ ; https://ods.od.nih.gov/HealthInformation/ODS_Frequently_Asked_Questions/ | n.d. | Read / Partial |
| S31 | WHO | Model List of Essential Medicines, 24th list | https://www.who.int/publications/i/item/B09474 | 2025-09-05 | Read |
| S32 | USPSTF | Vitamin, mineral and multivitamin supplementation, final | https://www.uspreventiveservicestaskforce.org/uspstf/recommendation/vitamin-supplementation-to-prevent-cvd-and-cancer-preventive-medication | 2022-06-21 | Read |
| S33 | USPSTF | Vitamin D, calcium: falls and fractures, draft | https://www.uspreventiveservicestaskforce.org/uspstf/recommendation/vitamin-d-calcium-combined-supplementation-primary-prevention-falls-fractures-communitydwelling-adults | 2024-12-17 | Read |
| S34 | Cochrane, via PubMed | Omega-3 fatty acids, CD003177 | https://pubmed.ncbi.nlm.nih.gov/32114706/ | 2020-02-29 | Read (abstract) |
| S35 | Search results (thuvienphapluat, luatvietnam, lsvn) | Advertising Law amendment 75/2025/QH15 and Decree 342/2025/NĐ-CP, titles only | https://thuvienphapluat.vn/van-ban/Thuong-mai/Luat-Quang-cao-sua-doi-2025-so-75-2025-QH15-555035.aspx | 2025 | Snippet |
| S36 | Luật sư Việt Nam | Criteria for non-prescription medicines, Circular 12/2025 | https://lsvn.vn/nhung-tieu-chi-bat-buoc-trong-viec-xac-dinh-thuoc-khong-ke-don-a158029.html | 2025-05-25 | Read |
| S37 | Government portal | Five 2026 Ministry of Health files, checked and not relevant | https://datafiles.chinhphu.vn/cpp/files/vbpq/2026/11/56-byt.signed.pdf (and 7/28-byt, 11/48-byt, 5/16-byt, 12/60-byt) | 2026 | Read |
| S38 | VNU Journal of Science: Medical and Pharmaceutical Sciences | Attitudes to health supplements, Phung Thuong commune, Hanoi | https://js.vnu.edu.vn/MPS/article/view/4852/4203 | 2026 (data 2022) | Read |

