// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

//! The law table: each lever's legal basis, deadline and charge rule, with citations.
//!
//! Every value rests on the primary texts in [`SOURCES`] (including the Privacy Act 1988
//! compilation C2026C00227, in force from 4 June 2026; Acts Interpretation Act 1901
//! compilation C2026C00117; Spam Act 2003 compilation C2016C00614; Spam Regulations 2021
//! F2021L00285; Do Not Call Register Act 2006 compilation C2021C00356; Interactive Gambling Act
//! 2001 compilation C2024C00646; and the OAIC's APP guidelines, chapters 7, 12 and 13).
//! Adding a lever needs a `Lever` variant, a row here and a letter; the match below makes a
//! missing row a compile error.

use serde::{Deserialize, Serialize};

use crate::core::register::Lever;
use crate::core::tracker::{Reason, Status};

/// The legal texts the table cites, with the version read.
pub const SOURCES: [&str; 7] = [
    "Privacy Act 1988 (Cth), compilation C2026C00227, in force from 4 June 2026",
    "Acts Interpretation Act 1901 (Cth), compilation C2026C00117, in force from 28 March 2026, s 36 (counting periods)",
    "Spam Act 2003 (Cth), compilation C2016C00614",
    "Spam Regulations 2021 (Cth), F2021L00285",
    "Do Not Call Register Act 2006 (Cth), compilation C2021C00356, in force from 1 September 2021",
    "Interactive Gambling Act 2001 (Cth), compilation C2024C00646, in force from 14 October 2024",
    "OAIC, Australian Privacy Principles guidelines, chapters 7, 12 and 13, read 25 October 2026",
];

/// The day the status lines below were read in their primary sources, unless a line gives
/// its own date.
pub const STATUS_READ: &str = "5 November 2026";

/// Where the law stands around the table: the sources are in the plan, section 3. A
/// statement about tranche 2 describes a draft and must say so.
pub const STATUS: [&str; 7] = [
    "In force: Privacy Act 1988 compilation C2026C00227. The Federal Register ends that version on 10 December 2026 and has not yet registered the next compilation.",
    "From 10 December 2026: APP 1.7 to 1.9 require a privacy policy to describe certain automated decisions. That is a transparency duty: it gives you no request to make, so no lever uses it.",
    "Children's Online Privacy Code (read 6 November 2026): s 26GC(10) requires the Commissioner to develop and register it within 24 months of Royal Assent on 10 December 2024, which the OAIC gives as 10 December 2026. The OAIC consulted on an Exposure Draft until 5 June 2026, and the Federal Register lists no such code yet. It would bind APP entities providing certain online services likely to be accessed by children. No lever uses it.",
    "From 1 January 2027: the Interactive Gambling Amendment (Gambling Reform) Act 2026, sch 1 items 46 and 47, adds s 33C(1)(h) and inserts 'and subsection 62P(2)' in APP 7.8(aa). APP 7.8 limits APP 7, which the app7 levers rest on, so reread it then. No lever changes on the face of the items.",
    "Tranche 2: the Privacy Amendment (Personal Data Protection) Bill 2026 is an Exposure Draft, not law, and may change. Consultation closed on 18 September 2026, and the draft's commencement table is blank.",
    "The Exposure Draft would replace APP 7 and add a right to erasure against large digital platforms only. Neither applies today: every lever above rests on the law in force.",
    "OAIC complaints: as at February 2026 the OAIC said it was unlikely to substantially progress a new complaint for some 6 to 12 months after lodgement, unless it finds exceptional circumstances, and it need not investigate every complaint. Where a recognised external dispute resolution scheme covers the business, such as the TIO or AFCA, generally try that scheme first, but the OAIC may decide not to investigate a complaint made more than 12 months after you became aware of the act or practice (s 41(1)(c)).",
];

/// When the entity must act. A request keeps the deadline it was drafted under (state format
/// 2), whose kind must be the one its lever's law gives, so a change to a lever's kind, or to
/// how a kind is written, is a change of format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Deadline {
    /// A fixed number of days that begins after the day the request is made, which that
    /// day is not counted in (s 20R(3); Acts Interpretation Act 1901 s 36(1) item 6).
    DaysAfter(u16),
    /// A fixed number of days that starts on the day the request is made, which is counted
    /// (ss 20T(2)(a), 21V(2)(a); Acts Interpretation Act 1901 s 36(1) item 2). Format 2 as
    /// first merged wrote both fixed periods as `days`; reading the state renames each to
    /// its lever's kind.
    DaysStarting(u16),
    /// Business days in the place the message was sent to (Spam Act Sch 2 cl 6(2)).
    BusinessDays(u16),
    /// 'A reasonable period', with the OAIC's general guide in days where it gives one.
    Reasonable { guide_days: Option<u16> },
    /// The law sets no time for a response.
    NotStated,
}

/// One row of the law table.
#[derive(Debug, Clone, Copy)]
pub struct Law {
    /// What the user asks for, as a heading.
    pub title: &'static str,
    /// The provisions that give the request and its deadline.
    pub provision: &'static str,
    pub deadline: Deadline,
    /// The deadline as a letter states it, with its citation.
    pub deadline_text: &'static str,
    /// Whether the entity may charge, with its citation.
    pub charge: &'static str,
}

/// The law table row for `lever`.
#[allow(clippy::too_many_lines)] // one arm per lever; splitting it would only scatter the table
pub fn law(lever: Lever) -> Law {
    const APP7_FREE: &str =
        "No charge may be made for making or giving effect to the request (APP 7.7).";
    const APP13_FREE: &str = "No charge may be made for the request, the correction or associating a statement (APP 13.5(b)).";
    match lever {
        Lever::App7NoMarketing => Law {
            title: "Stop sending me direct marketing",
            provision: "APP 7.6(c), 7.7(a)",
            deadline: Deadline::Reasonable {
                guide_days: Some(30),
            },
            deadline_text: "within a reasonable period after the request is made (APP 7.7(a)), which the OAIC's APP guidelines say would generally be no more than 30 days (paragraph 7.37)",
            charge: APP7_FREE,
        },
        Lever::App7NoFacilitation => Law {
            title: "Stop using or disclosing my information for other organisations' direct marketing",
            provision: "APP 7.6(d), 7.7(a)",
            deadline: Deadline::Reasonable {
                guide_days: Some(30),
            },
            deadline_text: "within a reasonable period after the request is made (APP 7.7(a)), which the OAIC's APP guidelines say would be no more than 30 days (paragraph 7.41)",
            charge: APP7_FREE,
        },
        Lever::App7Source => Law {
            title: "Tell me where you got my information",
            provision: "APP 7.6(e), 7.7(b)",
            deadline: Deadline::Reasonable {
                guide_days: Some(30),
            },
            deadline_text: "within a reasonable period after the request is made, unless it is impracticable or unreasonable to do so (APP 7.7(b)); the OAIC's APP guidelines say a reasonable period would generally be 30 days unless special circumstances apply (paragraph 7.47)",
            charge: APP7_FREE,
        },
        Lever::App11Destroy => Law {
            title: "Destroy or de-identify information you no longer need",
            provision: "APP 11.2",
            deadline: Deadline::NotStated,
            deadline_text: "APP 11.2 sets no timeframe; it requires reasonable steps to destroy or de-identify personal information an entity no longer needs for a permitted purpose",
            charge: "APP 11.2 is an obligation on the entity, not a request; it provides for no charge.",
        },
        Lever::App12 => Law {
            title: "Give me access to the personal information you hold about me",
            provision: "APP 12.1, 12.4(a)(ii)",
            deadline: Deadline::Reasonable {
                guide_days: Some(30),
            },
            deadline_text: "within a reasonable period after the request is made (APP 12.4(a)(ii)), which the OAIC's APP guidelines say should not exceed 30 calendar days (paragraph 12.67)",
            charge: "No charge may be made for making the request, and any charge for giving access must not be excessive (APP 12.8).",
        },
        Lever::App13 => Law {
            title: "Correct personal information that is wrong",
            provision: "APP 13.1, 13.5(a)(ii)",
            deadline: Deadline::Reasonable {
                guide_days: Some(30),
            },
            deadline_text: "within a reasonable period after the request is made (APP 13.5(a)(ii)), which the OAIC's APP guidelines say should not exceed 30 calendar days (paragraph 13.63)",
            charge: APP13_FREE,
        },
        Lever::App13NotifyRecipients => Law {
            title: "Notify the entities you disclosed my information to if you correct it",
            provision: "APP 13.2",
            deadline: Deadline::NotStated,
            deadline_text: "APP 13.2 sets no timeframe; it requires reasonable steps to give the notification unless it is impracticable or unlawful to do so",
            charge: "APP 13.2 sets no charge rule of its own; APP 13.5(b) bars charging for a correction request or a statement request.",
        },
        Lever::App13Statement => Law {
            title: "Associate my statement with the information if you refuse to correct it",
            provision: "APP 13.4, 13.5(a)(ii)",
            deadline: Deadline::Reasonable {
                guide_days: Some(30),
            },
            deadline_text: "within a reasonable period after the request is made (APP 13.5(a)(ii)), which the OAIC's APP guidelines say should not exceed 30 calendar days (paragraph 13.63)",
            charge: APP13_FREE,
        },
        Lever::S20rAccess => Law {
            title: "Give me access to my credit reporting information",
            provision: "Privacy Act s 20R(1), (3)",
            deadline: Deadline::DaysAfter(10),
            deadline_text: "within a reasonable period, but not longer than 10 days, after the request is made (section 20R(3))",
            charge: "No charge may be made if no access request was made to the body in the previous 3 months (section 20R(5)); otherwise any charge must not be excessive and must not apply to making the request (section 20R(6)).",
        },
        Lever::S20tCorrection => Law {
            title: "Correct my credit information",
            provision: "Privacy Act s 20T(1), (2)",
            deadline: Deadline::DaysStarting(30),
            deadline_text: "within the period of 30 days that starts on the day the request is made, or a longer period I agree to in writing (section 20T(2))",
            charge: "No charge may be made for the request or the correction (section 20T(5)).",
        },
        Lever::S20kBan => Law {
            title: "Do not use or disclose my credit reporting information during a ban period",
            provision: "Privacy Act s 20K(1)–(3)",
            deadline: Deadline::NotStated,
            deadline_text: "the ban period starts when the request is made and ends 21 days after the day it is made, unless extended (section 20K(3))",
            charge: "No charge may be made for the request or for giving effect to it (section 20K(6)).",
        },
        Lever::S21tAccess => Law {
            title: "Give me access to my credit eligibility information",
            provision: "Privacy Act s 21T(1), (3)",
            deadline: Deadline::Reasonable { guide_days: None },
            deadline_text: "within a reasonable period after the request is made (section 21T(3))",
            charge: "Any charge for giving access must not be excessive and must not apply to making the request (section 21T(6)).",
        },
        Lever::S21vCorrection => Law {
            title: "Correct my credit information",
            provision: "Privacy Act s 21V(1), (2)",
            deadline: Deadline::DaysStarting(30),
            deadline_text: "within the period of 30 days that starts on the day the request is made, or a longer period I agree to in writing (section 21V(2))",
            charge: "No charge may be made for the request or the correction (section 21V(5)).",
        },
        Lever::SpamUnsubscribe => Law {
            title: "Stop sending me commercial electronic messages",
            provision: "Spam Act 2003 s 18; Sch 2 cl 6",
            deadline: Deadline::BusinessDays(5),
            deadline_text: "at the end of the period of 5 business days beginning on the day this email is sent (Spam Act 2003, Schedule 2, clause 6(1)(e))",
            charge: "Using the unsubscribe address must not require a premium service, cost more than the usual cost of using that kind of address via the same communication technology, or require a fee or other charge payable to the sender or a related person (ordinary periodic carriage charges of a carrier or carriage service provider sender excepted), an account with the sender, person who caused the message to be sent or authoriser, or personal information other than the address itself (Spam Regulations 2021, section 7).",
        },
    }
}

/// One entry in the reply and excuse guide (`hadeshelm law --replies`).
#[derive(Debug, Clone, Copy)]
pub struct ReplyGuide {
    /// `"status"` for a recorded reply status, or `"reason"` for a refusal `--reason`.
    pub kind: &'static str,
    /// The state-file kebab-case name (set by `draft`, `sent` or `hadeshelm reply`, such as
    /// `id-requested` or `small-business`).
    pub name: &'static str,
    /// What the reply or ground means in Australian privacy law and HadesHelm.
    pub meaning: &'static str,
    /// The legal basis or guideline that applies, if any.
    pub basis: Option<&'static str>,
    /// What HadesHelm does and what to check or do next.
    pub next: &'static str,
}

/// Reply-guide row for `status`.
#[allow(clippy::too_many_lines)] // one arm per status; splitting it would only scatter the table
pub fn status_guide(status: Status) -> ReplyGuide {
    let (name, meaning, basis, next) = match status {
        Status::Drafted => (
            "drafted",
            "Recorded by `draft`; nothing has been sent yet.",
            None,
            "Review and send the draft from your own mailbox, then run `hadeshelm sent <TAG>`; `status` lists it under 'action needed'.",
        ),
        Status::Sent => (
            "sent",
            "Recorded as sent; no answer has been recorded yet.",
            Some(
                "Deadlines run from the recorded send date, never the draft date; under APP 13.4 and APP 13.5, a request to associate a statement follows a correction refusal and its OAIC guide response period runs from the statement request itself when sent as a standalone post-refusal request (or from the recorded correction refusal when `app13-statement` was bundled conditionally with `app13`); statutory periods are counted under Acts Interpretation Act 1901 s 36.",
            ),
            "Wait for a reply or record one with `hadeshelm reply <TAG> <status>`; `status` moves it from 'waiting' to 'overdue' once its statutory or OAIC guide date passes (business-day and undated deadlines never become overdue).",
        ),
        Status::Acknowledged => (
            "acknowledged",
            "The business says it received your request and has not yet given a substantive answer.",
            Some("Acknowledgement alone does not extend a statutory or OAIC guide period."),
            "Keep waiting (`status` lists it under 'waiting', then 'overdue' once its statutory or OAIC guide date passes; business-day and undated deadlines never become overdue) and record the substantive answer when it arrives.",
        ),
        Status::IdRequested => (
            "id-requested",
            "The business asked for proof of identity before acting on your request.",
            Some(
                "OAIC APP guidelines, paragraphs 12.15, 12.17 and 13.23 (for an access or correction request, an APP entity must be satisfied the request comes from you or an authorised representative, using proportionate minimum details or sighting before document copies).",
            ),
            "Ask what the business needs to verify and whether it can check details it already holds or sight a document. If you continue, use its verified contact channel. Keep document numbers out of HadesHelm and record the outcome.",
        ),
        Status::ChargeQuoted => (
            "charge-quoted",
            "The business quoted a fee before acting.",
            Some(
                "APP 7.7, APP 13.5(b), s 20K(6) and ss 20T(5) and 21V(5) must be free; under Spam Regulations 2021 s 7, using an unsubscribe address cannot require a premium service, cost more than the usual cost of using that kind of address via the same communication technology, or require a fee or other charge payable to the sender or a related person (ordinary periodic carriage charges of a carrier or carriage service provider sender excepted), an account with the sender, person who caused the message to be sent or authoriser, or personal information other than the address itself; APP 12.8 and s 21T(6) bar making-request charges and excessive access charges; s 20R(5) is free if no access request was made in the previous 3 months, otherwise s 20R(6) caps any access charge at not excessive and bars making-request charges.",
            ),
            "Check the lever's charge rule with `hadeshelm law`: push back on any prohibited charge or excessive access charge, or decide whether to pay.",
        ),
        Status::Fulfilled => (
            "fulfilled",
            "The business says it did what the request asked.",
            None,
            "Check the result (for `app7-source`, record any named upstream source with `--source`); `status` moves it to 'done'.",
        ),
        Status::Partial => (
            "partial",
            "The business did only part of what the request asked (such as giving access with records missing).",
            None,
            "Ask for the missing part or complain ('action needed' in `status`).",
        ),
        Status::Suppressed => (
            "suppressed",
            "The business says it stopped using or disclosing your information, not that it destroyed or de-identified it.",
            Some(
                "Suppression is not erasure: Australian law has no general right to erasure (APP 11.2 is an entity duty, not an individual right).",
            ),
            "Counts as 'done' for stop-using requests (`app7-no-marketing`, `app7-no-facilitation`, `spam-unsubscribe`); stays 'action needed' for `app11-destroy`, access or correction.",
        ),
        Status::NoRecord => (
            "no-record",
            "The business says it holds no personal information about you.",
            None,
            "Keep the record (`status` moves it to 'done'); if your details appear there later, draft and send a fresh request (`relisted` applies only after `fulfilled`, `suppressed` or `partial`).",
        ),
        Status::RefusedWithReasons => (
            "refused-with-reasons",
            "The business refused the request and gave written reasons.",
            Some(
                "APP 12.9 (for refusals under APP 12.2 or 12.3, or refusals of the requested access manner) and APP 13.3 (for correction refusals) require written reasons (except to the extent that it would be unreasonable to do so) and complaint options (with separate written-notice rules under Part IIIA for credit requests); APP 13.4 lets you ask to associate a statement if a correction is refused.",
            ),
            "Check the ground recorded with `--reason` (see the reason rows), then follow up, complain to the business or escalate ('action needed' in `status`).",
        ),
        Status::Refused => (
            "refused",
            "The business refused the request without giving written reasons.",
            Some(
                "APP 12.9 (for refusals under APP 12.2 or 12.3, or refusals of the requested access manner) and APP 13.3 (for correction refusals) require written reasons (except to the extent that it would be unreasonable to do so) and complaint options (with separate written-notice rules under Part IIIA for credit requests).",
            ),
            "Ask for written reasons if required, or complain to the business first ('action needed' in `status`).",
        ),
        Status::ExemptClaimed => (
            "exempt-claimed",
            "The business claims the Privacy Act or the cited provision does not apply to it.",
            Some(
                "See the `--reason` grounds (`small-business`, `not-direct-marketing`, `outside-jurisdiction`) for statutory carve-outs and limits.",
            ),
            "Verify whether the claimed exemption holds before accepting it ('action needed' in `status`).",
        ),
        Status::Bounced => (
            "bounced",
            "The message came back undelivered, so the business never received it.",
            None,
            "Only `abandoned` can follow `bounced` on that tag; optionally open the public register issue link (removing anything about you), then check another channel and draft again.",
        ),
        Status::Relisted => (
            "relisted",
            "After the business recorded `fulfilled`, `suppressed` or `partial` on your request, your information is in use or on show again.",
            None,
            "Only allowed after an earlier `fulfilled`, `suppressed` or `partial` record; reopens a `closed` request under 'action needed' to follow up or escalate (otherwise send a fresh request).",
        ),
        Status::Escalated => (
            "escalated",
            "You recorded a complaint to the business, an external dispute resolution scheme or a regulator.",
            Some(
                "Complain to the business first unless the OAIC considers complaining to it was not appropriate (Privacy Act s 40(1A); OAIC guide generally 30 days; ss 20R, 20T, 21T and 21V excepted under s 40(1B)); OAIC guidance advises generally trying a covered recognised EDR scheme such as AFCA or the TIO first (not an unconditional statutory prerequisite, though the OAIC may decline under s 41(1)(dc) and (dd)), and the OAIC may decline complaints made more than 12 months after awareness (s 41(1)(c)); Spam Act breaches go to the ACMA.",
            ),
            "Run `hadeshelm export --escalation <TAG>` to build an OAIC bundle (`status` lists it under 'waiting'); record `closed` or another outcome once resolved.",
        ),
        Status::Closed => (
            "closed",
            "You finished with a request that received an answer (`status` moves it to 'done').",
            None,
            "Nothing left to do unless your details reappear after an earlier `fulfilled`, `suppressed` or `partial` answer, in which case record `relisted`; otherwise draft and send a fresh request.",
        ),
        Status::Abandoned => (
            "abandoned",
            "You gave up on the request without a substantive answer (`status` moves it to 'abandoned').",
            None,
            "Nothing left on this tag; use `hadeshelm reply <TAG> --withdraw status` only if recorded by mistake.",
        ),
    };
    ReplyGuide {
        kind: "status",
        name,
        meaning,
        basis,
        next,
    }
}

/// Reply-guide row for a refusal `reason`.
pub fn reason_guide(reason: Reason) -> ReplyGuide {
    let (name, meaning, basis, next) = match reason {
        Reason::NotDirectMarketing => (
            "not-direct-marketing",
            "The business says it does not use or disclose your information for direct marketing.",
            Some(
                "APP 7 applies only where information is used or disclosed for direct marketing, and is displaced only to the extent that the Spam Act 2003, Do Not Call Register Act 2006 or Interactive Gambling Act 2001 Part 7B Division 5 applies (APP 7.8).",
            ),
            "If it still holds your details for other purposes, APP 12 (access) and APP 13 (correction) can still apply.",
        ),
        Reason::SmallBusiness => (
            "small-business",
            "The business claims the Privacy Act small business operator exemption (annual turnover A$3 million or less for the previous financial year, s 6D(1), or current year if new, s 6D(2), carrying on no business that is not a small business, s 6D(3)).",
            Some(
                "Privacy Act s 6D(4) and (9) exclude a small business from the exemption if it had annual turnover over A$3 million in a relevant prior financial year (s 6D(4)(a)), provides a health service and holds any health information except in an employee record (s 6D(4)(b)), discloses personal information for a benefit, service or advantage or provides a benefit, service or advantage to collect it (s 6D(4)(c) and (d), subject to s 6D(5) to (8) exceptions), is a contracted service provider for a Commonwealth contract or a credit reporting body (s 6D(4)(e) and (f)), or is related to a body corporate that carries on a business that is not a small business (s 6D(9)); separately, s 6E applies the Act to specified acts, practices or activities as if an organisation, and s 6EA allows opt-in.",
            ),
            "Check its turnover history, corporate group links, regulated role (s 6D(4) and (9), s 6E, s 6EA) and whether it trades in personal information before accepting the refusal.",
        ),
        Reason::OutsideJurisdiction => (
            "outside-jurisdiction",
            "The business claims Australian privacy law does not reach it.",
            Some(
                "Privacy Act s 5B(1A) and (3) can still reach an overseas organisation that carries on business in Australia.",
            ),
            "Check whether the business carries on business in Australia; for overseas sites with no established ABN, use their opt-out form if offered.",
        ),
        Reason::InsufficientVerification => (
            "insufficient-verification",
            "The business says it could not verify your identity from what you sent.",
            Some(
                "OAIC APP guidelines, paragraphs 12.15, 12.17 and 13.23 (for an access or correction request, an APP entity must be satisfied the request comes from you or an authorised representative, using proportionate verification); paragraphs 12.18, 12.21, 13.20 and 13.22 (no mandatory form or reason).",
            ),
            "Check the identity fields in the register. Ask which details did not match and whether the business can verify you from its existing records or by sighting a document. You can then decide whether to continue.",
        ),
        Reason::Other => (
            "other",
            "Another ground the business gave (`--note` records its words).",
            Some(
                "APP 12.3 lists the 10 statutory refusal grounds for access; the OAIC APP guidelines, paragraphs 12.18, 12.21, 13.20 and 13.22, say an entity cannot mandate a particular form or require you to explain why you are asking.",
            ),
            "Check the stated ground against `hadeshelm law`, then follow up, complain to the business or escalate.",
        ),
    };
    ReplyGuide {
        kind: "reason",
        name,
        meaning,
        basis,
        next,
    }
}

/// All reply statuses and refusal reasons in display order (`hadeshelm law --replies`).
pub fn reply_guide() -> Vec<ReplyGuide> {
    Status::ALL
        .into_iter()
        .map(status_guide)
        .chain(Reason::ALL.into_iter().map(reason_guide))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::core::named;

    use super::*;

    #[test]
    fn verification_replies_offer_options_besides_sending_a_copy() {
        for guide in [
            status_guide(Status::IdRequested),
            reason_guide(Reason::InsufficientVerification),
        ] {
            assert!(guide.next.contains("sight"));
            assert!(
                guide.next.contains("already holds") || guide.next.contains("existing records")
            );
        }
        assert!(
            status_guide(Status::IdRequested)
                .next
                .contains("Keep document numbers out")
        );
    }

    #[test]
    fn reply_guide_covers_every_status_and_reason_by_exact_name() {
        let rows = reply_guide();
        assert_eq!(rows.len(), Status::ALL.len() + Reason::ALL.len());
        let unique: BTreeSet<&str> = rows.iter().map(|r| r.name).collect();
        assert_eq!(unique.len(), rows.len());
        for status in Status::ALL {
            let row = status_guide(status);
            assert_eq!(row.kind, "status");
            assert_eq!(row.name, named(status));
            assert!(!row.meaning.is_empty());
            assert!(!row.next.is_empty());
        }
        for reason in Reason::ALL {
            let row = reason_guide(reason);
            assert_eq!(row.kind, "reason");
            assert_eq!(row.name, named(reason));
            assert!(!row.meaning.is_empty());
            assert!(row.basis.is_some());
            assert!(!row.next.is_empty());
        }
        assert!(
            status_guide(Status::NoRecord)
                .next
                .contains("fresh request")
        );
        assert!(status_guide(Status::Closed).next.contains("fulfilled"));
    }

    #[test]
    fn reply_guide_and_sources_reflect_verified_australian_provisions() {
        for (status, basis_needle) in [
            (Status::Sent, "APP 13.4"),
            (Status::Sent, "from the statement request itself"),
            (Status::Sent, "standalone post-refusal request"),
            (Status::Sent, "bundled conditionally with `app13`"),
            (Status::IdRequested, "an APP entity must be satisfied"),
            (Status::IdRequested, "access or correction request"),
            (
                Status::ChargeQuoted,
                "usual cost of using that kind of address",
            ),
            (Status::Refused, "APP 12.2 or 12.3"),
            (Status::Refused, "APP 13.3"),
            (Status::Escalated, "was not appropriate"),
            (
                Status::Escalated,
                "not an unconditional statutory prerequisite",
            ),
        ] {
            let basis = status_guide(status).basis.unwrap();
            assert!(basis.contains(basis_needle), "{status:?}: {basis}");
        }
        for status in [Status::Sent, Status::Acknowledged] {
            assert!(status_guide(status).next.contains("never become overdue"));
        }
        for (reason, basis_needle) in [
            (Reason::NotDirectMarketing, "only to the extent that"),
            (Reason::Other, "OAIC APP guidelines, paragraphs 12.18"),
            (
                Reason::InsufficientVerification,
                "access or correction request",
            ),
            (Reason::SmallBusiness, "from the exemption"),
            (Reason::SmallBusiness, "s 6D(9)"),
        ] {
            let basis = reason_guide(reason).basis.unwrap();
            assert!(basis.contains(basis_needle), "{reason:?}: {basis}");
        }
        assert!(SOURCES.iter().any(|s| s.contains("C2021C00356")));
        assert!(SOURCES.iter().any(|s| s.contains("C2024C00646")));
    }

    #[test]
    fn spam_charge_and_small_business_wording_match_statute() {
        for text in [
            law(Lever::SpamUnsubscribe).charge,
            status_guide(Status::ChargeQuoted).basis.unwrap(),
        ] {
            for needle in [
                "usual cost of using that kind of address via the same communication technology",
                "fee or other charge",
                "with the sender, person who caused the message to be sent or authoriser",
            ] {
                assert!(text.contains(needle), "{text}");
            }
        }
        let small = reason_guide(Reason::SmallBusiness);
        assert!(small.meaning.contains("previous financial year"));
        assert!(small.meaning.contains("s 6D(3)"));
        let basis = small.basis.unwrap();
        for needle in [
            "except in an employee record",
            "provides a benefit, service or advantage to collect",
            "body corporate that carries on a business that is not a small business",
            "s 6E applies the Act",
            "s 6EA",
        ] {
            assert!(basis.contains(needle), "{basis}");
        }
    }
}
