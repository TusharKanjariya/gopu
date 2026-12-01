# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

(Desktop app: Tauri v2 webview windows in `apps/desktop/ui/*.html`. Windows 10/11 ships now; macOS is in v1 scope.)

## Users
Primary: office knowledge workers who write many emails and chats a day (Outlook, Teams, Slack, Gmail, browsers) and want replies drafted and their day remembered. Secondary: power users who bring their own model key, value open source, and drive everything from the keyboard; their depth stays available but tucked away.

## Product Purpose
A local-first desktop companion. The Gopu key (Right Ctrl), tapped in any text box: drafts a reply from what's on screen when the box is empty, polishes a draft, or carries out an instruction. Memory: reads on-screen text through OS accessibility APIs (never screenshots) into a local, searchable store you can ask questions of. Reminders that know their context. Success: the user forgets Gopu is a separate app; it feels like part of the OS that writes well.

## Positioning
Open source (Apache-2.0), so you can check what an app that reads your screen does. Local-first: no account, no analytics, no model calls you didn't ask for. Bring any model (Groq free tier by default, OpenAI, Anthropic, OpenRouter, Ollama). Works in the app you're already in rather than in its own window.

## Operating Context
Most use happens outside Gopu's own windows: a tap of the key in someone else's app, the mascot overlay on the field, a slide-out reminder note. Gopu's own windows: Settings (with memory search and privacy), Welcome (first run, model key), Ask (questions to memory), the overlay, and the screen-edge anchor tab. Starts with Windows, lives in the tray.

## Capabilities and Constraints
- UI windows: `settings.html`, `welcome.html`, `ask.html`, `overlay.html`, `anchor.html`.
- Plain HTML/CSS/JS per window, no framework or build step.
- Must follow OS light/dark mode.
- Secrets are masked in memory; Ctrl+Alt+P pauses memory for 15 minutes.

## Brand Commitments
Binding, from `docs/brand/decisions.md` (settled, not to be reopened):
- Name **Gopu**, wordmark `gopu.`; tagline "Your little buddy with a big memory."; subtitle "Remembers what you saw. Writes what you mean."
- Mascot: a cartoon gold baby elephant in Burnt Saffron (body `#E8891C`, shade `#B2600B`, outline `#2B170A`, light `#FFD29A`, cheek `#F06A5E`), side view, trunk hanging down. It must read at 16 px. No Ganesha cues, never a real person's likeness, and never say where the name comes from.
- App UI follows **each OS's native look** (Windows 11 settings style on Windows, macOS's own look on Mac) with saffron as the only brand colour, for selection, focus and the primary button (decision 16, reconfirmed 2026-12-01: "premium" works inside this rule).
- Gopu-key animation is "Gopu Walk" (`prototype/gopu-key.html`); the speech bubble is the status. All motion is our own.
- Never copy another app's prompt text, art or names.

## Evidence on Hand
- Mascot assets: `assets/mascot/` (SVG, glyph PNGs 16/32/256), app icons in `apps/desktop/icons/`.
- Demo: `assets/demo/gopu-key.gif`.
- No testimonials, user counts, press or benchmarks exist; do not invent them.

## Product Principles
1. Feel like part of the OS: native patterns, quiet chrome, saffron only where it marks focus or the main action.
2. Honest about privacy: always show what stays on the PC and what leaves it, in plain words.
3. Keyboard first, mouse friendly: every action reachable by keyboard; power features tucked away, not hidden.
4. The mascot carries the personality, the UI carries the precision.
5. Never lose the user's words: errors keep drafts safe and say so.

## Accessibility & Inclusion
Full keyboard access and screen-reader support (Narrator on Windows) are already built and must be kept. Respect OS light/dark, high contrast and reduced motion.
