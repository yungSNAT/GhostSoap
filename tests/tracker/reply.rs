// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: AGPL-3.0-or-later
// Additional terms under AGPL-3.0 section 7(b): see NOTICE.

//! `reply` and `status`: answers recorded lever by lever, and requests listed by action.

use super::*;

fn assert_guide_status(home: &Path, tag: &str, guide: Date) {
    let machine = done(&run(home, &["status", "--due", "--json"]));
    let json: serde_json::Value = serde_json::from_str(&machine).unwrap();
    assert_eq!(json["degraded"], false);
    assert_eq!(json["counts"]["waiting"], 2);
    assert_eq!(json["counts"]["done"], 1);
    let rows = json["requests"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    assert!(rows.iter().all(|row| row["tag"] == tag
        && row["entry"] == "cotality-au"
        && row["due_kind"] == "oaic-guide"
        && row["due_date"] == guide.to_string()));
    for private in ["a list broker", "Lara", "croft-manor", "0400"] {
        assert!(!machine.contains(private));
    }
}

fn assert_statutory_status(home: &Path, law: Date) {
    let data: serde_json::Value =
        serde_json::from_str(&done(&run(home, &["status", "--due", "--json"]))).unwrap();
    assert_eq!(data["requests"][0]["due_kind"], "statutory");
    assert_eq!(data["requests"][0]["due_date"], law.to_string());
    assert!(data["notice"].as_str().unwrap().contains("public holiday"));
}

#[test]
fn reply_records_answers_lever_by_lever_and_status_lists_them() {
    let (_tmp, home, _drafts, tag, _file) = start_drafted();
    let today = today();
    let error = refused(&run(&home, &["reply", &tag, "acknowledged"]));
    assert!(
        error.contains(&format!("{tag} is not recorded as sent")),
        "{error}"
    );
    done(&run(&home, &["sent", &tag]));

    let line = |what: &str| format!("reply   {tag}  cotality-au  {what}\n");
    let stdout = done(&run(&home, &["reply", &tag, "acknowledged"]));
    assert_eq!(stdout, line(&format!("recorded acknowledged on {today}")));
    let stdout = done(&run(&home, &["reply", &tag, "acknowledged"]));
    assert_eq!(
        stdout,
        line(&format!("already recorded acknowledged on {today}"))
    );
    let source = ["reply", &tag, "fulfilled", "--source", "a list broker"];
    assert!(refused(&run(&home, &source)).contains("name the one the source was given for"));
    done(&run(
        &home,
        &[&source[..], &["--lever", "app7-source"]].concat(),
    ));
    let marketing = ["--lever", "app7-no-marketing"];
    let refusal = [
        "reply",
        &tag,
        "refused-with-reasons",
        "--reason",
        "small-business",
    ];
    done(&run(&home, &[&refusal[..], &marketing].concat()));
    let stdout = done(&run(
        &home,
        &[&["reply", &tag, "--withdraw", "status"][..], &marketing].concat(),
    ));
    assert_eq!(stdout, line("the latest answer is withdrawn"));

    let guide = today + 30.days();
    assert_guide_status(&home, &tag, guide);
    let stdout = done(&run(&home, &["status"]));
    assert_eq!(
        stdout,
        format!(
            "overdue 0  action needed 0  waiting 2  done 1  abandoned 0\n\
             waiting        {tag}  cotality-au  app7-no-marketing  acknowledged  OAIC guide {guide}\n\
             waiting        {tag}  cotality-au  app7-no-facilitation  acknowledged  OAIC guide {guide}\n\
             done           {tag}  cotality-au  app7-source  fulfilled  OAIC guide {guide}\n"
        )
    );
    let due = done(&run(&home, &["status", "--due"]));
    assert_eq!(due.lines().count(), 4, "each has a date: {due}");
}

#[test]
fn reply_takes_only_the_answers_reasons_and_withdrawals_it_knows() {
    let (_tmp, home, _drafts, tag, _file) = start_drafted();
    done(&run(&home, &["sent", &tag]));
    for usage in [
        &["reply", &tag, "sent"][..],
        &["reply", &tag],
        &["reply", &tag, "refused", "--reason", "busy"],
        &["reply", &tag, "--withdraw", "everything"],
    ] {
        assert_eq!(run(&home, usage).status.code(), Some(2), "{usage:?}");
    }
    let state = stored(&home);
    let requests = &state.message(&tag).unwrap().requests;
    assert!(requests.iter().all(|r| r.events.is_empty()));
}

#[test]
fn a_credit_correction_shows_the_law_date_and_an_agreed_longer_period_moves_it() {
    use hadeshelm::core::deadline::past_weekend;

    let (tmp, home, drafts) = start();
    let correction = [
        "draft",
        "--entry",
        "equifax-au",
        "--lever",
        "s20t-correction",
        "--detail",
        "The default listed for 2024 is not mine.",
        "--out",
        drafts.to_str().unwrap(),
    ];
    let [tag] = tags(&done(&run(&home, &correction))).try_into().unwrap();
    done(&run(&home, &["sent", &tag]));
    let today = today();
    // 30 days that start on the day it was sent (s 20T(2)(a)).
    let law = past_weekend(today + 29.days());
    let stdout = done(&run(&home, &["status", "--due"]));
    assert!(
        stdout.contains(&format!(
            "waiting        {tag}  equifax-au  s20t-correction  sent  law's last day {law}\n"
        )),
        "{stdout}"
    );
    assert!(stdout.contains("(Acts Interpretation Act 1901 s 36(2))"));
    assert_statutory_status(&home, law);

    let until = (today + 29.days()).to_string();
    let error = refused(&run(&home, &["reply", &tag, "--agreed-until", &until]));
    assert!(
        error.contains("is not later than the law's last day"),
        "{error}"
    );
    let later = today + 45.days();
    let agreed = ["reply", &tag, "--agreed-until", &later.to_string()];
    let line =
        |what: &str| format!("reply   {tag}  equifax-au  {what} a longer period to {later}\n");
    assert_eq!(done(&run(&home, &agreed)), line("recorded"));
    assert_eq!(done(&run(&home, &agreed)), line("already recorded"));
    let moved = format!("law's last day {}", past_weekend(later));
    assert!(done(&run(&home, &["status"])).contains(&moved));
    let stdout = done(&run(&home, &["reply", &tag, "--withdraw", "extension"]));
    assert!(stdout.ends_with("the latest longer period is withdrawn\n"));

    // A draft run that stops leaves its letter marked in the list.
    let (output, _blocked) = blocked_drafts(tmp.path());
    refused(&draft_cotality(&home, &output, &[]));
    let stdout = done(&run(&home, &["status"]));
    assert!(
        stdout.contains("cotality-au  app7-no-marketing  drafted  (its draft run did not finish: draft it again)"),
        "{stdout}"
    );
    assert!(stdout.starts_with("overdue 0  action needed 3  waiting 1  done 0  abandoned 0\n"));
}

#[test]
fn json_status_distinguishes_undated_requests_from_history() {
    let (_tmp, home, _drafts, _tag, _file) = start_drafted();
    let view = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&done(&run(&home, args))).unwrap()
    };
    let all = view(&["status", "--json"]);
    assert!(
        all["requests"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["due_kind"] == "none" && row["due_date"].is_null())
    );
    let dated = view(&["status", "--due", "--json"]);
    assert_eq!(dated["requests"], serde_json::json!([]));
    assert_eq!(dated["counts"], all["counts"]);
    assert!(dated["notice"].is_null());
    state::update(&home, SecretString::from(PASSPHRASE.to_owned()), |s| {
        for message in &mut s.messages {
            message.superseded = true;
        }
        Ok(())
    })
    .unwrap();
    let historical = view(&["status", "--json"]);
    assert_eq!(historical["requests"], serde_json::json!([]));
    assert_eq!(historical["degraded"], false);
    assert!(historical["notice"].as_str().unwrap().contains("history"));
}

#[test]
fn json_status_keeps_business_day_requests_visible_without_guessing_a_date() {
    let (_tmp, home, _drafts, tag, _file) = start_drafted();
    state::update(&home, SecretString::from(PASSPHRASE.to_owned()), |s| {
        let request = &mut s.messages[0].requests[0];
        request.lever = Lever::SpamUnsubscribe;
        request.deadline = Deadline::BusinessDays(5);
        Ok(())
    })
    .unwrap();
    done(&run(&home, &["sent", &tag]));
    let status = |args: &[&str]| -> serde_json::Value {
        serde_json::from_str(&done(&run(&home, args))).unwrap()
    };
    let all = status(&["status", "--json"]);
    let rows = all["requests"].as_array().unwrap();
    let row = rows
        .iter()
        .find(|r| r["lever"] == "spam-unsubscribe")
        .unwrap();
    assert_eq!(row["due_kind"], "business-days");
    assert!(row["due_date"].is_null());
    let dated = status(&["status", "--due", "--json"]);
    assert_eq!(dated["counts"], all["counts"]);
    let dated_rows = dated["requests"].as_array().unwrap();
    assert_eq!(dated_rows.len(), 2);
    assert!(dated_rows.iter().all(|r| r["due_date"].is_string()));
}

#[test]
fn a_status_that_cannot_read_the_state_is_degraded_not_empty() {
    let (_tmp, home, _drafts, _tag, _file) = start_drafted();
    let out = hadeshelm(
        &home,
        &["status", "--passphrase-stdin"],
        "not the passphrase\n",
    );
    assert_eq!(
        text(&out.stdout),
        "DEGRADED: wrong passphrase\noverdue ?  action needed ?  waiting ?  done ?  abandoned ?\n"
    );
    let error = refused(&out);
    assert!(error.contains("error: the state could not be read, so this is not an all-clear"));
    let out = hadeshelm(
        &home,
        &["status", "--json", "--passphrase-stdin"],
        "wrong\n",
    );
    assert!(!out.status.success());
    let degraded: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        degraded,
        serde_json::json!({"degraded": true, "counts": null, "requests": null})
    );
}

#[test]
fn a_bounced_letter_offers_a_register_report_without_personal_details() {
    let (_tmp, home, _drafts, tag, _file) = start_drafted();
    done(&run(&home, &["sent", &tag]));
    let stdout = done(&run(&home, &["reply", &tag, "bounced"]));
    let link = "https://github.com/yungSNAT/HadesHelm/issues/new?title=Bounced%3A%20cotality-au%20by%20email&body=";
    assert!(stdout.contains(link), "{stdout}");
    let report = stdout.lines().find(|l| l.contains(link)).unwrap();
    for detail in ["Lara", "croft-manor", "0400", "3127"] {
        assert!(!report.contains(detail), "{report}");
    }
    let again = done(&run(&home, &["reply", &tag, "bounced"]));
    assert!(!again.contains("issues/new"), "{again}");
}
