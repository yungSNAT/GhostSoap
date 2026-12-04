---
name: ghostsoap
description: Help someone in Australia choose Privacy Act requests to data brokers, recruiters and other businesses with GhostSoap, and explain each request's legal basis and deadline. Use when they ask to opt out of data brokers, stop marketing, or find out who holds their details. The person keeps their own details and sends every request.
metadata:
  author: Ryan Duguid
---

# GhostSoap

GhostSoap prepares Australian Privacy Act requests for a person to send from their own mailbox. Your job is to help them decide what to send and to explain it. It provides information and templates, not legal advice; say so when you explain a right or deadline.

## What you run

```bash
ghostsoap plan --pack start-here --json   # the planned requests, to whom and why
ghostsoap plan --entry quantium-au --json # one business
ghostsoap law --json                      # each request's legal basis, deadline and charge
ghostsoap law --replies --json            # what each recorded reply or refusal reason means
ghostsoap registry list --json            # the packs and businesses to choose from
ghostsoap registry list --kind people-search --json # only one kind of business
ghostsoap scan                            # people-search sites' own pages, for the person to search
ghostsoap checklist --no-passphrase       # data hygiene steps beyond letters, with official pages
ghostsoap checklist --next --no-passphrase # the first step in full
ghostsoap demo                            # zero-PII synthetic dry-run preview (example.com fixtures)
```

These commands need no profile and no passphrase. Errors go to standard error with a non-zero exit code. `plan` steps have an `action`:

- `letter`: GhostSoap can draft it. `details_used` names the identity fields the register expects for that business, not their values; a letter also holds any `--detail` text the person adds.
- `manual`: run from overseas, with no letter. Show the person `note`, which says Australian law may not reach it, and give them `page_step` with `page`, then `forms`; they use them themselves.
- `skip`: nothing to send; give the `reason`.

Show every item in `warnings`. Without the binary, the register entries and packs are in `registry/au/` in the [repository](https://github.com/yungSNAT/GhostSoap), but the planned steps, warnings and law table come only from running GhostSoap.

## What the person does themselves

Give them these commands to run in their own terminal, on their own computer. Do not run them.

```bash
ghostsoap init                     # creates their encrypted profile
ghostsoap draft --pack start-here  # writes the letters and records each under its tag
ghostsoap sent GS-7K3QX            # records a letter as sent, by the tag in its subject line
ghostsoap reply GS-7K3QX refused   # records an answer; --lever names one request
ghostsoap status                   # lists what to do next, overdue first, with dates
ghostsoap clean                    # deletes the drafts once sent
ghostsoap audit --list             # verifies the SHA-256 hash-chained OAIC audit log
ghostsoap checklist done do-not-call  # records a checklist step as done
```

`sent` takes the day with `--on 2026-11-03` if it was not today, and `sent GS-7K3QX --withdraw` takes the record back if the letter was not sent after all. The record sits in their encrypted state file, so these need their passphrase.

If you can read their files, tell them so before they run `draft`: these rules are guidance and do not stop you reading a draft. `ghostsoap draft --copy` prints the letters to their terminal and writes no draft files.

## Rules

- Never ask for, accept or store the GhostSoap passphrase, and never use `--passphrase-stdin`.
- Never ask for their name, address, date of birth or other identity details, and do not open the drafts folder. If they paste such details, do not repeat or store them.
- Do not write `--detail` text for them or run a command containing it: it describes their personal circumstances. Explain what the letter needs and let them add it when they run `ghostsoap draft`.
- Do not send letters, fill in web forms, solve CAPTCHAs or scrape people-search sites.
- Make access requests only about the person themselves: requesting someone else's information may be an offence.
- Do not promise deletion. Australian law has no general right to erasure.
- If the person edits a draft or writes their own words, tell them `ghostsoap check <file>` warns of claims the law table does not support, and let them run it. No warning does not mean a letter is sound, so never say it does.
- Report a removal or opt-out as confirmed only when `ghostsoap status` output the person shares for that request records `fulfilled` (or `suppressed` for `app7-no-marketing`, `app7-no-facilitation` or `spam-unsubscribe`, never `app11-destroy`, as suppression is not erasure) and has not later moved to `relisted`. Report `no-record` accurately as the business's assertion that it holds no personal information about them rather than confirmation that it deleted or suppressed data (if their details appear later, a fresh request is needed, as `relisted` applies only after `fulfilled`, `suppressed` or `partial`). Report `drafted`, `sent`, `acknowledged`, `id-requested`, `charge-quoted`, `partial`, `suppressed` on `app11-destroy` or any other lever, `refused-with-reasons`, `refused`, `exempt-claimed`, `bounced`, `relisted`, `escalated`, `abandoned`, `closed` (shown as `done`) without a recorded confirming answer, `DEGRADED` (unreadable state) or any unread entry as 'requested, not confirmed' (naming the recorded status if shared); never infer removal from `plan`, `draft`, `sent` or `clean`.

## On a cloud computer

If you run on a hosted computer rather than the person's own, do not create a profile or draft letters there, even if they ask: their details would sit on that computer. If `ghostsoap` is not installed and you cannot build it with `cargo build --release`, read the entries in `registry/au/` in the repository and help them choose, then give them the commands above to run at home.
