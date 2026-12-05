<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/banner-phone-light.svg">
    <source media="(max-width: 600px)" srcset=".github/assets/banner-phone.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/banner-light.svg">
    <img src=".github/assets/banner.svg" width="100%" alt="HadesHelm. Privacy Act requests to data brokers, sent by you. Pixel art of a Corinthian helm beside the HadesHelm wordmark in slab-serif block letters.">
  </picture>
</p>

<div align="center">

[![tests](https://github.com/yungSNAT/HadesHelm/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/yungSNAT/HadesHelm/actions/workflows/ci.yml) [![Codecov](https://codecov.io/gh/yungSNAT/HadesHelm/graph/badge.svg)](https://codecov.io/gh/yungSNAT/HadesHelm) [![CodeQL](https://github.com/yungSNAT/HadesHelm/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/yungSNAT/HadesHelm/actions/workflows/codeql.yml) [![OSV-Scanner](https://github.com/yungSNAT/HadesHelm/actions/workflows/osv-scanner.yml/badge.svg?branch=main)](https://github.com/yungSNAT/HadesHelm/actions/workflows/osv-scanner.yml) [![SonarCloud](https://sonarcloud.io/api/project_badges/measure?project=EquityBot_HadesHelm&metric=alert_status)](https://sonarcloud.io/summary/new_code?id=EquityBot_HadesHelm) [![Codacy code quality](https://app.codacy.com/project/badge/Grade/09b3719406164acc84f055d5b9c4da35)](https://app.codacy.com/gh/yungSNAT/HadesHelm/dashboard)<br> [![VirusTotal lookup](.github/assets/badges/virustotal.svg)](https://www.virustotal.com/gui/home/search)
[![OpenSSF Scorecard](https://raw.githubusercontent.com/ryanduguid/.github/badges/yungSNAT/HadesHelm.svg)](https://scorecard.dev/viewer/?uri=github.com/yungSNAT/HadesHelm)<br>
[![rust: 1.99+](.github/assets/badges/rust.svg)](https://www.rust-lang.org/) [![licence: AGPL-3.0-or-later](.github/assets/badges/licence.svg)](#licences)

[Web page](https://yungsnat.github.io/HadesHelm/) · [Install](#install) · [Use](#use) · [What replies mean](#what-replies-mean) · [With an AI agent](#with-an-ai-agent) · [Safety](#safety) · [What leaves your machine](#what-leaves-your-machine) · [When to choose something else](#when-to-choose-something-else) · [Development](#development) · [Credits](#credits) · [Licences](#licences)

</div>

_A helm of invisibility for your details._

HadesHelm is a free, local-first tool that helps people in Australia reclaim their privacy. It prepares Privacy Act requests to data brokers, recruiters and other businesses for you to send from your own mailbox, tracks each deadline and reply, guides you through the data hygiene steps email cannot fix, and exports a tamper-evident OAIC escalation bundle when a business does not respond.

**Status: milestones M0 to M2, M3a and M4 complete.** HadesHelm has a sourced [register](registry/README.md) of Australian entities, prepares request letters for you to send yourself, opens people-search pages with `scan`, runs a zero-PII `demo`, records each letter, the day you sent it and each answer, lists what to do next with each request's dates, verifies its hash-chained log with `audit`, exports plaintext backups and OAIC escalation bundles (`export --escalation`), and keeps a checklist of data hygiene steps with your progress. The [plan](docs/plan.md) sets out what comes next.

## Formerly GhostSoap

HadesHelm was called GhostSoap until December 2026. Old links to `github.com/yungSNAT/GhostSoap` redirect here, but the old site address does not, so use [yungsnat.github.io/HadesHelm](https://yungsnat.github.io/HadesHelm/). The command is now `hadeshelm`. What GhostSoap saved keeps working: if there is no HadesHelm data folder, HadesHelm uses the GhostSoap one; `GHOSTSOAP_HOME` still works when `HADESHELM_HOME` is not set; `GS-` tags in letters you already sent are still recognised, though new letters get `HH-` tags; and `forget`, `clean` and `audit` still recognise GhostSoap's drafts, exports, escalation bundles and hash chain.

If a draft folder contains manifests from both versions, HadesHelm leaves the drafts and both manifests in place. Use a separate `--out` folder for new drafts.

## Install

There is no prebuilt download yet, so you need [Git](https://git-scm.com/) and [Rust](https://rustup.rs/). This builds HadesHelm and shows what it would send. It needs none of your details and sends nothing.

```bash
cargo install --git https://github.com/yungSNAT/HadesHelm hadeshelm --locked
hadeshelm plan --pack start-here
```

That installs the latest commit on the default branch. To build from a clone instead, run `git clone https://github.com/yungSNAT/HadesHelm`, then `cargo install --locked --path .` inside it.

You should see a list of businesses, each with how to contact it and what would be asked, starting with:

```text
letter  equifax-marketing-au  by email to customercomplaintsAU@equifax.com
    app7-no-marketing (APP 7.6(c), 7.7(a); a reasonable period, OAIC guide 30 days)
    app7-no-facilitation (APP 7.6(d), 7.7(a); a reasonable period, OAIC guide 30 days)
    app7-source (APP 7.6(e), 7.7(b); a reasonable period, OAIC guide 30 days)
    details used: full name, email, phone, address
```

## Use

```bash
hadeshelm init                                   # your details, encrypted under a passphrase
hadeshelm registry list --query equifax          # find a business by its name or legal entity
hadeshelm registry check-form experian-marketing-au --page saved.html # what its form asks of you
hadeshelm plan --pack start-here                 # what would be sent, to whom and why
hadeshelm draft --pack start-here                # write the letters to the drafts folder
hadeshelm scan --open                            # open people-search sites' own pages in your browser
hadeshelm sent HH-7K3QX                          # record a letter as sent, by the tag in its subject
hadeshelm reply HH-7K3QX acknowledged            # record an answer
hadeshelm status                                 # what to do next, overdue first, with dates
hadeshelm status --due --json                    # dated requests and counts for the full tracker
hadeshelm clean                                  # delete the drafts once sent
hadeshelm demo                                   # zero-PII dry-run status, checklist and HTML preview
hadeshelm audit --list                           # verify the SHA-256 hash-chained OAIC audit log
hadeshelm export                                 # plaintext backup + SHA-256 manifest (or --escalation TAG)
hadeshelm forget                                 # delete your profile, records and drafts
hadeshelm law                                    # each request's legal basis and deadline
hadeshelm law --replies                          # what each reply or refusal reason means
hadeshelm checklist --next                       # the next data hygiene step, with its official page
hadeshelm completions bash                       # shell completions (bash, zsh, fish, powershell or elvish)
```

`plan` and `draft` take `--pack` or `--entry` (repeatable). Without `--lever`, they ask each business to stop direct marketing, to stop passing your details to other marketers and to say where it got them (APP 7). Other requests are named with `--lever`. Requests that return your details or need your own words go to one business at a time, and those that need your own words take `--detail`, for example `hadeshelm draft --entry equifax-au --lever s20t-correction --detail "The default listed for 2024 is not mine."`. Each letter includes only the details that business needs. Overseas people-search sites, and services whose privacy policy names an overseas company with no ABN (Indeed, LinkedIn), get no letter: HadesHelm has not established that Australian privacy law reaches them (it can reach an overseas business that carries on business in Australia, under section 5B), so it names a page of their own to check (a people-search site's search page, or the privacy or help page for Indeed and LinkedIn) and their own opt-out or privacy request form instead.

Packs: `start-here`, `marketing`, `people-search`, `property`, `credit`, `loyalty`, `recruitment`, `data-breaches`, `telecommunications`, `banks-and-lenders`, `insurers` and `retail`. To ask a business you no longer deal with to destroy or de-identify your details (APP 11.2), name that request, for example `hadeshelm draft --entry hays-au --lever app11-destroy` (add the APP 7 levers too if you want both). With `--pack`, the request goes to every business in the pack that accepts it, including any you still deal with or work through, so use a pack only if you have left them all. Only you know whether you still deal with a business, so for consumer firms choose the ones you have left with `--entry`, for example `--entry optus-au --lever app11-destroy`. SEEK is in no pack. `--entry seek-au` alone asks SEEK for the APP 7 requests. A named lever replaces those, so to ask it as well to destroy what it no longer needs, name all 3: `--entry seek-au --lever app7-no-marketing --lever app7-source --lever app11-destroy`. Neither closes your SEEK account. Records of your employment through an agency, for example as a labour-hire worker, may be exempt from the Privacy Act (section 7B(3)); your records as a candidate are not.

Drafts default to `.eml` files (`X-Unsent: 1`, sanitised RFC 5322 headers) your mail program opens ready to review and send, or text files to post or paste into a web form; `--format eml` (or `--format text`) selects the format explicitly, `--format pdf` writes letters to post as A4 PDFs to print (email stays `.eml`) embedding a font subset for a letter whose details use Central European, Turkish or Vietnamese Latin, Greek, Cyrillic or the 6,763 simplified Chinese characters of GB 2312 (in mainland forms, also for a Japanese or traditional name written in them), and refuses one with any other character, such as Korean, Japanese kana, a traditional-only or rarer hanzi (喆) or a combining mark, naming it and its code point and pointing to `--format text`, which keeps it, and `draft --copy` prints them without writing files. They are written to a `drafts` folder beside your profile (or the folder `--out` names) and stay plaintext until you run `hadeshelm clean`, and your mailbox's Sent folder keeps copies. `draft` warns, without stopping, when it finds the drafts folder inside a Git working tree, where the letters could be committed, or inside a OneDrive, Dropbox or iCloud Drive folder, where they could be uploaded. It looks only in the usual places, so a folder it does not warn about may still be committed, synced or shared. Each draft is dated the day you made it, so check the date if you send it later, and text you give with `--detail` goes into the letter as you wrote it. `draft --mailto` also prints a ready-to-send link for a letter short enough for one; the link holds the whole letter, so it stays in your terminal's history.

`draft`, with or without `--copy`, also records each letter in your encrypted state file under the tag in its subject line, such as `HH-7K3QX`: the business, the channel, the requests and where the draft was written. Drafting again before you send replaces the earlier draft under the same tag, and deletes the earlier file only if it still holds what HadesHelm wrote. After a withdrawal, the next draft has a new tag so the earlier record stays as history. Once you have sent a letter, run `hadeshelm sent HH-7K3QX`; several tags can follow `sent`. It records today's date and the channel the letter was drafted for unless you give `--on 2026-11-03` or `--channel post`. Repeating it changes nothing. To change the day or channel add `--correct`, and to take the record back, because the letter was not sent after all, run `hadeshelm sent HH-7K3QX --withdraw`. Neither deletes the earlier record. When the business answers, run `hadeshelm reply HH-7K3QX <status>`, such as `fulfilled`, `refused-with-reasons --reason small-business` or `id-requested`; it applies to every request in the letter unless `--lever` names some, `--source` records a source the answer names, and `--withdraw status` takes back a wrong answer. When you first record `bounced`, `reply` also prints a link to a public register issue that names only the business and the channel, so you can report an address that may be out of date; HadesHelm sends nothing, and you remove anything about you before you submit it. A letter that bounced can only be given up (`abandoned`), and one with an answer is finished with `closed`, after which only `relisted` can be recorded. For a credit correction, `--agreed-until 2027-01-15` records a longer period you agreed to in writing. `hadeshelm status` lists every request as overdue, action needed, waiting, done or abandoned, with the law's last day or the OAIC's guide date from the day you sent it; `--due` lists only dated requests, soonest first. The law's last day is counted as the Acts Interpretation Act 1901 s 36 directs and moved past a weekend, but not past a public holiday where the business acts, which HadesHelm does not know. If the state cannot be read, `status` says DEGRADED and shows no counts. A profile made by an earlier version needs no new `init`: the first of these commands brings the state file up to date, and no earlier version can then read it.

`hadeshelm export` writes your profile and every letter's record, decrypted, to a new file alongside a `.sha256` manifest so they survive a lost device or a forgotten passphrase: `hadeshelm-export-<date>.toml` in the data folder, or the file `--out` names. Pass `--escalation <TAG>` to write a self-contained OAIC escalation bundle (`summary.txt`, `record.toml` and `manifest.sha256`) for one letter. `hadeshelm audit` verifies the tamper-evident SHA-256 hash chain across recorded sent, reply and escalation events (`--export` and `--manifest` verify backups and bundles without unlocking the vault). `hadeshelm demo` runs a zero-PII dry run using `example.com` fixtures (`--html <file>` writes a self-contained HTML preview) without touching your vault. It refuses a file or link already at that path, makes the file readable only by you on macOS and Linux (on Windows it keeps the folder's access list) and warns as `draft` does when the folder is inside a Git working tree or a sync folder. The file is plaintext: keep it private and delete it when you no longer need it. If writing the export fails, HadesHelm deletes the part it wrote, or says where it is. HadesHelm cannot read an export back yet.

`hadeshelm forget` lists what it will delete and asks you to type `forget` (`--yes` skips the question): the state file, exports it wrote under their default name in the data folder, and the drafts HadesHelm wrote in its drafts folder and in each folder the state records from `draft --out`, but only drafts that still hold what HadesHelm wrote; other files stay, as do exports you wrote elsewhere with `export --out`. `--no-passphrase` deletes without reading the state, so the `--out` folders are not looked in. It leaves a recorded folder that has since become a link, and reports it and each other path it cannot delete, then carries on. HadesHelm keeps nothing in the system keyring. Deleting does not erase: the disk may still hold what was deleted.

`hadeshelm checklist` lists data hygiene steps that letters do not cover, such as a breach check, your credit reports, a credit ban after fraud, the Do Not Call Register, a silent number and silent enrolment, each linked to its official page with the day the page was checked. `--next` shows the next step in full. Your progress is kept in your encrypted state: `hadeshelm checklist done breach-check` marks a step done (`--on` gives another day), `not-for-me` marks one that does not apply to you and `clear` removes a mark. A step marked done comes back as 'check again' once its re-check interval has passed. `--no-passphrase` lists the steps without your progress. HadesHelm submits nothing for you.

If you edit a draft or write your own words, `hadeshelm check <file>` warns of claims the law table does not support: a sentence that holds a word for erasing and a legal source or a word of duty, the GDPR, California's privacy law, foreign article numbers and time periods written as a number and a unit. A flag may be harmless. To check `--detail` text, save it to a file first. The check matches words and never stops you sending. It passes the law table's own wording wherever it appears, even where that row does not apply to the business you are writing to, and it refuses a file it cannot match, with the same warnings: an empty file, HTML, or a base64 or quoted-printable mail body. No warning does not mean a letter is accurate or legally sound, and the check is not legal advice.

## What replies mean

HadesHelm is draft-only by design: it never reads your mailbox, sends replies or chases businesses for you. You review and send each letter from your own mailbox, record each answer with `hadeshelm reply <tag> <answer>`, and `hadeshelm status` then lists what to do next. It sorts each request into one of 5 states (`action` in [`src/core/tracker/reply.rs`](src/core/tracker/reply.rs)):

| State | Answers that put a request there |
| --- | --- |
| Overdue | `sent` or `acknowledged`, and the deadline has passed |
| Waiting | `sent` or `acknowledged` before the deadline; `escalated` |
| Done | `fulfilled`, `no-record`, `closed`; `suppressed` on a stop-using request (marketing, other marketers, spam unsubscribe) |
| Needed | Everything else: `drafted`, `id-requested`, `charge-quoted`, `partial`, `refused`, `refused-with-reasons`, `exempt-claimed`, `bounced`, `relisted`, and `suppressed` on any other request: you send, answer, complain or close it |
| Abandoned | `abandoned` |

The deadline comes from the law table in [`src/core/law.rs`](src/core/law.rs), the same one `hadeshelm law` prints. It is a fixed number of days where the Act sets one (10 days for credit reporting access, 30 days for a credit reporting correction), 'a reasonable period' with the OAIC's 30-day guide for most APP requests, business days for a spam unsubscribe, and none where the law sets no time (APP 11.2 and APP 13.2). For a credit correction, a longer period you agreed in writing (`hadeshelm reply --agreed-until`) replaces the statutory date. Overdue is worked out from the date each time and never stored. A request with no day count, or counted in business days, is never marked overdue. `suppressed` means the business says it stopped using the information, not that it destroyed it.

### Common replies and excuses

| Reply or `--reason` | What it means under Australian law | What to check or do next |
| --- | --- | --- |
| `id-requested` / `--reason insufficient-verification` | An APP entity must be satisfied that an access or correction request comes from you or an authorised representative (OAIC APP guidelines, paragraphs 12.15, 12.17 and 13.23), seeking only the minimum proportionate details needed or sighting rather than copying documents | Check what details the register expects; HadesHelm never stores Medicare, passport or licence numbers |
| `charge-quoted` | APP 7, APP 13 and s 20K requests are free; under Spam Regulations 2021 s 7, an unsubscribe address cannot require a premium service, cost more than the usual cost of using that kind of address via the same communication technology, or require a fee or other charge payable to the sender or a related person (a carrier or carriage service provider sender's ordinary periodic carriage charges excepted), an account with the sender, person who caused the message to be sent or authoriser, or personal information beyond the address; APP 12 and s 21T access requests are free to make, with any access charge capped at not excessive (APP 12.8, s 21T(6)); s 20R credit access is free once every 3 months (s 20R(5)) and otherwise capped at not excessive (s 20R(6)) | Compare the quote against `hadeshelm law` and dispute any prohibited fee or excessive access charge |
| `--reason not-direct-marketing` | APP 7 applies only to direct marketing and yields only to the extent that the Spam Act, Do Not Call Register Act or Interactive Gambling Act 2001 Part 7B Division 5 applies (APP 7.8) | If the business holds your details for other purposes, APP 12 (access) and APP 13 (correction) can still apply |
| `--reason small-business` | Small business operator exemption applies only where annual turnover was A$3 million or less in the previous financial year (s 6D(1); current year if new, s 6D(2)) and no business that is not a small business is carried on (s 6D(3)). It is excluded under s 6D(4) and (9) if the business exceeded A$3 million in an earlier relevant financial year (s 6D(4)(a)), provides a health service and holds any health information other than in an employee record (s 6D(4)(b)), discloses personal information for a benefit, service or advantage or provides a benefit, service or advantage to collect it (s 6D(4)(c) and (d), subject to s 6D(5) to (8)), is a Commonwealth contract service provider or credit reporting body (s 6D(4)(e) and (f)), or is related to a body corporate that carries on a business that is not a small business (s 6D(9)). Separately, s 6E applies the Act to specified activities as if the operator were an organisation, and s 6EA allows opting in | Check its turnover history, group links, regulated role, s 6E activities, s 6EA opt-in and whether it trades in personal information before accepting the exemption |
| `--reason outside-jurisdiction` | Privacy Act s 5B(1A) and (3) can still reach an overseas business that carries on business in Australia | Check for an Australian link; for overseas sites with no established ABN, use their opt-out form if offered |
| `refused` / `refused-with-reasons` / `exempt-claimed` | Refusing access under APP 12.2 or 12.3 (or access in the requested manner, APP 12.9) or refusing APP 13 correction (APP 13.3) requires written reasons (except to the extent unreasonable) and complaint options (Part IIIA has separate notice rules for credit requests); OAIC APP guidelines, paragraphs 12.18, 12.21, 13.20 and 13.22, say an entity cannot mandate a form | Check the stated ground against `hadeshelm law`, follow up or complain |
| `suppressed` | The business stopped using or disclosing your details, not that it destroyed them | Done for stop-using requests; stays 'action needed' for `app11-destroy`, access or correction |
| `partial` / `relisted` | Only part of the request was met, or your details reappeared after an earlier `fulfilled`, `suppressed` or `partial` answer (`no-record` needs a fresh request) | Follow up on the missing part or escalate |
| `bounced` | Message undelivered; `reply` prints a public register issue link with no personal details | Can only be marked `abandoned` on that tag; draft again to another channel if available |
| `escalated` | Recorded complaint; complain to the business first unless the OAIC considers complaining to it was not appropriate (s 40(1A); OAIC guide generally 30 days; ss 20R, 20T, 21T and 21V excepted under s 40(1B)); OAIC guidance advises generally trying a covered recognised EDR scheme (AFCA or TIO) first rather than an unconditional statutory precondition (s 41(1)(dc) and (dd)), then OAIC (which may decline complaints made over 12 months after awareness, s 41(1)(c)), or ACMA for spam | Run `hadeshelm export --escalation <TAG>` to build an OAIC bundle |

Run `hadeshelm law --replies` (or `hadeshelm law --replies --json`) for the full reply guide with statutory citations, and `hadeshelm reply --help` for every status and reason.

To leave a business out of a pack, add `--exclude-entry` with its ID to both your plan and your draft. For example, `hadeshelm plan --pack start-here --exclude-entry cotality-au` previews that pack without Cotality. You can repeat the option. Each exclusion applies to that run.

## With an AI agent

[`skills/hadeshelm/SKILL.md`](skills/hadeshelm/SKILL.md) lets an AI agent help you choose requests and explain them, using `hadeshelm plan --pack start-here --json` and `hadeshelm law --json`, which need no profile. You still run `init` and `draft` and send every letter yourself.

For an agent on your computer that reads skills, copy `skills/hadeshelm` into its skills folder. A hosted agent runs on its own computer, not yours: never put your profile there.

The skill is guidance, not a lock. It does not stop an agent that can read your files from reading plaintext drafts, so keep agents away from HadesHelm's data folder or use `hadeshelm draft --pack start-here --copy`, which writes no draft files. What an agent reads may reach its provider, including which businesses and requests you choose.

## Safety

- Your profile, the record of your letters (which businesses, which requests, the day you sent each and the folder each draft went to) and your checklist progress are encrypted with [age](https://age-encryption.org/) under your passphrase, in one file in your user data folder: `%LOCALAPPDATA%\HadesHelm` on Windows, `~/Library/Application Support/HadesHelm` on macOS, and `$XDG_DATA_HOME/hadeshelm` (by default `~/.local/share/hadeshelm`) on Linux. Set `HADESHELM_HOME` to use another folder. A lost passphrase cannot be recovered. `init` and each command that changes the file warn, without stopping, when that folder is inside a Git working tree or a OneDrive, Dropbox or iCloud Drive folder; like the drafts check, it looks only in the usual places.
- Requests for access return personal information. Make them only about yourself: requesting someone else's information may be an offence. HadesHelm never puts them in a pack.
- If someone with access to your device may be watching what you do, read eSafety's [online safety checklist](https://www.esafety.gov.au/key-topics/domestic-family-violence/online-safety-checklist) before you start.

## What leaves your machine

Nothing from HadesHelm itself: it makes no network connections, and you send each letter yourself. CI holds it to that: it fails if a known network crate or socket use reaches HadesHelm, and runs the Linux tests with no network. An AI agent you use is separate: what it reads may reach its provider. [SECURITY.md](SECURITY.md#threat-model) has the threat model.

## What it will do

- Send requests under the Australian Privacy Principles and the credit reporting rules in Part IIIA of the Privacy Act: stop direct marketing, tell me where you got my information, destroy what you no longer need, give me access, correct it.
- Keep a register of Australian data brokers, recruiters and large consumer businesses, each entry sourced and dated.
- Track deadlines and replies in an encrypted file on your computer, and export an escalation pack.

## What it will not do

- Act for you. You review and send every request yourself.
- Collect anything. There is no server, account, telemetry or analytics.
- Scrape people-search sites, solve CAPTCHAs or fill in web forms automatically.
- Promise deletion. Australian law has no general right to erasure; HadesHelm tells you what each request can and cannot achieve.

If a business does not fix the problem, complain to it first and generally give it 30 days. Where a recognised external dispute resolution scheme covers the business, generally go there before the OAIC: the Telecommunications Industry Ombudsman for telcos and the Australian Financial Complaints Authority (AFCA) for its members, such as banks, credit providers, general insurers and life insurers. AFCA says it cannot accept private health insurance complaints, and the Commonwealth Ombudsman, which takes them, is not on the OAIC's register of recognised schemes, so the register sends health insurers to the OAIC. Watch the 12-month mark whilst a scheme has your complaint: the OAIC may decide not to investigate a complaint made more than 12 months after you became aware of the act or practice (Privacy Act s 41(1)(c)), and that paragraph makes no allowance for time spent at a scheme. Expect the OAIC to take a long time. Its [2 March 2026 advice](https://www.oaic.gov.au/news/blog/handling-privacy-complaints-a-new-approach-for-a-new-era) said that, as at February 2026, it was unlikely to substantially progress a new complaint for some 6 to 12 months after lodgement unless it finds exceptional circumstances. It may decide not to investigate a complaint at all, and it will not always award compensation. `hadeshelm law` prints the dated status of the law, including what the tranche 2 Exposure Draft, which is not law, would change.

HadesHelm provides information and templates, not legal advice. For advice, contact a community legal centre or the [Office of the Australian Information Commissioner](https://www.oaic.gov.au/). For help in a language other than English, the OAIC has [translated information](https://www.oaic.gov.au/engage-with-us/translations) and asks you to call the [Translating and Interpreting Service](https://www.tisnational.gov.au/) on 131 450, then ask for 1300 363 992.

## When to choose something else

HadesHelm suits you if you want to keep your details on your own computer and send each request yourself. Other options fit other needs:

- **Someone else does the work:** paid data-removal services handle removals for you, which means giving them your details.
- **A guide rather than a tool:** free Australian opt-out guides walk through removals site by site without installing software.
- **The tool sends and follows up for you, or you live outside Australia:** comparable open source tools also run on your own computer, and some send letters from your mailbox and read the replies, which HadesHelm does not. They are built mainly for UK, EU or US privacy law, though some also write Australian letters (checked 27 November 2026).
- **A result gone from Google:** [Results about you](https://support.google.com/websearch/answer/12719076) asks Google to drop a result from Search. The information stays on the source page, so it complements a request to the site.
- **Whether a breach exposed you:** [Have I Been Pwned](https://haveibeenpwned.com/) checks whether your email address is in a known data breach. If identity documents leaked, [IDCARE](https://www.idcare.org/), Australia's national identity and cyber incident support service, offers free support.
- **Fewer telemarketing calls:** the ACMA's [Do Not Call Register](https://www.donotcall.gov.au/) lets you register an Australian phone, mobile or fax number to opt out of most unsolicited telemarketing calls and faxes.

## Checks you can repeat

Each claim below has a public record or a command you can run from a clone.

- **Tests:** [CI](https://github.com/yungSNAT/HadesHelm/actions/workflows/ci.yml) runs the tests on Linux and Windows for every pull request and push to `main`; `cargo test --locked --workspace` runs them locally.
- **Coverage:** CI fails unless every line of Rust in the coverage report runs in a test, and uploads the report to [Codecov](https://codecov.io/gh/yungSNAT/HadesHelm). Locally, with [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) installed: `cargo llvm-cov --workspace`.
- **Static analysis:** `cargo clippy --locked --workspace --all-targets -- -D warnings` must pass in CI. [CodeQL](https://github.com/yungSNAT/HadesHelm/actions/workflows/codeql.yml), [OSV-Scanner](https://github.com/yungSNAT/HadesHelm/actions/workflows/osv-scanner.yml), [SonarCloud](https://sonarcloud.io/summary/new_code?id=EquityBot_HadesHelm) and [Codacy](https://app.codacy.com/gh/yungSNAT/HadesHelm/dashboard) publish their results.
- **No network:** `cargo run --locked -p xtask -- no-network` fails if a known network crate or socket use reaches HadesHelm; CI runs it and runs the Linux tests with no network.
- **Audit log hash chain:** `hadeshelm demo` builds and verifies a synthetic chain without touching your data; `hadeshelm audit` verifies your own, and `hadeshelm audit --export <file>` verifies a plaintext backup without unlocking your state.
- **Encrypted state:** your state file is in the [age](https://age-encryption.org/) format, so its first line is the age header: on Linux, `head -c 21 ~/.local/share/hadeshelm/state.age` prints `age-encryption.org/v1` (the data folder for each system is under [Safety](#safety)).

## Development

HadesHelm is written in Rust; `rust-toolchain.toml` pins the compiler.

```bash
cargo build --release
```

## Credits

The banner's lettering and emblem are drawn from Cascadia Mono and Besley glyphs (SIL OFL 1.1).

## Licences

- Ryan Duguid's code is licensed under [AGPL-3.0-or-later](LICENSE). The [section 7(b) terms](NOTICE) require preserving attribution to Ryan Duguid in his retained material or the covered work's Appropriate Legal Notices. Ryan asks for a link to this repository.
- Register and checklist data (`registry/` and `checklist/`): [CC0-1.0](LICENSE-DATA), so other privacy projects can reuse it.

Versions released before this change keep the licences they were released with, including any future grants under those terms.

---

<p align="center"><sub>Your details, your mailbox, your call.<br>Reusing this code? See <a href="#licences">Licences</a> and the <a href="NOTICE">attribution terms</a>.<br>Made by <a href="https://github.com/yungSNAT">yungSNAT</a>. <i>Ad gloriam eius, non meam.</i></sub></p>
