# 00. The owner's request (2026-12-19), and how to start

The owner (anh Quân) asked, in Vietnamese:

- Build a health site that gathers **all essential nutrients** and information about **dishes, foods, vitamins and nutrition**.
- Gather information about **medicines and dietary supplements** a family needs.
- Study doctors' YouTube channels (starting with `@BacsiTranVanPhucOfficial`) to bring **medical advice**.
- Keep **sample prescriptions for the family**, locked by a **6-digit PIN** (since 2027-01-01 by sign-in instead, [04-VAULT](04-VAULT.md)).
- Purpose: know **at roughly what age people need to do what to limit disease**.
- Find everything from the **Vietnamese Ministry of Health** (menus, nutrition, recommendations).
- Programme mainly in **Rust**; the agent chooses the best front-end approach.
- Use all available Q Kit skills (repository `mquan1192/ai-skills`) to audit, research and write code; the agent chooses model and effort per task.

## Start of every session

1. Read `CLAUDE.md`, this brief (00 → 07) and `docs/STATUS.md`.
2. Take the next open item in STATUS; record the task, your model and effort in HISTORY.
3. Before stopping, update STATUS (and DECISIONS): done, left, next step, owner questions.
