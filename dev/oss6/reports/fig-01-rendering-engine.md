# Figma Rendering Engine Architecture

**Research Report — fig-01**
**Date:** 2026-10-10
**Scope:** Publicly documented architecture of Figma's rendering engine

---

## 1. Architecture Overview

Figma is a browser-based design tool that renders complex, zoomable 2D documents at 60fps. Rather than relying on the browser's built-in rendering stack (HTML/DOM/SVG/Canvas2D), Figma built a **custom, game-engine-style rendering pipeline** that runs inside the browser.

The architecture has three main layers:

```
┌─────────────────────────────────────────────────────┐
│  UI Layer (React + TypeScript)                       │
│  - Panels, toolbars, comment overlays, DOM UI         │
├─────────────────────────────────────────────────────┤
│  Editor Core (C++ compiled to WebAssembly)           │
│  - Document model, scene graph, text layout           │
│  - Tile-based renderer, compositor, render tree       │
├─────────────────────────────────────────────────────┤
│  Graphics Backend (WebGL 1 → WebGPU)                  │
│  - Shaders (GLSL / WGSL), GPU draw calls              │
│  - Dawn (Chromium's WebGPU impl) for native builds    │
└─────────────────────────────────────────────────────┘
```

The editor is written in **C++** and cross-compiled to **WebAssembly** (originally asm.js) via **Emscripten**. The UI layer is React/TypeScript. The graphics backend transitioned from **WebGL** (2015) to **WebGPU** (2023-2025 rollout).

---

## 2. Technology Choices & Rationale

### 2.1 C++ → WebAssembly (not JavaScript)

From the beginning, Figma chose C++ compiled to asm.js/WebAssembly rather than JavaScript for the editor core. Evan Wallace (co-founder/CTO) detailed the rationale in 2015 and 2017:

- **Full control of memory layout**: compact 32-bit floats or bytes instead of JS 64-bit doubles — critical for large documents.
- **No GC pauses**: All C++ objects live in a pre-allocated typed array; the JavaScript GC is never involved, making 60fps achievable.
- **LLVM optimization**: Pre-optimized machine code within ~2x of native performance.
- **Predictable performance**: asm.js/Wasm is free of deoptimization points; JITs can do ahead-of-time compilation.
- **WebAssembly benefits**: ~20x faster parsing than asm.js, cacheable native translation, native 64-bit integer support.

**Result:** Wasm cut load time by **3x** across all document sizes (2017 measurement).

### 2.2 WebGL (2015) → WebGPU (2025)

Figma's 2015 bet on WebGL was considered bold — WebGL was designed for 3D games, not complex 2D apps. But it gave Figma:

- Direct GPU access bypassing the browser's HTML rendering pipeline
- Retained-mode rendering (geometry uploaded once, not re-tessellated every frame)
- Support for masking, blurring, blend modes, dithered gradients, nested layer opacity
- Full anti-aliasing and GPU acceleration

**Why WebGPU (announced Sept 2025):**
- **Compute shaders**: Move work off the CPU onto the GPU's parallel processing (e.g., blur optimization)
- **No global state bugs**: WebGL's bug-prone global binding state replaced with explicit, per-draw-call state
- **Better error handling**: Async errors with helpful messages vs. synchronous error checks that tank performance
- **Performance**: Explicit draw-call arguments, batched uniform uploads, bindGroup caching, RenderBundles to reduce CPU overhead

Figma maintains a **dual backend** (WebGL + WebGPU) with a dynamic fallback system: if WebGPU fails mid-session (e.g., device loss), it falls back to WebGL without re-creating the context.

### 2.3 Dawn for Native Builds

Figma also compiles the C++ renderer to native x64/arm64 for server-side rendering and testing. They incorporated **Dawn** (Chromium's WebGPU implementation) so both Wasm and native paths use the same underlying WebGPU→Metal/Vulkan/DirectX translation layer.

---

## 3. Rendering Pipeline: Scene Graph to Pixels

### 3.1 Scene Document Model

Figma's document is a tree of nodes (the "DOM" equivalent). Each node has:
- Transform (position, rotation, scale, skew)
- Geometry (curves, paths, rectangles, text)
- Visual properties (fills, strokes, effects, opacity, blend mode)
- Masking / clipping relationships

### 3.2 Tile-Based Rendering

Figma's renderer is a **highly-optimized tile-based engine**. The canvas is divided into tiles, and:

1. **Culling**: Only tiles intersecting the viewport are rendered. Off-screen tiles are skipped entirely.
2. **Tiling at multiple zoom levels**: Geometry is tessellated and cached per-tile at appropriate Level-of-Detail (LOD). When zooming, pre-computed tiles at the target resolution are used rather than re-tessellating from scratch.
3. **Tile caching**: Rendered tiles are cached on the GPU (in textures/framebuffers). Panning reuses cached tiles; only newly exposed tiles are rendered.
4. **Dirty tracking**: Only tiles affected by document changes are invalidated and re-rendered.

### 3.3 Compositing & Render Tree

Figma implements its **own compositor and render tree** (modeled after browser render trees):

- **Layer tree** → **Render tree** transformation: the scene graph is flattened into a list of render objects sorted by z-order.
- **Layer compositing**: Nested layer opacity requires off-screen framebuffer passes — a layer with opacity < 1 is rendered to an intermediate texture, then composited with the backing layer.
- **Masking & clipping**: Masks are applied via stencil or shader-based techniques. Clip shapes define the visible region.
- **Blend modes**: Custom shaders implement multiply, screen, overlay, etc. via GPU blending equations.
- **Effects**: Blurs (now optimizable via WebGPU compute shaders), shadows, and gradient dithering are computed in fragment shaders.

### 3.4 Text Rendering

Figma has its **own text layout engine** (browser text layout was inconsistent across platforms/platforms). Text is:
- Shaped into glyphs
- Rendered to textures (glyph atlases)
- Composited as textured quads with proper anti-aliasing

### 3.5 Draw Call Pipeline (WebGPU era)

```
Scene Graph
    ↓ (culling, LOD selection, dirty check)
Visible Tile List
    ↓ (sort by z-order / material / batch key)
Render Object List
    ↓ (encode: uniforms + geometry + material)
Draw Calls (encoded)
    ↓ (submit: batch uniform uploads, bind groups)
GPU Execution (render passes)
    ↓
Framebuffer → Display
```

Key WebGPU-era improvements:
- **Explicit draw calls**: `context->draw(vertexBuffer, framebuffer, {texture}, material, …)` instead of WebGL's global state binding
- **Batched uniforms**: `encodeDraw()` calls accumulate uniform data; `submit()` uploads all at once into a single buffer
- **Bind group caching**: Reuse bind groups as much as possible
- **Render passes**: Batch draw calls into render passes to minimize CPU overhead

### 3.6 Shader Architecture

- Shaders written in **GLSL (WebGL 1)** — the source of truth
- A custom **shader processor** converts GLSL → WGSL automatically:
  1. Parse GLSL
  2. Translate to newer GLSL (uniform blocks, etc.)
  3. Run **naga** (open-source translator) to convert to WGSL
- Both GLSL and WGSL are generated; the appropriate one is used per backend

---

## 4. Tiled Rendering / Viewport Culling

Figma's tiled rendering is the primary strategy for handling massive documents:

| Technique | How it works |
|---|---|
| **Viewport culling** | Only tiles intersecting the visible viewport are drawn. A document with 100,000 objects only renders the ~50-200 visible tiles. |
| **Tile caching** | Rendered tiles persist in GPU memory. Panning shifts the viewport and reuses cached tile textures. |
| **LOD (Level of Detail)** | Multiple zoom levels have pre-tessellated geometry. Zooming snaps to the nearest LOD rather than re-tessellating curves at every scale. |
| **Incremental updates** | Only dirty tiles (affected by edits) are re-rendered. A text edit in one corner doesn't re-render the other three quadrants. |
| **Time-sliced rendering** | Rendering work is split across frames. Local edits are prioritized over remote multiplayer changes. |
| **IndirectBuffer** | Large resources (image/geometry buffers) are referenced via handles to out-of-heap typed arrays, reducing memory fragmentation and allowing >2GB data in 32-bit browsers. |

---

## 5. Performance Techniques for 60fps

### 5.1 Frame Budget Management

Figma measures two metrics:
- **Average frame time** (target: ≤16.6ms for 60fps)
- **Maximum frame time** (hitching — jarring pauses)

Benchmarks run on **every commit** via:
- Cloud-based GPU VMs (headless Chromium) — mass regression detection
- Physical hardware lab (older MacBooks, Windows laptops, Chromebooks) — precise profiling

### 5.2 Renderer Restructuring (2018)

The "Figma, faster" rewrite (by Jamie Wong and team):
- Restructured the document renderer
- Fixed WebAssembly bugs (including Chrome compiler deadlocks, GPU bug workarounds)
- Result: **up to 3x faster** zooming, dragging, and file loading in dense documents

### 5.3 Multiplayer-Aware Rendering

With 50+ concurrent editors:
- Local edits are prioritized in the render queue
- Remote changes are time-sliced across frames
- Slower devices see the most improvement from this scheduling

### 5.4 UI Layer Optimization (React at 60fps)

- Comment pins use a single overlay container positioned via CSS `translate` (O(1) per viewport change) instead of per-pin transforms (O(n))
- Viewport info broadcast via custom event emitter instead of Redux, preventing re-render of unrelated components
- Functional components + `React.memo` / `useMemo` to avoid unnecessary reconciliation

### 5.5 GPU Efficiency

- **No synchronous WebGL error checks** (they tank performance)
- **Bind group caching** (WebGPU)
- **Draw call batching** into render passes
- **MSAA** (Multi-Sample Anti-Aliasing) via WebGPU
- **Compute shaders** for blur (planned/rolling out)

### 5.6 WebGPU Rollout Strategy

- Non-load-blocking compatibility tests after session start
- Device blocklist based on fallback rates
- Dynamic mid-session fallback WebGPU → WebGL
- Rollout monitored by GPU type, OS, browser — performance improvement on some device classes, neutral on others, no regressions

---

## 6. Comparison: Figma vs. Browser Rendering

| Aspect | Browser (HTML/SVG) | Figma (Custom) |
|---|---|---|
| Rendering mode | Immediate (re-tessellates on zoom) | Retained (tile-cached) |
| GPU acceleration | Inconsistent | Always GPU |
| Anti-aliasing | Varies | Fully anti-aliased |
| Mask/blend support | Wildly inconsistent | Custom shaders |
| Text layout | Inconsistent cross-platform | Own layout engine |
| Zoom performance | Re-tessellates every frame | Tile LOD + caching |
| GC pauses | Possible (JS GC) | None (Wasm heap) |

---

## 7. Key Insights for Our Own Engine

1. **Game engine architecture works for 2D design tools** — scene graph, render tree, compositor, tile culling, LOD are all proven patterns.
2. **C++ → Wasm gives predictable 60fps** by eliminating GC pauses and enabling AOT compilation.
3. **Tile-based rendering is essential** for infinite-canvas apps with large documents.
4. **Retained-mode GPU rendering** (WebGL/WebGPU) is far superior to immediate-mode Canvas 2D for complex scenes.
5. **Multiplayer-aware frame scheduling** (prioritize local edits, time-slice remote) is critical when many users edit simultaneously.
6. **Invest in performance infrastructure early** — per-commit benchmarking on real hardware catches regressions before users do.
7. **WebGPU compute shaders** are the next frontier for moving expensive 2D effects (blur, gradients) to the GPU.

---

## 8. References

1. Wallace, E. (2015). *Building a professional design tool on the web*. Figma Blog. https://www.figma.com/blog/building-a-professional-design-tool-on-the-web/
2. Wallace, E. (2017). *WebAssembly cut Figma's load time by 3x*. Figma Blog. https://www.figma.com/blog/webassembly-cut-figmas-load-time-by-3x/
3. Wong, J. (2018). *Figma, faster*. Figma Blog. https://www.figma.com/blog/figma-faster/
4. Lam, K. (2020). *React at 60fps: improving scrolling comments in Figma*. Figma Blog. https://www.figma.com/blog/improving-scrolling-comments-in-figma/
5. Ching, A. (2023). *How Figma draws inspiration from the gaming world*. Figma Blog. https://www.figma.com/blog/how-figma-draws-inspiration-from-the-gaming-world/
6. Kim, S. & Woods, L. (2023). *Keeping Figma fast*. Figma Blog. https://www.figma.com/blog/keeping-figma-fast/
7. Ringlein, A. & Anderson, L. (2025). *Figma rendering: Powered by WebGPU*. Figma Blog. https://www.figma.com/blog/figma-rendering-powered-by-webgpu/
8. Wallace, E. *Figma — Made by Evan*. https://madebyevan.com/figma/
