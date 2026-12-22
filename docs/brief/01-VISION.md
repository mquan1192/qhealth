# 01. Vision and quality bar

**One sentence:** a calm, trustworthy family health notebook in Vietnamese, with English and Japanese translations, where every fact has a source and every page loads instantly on a phone.

## Who uses it

The owner's family: adults managing their own and their parents' health, parents of young children, grandparents reading on a phone with large text. Questions sound like "40 tuổi cần khám gì?", "rau nào nhiều sắt?", "con sốt dùng thuốc gì, lưu ý gì?", "vitamin D có cần uống không?".

## Principles

1. **Trust before breadth.** A short page with a correct, cited number beats a long page with a guessed one. Uncertainty is stated, not hidden.
2. **Vietnam first.** Bộ Y tế and Viện Dinh dưỡng numbers, Vietnamese foods, Vietnamese regulations. Foreign sources fill gaps and say so.
3. **Action-oriented.** Each life-stage page says what to do, when and why. Nutrient pages end with foods and kitchen tips.
4. **Safe by design.** No dosage on public medicine pages; supplements carry the legal warning and an evidence level; videos carry a trust label.
5. **Private stays private.** The prescription vault is encrypted on the server and never in the repository.

## Quality bar

- Works without JavaScript; JS only adds instant search, theme toggle and click-to-load videos.
- Light and dark themes; readable at 360 px; text ≥ 16 px; targets ≥ 44 px on touch; WCAG 2.2 AA contrast.
- First page view under 50 KB transferred (HTML + CSS + JS, compressed), no web fonts, no third-party request before a click.
- Strict CSP without `unsafe-inline`.
