# ScholarLink: pitch review and recommendations

Review of *ScholarLink · Icon Sticc · CamDX Hackathon 2026* (7 slides).

## Verdict

The idea is strong and the right size for CamDX. The problem is clear, the data sources are real, and three records can be built in two days. The deck is honest and plainly written. Keep that.

Four things are missing, and judges will notice:

1. **A person.** The deck talks about "a poor student" but never shows one.
2. **Proof.** There are no numbers on time, cost, applicants or places.
3. **Answers to the hard questions.** What about students who aren't in IDPoor? Students with no smartphone? Privacy?
4. **A "this could ship next month" moment.** Show that the CamDX integration is realistic, show who would use it first, and say what you need.

---

## Top 10 changes, most important first

### 1. Lead with one student
Open with a persona and follow her through the deck and the demo.

> **Sophea, 18, from Rovieng district, Preah Vihear.** Grade B on her BacII. Her family has an IDPoor Level 1 card. She got a place at a university in Phnom Penh. To apply for a scholarship she has to travel to the commune office twice, pay for photocopies and photos, and wait weeks without knowing whether her file arrived.

Then: *"With ScholarLink, Sophea applies from her phone, and the committee sees her verified IDPoor, exam and enrollment records."* Add a time only after measuring the flow.

> Make the travel, cost and waiting-time figures real by asking 3–5 classmates who applied. "We asked 5 students: average X trips, Y riels, Z weeks" is far stronger than a guess.

### 2. Show the moment ScholarLink flags a mismatch
Seed one applicant who selects "low-income household" and whose IDPoor lookup returns *not found*. Show the committee the applicant’s declaration and the lookup result side by side. The mismatch calls for follow-up; IDPoor coverage alone does not establish whether the student qualifies.

### 3. Explain what happens to students who aren't in IDPoor
IDPoor doesn't cover every family in need. Some families became poor recently, and some were missed. A judge from the ministry will ask about this. Answer it in the product:
- **Not found in IDPoor** is a flag for a person to review, never an automatic rejection.
- The student can add supporting evidence (the old paper route, but only as an exception) or be pointed to **On-Demand IDPoor** at the commune.
- **Expired IDPoor** produces a "needs renewal" flag with guidance.

### 4. Explain how students without CamDigiKey or a smartphone can apply
Add **assisted applications**. A school, university or commune officer applies with the student present, records the student's consent, and the officer's ID goes in the log. One slide line and one seeded example are enough.

### 5. Make privacy a feature, not a footnote
Government judges care about this. Three concrete mechanisms:
- **Consent for each record.** The student sees exactly which 3 records will be requested, from which ministry, for which purpose, and for how long.
- **Data minimisation.** The committee sees "IDPoor Level 1, valid until 2027-06", not the full household roster.
- **A "who viewed my data" log.** Every CamDX request and every committee view is logged and visible to the student.

### 6. Help the committee, but leave the decision to people
Show an **explainable eligibility checklist**: ✓ IDPoor Level 1 (Ministry of Planning, fetched 12 Dec 10:42), ✓ BacII grade B, ✓ enrolled full-time. Avoid a black-box score. People decide, and every decision needs a written reason. Add an appeal path. Fairness and accountability score well with government judges.

### 7. Make the CamDX integration look real
CamDX is built on **X-Road**. Make your simulated services follow X-Road REST conventions: service paths like `/r1/{instance}/GOV/{member}/{subsystem}/{service}`, an `X-Road-Client` header, and an `X-Road-Id` message ID on each response. Show the message ID next to each verified record. Then say: *"We demonstrated the adapter with simulated data. A real pilot needs CamDX registration, service authorization, and integration validation."* Check the exact conventions against the CamDX developer documentation available at the hackathon.

### 8. Add numbers, with sources
Fill these in before you present, and **don't present any number you can't source**:
- National scholarships offered by MoEYS per year, and how many are reserved for poor students
- BacII candidates and pass rate for the latest year
- IDPoor households (Ministry of Planning)
- Your own survey: trips, cost and waiting time per applicant

### 9. Fix the wording
- "Poor students" → **"students from low-income families"** (more respectful, and friendlier).
- "Documents: **None**" goes too far, because an essay or a reference may still be needed. Say **"No photocopies of records the government already holds."**
- Add rows to the comparison table: **Time to decision** (weeks → days), **Cost to student** (travel and copies → none), **Student sees status** (no → yes, live).

### 10. End with a roadmap, a sustainability story and an ask
- **Pilot:** one university's scholarship round (SETEC itself?) → MoEYS national scholarships → NGO and private foundation scholarships.
- **The same rail serves other providers:** banks' CSR scholarships, NGOs, provincial programmes, and later student loans and dorm allocation.
- **Sustainability:** free for the ministry and public universities; private and NGO scholarship providers pay a small per-programme fee.
- **The ask:** CamDX sandbox access and a meeting with the MoEYS scholarship office.

---

## Revised deck, slide by slide (copy ready)

| # | Slide | Content |
|---|---|---|
| 1 | **Title** | ScholarLink: *Apply for a scholarship from your phone. Verified records come from CamDX, not photocopies.* Team Icon Sticc, SETEC Institute |
| 2 | **Meet Sophea** | Photo-free illustration or silhouette. Her situation, her trips to the commune office, her costs, her waiting. One line: *"She is exactly who the scholarship is for, and the process works against her."* |
| 3 | **The problem, in numbers** | Today’s paperwork and three sourced numbers. Explain why relying on photocopies makes it hard for committees to verify eligibility. |
| 4 | **The idea** | *Students apply once with CamDigiKey. CamDX brings in the records the government already has.* (Keep your current orange slide. It's the strongest slide in the deck.) |
| 5 | **How it works** | Your 4 steps, plus a simple diagram: Student app → ScholarLink → CamDX (X-Road) → Ministry of Planning (IDPoor), MoEYS (BacII exam), University (enrollment). A consent lock icon on the arrow. |
| 6 | **Live demo** | Sophea applies → records arrive one by one → the committee approves with a reason → Sophea’s status updates live and she checks the access log. Show Dara’s flag for human review. |
| 7 | **Fair, private, accountable** | Consent per record · minimum data · "who viewed my data" log · people decide with written reasons · human review for applicants missing from IDPoor. Keep appeals and assisted applications on the roadmap unless demonstrated. |
| 8 | **Today vs ScholarLink** | Your table plus the 3 new rows from point 9 |
| 9 | **Roadmap and ask** | Pilot → MoEYS → NGOs and private providers. The ask: CamDX sandbox and a MoEYS meeting. |
| 10 | **Team** | Same photo style for everyone (front-facing, similar background), **plus a role under each name** (e.g. Backend, Mobile, Design, Data and integration, Product and pitch). Mixed casual photos with sunglasses or seen from behind cost credibility with government judges. |

---

## Questions judges will ask, with short answers

| Question | Answer |
|---|---|
| Is this legal? Who gave consent? | The student explicitly consents for each record through CamDigiKey. The consent is stored, time-limited and can be revoked. Each CamDX request carries the consent reference and is logged. |
| What if CamDX or a ministry service is down? | The application waits in *Verifying* and retries automatically. The student is never blamed or rejected because a service failed. The committee sees "service unavailable, retrying". |
| What if a student isn't in IDPoor? | A person reviews it. The student can add evidence or is referred to On-Demand IDPoor. Nobody is rejected automatically. |
| No smartphone? | We plan to pilot assisted applications at the school, university or commune, with the officer’s ID logged. |
| Can this be gamed? | The demo shows records from simulated source systems, flags discrepancies for review, and records committee detail views and decisions in append-only logs. Duplicate-application detection is planned. |
| Why Rust? | One language for the server, web and mobile. Memory safety for citizen data. Fast and cheap to host. Shared validation code, so the app and the server can't disagree on the rules. |
| How do you get to production? | Register with CamDX, secure service authorization, onboard CamDigiKey, and validate the real integrations before piloting with one university. |

---

## 3-minute demo script

1. **(0:00)** *"This is Sophea."* Open the student app on a phone in Khmer and sign in with (simulated) CamDigiKey.
2. **(0:30)** Choose the MoEYS scholarship. The consent screen lists each record, its source, and the purpose. Tap *Agree*.
3. **(0:50)** Watch the 3 records arrive one by one, each with a source and an X-Road message ID. Submit.
4. **(1:20)** Switch to the committee screen on a laptop. Sophea is in the queue with a full green checklist.
5. **(1:40)** Open **Dara**, who declared a low-income household and whose IDPoor lookup returned *not found*. Show the flag. *"The reviewer can follow up before deciding."*
6. **(2:10)** Approve Sophea with a reason. Her phone updates live (and gets a Telegram message, if you built that stretch).
7. **(2:30)** On Sophea’s phone, open *Who viewed my data*. Close: *"Sophea sees what was checked, who viewed her application, and why the committee approved it."*

**Rehearse this 5 times, and record a backup video of it** in case the Wi-Fi fails during judging.
