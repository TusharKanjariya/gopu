//! Prints the focused field and its on-screen context, 8 s after start so you can click into the box:
//! `cargo run -p gopu-core --example focused_field`
fn main() {
    println!("Click into the box now; reading in 8 s...");
    std::thread::sleep(std::time::Duration::from_secs(8));
    let Some(field) = gopu_core::platform::focused_field() else { return println!("no field focused") };
    println!("rect {:?} caret {:?}\ntext {:?}\nbefore caret {:?}\nselection {:?}\ncase {:?}\n", field.rect, field.caret, field.text, field.before_caret, field.selection, gopu_core::assist::local_case(&field));
    around_focus();
    let ctx = gopu_core::platform::on_screen_context(&field);
    println!("app: {} | {}\nwalk {} ms, field found: {}", ctx.app, ctx.window_title, ctx.took_ms, ctx.anchored);
    println!("--- last 300 chars before ---\n{}", ctx.before.chars().rev().take(300).collect::<Vec<_>>().into_iter().rev().collect::<String>());
}

/// The focused element's ancestors (3 up) and everything under the top one: type, class, rect, focus, name and
/// TextPattern text (first 60 chars), to see where a rich editor really keeps its text.
#[cfg(windows)]
pub fn around_focus() {
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Accessibility::*;
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).unwrap();
        let walker = uia.RawViewWalker().unwrap();
        let focus = uia.GetFocusedElement().unwrap();
        let cut = |s: String| s.chars().take(60).collect::<String>().replace('\n', "⏎");
        let line = |e: &IUIAutomationElement| {
            let r = e.CurrentBoundingRectangle().unwrap_or_default();
            let tp = e.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId).ok().and_then(|p| p.DocumentRange().ok()?.GetText(200).ok()).map(|b| cut(b.to_string()));
            format!(
                "type {} class {:?} rect ({},{} {}x{}) focusable {} focused {} name {:?} text {:?}",
                e.CurrentControlType().map(|t| t.0).unwrap_or(0),
                e.CurrentClassName().map(|b| cut(b.to_string())).unwrap_or_default(),
                r.left, r.top, r.right - r.left, r.bottom - r.top,
                e.CurrentIsKeyboardFocusable().map(|b| b.as_bool()).unwrap_or(false),
                e.CurrentHasKeyboardFocus().map(|b| b.as_bool()).unwrap_or(false),
                e.CurrentName().map(|b| cut(b.to_string())).unwrap_or_default(),
                tp
            )
        };
        let mut top = focus.clone();
        for _ in 0..3 {
            match walker.GetParentElement(&top) { Ok(p) => top = p, Err(_) => break }
        }
        fn walk(w: &IUIAutomationTreeWalker, e: &IUIAutomationElement, depth: usize, line: &dyn Fn(&IUIAutomationElement) -> String, n: &mut usize) {
            if *n > 80 || depth > 8 { return }
            *n += 1;
            println!("{}{}", "  ".repeat(depth), line(e));
            let mut c = unsafe { w.GetFirstChildElement(e) }.ok();
            while let Some(k) = c {
                walk(w, &k, depth + 1, line, n);
                c = unsafe { w.GetNextSiblingElement(&k) }.ok();
            }
        }
        println!("--- focused ---\n{}\n--- 3 levels up, and everything under it ---", line(&focus));
        walk(&walker, &top, 0, &line, &mut 0);
    }
}
