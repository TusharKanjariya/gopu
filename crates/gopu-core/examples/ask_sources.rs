//! What Ask Gopu would send the model for a question, from your own memory, without calling it:
//! `cargo run -p gopu-core --example ask_sources -- what am I working on right now`
//! `GOPU_AT=<Unix seconds>` asks as if it were then; `GOPU_ASK=1` also calls the model and prints its answer.
use gopu_core::memory::{db_path, now, Store};

fn main() {
    let store = Store::open_read_only(&db_path().expect("no folder")).expect("memory");
    let q = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    let at = std::env::var("GOPU_AT").ok().and_then(|t| t.parse().ok()).unwrap_or_else(now);
    let (block, list) = gopu_core::ask::sources(&store, &q, &[], at);
    println!("{} sources, {} chars\n\n{block}", list.len(), block.chars().count());
    if std::env::var_os("GOPU_ASK").is_some() {
        let me = gopu_core::settings::Settings::load().resolve(gopu_core::setting);
        match gopu_core::ask::ask(&gopu_core::llm::Llm::new(&me), &store, &q, &[], &[], &me, at) {
            Ok(a) => println!("===== ANSWER\n{}", a.text),
            Err(e) => println!("===== FAILED\n{e}"),
        }
    }
}
