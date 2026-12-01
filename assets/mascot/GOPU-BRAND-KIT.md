# Gopu — Brand Kit

**Product name:** Gopu  
**Display name:** gopu.  
**Category:** Open-source, privacy-first personal AI memory companion  
**Tagline:** Your little buddy with a big memory.  
**Short tagline:** Your memory. Your machine.  
**Brand personality:** Friendly, calm, warm, trustworthy, playful, minimal.  

## One-line pitch

Gopu is a friendly, open-source desktop AI companion that helps you remember your digital work and find useful context while putting you in control of your data.

## Short description

Gopu is your little AI buddy with a big memory. Designed to run locally and respect your privacy, Gopu helps you remember what you've read, written, and worked on, so you can pick up where you left off without explaining everything again.

## Longer product description

Meet Gopu: a friendly, open-source AI memory companion for your desktop. Gopu is designed to help you keep track of your work across apps, recall useful context, and get help with everyday writing and productivity. Privacy is central to its design: local-first storage, transparent code, explicit controls over what gets captured, and an architecture intended to support local AI models. Gopu aims to feel less like another chatbot and more like a little buddy who remembers the important things.

**Important:** The descriptions above communicate the product vision. Do not claim specific features or that all processing is fully offline until the implementation is built and verified.

## Identity

- Official name: Gopu
- Wordmark: gopu.
- Mascot: a small golden, round-eared companion with rosy cheeks, bright eyes, and a reassuring smile
- Tone: simple, helpful, warm, non-intrusive
- Signature phrase: "Hey, I'm Gopu!"

## Mascot and visual system

- Main warm gold: `#FFC977`
- Deep cocoa outline: `#8C603A`
- Cream background: `#FFF8ED`
- Soft cheek pink: `#F29A8A`
- Light muzzle: `#FFE6B4`
- Dark text: `#493527`
- Recommended fonts: Nunito, Quicksand, or a similarly friendly rounded sans-serif (subject to license review)
- Artwork: `gopu-elephant.svg` (editable vector source; front-facing, so not for public use under brand decision 13). The side-view Gopu used in the app is drawn in code (`apps/desktop/ui/overlay.html`).
- Glyph: `gopu-glyph.svg`, Gopu's side-view head cropped from that art (ear set back so it reads at 16 px), with PNGs at 16, 32 and 256 px. It is the app icon (`apps/desktop/icons/icon.png` 128 px and `icon.ico` 16 to 256 px, each size rendered from the vector in VectorCraft) and the small head in Ask, the reminder note and the screen-edge tab (2026-12-01).

## Example website hero

# Meet Gopu.

### Your little buddy with a big memory.

Remember what matters. Find your context. Stay in control of your data.

**Open source. Local-first. Made for you.**

CTA: Get Gopu  |  View on GitHub

## GitHub repository tagline

`🐻 Gopu — your little buddy with a big memory. An open-source, privacy-first AI memory companion for your desktop.`

## Suggested repository structure

```text
gopu/
├── apps/
│   └── desktop/
├── packages/
│   ├── core/
│   ├── memory/
│   ├── ai/
│   └── ui/
├── assets/
│   └── gopu-elephant.svg
├── docs/
├── README.md
├── LICENSE
└── CONTRIBUTING.md
```

## Suggested README introduction

# 🐻 Gopu

**Your little buddy with a big memory.**

Gopu is an open-source, privacy-first desktop AI memory companion. Its goal is to help you remember useful context from your work and make everyday tasks easier, while giving you clear control over your information.

### What we're building

- **Personal memory:** Bring useful desktop context together in one place.
- **Contextual assistance:** Ask questions and get help using the information you've chosen to keep.
- **Local-first design:** Store memory on your device by default.
- **Transparent privacy controls:** Choose which apps and content Gopu can access.
- **Open-source foundation:** Understand, modify, and improve the software yourself.

> Project status: Early development. Features listed above are planned goals unless marked as implemented.

## Suggested command and package names

- Application: `Gopu`
- Repository: `gopu`
- CLI: `gopu`
- Core package: `gopu-core`
- Local database: `gopu.db`
- MCP integration (if built): `gopu-mcp`

## Voice samples

- "Hey, I'm Gopu! What are we working on?"
- "Found it! Here's where you left off."
- "Want me to help you write that?"
- "Your data stays in your control."

## Naming and privacy notes

Check software trademarks, GitHub repository names, package registry availability, and domains before public launch. The brand assets in this kit are an original generated vector concept. The product vision is not a claim that an implementation has been independently audited or that a specific privacy guarantee is already in place.
