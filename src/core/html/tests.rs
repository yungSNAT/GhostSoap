use super::*;

#[test]
fn keeps_main_text_only() {
    let html = "<html><head><title>T</title></head><body><nav>Menu</nav>\
        <main class=\"x\"><h1>Privacy</h1><p>Email <b>privacy@x.au</b></p></main>\
        <footer>2026</footer></body></html>";
    assert_eq!(main_text(html), "Privacy Email privacy@x.au");
}

#[test]
fn lists_the_fields_a_page_serves() {
    let html = "<form>1 < 2 <INPUT type=text NAME=firstName><input required name='email'>\
        <input type=\"checkbox\" data-name=\"x\" name=\"item&#91;1&#93;\"/>\
        <textarea\nname = \"message\"></textarea><select name=\"state\"></select>\
        <input name=\"email\"><input type=\"submit\"><button name=\"go\">Go</button>\
        <label for=\"name\">Name</label></form>";
    assert_eq!(
        field_names(html),
        ["firstName", "email", "item[1]", "message", "state"]
    );
}

#[test]
fn describes_each_field_without_its_value() {
    let html = "<label for=\"g\">Given <b>name</b></label><input id=g name=first value=\"Kim\">\
        <label>Email <input type=EMAIL name=email aria-required=TRUE></label>\
        <input name=tel autocomplete=TEL placeholder=\"Phone\" aria-label=\"Mobile\" required>\
        <label for=\"none\"></label><select name=state></select><label>Orphan</label>";
    let found = fields(html);
    let summary: Vec<(&str, &str, &str, bool, &str, &str)> = found
        .iter()
        .map(|f| {
            let kind = f.kind.as_str();
            (
                f.name.as_str(),
                f.element.as_str(),
                kind,
                f.required,
                f.autocomplete.as_str(),
                f.label.as_str(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            ("first", "input", "", false, "", "Given name"),
            ("email", "input", "email", true, "", "Email"),
            ("tel", "input", "", true, "tel", "Mobile"),
            ("state", "select", "", false, "", ""),
        ]
    );
    assert_eq!(found[0].id, "g");
    assert!(!format!("{found:?}").contains("Kim"));
}

#[test]
fn a_label_never_holds_a_value_the_page_gives_a_field() {
    let html = "<label>Note <textarea name=n>Kim, 12 High St</textarea></label>\
        <label>State <select name=s><option>NSW<option>Passport</select> of residence</label>\
        <label>Pick <input name=p list=l><datalist id=l><option>Secret</datalist></label>\
        <label>Sum <output name=o>42</output></label>\
        <label>Odd <select name=q><datalist>Kept</datalist><textarea name=r>Lee</select>\
        x</textarea></label>";
    let found = fields(html);
    let labels: Vec<&str> = found.iter().map(|f| f.label.as_str()).collect();
    assert_eq!(labels, ["Note", "State of residence", "Pick", "Odd", ""]);
    let shown = format!("{found:?}");
    for value in ["Kim", "NSW", "Passport", "Secret", "42", "Kept", "Lee"] {
        assert!(!shown.contains(value), "{value} in {shown}");
    }
}

#[test]
fn an_empty_for_labels_nothing() {
    let found = fields("</label><input name=a placeholder=Phone><label for=\"\">Other</label>");
    assert_eq!(found[0].label, "Phone");
}

#[test]
fn the_weekly_check_reads_type_as_written_and_only_inputs_have_a_kind() {
    // As the weekly form check always has: `type` is not entity-decoded for its tests.
    let html = "<input type=\"&#104;idden\" name=a><textarea type=hidden name=t></textarea>\
        <textarea type=password name=p></textarea>";
    assert_eq!(field_names(html), ["a", "p"]);
    assert_eq!(fields(html)[1].kind, "");
}

#[test]
fn a_label_leaves_out_what_is_hidden_inside_it() {
    let html = "<label for=x>Note <textarea hidden>Kim</textarea></label><input id=x name=y>\
        <label>Country <select hidden name=c><option>AU</select><input name=q></label>\
        <label>Email <span hidden>passport required</span><input name=e></label>\
        <label>Given <svg hidden></svg> name <input name=g></label>\
        <label>Family <template hidden>x</template> name <input name=f></label>";
    let labels: Vec<String> = fields(html).into_iter().map(|f| f.label).collect();
    assert_eq!(
        labels,
        ["Note", "Country", "Email", "Given name", "Family name"]
    );
}

#[test]
fn an_unclosed_hidden_option_ends_at_the_next_option() {
    let html = "<select name=s><option hidden>Choose<option>AU</select>\
        <select name=t><option hidden>A</option><optgroup label=g><option hidden>B\
        <optgroup label=h><option hidden>C</select>\
        <input name=u list=d><datalist id=d><option hidden>D</datalist>\
        <label>Later <input name=l></label>";
    assert_eq!(field_names(html), ["s", "t", "u", "l"]);
    assert_eq!(fields(html)[3].label, "Later");
}

#[test]
fn a_wrapping_label_names_only_its_first_field_so_labels_fit_in_the_page() {
    // Copied into every field inside it, this label would need about 10 GB.
    let n = 10_000;
    let mut html = format!("<label>{}", "word ".repeat(200_000));
    for i in 0..n {
        html.push_str(&format!("<input name=n{i}>"));
    }
    html.push_str("</label>");
    let found = fields(&html);
    assert_eq!(found.len(), n);
    let label_bytes: usize = found.iter().map(|f| f.label.len()).sum();
    assert!(label_bytes <= html.len(), "{label_bytes} label bytes");
    assert!(found[0].label.starts_with("word word"));
    assert!(found[1..].iter().all(|f| f.label.is_empty()));
}

#[test]
fn every_field_is_kept_though_the_weekly_check_lists_each_name_once() {
    let html = "<input name=\"f[]\" aria-label=Name><input name=\"f[]\" aria-label=Passport>";
    let labels: Vec<String> = fields(html).into_iter().map(|f| f.label).collect();
    assert_eq!(labels, ["Name", "Passport"]);
    assert_eq!(field_names(html), ["f[]"]);
}

#[test]
fn many_fields_labels_and_fieldsets_read_in_linear_time() {
    // Quadratic scanning would take minutes on this input.
    let n = 100_000;
    let mut html = "<fieldset>".repeat(n);
    for i in 0..n {
        html.push_str(&format!(
            "<label for=i{i}>L</label><input id=i{i} name=n{i}>"
        ));
    }
    let found = fields(&html);
    assert_eq!(found.len(), n);
    assert_eq!(found[n - 1].label, "L");
}

#[test]
fn skips_controls_a_user_cannot_fill_in() {
    let html = "<input type=hidden name=email><input TYPE=\"Hidden\" name=a>\
        <input type=submit name=go><input type=reset name=r><input type=button name=b>\
        <input type=image name=i><input name=off disabled><select name=s disabled></select>\
        <textarea name=ro readonly></textarea><input type=email name=kept>";
    assert_eq!(field_names(html), ["kept"]);
}

#[test]
fn controls_hidden_by_the_hidden_attribute_are_skipped() {
    let html = "<?pi hidden ?><input type=\"text\" name=\"email\" hidden><div hidden><p>\
        <input name=inner></p><div><select name=deep></select></div></div>\
        <section hidden/><input name=under></section>\
        <img hidden src=x><br hidden><input name=seen>";
    assert_eq!(field_names(html), ["seen"]);
}

#[test]
fn controls_in_a_disabled_fieldset_cannot_be_filled_in() {
    let html = "<fieldset disabled><input name=off><fieldset><select name=deep></select>\
        </fieldset></fieldset><fieldset><input name=on></fieldset><input name=after>";
    assert_eq!(field_names(html), ["on", "after"]);
}

#[test]
fn readonly_applies_only_to_text_controls() {
    let html = "<select name=s readonly></select><input type=checkbox name=c readonly>\
        <input type=radio name=r readonly><input name=t readonly><input type=email name=e readonly>";
    assert_eq!(field_names(html), ["s", "c", "r"]);
}

#[test]
fn the_contents_of_a_textarea_are_text() {
    let html = "<textarea name=\"message\"><input name=\"email\"></TEXTAREA><input name=after>";
    assert_eq!(field_names(html), ["message", "after"]);
}

#[test]
fn ignores_fields_in_comments_scripts_and_templates() {
    let html = "<!-- <input name=\"old\"> --><script>'<input name=\"js\">'</script>\
        <template><input name=\"later\"></template><noscript><input name=\"ns\"></noscript>\
        <input data-x=\"<input name=decoy>\" name=\"real\">";
    assert_eq!(field_names(html), ["real"]);
}

#[test]
fn a_page_without_fields_lists_none() {
    assert!(field_names("<p>Use our form at <a href=\"/f\">this page</a>.</p>").is_empty());
    assert!(field_names("<input type=\"text\"><input name=\"\">").is_empty());
}

#[test]
fn a_tag_can_have_an_unquoted_attribute() {
    assert_eq!(
        main_text("<main id=policy>Policy text</main>"),
        "Policy text"
    );
}

#[test]
fn falls_back_to_body_and_skips_scripts_and_comments() {
    let html = "<BODY><script>var a = '<p>';</script><!-- note -->Hello\n\n  <STYLE>p{}</STYLE>world</BODY>";
    assert_eq!(main_text(html), "Hello world");
}

#[test]
fn does_not_take_a_tag_that_only_starts_with_main() {
    let html = "<body><mainmenu>Menu</mainmenu><main-nav>Nav</main-nav><p>Text</p></body>";
    assert_eq!(main_text(html), "Menu Nav Text");
}

#[test]
fn ignores_main_tags_in_comments_scripts_and_templates() {
    let html = "<!-- <main>Old placeholder</main> --><html><body>\
        <template><main>Template</main></template>\
        <script>document.write('<main>Fake</main>')</script>\
        <main>Current <script>'</main>'</script>policy</main></body></html>";
    assert_eq!(main_text(html), "Current policy");
}

#[test]
fn skipped_elements_end_at_their_own_end_tag() {
    let html = "<body><script>const e = \"</scripture><main>Decoy</main>\";</script>\
        <template><template>x</template><main>Decoy</main></template>\
        <template><script>\"</template>\"</script><main>Decoy</main></template>\
        <svg><svg/><svg><text>t</text></svg><main>Decoy</main></svg>\
        <main>Actual policy</main></body>";
    assert_eq!(main_text(html), "Actual policy");
}

#[test]
fn cdata_and_quoted_end_tags_do_not_end_skipped_elements() {
    for skipped in [
        "<svg><![CDATA[x > </svg><main>Decoy</main>]]></svg>",
        "<script>x</script title=\"><main>Decoy</main>\">",
    ] {
        let html = format!("<body>{skipped}<main>Actual</main></body>");
        assert_eq!(main_text(&html), "Actual");
    }
    for html in [
        "<body><script>x</script >Text",
        "<body>Text<script>x</script",
    ] {
        assert_eq!(main_text(html), "Text");
    }
}

#[test]
fn unclosed_skipped_elements_hide_their_remaining_text() {
    for tail in [
        "<template><!-- </template> --> unclosed < 3 <main>Hidden</main>",
        "<script>unclosed <main>Hidden</main>",
    ] {
        assert_eq!(main_text(&format!("<body>Visible {tail}")), "Visible");
    }
}

#[test]
fn a_self_closing_svg_skips_only_itself() {
    for svg in ["<svg/>", "<svg aria-label=\"a > b\"/>"] {
        let html = format!("<body>{svg}<main>Actual policy</main></body>");
        assert_eq!(main_text(&html), "Actual policy");
    }
}

#[test]
fn a_less_than_sign_that_starts_no_tag_is_text() {
    let html = "<main>Threshold: 5 < 10 > 0. Requests remain available.</main>";
    assert_eq!(
        main_text(html),
        "Threshold: 5 < 10 > 0. Requests remain available."
    );
    assert_eq!(main_text("<main>a <3 b</main><p>Not main</p>"), "a <3 b");
}

#[test]
fn nested_main_keeps_the_whole_first_element() {
    let html = "<main>Before <main>Inner</main> After</main><main>Second</main>";
    assert_eq!(main_text(html), "Before Inner After");
}

#[test]
fn a_quoted_angle_bracket_does_not_end_a_tag() {
    let html = "<main><a title=\"a > b\" data-x = 'c>d'>Link</a> text</main>";
    assert_eq!(main_text(html), "Link text");
}

#[test]
fn decodes_entities() {
    assert_eq!(
        main_text("A&amp;B &lt;x&gt; &#39;q&#x27; a&nbsp;b &bogus; & c"),
        "A&B <x> 'q' a b &bogus; & c"
    );
    // The `;` must be at most 10 bytes after the `&`.
    assert_eq!(main_text("&#00000065; &#000000065;"), "A &#000000065;");
}

#[test]
fn many_unterminated_ampersands_decode_in_linear_time() {
    // Quadratic scanning would take minutes on this input.
    let text = "&".repeat(500_000);
    assert_eq!(decode_entities(&text), text);
}

#[test]
fn detects_html_by_media_type_or_markup() {
    let page = b"\xEF\xBB\xBF \n<!DOCTYPE HTML><html></html>";
    assert!(is_html(Some("text/html; charset=utf-8"), b""));
    assert!(is_html(Some("TEXT/HTML"), b""));
    assert!(is_html(None, page));
    assert!(is_html(None, b"<HTML lang=\"en\">"));
    assert!(!is_html(Some("application/pdf"), page));
    assert!(!is_html(None, b"%PDF-1.7"));
}

#[test]
fn decodes_cloudflare_protected_emails() {
    let html = "<a href=\"/cdn-cgi/l/email-protection\" class=\"__cf_email__\" \
        data-cfemail=\"4232302b3423213b02273a232f322e276c212d2f6c2337\">[email protected]</a> \
        <a href=\"/cdn-cgi/l/email-protection#5a323f362a1a3f223b372a363f74393537743b2f\">Help</a> \
        <span data-cfemail=\"zz\"></span><span data-cfemail=\"4\"></span>\
        <span data-cfemail=\"4232302b3423213b02273a232f322e276c212d2f6c2337z\"></span>\
        <span data-cfemail=\"4232302b3423213b02273a232f322e276c212d2f6c2337'x\"></span>\
        <a href=\"/cdn-cgi/l/email-protection#4232302b3423213b02273a232f322e276c212d2f6c2337'x\">";
    assert_eq!(
        cloudflare_emails(html),
        ["privacy@example.com.au", "help@example.com.au"]
    );
    assert!(cloudflare_emails("<p>privacy@example.com.au</p>").is_empty());
}

#[test]
fn a_select_ends_at_its_own_end_tag_not_one_in_a_comment() {
    let html = "<label>State<select name=s><!-- </select> --><option>SECRET</option></select>\
        </label>";
    assert_eq!(fields(html)[0].label, "State");
    // Nor does a value end at a label's end, though that label's text stops there.
    let html = "<label>A<select name=s><option>X</label>Y</select><input name=t></label>";
    let labels: Vec<String> = fields(html).into_iter().map(|f| f.label).collect();
    assert_eq!(labels, ["A", ""]);
}

#[test]
fn a_field_without_a_name_is_kept_but_not_listed_for_the_weekly_check() {
    let html = "<input type=password aria-label=Password><input name=a>";
    assert_eq!(fields(html)[0].kind, "password");
    assert_eq!(field_names(html), ["a"]);
}

#[test]
fn notes_markup_it_does_not_fully_handle() {
    for html in [
        "<!-- open",
        "<!-- a --!> b -->",
        "<input name=a aria-label=\"&#0000000065;\">",
        "<input name=\"&#97\">",
        "<label>&#99999999999;</label>",
        "</textarea>",
        "</template>",
        "</label>",
        "</fieldset>",
        "</select>",
        "<input name=a",
        "<input name='a>",
        "<template>",
        "<textarea name=t>",
        "<div hidden>",
        "<select name=s><option>a",
        "<input a=b=\"c d=\"e><f\" type=text name=q>",
        "<p a=b='c d='e><f'>",
        "<datalist></select></datalist>",
        "<label>A <input name=a>",
        "<fieldset><input name=a>",
    ] {
        assert!(read_fields(html).1, "{html}");
    }
    for html in [
        "<label>A <input name=a></label>",
        "<!-- a --><!-->",
        "<fieldset></fieldset>",
        "<select name=s></select><datalist></datalist><output></output>",
        "<textarea name=t>x</textarea>",
        "<input name=\"&#97;&#x62;\">",
        "<p>a<p>b</div>",
        "<a href=x?q=\"1\" title=\"a=b\">a</a><br/><input/type=text name=q>",
    ] {
        assert!(!read_fields(html).1, "{html}");
    }
}

#[test]
fn the_upload_scan_notes_markup_it_does_not_fully_handle() {
    for html in [
        "<textarea>",
        "</script>",
        "<!-- --!>",
        "<input type=text aria-label=\"&#00000000065;\">",
        "<div",
        "<input a=b=\"c d=\"e><f\" type=text>",
    ] {
        assert_eq!(has_file_input(html), (false, true), "{html}");
    }
    assert_eq!(
        has_file_input("<input type=\"&#0000000102;ile\">"),
        (true, false)
    );
    assert_eq!(has_file_input("<input type=file"), (true, true));
    assert_eq!(has_file_input("<textarea>x</textarea>"), (false, false));
}

#[test]
fn decodes_references_at_least_as_generously_as_a_browser() {
    assert_eq!(
        decode_any("&#0000000102;&#x66&#102ile&shy;&nbsp&foo;&ampx&#;&#X41;&#99999999999;&"),
        "fffile  &ampx&#;A\u{fffd}&"
    );
    assert_eq!(decode_any("&AMP;&lt&gt;&quot;&apos;"), "&<>\"'");
}

#[test]
fn a_tag_ends_where_html_attribute_rules_end_it() {
    for tag in [
        "<input a=b=\"c d=\"e><f\" type=file>",
        "<input =\"a b=\"><c\" type=password>",
        "<input a==\"b c=\"><d\" type=file>",
        "<p title = 'a>b' / data-x>",
        "</p a=\"b>\">",
        "<a/b=c>",
        "<a b />",
        "<a b c>",
        "<a b =c>",
        "<a b= >",
        "<a href=/x/>",
    ] {
        let page = format!("{tag}x>");
        assert_eq!(fields::html_tag_end(&page, 0), Some(tag.len()), "{tag}");
    }
    assert_eq!(fields::html_tag_end("<a b=\">", 0), None);
    // The reader's own end, kept for the weekly check, differs on the first.
    assert_eq!(tag_end("<input a=b=\"c d=\"e><f\" type=file>", 0), Some(19));
}

#[test]
fn crude_runs_skip_nothing_and_stay_within_twice_the_page() {
    assert_eq!(
        crude_runs("<!-- <input type=file> --><label>Pass<b>port</b></label><OPTION>Id&#32;card"),
        [
            "<label>pass<b>port</b>",
            "<input type=file> -->",
            "<option>id card"
        ]
    );
    // A start tag ends where HTML's attribute rules end it, not at a quoted `>`.
    assert_eq!(
        crude_runs("<input a=b=\"c d=\"e><f\" type=file><p>"),
        ["<input a=b=\"c d=\"e><f\" type=file>"]
    );
    let html = "<label><input title=\"".repeat(10_000);
    let total: usize = crude_runs(&html).iter().map(String::len).sum();
    assert!(total <= 2 * html.len(), "{total}");
}
