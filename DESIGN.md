---
name: Gopu
description: Your little buddy with a big memory. Native-looking desktop windows with one saffron accent.
colors:
  saffron: "#E8891C"
  saffron-deep: "#B2600B"
  elephant-ink: "#2B170A"
  tusk-cream: "#FFD29A"
  highlight-light: "#FFE0B0"
  highlight-dark: "#6B4413"
  you-bubble-light: "#FBE9D6"
  you-bubble-dark: "#4A3218"
  shell-light: "#F3F3F3"
  surface-light: "#FFFFFF"
  hairline-light: "#E5E5E5"
  field-edge-light: "#D1D1D1"
  hover-light: "#EAEAEA"
  ink-light: "#1B1B1B"
  sub-light: "#616161"
  shell-dark: "#202020"
  surface-dark: "#2B2B2B"
  hairline-dark: "#3A3A3A"
  field-dark: "#2F2F2F"
  field-edge-dark: "#4A4A4A"
  hover-dark: "#333333"
  ink-dark: "#F3F3F3"
  sub-dark: "#A8A8A8"
  ok-light: "#107C10"
  ok-dark: "#6CCB5F"
  bad-light: "#C42B1C"
  bad-dark: "#FF99A4"
typography:
  display:
    fontFamily: "'Segoe UI Variable Display', 'Segoe UI', system-ui, sans-serif"
    fontSize: "24px"
    fontWeight: 600
    lineHeight: 1.25
  title:
    fontFamily: "'Segoe UI Variable Display', 'Segoe UI', system-ui, sans-serif"
    fontSize: "16px"
    fontWeight: 600
    lineHeight: 1.35
  body:
    fontFamily: "'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.4
  body-strong:
    fontFamily: "'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 600
    lineHeight: 1.4
  caption:
    fontFamily: "'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: 1.35
rounded:
  control: "4px"
  nav: "5px"
  card: "6px"
  window: "8px"
  pill: "999px"
spacing:
  xxs: "2px"
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "20px"
  xxl: "24px"
  page: "32px"
components:
  button-primary:
    backgroundColor: "{colors.saffron-deep}"
    textColor: "{colors.surface-light}"
    rounded: "{rounded.control}"
    padding: "6px 18px"
  button-primary-dark:
    backgroundColor: "{colors.saffron}"
    textColor: "{colors.ink-light}"
    rounded: "{rounded.control}"
    padding: "6px 18px"
  button-standard:
    backgroundColor: "{colors.surface-light}"
    textColor: "{colors.ink-light}"
    rounded: "{rounded.control}"
    padding: "6px 14px"
  input-text:
    backgroundColor: "{colors.surface-light}"
    textColor: "{colors.ink-light}"
    rounded: "{rounded.control}"
    padding: "6px 10px"
  nav-item:
    textColor: "{colors.ink-light}"
    rounded: "{rounded.nav}"
    padding: "9px 14px"
  nav-item-active:
    backgroundColor: "{colors.hover-light}"
    textColor: "{colors.ink-light}"
    rounded: "{rounded.nav}"
    padding: "9px 14px"
  choice-card:
    backgroundColor: "{colors.surface-light}"
    textColor: "{colors.ink-light}"
    rounded: "{rounded.card}"
    padding: "10px 12px"
---

# Design System: Gopu

## Overview

**Creative North Star: "The Quiet Companion"**

Gopu's windows should feel like they shipped with the OS. On Windows that means the Windows 11 Settings grammar: a grey shell with a left nav, one lighter content sheet with an 8px top-left corner, Segoe UI Variable, hairline borders and a 2px bottom stroke on fields. On macOS the same screens follow macOS conventions. Each OS's look is the starting point, not a skin we fight.

The chrome stays quiet so the elephant can be the warmth. Saffron marks only three things: the primary action, focus and selection. Personality comes from the mascot's moments (Gopu Walk, the speech bubble, empty states and the first run), never from decorated chrome. Premium means precision: exact alignment, consistent radii, clear focus, no layout jumps, honest copy, and motion that is short and purposeful.

Density is medium. These are utility windows people open briefly to change a setting or find something, so scanning beats spectacle.

**Key Characteristics:**
- Native OS look in light and dark, with saffron as the only brand colour.
- A flat, layered shell: Mica-style backdrop, solid content sheet, 1px hairlines.
- The mascot carries the emotion; the UI carries the precision.
- Keyboard-complete, with a visible saffron focus ring on every control.

## Colors

Neutral greys from the OS with one warm accent. The saffron shows up rarely, so it always means "this one".

### Primary
- **Burnt Saffron** (#E8891C): the focus ring, selection outlines, the active-nav pip, progress fills, and the primary button in dark mode. The mascot's body colour.
- **Deep Saffron** (#B2600B): the primary button fill in light mode. White text on it passes AA, which plain saffron does not.

### Neutral
- **Shell** (#F3F3F3 / #202020): the window backdrop behind the nav. It matches the Windows 11 Mica fallback.
- **Sheet** (#FFFFFF / #2B2B2B): the content area and fields.
- **Hairline** (#E5E5E5 / #3A3A3A): card borders and dividers.
- **Field Edge** (#D1D1D1 / #4A4A4A): input and button strokes.
- **Ink** (#1B1B1B / #F3F3F3) and **Sub Ink** (#616161 / #A8A8A8): body text, and hints or secondary text.

### Brand-only (mascot and highlights)
- **Elephant Ink** (#2B170A): the mascot outline and the screen-edge anchor tab.
- **Tusk Cream** (#FFD29A): mascot highlights. **Search Highlight** (#FFE0B0 / #6B4413): `<mark>` in search results. **You Bubble** (#FBE9D6 / #4A3218): the user's own messages in Ask.

### Status
- **OK** (#107C10 / #6CCB5F) and **Error** (#C42B1C / #FF99A4): status text only, never as fills.

### Named Rules
**The Three Jobs Rule.** Saffron does exactly three jobs: the primary action, focus and selection. It never fills a heading, a decorative panel or a background.

**The One Primary Rule.** Each window has at most one saffron-filled button visible at a time.

## Typography

**Display Font:** Segoe UI Variable Display (fallback: Segoe UI, system-ui)
**Body Font:** Segoe UI Variable Text (fallback: Segoe UI, system-ui)

**Character:** the system face, with no webfonts. On macOS, `system-ui` resolves to SF Pro, which keeps the native promise.

### Hierarchy
- **Display** (600, 24px): the page title, once per page.
- **Title** (600, 16px): section headings inside a page.
- **Body** (400, 14px, 1.4): everything else. Every window uses 14px; 13px is legacy.
- **Body Strong** (600, 14px): field labels, card titles, legends.
- **Caption** (400, 12px): hints under fields, nav group labels, card sub-lines.

### Named Rules
**The Weight-Not-Size Rule.** Hierarchy inside a page comes from weight (400 to 600) and Sub Ink, not from extra sizes. There are five steps and no more.

## Layout

Settings-style windows use a 200px left nav on the shell, then a content sheet with `24px 32px` page padding and a sticky footer (`14px 32px`) for Save and status. Groups are separated by 16–20px; label to field is 6px; hint is 4px under its field. Choice cards sit in a three-column grid with an 8px gap. Spacing follows a 4px base (2, 4, 8, 12, 16, 20, 24, 32).

## Elevation & Depth

Flat by default, with depth from tone rather than shadow: the shell is darker than the sheet, and the sheet has a 1px hairline and an 8px top-left corner. That is the Windows 11 Settings model. Mica (or macOS vibrancy) behind the shell is the target material; until a window enables it, the solid Shell colour is the fallback. Shadows appear only on things that float above other apps: flyouts, the Ask panel, reminder notes and the overlay bubble.

### Shadow Vocabulary
- **Flyout** (`box-shadow: 0 8px 16px rgba(0,0,0,.14)`): floating panels and notes above other apps.

### Named Rules
**The Float-Only Shadow Rule.** A shadow means "this sits above other apps". Cards and fields inside a window never get one.

## Shapes

Small, consistent corners: 4px on controls (buttons, fields), 5px on nav items, 6px on cards and result rows, 8px on the sheet's top-left corner and floating windows. Only weekday toggles and status dots are full circles.

## Components

### Buttons
- **Shape:** 4px corners, 1px Field Edge stroke, 6px vertical padding.
- **Primary:** Deep Saffron fill with white text (light mode), Burnt Saffron fill with Ink text (dark mode), weight 600.
- **Standard:** Sheet fill, Ink text, Field Edge stroke.
- **Danger:** a standard button with Error text; destructive steps confirm inline.
- **Focus:** a 2px saffron outline with a 1px offset.

### Inputs / Fields
- **Style:** Sheet fill, 1px Field Edge stroke with a 2px bottom stroke, 4px corners, `6px 10px` padding.
- **Focus:** the bottom stroke turns saffron, as in Windows 11.
- **Inline-editable rule:** reads as plain text until it is hovered or focused, then shows a field.

### Choice Cards
- **Style:** 1px Hairline border, 6px corners, a bold title with a caption sub-line, hover tint.
- **Selected:** a 2px saffron border, with the padding reduced 1px so nothing shifts.

### Navigation
- **Style:** text items with 5px corners and hover tint. The active item gets the hover tint, weight 600 and a 3px saffron pip at the left. Group labels are captions in Sub Ink.

### Reminder Note
Reminders, "Remind you?" offers and check-ins show in their own small window by the tab (`ui/note.html`, 340px), never inside Ask. Each is a Sheet-style card (8px corners, Flyout shadow) with Gopu's head and standard buttons only, no saffron fills. Several due reminders fold into one card ("+N more · Show"). Ignored for a minute, the note folds back into the tab, which keeps its saffron ring while a reminder is due; clicking the tab shows it again.

### Gopu Head Glyph
The small mascot (Ask's grip, the note, the screen-edge tab) is the side-view head cropped from the Gopu Walk art, with the ear set back so the face reads at 22px (`viewBox="78 32 112 112"`). Never the front-facing head (brand decision 13).

### Gopu Bubble (signature)
The mascot's speech bubble is the status for the Gopu key ("Thinking…", "Writing a reply…", "Done!", "Oops. Your draft is safe."). There is never a separate status panel. See `prototype/gopu-key.html`.

## Do's and Don'ts

### Do:
- **Do** use the shared token names (`--bg --card --line --field --fline --text --sub --hover --accent --accent-fg --ring --ok --bad`) in every window, with light and dark values.
- **Do** keep a visible 2px saffron focus ring on every interactive element.
- **Do** design light, dark and high contrast together; test `forced-colors`.
- **Do** keep motion short (120–200ms ease-out) and honour `prefers-reduced-motion`.

### Don't:
- **Don't** use saffron for headings, backgrounds or decoration (The Three Jobs Rule).
- **Don't** add webfonts, gradients, glassmorphism inside the sheet or drop shadows on in-window cards.
- **Don't** use mascot art borrowed from other apps or other apps' motion; the elephant follows `docs/brand/decisions.md`.
- **Don't** use Ganesha cues anywhere (crown, tilak, mouse, lotus, multiple arms).
