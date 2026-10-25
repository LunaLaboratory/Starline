# Figma Text Rendering & Typography System — Research Report

**Agent:** fig-07  
**Date:** 2026-10-10  
**Scope:** Figma's text rendering pipeline, font management, layout engine, international text support, performance techniques, and text styles/variables.

---

## Table of Contents

1. [Overview](#overview)
2. [Text Rendering Pipeline](#text-rendering-pipeline)
3. [Font Management](#font-management)
4. [Text Layout Engine](#text-layout-engine)
5. [International Text Support](#international-text-support)
6. [Emoji Rendering](#emoji-rendering)
7. [Performance Techniques](#performance-techniques)
8. [Text Styles and Variables](#text-styles-and-variables)
9. [Architecture Summary](#architecture-summary)
10. [References](#references)

---

## 1. Overview

Figma implements a **fully custom text rendering pipeline** that bypasses the browser's native text rendering entirely. This decision dates back to Figma's founding in 2015, when the team chose to build their own rendering engine on top of WebGL (now transitioning to WebGPU) rather than rely on HTML, SVG, or 2D canvas. The motivation was clear: browser text layout was inconsistent across platforms, and none of the standard web rendering APIs provided the performance, control, or cross-platform consistency a professional design tool requires.

As stated in Figma's engineering blog:

> "Text layout is inconsistent between browsers and is even inconsistent between the same browser on different platforms."  
> — [Building a professional design tool on the web](https://www.figma.com/blog/building-a-professional-design-tool-on-the-web/)

Figma's text system is built on several key technologies:
- **C++ core** compiled to **WebAssembly (WASM)** via Emscripten
- **WebGL/WebGPU** for GPU-accelerated rendering
- **HarfBuzz** for text shaping (glyph selection and positioning)
- **Custom font fallback** mechanism (Noto fonts)
- **Custom text layout engine** (line breaking, kerning, ligatures)

---

## 2. Text Rendering Pipeline

### 2.1 High-Level Architecture

Figma's rendering architecture follows a layered design:

```
┌─────────────────────────────────────────────┐
│  UI Layer (TypeScript + React)              │
│  Toolbar, panels, property inspectors       │
├─────────────────────────────────────────────┤
│  Document Model (C++ → WASM)                │
│  Scene graph, text layout, glyph caching    │
├─────────────────────────────────────────────┤
│  Rendering Engine (C++ → WebGL/WebGPU)      │
│  Tile-based renderer, glyph rasterization   │
└─────────────────────────────────────────────┘
```

The canvas and document model are written in C++ and compiled to WASM. Only the UI chrome (toolbar, panels, menus) is JavaScript/React. This split allows Figma to heavily optimize the performance-critical path while using modern UI frameworks for the interface.

### 2.2 Text Shaping with HarfBuzz

Figma uses **HarfBuzz** as its text shaping engine. HarfBuzz is the industry-standard open-source text shaping library used by Chrome, Firefox, Android, Adobe products, and many others. It is confirmed as a user on HarfBuzz's GitHub repository.

**What HarfBuzz does:**
- Converts Unicode codepoints to glyph indices
- Applies OpenType layout features (kerning, ligatures, alternates)
- Handles complex script shaping (Arabic joining, Devanagari reordering, etc.)
- Positions glyphs with proper advance widths and offsets

**The shaping pipeline:**
1. Text is passed to HarfBuzz as UTF-8 with script and direction metadata
2. HarfBuzz queries the font's OpenType tables (GSUB for substitutions, GPOS for positioning)
3. Output: glyph IDs + x/y positions for each glyph
4. Figma's renderer then rasterizes and composites these glyphs

### 2.3 Glyph Rasterization

Figma rasterizes glyphs on the GPU using a **tile-based rendering** approach:

- The canvas is divided into tiles
- Only visible or "dirty" tiles are re-rendered
- Glyphs are rasterized to textures and cached
- The renderer supports sub-pixel anti-aliasing

This tile-based approach is essential for the infinite canvas model — it enables efficient partial updates without re-rendering the entire scene.

### 2.4 WebGPU Transition (2023–2025)

Figma has been migrating from WebGL to **WebGPU**, which enables:

- **Compute shaders**: Move blur/filter work from CPU to GPU
- **MSAA (Multi-Sample Anti-Aliasing)**: Better quality without hacks
- **RenderBundles**: Reduce CPU overhead of draw calls
- **Better parallelism**: GPU can stay fed while CPU prepares next frame

The renderer maintains a dual-backend approach:
- GLSL shaders for WebGL compatibility
- WGSL shaders for WebGPU (auto-translated via `naga` + custom shader processor)
- Dynamic fallback from WebGPU to WebGL if issues are detected

---

## 3. Font Management

### 3.1 Font Sources

Figma supports multiple font sources:

| Source | Availability | Notes |
|--------|-------------|-------|
| **Google Fonts** | Always available | Bundled, no setup needed |
| **Apple System Fonts** | macOS/iOS | Native system fonts |
| **Locally Installed Fonts** | Via FigmaAgent | Requires font installer |
| **Uploaded Fonts** | Account-level | For MCP/agent use |
| **Adobe Fonts** | Via FigmaAgent | Synced through desktop app |

### 3.2 FigmaAgent (Font Installer)

The **FigmaAgent** is a background process that makes locally installed fonts available to Figma:

- Runs as a silent background service (no UI)
- Exposes HTTP/HTTPS server on `localhost` (ports 44950/44951)
- Only accepts connections from `figma.com`
- Automatically detects installed fonts on the system
- Supports variable fonts (expands named instances)
- Available on macOS, Windows, and Linux (via third-party helpers)

**API Endpoints:**
- `GET /font-files` — List installed fonts with metadata
- `GET /font-file?file=<path>` — Stream a font file by path

On Linux, community-maintained helpers like `figma-agent` (Rust) and `figma-agent-linux` provide equivalent functionality.

### 3.3 Font Fallback Mechanism

Figma's font fallback is notably **simpler than browser fallback chains**:

1. **Primary font** is tried first
2. If a glyph is missing, Figma falls back to **Noto fonts** only
3. If Noto doesn't have the glyph either, **nothing is drawn** (blank/transparent)

This is documented in Figma's blog post ["When fonts fall"](https://www.figma.com/blog/when-fonts-fall/):

> "Figma chooses this path. It also, by the way, falls back only to Noto fonts. It does so both regardless of the platform it's being used on."

**Key differences from browser font fallback:**
- Browsers chain through multiple system fonts (`.LastResort` on macOS, etc.)
- Figma only falls back to Noto — no system font chain
- No user-configurable font stack (unlike CSS `font-family` stacks)
- This can cause issues with scripts not well-covered by Noto (e.g., some Indic scripts)

### 3.4 Missing Font Handling

When a font is missing:
- A "missing font" icon appears in the left sidebar
- The Missing Fonts modal shows affected layers
- Users can batch-replace missing fonts with available alternatives
- Google Fonts are always available as fallbacks

---

## 4. Text Layout Engine

### 4.1 Custom Layout Engine

Figma implements its **own text layout engine** in C++ (compiled to WASM). This engine handles:

- **Line breaking** (word wrap)
- **Paragraph layout** (spacing, indentation)
- **Text alignment** (left, right, center, justified)
- **Vertical alignment** (top, middle, bottom)
- **Text on path** (along vector curves)

The layout engine is cached — when text properties change, only the affected text layers are re-laid out.

### 4.2 Line Breaking and Wrap Styles

Figma offers three wrap styles:

| Style | Behavior | Best For |
|-------|----------|----------|
| **Auto** | Fits as many words as possible per line; uneven lines | General use (default) |
| **Balance** | Distributes text evenly across lines; similar line lengths | Headlines, buttons, badges |
| **Pretty** | Keeps lines full; adjusts last 4 lines to avoid orphans | Body copy, descriptions |

The `Balance` and `Pretty` styles correspond to CSS `text-wrap: balance` and `text-wrap: pretty`, though Figma's implementation is independent and may produce different results.

### 4.3 Kerning and Ligatures

- **Kerning**: Applied automatically via HarfBuzz/GPOS tables. Users can adjust letter-spacing globally but not per-pair.
- **Ligatures**: Applied via HarfBuzz/GSUB tables when the font supports them (OpenType features).
- **OpenType Features**: Figma supports OpenType features in text styles (accessible via type settings).

### 4.4 Text on Path

Figma supports text that follows vector paths — text can flow along curves, circles, and custom shapes. This is computed in the layout engine by mapping glyphs to path segments.

---

## 5. International Text Support

### 5.1 CJK (Chinese, Japanese, Korean)

Figma provides **full CJK support** with some caveats:

**Supported features:**
- All Unicode CJK characters render correctly when appropriate fonts are selected
- Noto Sans CJK fonts available (SC, TC, JP, KR variants)
- Horizontal text layout
- Character-by-character line breaking (no hyphenation for CJK)

**Known issues:**
- **Han unification**: Same Unicode code point may render different glyph shapes depending on the font's regional variant. Users must select the correct Noto subfamily (Noto Sans SC vs. JP vs. KR) for proper regional shapes.
- **Line height**: Default line heights may be too tight for dense CJK text
- **No vertical text**: Figma does not support vertical CJK layout (top-to-bottom, right-to-left columns)
- **No CJK-specific justification**: No support for traditional CJK justification rules (e.g., adjusting spacing between punctuation)

**Font selection for CJK:**
- Figma lists Noto CJK fonts with shorthand: `Noto Sans SC`, `Noto Sans TC`, `Noto Sans JP`, `Noto Sans KR`
- If a font doesn't support a CJK character, Figma falls back to Noto
- Users can manually select the appropriate regional font variant

### 5.2 RTL (Right-to-Left) and Bidirectional Text

Figma supports **RTL scripts** including Arabic, Hebrew, Farsi, and Urdu:

**Features:**
- Automatic direction detection based on language
- Manual direction override per paragraph
- Bidirectional text support (mixed LTR/RTL in same paragraph)
- RTL text alignment

**Implementation:**
- HarfBuzz handles the bidirectional algorithm (Unicode Bidi Algorithm)
- Text direction is detected automatically from the first strong directional character
- Users can override direction via the text properties panel

**Known limitations:**
- Some users report issues with Hebrew letter ordering (historical bug, largely fixed)
- Complex bidi scenarios (mixed numbers, embedded LTR in RTL) may have edge cases
- No automatic UI mirroring for RTL layouts (components don't flip automatically)

### 5.3 Complex Script Support

Through HarfBuzz, Figma inherits support for:
- **Arabic**: Contextual joining, ligatures, mark positioning
- **Devanagari/Indic**: Reordering, matra positioning, conjuncts
- **Thai**: Tone mark positioning, vowel reordering
- **Hebrew**: Pointing (niqqud) positioning

However, the Noto-only fallback means some less-common scripts may not render if the primary font lacks glyphs and Noto doesn't cover them.

---

## 6. Emoji Rendering

### 6.1 Emoji Approach

Figma uses **Apple emoji style** and renders emoji as **64×64 full-color PNGs** rather than using color font formats (CBDT/CBLC, SBIX, or SVG-in-OpenType).

From Figma's blog post ["Happy Emoji Release Day at Figma"](https://www.figma.com/blog/happy-emoji-release-day-at-figma):

> "We decided to use 64x64 full color PNGs for each individual emoji (compared to Slack's all-in-one image). There is a slight delay the first time you add a specific emoji, but we cache it so that subsequent uses are fast."

**Advantages:**
- Consistent appearance across platforms
- High resolution (64×64) for crisp rendering at any size
- No dependency on system emoji fonts
- Memory efficient (only used emoji are cached)

**Disadvantages:**
- First-use delay for uncached emoji
- Not vector-based (may look slightly soft at very large sizes)
- Apple emoji style only (no Google Noto emoji or Microsoft emoji variants)

### 6.2 Emoji Input

- Type `:` followed by emoji code (e.g., `:heart:`) for search
- System emoji picker support (Ctrl+Cmd+Space on macOS)
- Windows Touch Keyboard support

---

## 7. Performance Techniques

### 7.1 Tile-Based Rendering

The canvas is divided into tiles. Only visible or dirty tiles are re-rendered. This enables:
- Infinite canvas without memory explosion
- Efficient partial updates
- GPU-friendly batching

### 7.2 Text Layout Caching

Figma caches text layout results aggressively:
- When a text style changes, only affected text layers are re-laid out
- The dependency graph (QueryGraph) tracks which text layers depend on which styles
- Glyph information is cached and reused across frames

### 7.3 Dynamic Page Loading

Introduced to improve load times:
- Only the selected page is loaded initially
- Additional pages load on demand
- 33% speed-up for slowest file loads
- 70% reduction in nodes in memory on client
- 33% reduction in out-of-memory errors

### 7.4 WebAssembly Performance

- C++ core compiled to WASM runs at near-native speed
- 3× faster load times compared to asm.js
- Same codebase compiles to WASM (browser) and native (server-side rendering)

### 7.5 Time-Sliced Rendering

- Local edits are prioritized over remote edits
- Rendering work is time-sliced to maintain responsiveness
- Slower devices see improved perceived frame rate

### 7.6 GPU Acceleration

- All rendering done on GPU via WebGL/WebGPU
- Fully anti-aliased output
- Compute shaders (WebGPU) for blur filters
- MSAA support (WebGPU)

### 7.7 Known Performance Issues

- Large text blocks can cause slowdowns (reported by users)
- Complex documents with thousands of layers can hit performance ceilings
- Performance can feel "random" — files may slow down unpredictably
- Some users report 83% file size reduction needed to restore performance

---

## 8. Text Styles and Variables

### 8.1 Text Styles

Text styles are **composite property sets** that can be reused:

| Property | Supported |
|----------|-----------|
| Font family, weight, size | ✓ |
| Line height | ✓ |
| Letter spacing | ✓ |
| Paragraph spacing/indentation | ✓ |
| Decoration (underline, strikethrough) | ✓ |
| Letter case (transform) | ✓ |
| Lists | ✓ |
| OpenType features | ✓ |
| Horizontal/vertical alignment | ✕ |
| Color/fill | ✕ |
| Resizing behavior | ✕ |

Text styles can be published to team libraries and shared across files.

### 8.2 Typography Variables (2024+)

Figma added **variable support for typography** in mid-2024. Variables can control:

- **Font family** (string variable)
- **Font weight & style** (string or number variable)
- **Font size** (number variable)
- **Line height** (number variable)
- **Letter spacing** (number variable)
- **Paragraph spacing & indentation** (number variable)

**Key concepts:**
- **Modes**: Variables can have multiple values per mode (e.g., Desktop vs. Mobile, Light vs. Dark, English vs. Arabic)
- **Aliasing**: Variables can reference other variables, enabling design token hierarchies
- **Scoping**: Variables can be scoped to specific properties (e.g., only line-height)
- **Inheritance**: Auto-sized layers inherit the parent frame's variable mode

**Variables vs. Styles:**
- Variables store single raw values; styles store composite values
- Variables support modes (themes); styles don't (but can use variables that have modes)
- Variables support aliasing; styles don't
- Variables can be applied to styles; styles cannot be applied to variables

### 8.3 Design Token Integration

Figma's variable system supports design token workflows:
- Primitive tokens (global values)
- Semantic tokens (context-specific)
- Component-specific tokens
- Token aliasing for maintainability
- Code syntax for developer handoff

---

## 9. Architecture Summary

```
┌──────────────────────────────────────────────────────────┐
│                    Figma Text System                      │
├──────────────────────────────────────────────────────────┤
│                                                          │
│  ┌─────────────┐    ┌──────────────┐    ┌────────────┐  │
│  │   Font      │    │   Text       │    │  Glyph     │  │
│  │   Manager   │───→│   Layout     │───→│  Cache     │  │
│  │             │    │   Engine     │    │            │  │
│  │ • FigmaAgent│    │              │    │ • Per-font │  │
│  │ • Google    │    │ • Line break │    │ • Per-size │  │
│  │ • Noto      │    │ • Bidi       │    │ • GPU tex  │  │
│  │ • Fallback  │    │ • Alignment  │    │            │  │
│  └─────────────┘    └──────────────┘    └────────────┘  │
│         │                  │                    │        │
│         ▼                  ▼                    ▼        │
│  ┌─────────────────────────────────────────────────────┐ │
│  │              HarfBuzz Text Shaping                   │ │
│  │  • GSUB (ligatures, alternates, substitutions)      │ │
│  │  • GPOS (kerning, mark positioning)                 │ │
│  │  • Bidi (Unicode Bidirectional Algorithm)           │ │
│  └─────────────────────────────────────────────────────┘ │
│         │                                                │
│         ▼                                                │
│  ┌─────────────────────────────────────────────────────┐ │
│  │           WebGL / WebGPU Renderer                    │ │
│  │  • Tile-based rendering                              │ │
│  │  • GPU rasterization                                 │ │
│  │  • Compute shaders (WebGPU)                          │ │
│  │  • MSAA anti-aliasing                                │ │
│  └─────────────────────────────────────────────────────┘ │
│                                                          │
└──────────────────────────────────────────────────────────┘
```

---

## 10. References

### Figma Engineering Blog
- [Building a professional design tool on the web](https://www.figma.com/blog/building-a-professional-design-tool-on-the-web/) — Why Figma built a custom renderer
- [Figma is powered by WebAssembly](https://www.figma.com/blog/webassembly-cut-figmas-load-time-by-3x/) — WASM performance gains
- [Keeping Figma Fast](https://www.figma.com/blog/keeping-figma-fast/) — Performance optimization techniques
- [Figma rendering: Powered by WebGPU](https://www.figma.com/blog/figma-rendering-powered-by-webgpu/) — WebGPU migration details
- [Speeding Up File Load Times, One Page At A Time](https://www.figma.com/blog/speeding-up-file-load-times-one-page-at-a-time/) — Dynamic page loading
- [When fonts fall](https://www.figma.com/blog/when-fonts-fall/) — Font fallback mechanism
- [Happy Emoji Release Day at Figma](https://www.figma.com/blog/happy-emoji-release-day-at-figma/) — Emoji rendering approach
- [Building Accessibility Into a Canvas-Based Product](https://www.figma.com/blog/building-accessibility-into-a-canvas-based-product/) — Mirror DOM and accessibility

### Figma Help Center
- [Guide to text in Figma Design](https://help.figma.com/hc/en-us/articles/360039956434-Guide-to-text-in-Figma-Design)
- [Explore text properties](https://help.figma.com/hc/en-us/articles/360039956634-Explore-text-properties) — Wrap styles, alignment
- [Add a font to Figma](https://help.figma.com/hc/en-us/articles/360039956894-Add-a-font-to-Figma) — Font installation
- [Add text in Chinese, Japanese, and Korean](https://help.figma.com/hc/en-us/articles/360040449673-Add-text-in-Chinese-Japanese-and-Korean) — CJK support
- [Add right-to-left text](https://help.figma.com/hc/en-us/articles/4972283635863-Add-right-to-left-text) — RTL support
- [Create and apply text styles](https://help.figma.com/hc/en-us/articles/360039957034-Create-and-apply-text-styles)
- [Overview of variables, collections, and modes](https://help.figma.com/hc/en-us/articles/14506821864087-Overview-of-variables-collections-and-modes)
- [The difference between variables and styles](https://help.figma.com/hc/en-us/articles/15871097384471-The-difference-between-variables-and-styles)
- [Guide to the Figma desktop app](https://help.figma.com/hc/en-us/articles/5601429983767-Guide-to-the-Figma-desktop-app) — FigmaAgent

### External Sources
- [HarfBuzz GitHub](https://github.com/harfbuzz/harfbuzz) — Confirms Figma as a user
- [Text Shaping — Wikipedia](https://en.wikipedia.org/wiki/Text_shaping) — Overview of shaping engines
- [HarfBuzz Manual](https://harfbuzz.github.io/why-do-i-need-a-shaping-engine.html) — Why shaping is needed
- [figma-agent (sudosubin)](https://github.com/sudosubin/figma-agent) — Open-source font helper for Linux/macOS
- [figma-agent-linux (neetly)](https://github.com/neetly/figma-agent-linux) — Linux font helper
- [Figma Rendering Architecture — Kaelan](https://kaelan.fyi/research/figma-architecture/) — Architecture analysis
- [Techniques for Rendering Text with WebGL — CSS-Tricks](https://css-tricks.com/techniques-for-rendering-text-with-webgl/) — WebGL text techniques
- [CJK Typesetting in 2025 — Asian Absolute](https://asianabsolute.co.uk/blog/cjk-typesetting-challenges-workflows-and-best-practices) — CJK in Figma
- [Figma Typography Variables — Master.dev](https://master.projects/software/blog/figma-typography-variables/) — Typography variables guide
- [Setting up typography variables in Figma — UX Design](https://uxdesign.cc/set-up-typography-variables-in-figma-359cfea88b68) — Variable setup tutorial

---

*Report compiled from public sources including Figma's engineering blog, help center, GitHub repositories, and community resources. Figma's internal implementation details are proprietary; this report is based on publicly available information and informed analysis.*
