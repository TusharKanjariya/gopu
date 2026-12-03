//! Live check of every field case against the configured LLM, with made-up screen content:
//! `cargo run -p gopu-core --example field_cases [-- mixed|dm|ai|when [one]|plans [two]]`
use gopu_core::{assist, llm::Llm, Field, OnScreenContext};

fn main() {
    let me = gopu_core::settings::Settings::load().resolve(gopu_core::setting);
    let llm = Llm::new(&me);
    let anon = gopu_core::settings::Resolved { user_name: None, ..me.clone() };
    let ctx = OnScreenContext {
        app: "Slack.exe".into(),
        window_title: "#launch | Acme".into(),
        before: "Maya Patel\n10:02 AM\nHey! Could you review the launch deck today? Need it before Friday 🙏".into(),
        after: "Message #launch".into(),
        anchored: true,
        url: None,
        chat_header: None,
        took_ms: 0,
    };
    let field = |text: &str, selection: &str| Field { text: text.into(), selection: selection.into(), ..Default::default() };
    let cases = [
        ("empty", field("", "")),
        ("draft", field("ya ill check it later today", "")),
        ("instruction", field("reply saying ill send notes by thursday evening", "")),
        ("instruction, stray quote", field("\"reply saying ill send notes by thursday evening", "")),
        ("selection", field("Sure, I will definately look at it and send you my thoughts.", "definately look at it")),
        ("selected instruction", field("Thanks Maya!\nwrite one line saying the deck looks great", "write one line saying the deck looks great")),
    ];

    // `-- plans`: replies that set a plan carry it back for the "Remind you?" offer; text never has the plan line
    if std::env::args().nth(1).as_deref() == Some("plans") {
        let dm = OnScreenContext {
            app: "Discord.exe".into(),
            window_title: "@Bhavadip Nimavat - Discord".into(),
            before: "Bhavadip Nimavat 5:17 PM\nkal working j che ho bhai sir a kahyu".into(),
            after: "Message @Bhavadip Nimavat".into(),
            ..ctx.clone()
        };
        for (c, text) in [(&dm, "Ok, kal savare 10:30 e Indigo ni meeting hase"), (&dm, "ok kal 6 vage call kariye"), (&dm, "thanks bhai"), (&ctx, "reply saying ill send notes by thursday evening"), (&ctx, "")].into_iter().take(if std::env::args().any(|a| a == "two") { 2 } else { 5 }) {
            std::thread::sleep(std::time::Duration::from_secs(12)); // the free tier's per-minute limit
            match assist::run(&llm, &field(text, ""), c, &me, None) {
                Ok(o) => println!("[{text}] -> {:?}\n  {}\n  plan: {:?}\n", o.case, o.text.replace('\n', "\n  "), o.plan),
                Err(e) => println!("[{text}] ERROR: {e}\n"),
            }
        }
        return;
    }

    // `-- when [one]`: a "tomorrow" written yesterday is today (2026-12-03); one written today stays tomorrow
    if std::env::args().nth(1).as_deref() == Some("when") {
        let chat = |app: &str, title: &str, before: &str| OnScreenContext { app: app.into(), window_title: title.into(), before: before.into(), after: "Type a message".into(), ..ctx.clone() };
        let cases = [
            ("group chat, moved yesterday to 'tomorrow morning'", chat("WhatsApp.exe", "WhatsApp", "Nova // Orbit Labs\n~ Kiran Nova, ~ Meera Nova, You\nYesterday\nAny feedback from your testing we can discuss today?\n10:39 am\n~ Kiran Nova\nWe can schedule a meeting at 5 p.m. for our feedback.\n10:47 am\nPlease change the meeting time to 5:30\n4:21 pm\nYou:\nhttps://meet.google.com/abc-defg-hij\n5:22 pm\n~ Kiran Nova\nHello,\nSorry for the inconvenience, but we have to postpone the meeting on tomorrow morning.\n5:24 pm\nYou:\nOkay, no problem.\n5:25 pm")),
            ("the same, written today", chat("WhatsApp.exe", "WhatsApp", "Nova // Orbit Labs\n~ Kiran Nova, ~ Meera Nova, You\nToday\n~ Kiran Nova\nSorry, we have to postpone today's meeting to tomorrow morning. Is that ok?\n12:05 am")),
            ("work chat, day beside the time", chat("ms-teams.exe", "Chat | Priya Shah | Microsoft Teams", "Priya Shah\nPriya Shah\nYesterday 4:40 PM\nThe client call is tomorrow at 11 PM, can you join?\nYou\nYesterday 4:42 PM\nYes, I'll be there\nPriya Shah\n9:05 AM\nWhen is the client call again?")),
            ("email", chat("chrome.exe", "Invoice check - Gmail", "Invoice check\nAnna Berg\nYesterday, 16:12\nto me\nHi, accounts closes the books tomorrow. Is the March invoice on its way to them?\nThanks, Anna")),
        ];
        let plain = gopu_core::settings::Resolved { about: None, style: None, ..anon.clone() }; // nothing personal leaves the PC
        let n = if std::env::args().nth(2).as_deref() == Some("one") { 1 } else { cases.len() };
        for (name, c) in cases.into_iter().take(n) {
            let t0 = std::time::Instant::now();
            match assist::run(&llm, &field("", ""), &c, &plain, None) {
                Ok(o) => println!("[{name}] {} ms\n  {}\n", t0.elapsed().as_millis(), o.text.replace('\n', "\n  ")),
                Err(e) => println!("[{name}] ERROR: {e}\n"),
            }
            std::thread::sleep(std::time::Duration::from_secs(25)); // the free tier's per-minute limit
        }
        return;
    }

    // `-- ai`: text typed for another AI or a search box is polished, never answered (#1); the same words in Slack are carried out
    if std::env::args().nth(1).as_deref() == Some("ai") {
        let gpt = OnScreenContext { app: "chrome.exe".into(), window_title: "ChatGPT - Google Chrome".into(), before: "ChatGPT\nNew chat\nWhat can I help with?".into(), after: "Ask anything".into(), url: Some("https://chatgpt.com/".into()), ..ctx.clone() };
        let search = OnScreenContext { app: "msedge.exe".into(), window_title: "Google - Microsoft Edge".into(), before: "Google".into(), after: "Google Search\nI'm Feeling Lucky".into(), url: Some("https://www.google.com/".into()), ..ctx.clone() };
        for (c, text) in [(&gpt, "write me a poem about monsoon in gujrati"), (&gpt, "explain rust lifetimes like im 5. make this shorter and clearer"), (&search, "cheap flight mumbai to goa in december"), (&ctx, "write me a poem about monsoon in gujrati")] {
            std::thread::sleep(std::time::Duration::from_secs(12)); // the free tier's per-minute limit
            match assist::run(&llm, &field(text, ""), c, &me, None) {
                Ok(o) => println!("[{} | {text}] -> {:?}\n  {}\n", c.app, o.case, o.text.replace('\n', "\n  ")),
                Err(e) => println!("[{text}] ERROR: {e}\n"),
            }
        }
        return;
    }

    // `-- above`: a reply, then a request about it on the next line ("make above paragraph shorter"); with the caret on
    // a new line under it (Enter pressed, or a web editor's trailing newline) and with no caret known
    if std::env::args().nth(1).as_deref() == Some("above") {
        let hn = OnScreenContext { app: "chrome.exe".into(), window_title: "Why is CORS so annoying? | Hacker News".into(), before: "dev42 2 hours ago\nCORS is security theatre. Every API should just be HTTPS and send proper auth headers.\nreply".into(), after: "add comment".into(), ..ctx.clone() };
        let text = "I totally agree, HTTPS should be the default for any API. CORS feels like a band-aid that complicates legitimate cross-origin requests. In practice I've been moving toward token-based auth with proper server-side headers to avoid CORS workarounds. Have you tried using reverse-proxy solutions to sidestep CORS altogether?\nMake above paragraph sorter.\n";
        // a length in words ("around 250 words") is a target, not a hint (2026-12-01)
        let words = "Every few days I scroll past \"AI is replacing jobs\" headlines, but I dug deeper and listed 19 new roles that emerged after ChatGPT launched in Nov 2022, like Prompt Engineer and AI Ethics Auditor. These jobs blend technical skill, domain knowledge, and an eye for machine intent. The takeaway: upskill and target these niche roles instead of fearing AI.
Write in shorter way around 250 words.
";
        let q = "Question: why do browsers enforce CORS at all?
Answer:
"; // the usual at-caret case: still only adds below
        for (name, text, before) in [("caret on the new line", text, Some(text)), ("no caret", text, None), ("Answer: line", q, Some(q)), ("word count", words, None), ("word count, caret on a new line", words, Some(words))] {
            let f = Field { text: text.into(), before_caret: before.map(Into::into), ..Default::default() };
            std::thread::sleep(std::time::Duration::from_secs(12)); // the free tier's per-minute limit
            match assist::run(&llm, &f, &hn, &me, None) {
                Ok(o) => println!("[{name}] -> {:?} replaces={} words={}\n  {}\n", o.case, o.replaces_draft(), o.text.split_whitespace().count(), o.text.replace('\n', "\n  ")),
                Err(e) => println!("[{name}] ERROR: {e}\n"),
            }
        }
        return;
    }

    // the user's run (2026-11-26): their own words plus a request about how to write them, typed or selected.
    // `-- mixed`: just these
    let intro = OnScreenContext {
        app: "msedge.exe".into(),
        window_title: "Introduce yourself".into(),
        before: "Priya · Team lead\n#welcome · just now\nWelcome aboard! Before Monday's kickoff, could you introduce \
                 yourself to the team? Who you are, what you work on, and one thing you're great at.\nWho am I?"
            .into(),
        after: "Post".into(),
        anchored: true,
        url: None,
        chat_header: None,
        took_ms: 0,
    };
    let mixed = "I am Tushar, Full-Stack Developer. Write like a grinding way";
    let tone = "Write about me in comedy and grinding tone.";
    for (name, f, who) in [
        ("draft + request", field(mixed, ""), &anon),
        ("draft + request, selected", field(mixed, mixed), &anon),
        // with the user's own name and About: the name as set, and a short answer despite the tone request
        ("tone request, as the user", field(tone, ""), &me),
    ] {
        match assist::run(&llm, &f, &intro, who, None) {
            Ok(o) => println!("[{name}] -> {:?} asked={}\n  {}\n", o.case, o.asked, o.text.replace('\n', "\n  ")),
            Err(e) => println!("[{name}] ERROR: {e}\n"),
        }
    }
    if std::env::args().nth(1).as_deref() == Some("mixed") {
        return;
    }

    let only_dm = std::env::args().nth(1).as_deref() == Some("dm"); // `-- dm`: just the chat scenario below
    for (name, f) in cases.into_iter().filter(|_| !only_dm) {
        let t0 = std::time::Instant::now();
        match assist::run(&llm, &f, &ctx, &anon, None) {
            Ok(o) => println!("[{name}] -> {:?} ({} ms)\n  {}\n", o.case, t0.elapsed().as_millis(), o.text.replace('\n', "\n  ")),
            Err(e) => println!("[{name}] ERROR: {e}\n"),
        }
    }

    // A one-to-one chat laid out the way Discord's tree reads: the author's name only on the first message of a group,
    // timestamps and hover actions in between, romanized Gujarati, and the user (Rahul) sent the latest messages.
    let dm = OnScreenContext {
        app: "Discord.exe".into(),
        window_title: "@Priya Shah - Discord".into(),
        before: "Rahul Mehta\nOnline\nUnmute\nDirect Message\nPriya Shah chat\naa report kone banavyo chhe?\nPriya Shah\n\
                 aa to automatically aavyo chhe, mare edit nathi thato\n:thumbsup:\nAdd Reaction\nEdit\nForward\nMore\n3:12 PM\n\
                 meeting 11 vage chhe ke 12?\nReply\nRahul Mehta\nmeeting 11 vage chhe\nHa\n3:19 PM\nzoom link savare mokli dais\n\
                 agenda pan share kari dais\n(\nedited\n)\n👍\n1\nAdd Reaction\nEdit\nForward\nMore"
            .into(),
        after: "Message @Priya Shah\nPriya Shah's profile".into(),
        anchored: true,
        url: None,
        chat_header: None,
        took_ms: 0,
    };
    for name in [Some("Rahul Mehta"), None] {
        let who = gopu_core::settings::Resolved { user_name: name.map(String::from), ..anon.clone() };
        match assist::run(&llm, &field("\u{FEFF}\n", ""), &dm, &who, None) {
            Ok(o) => println!("[empty, user spoke last, name {name:?}] -> {:?}\n  {}\n", o.case, o.text),
            Err(e) => println!("[empty, user spoke last] ERROR: {e}\n"),
        }
    }
}
