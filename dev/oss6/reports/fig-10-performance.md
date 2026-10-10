# Figma Performance Optimization: Rendering Architecture Deep Dive

> **Agent:** fig-10  
> **Date:** 2026-10-10  
> **Scope:** Figma's rendering engine, memory management, large document handling, GPU acceleration, and 60fps maintenance techniques

---

## Table of Contents

1. [Executive Summary](#executive-summary)
2. [Architecture Overview](#architecture-overview)
3. [Viewport Culling and Tiled Rendering](#viewport-culling-and-tiled-rendering)
4. [Layer Caching and Invalidation Strategies](#layer-caching-and-invalidation-strategies)
5. [Handling Large Documents (100k+ Layers)](#handling-large-documents-100k-layers)
6. [Memory Management Techniques](#memory-management-techniques)
7. [GPU Acceleration Usage](#gpu-acceleration-usage)
8. [Maintaining 60fps During Pan/Zoom](#maintaining-60fps-during-panzoom)
9. [Performance Testing Infrastructure](#performance-testing-infrastructure)
10. [Key Takeaways and Lessons Learned](#key-takeaways-and-lessons-learned)
11. [References and Sources](#references-and-sources)

---

## Executive Summary

Figma is a browser-based design tool that renders complex vector graphics at 60fps with documents containing 100,000+ layers. Unlike conventional web applications, Figma does not use the DOM, SVG, or Canvas 2D for its core rendering. Instead, it employs a **custom C++ rendering engine compiled to WebAssembly**, which drives the GPU through **WebGL** (2015–2025) and now **WebGPU** (2025–present). The engine is described as "a browser inside a browser" — with its own scene graph (DOM), compositor, text layout engine, and tile-based rasterizer.

Key performance achievements:
- **3x speedup** from WebAssembly migration (2018)
- **60fps** maintained during pan/zoom even with tens of thousands of shapes
- **33% faster load times** for the slowest 5% of files via dynamic page loading
- **70% reduction** in client-side nodes in memory via incremental loading
- **30–50% faster** layer panel interactions after rearchitecture
- **20% memory savings** in server-side Rust deserialization

---

## Architecture Overview

### The "Browser Inside a Browser" Model

Figma's architecture is fundamentally different from typical web applications:

| Layer | Technology | Purpose |
|-------|-----------|---------|
| **UI Layer** | React + TypeScript | Panels, toolbars, property inspectors |
| **Rendering Engine** | C++ → WebAssembly | Scene graph, rasterization, compositing |
| **Graphics API** | WebGL → WebGPU | GPU draw calls, shaders, textures |
| **Multiplayer Server** | Rust | Real-time collaboration, document sync |

The core insight: **Figma treats the browser as a game console** — a fixed, constrained platform where developers must squeeze maximum performance from limited resources. This philosophy drives every architectural decision.

### Why Not DOM/SVG/Canvas 2D?

Figma explicitly rejected standard web rendering approaches for these reasons:

1. **HTML/SVG**: DOM overhead makes them slower than Canvas 2D; optimized for scrolling, not zooming; geometry re-tessellated on every scale change
2. **Canvas 2D**: Immediate-mode API requires re-uploading all geometry every frame — wasteful and bottleneck-prone
3. **GPU Acceleration**: No guarantee in HTML/SVG; many operations still CPU-rendered
4. **Feature Gaps**: Masking, blurring, blend modes vary across browsers; often not anti-aliased; low resolution on high-DPI displays
5. **Text Layout**: Inconsistent across browsers and even across platforms on the same browser

---

## Viewport Culling and Tiled Rendering

### Tile-Based Rendering Engine

Figma's renderer is a **highly-optimized tile-based engine**. The visible canvas is divided into a grid of tiles, and the GPU rasterizes them independently. This approach provides several critical advantages:

1. **Infinite canvas without memory explosion** — Only visible tiles are rendered
2. **Efficient partial updates** — Only dirty tiles are re-rendered
3. **GPU-friendly batching** — Tiles can be processed in parallel

### Viewport Culling

Viewport culling ensures that only objects intersecting the current viewport are processed for rendering. Figma employs spatial indexing (similar to R-trees or quadtrees used in game engines) to quickly determine which layers are visible:

- **Spatial Index**: A data structure maps layer bounding boxes to screen regions, enabling O(log n) lookups for visible objects
- **Culling at multiple levels**: Individual layers, groups, and frames are all subject to culling
- **Off-screen objects are skipped entirely** — no draw calls issued for invisible content

### How Tiling Works

```
┌─────────────────────────────────────┐
│  Tile (0,0)  │  Tile (1,0)  │  Tile (2,0)  │
│  [cached]    │  [dirty]     │  [cached]    │
├──────────────┼──────────────┼──────────────┤
│  Tile (0,1)  │  Tile (1,1)  │  Tile (2,1)  │
│  [cached]    │  [visible]   │  [cached]    │
├──────────────┼──────────────┼──────────────┤
│  Tile (0,2)  │  Tile (1,2)  │  Tile (2,2)  │
│  [off-screen]│  [off-screen]│  [off-screen]│
└─────────────────────────────────────┘
```

- **Cached tiles**: Reused from previous frames (pan/zoom operations often leave many tiles unchanged)
- **Dirty tiles**: Re-rendered when content changes
- **Off-screen tiles**: Not rendered at all

### Level of Detail (LOD)

Borrowed from game engine techniques, Figma uses LOD principles:
- **Zoomed out**: Lower-detail versions of complex elements (e.g., simplified shapes instead of full vector detail)
- **Zoomed in**: Full-fidelity rendering with all effects
- **Memory budget**: Higher detail reserved for objects close to the camera (viewport center)

---

## Layer Caching and Invalidation Strategies

### Scene Graph Architecture

Figma maintains a **scene graph** — an in-memory database of all layer properties and their relationships. This is the "DOM" of Figma's internal browser:

- **Nodes**: Layers (frames, shapes, text, groups, components, instances)
- **Edges**: Parent-child relationships, component dependencies
- **Properties**: Position, size, fill, stroke, effects, blend modes, opacity

### Invalidation Strategy

When a layer changes, Figma does NOT re-render the entire canvas. Instead:

1. **Dirty marking**: The changed layer and its affected ancestors/descendants are marked dirty
2. **Tile invalidation**: Tiles intersecting the dirty region are marked for re-rendering
3. **Partial redraw**: Only dirty tiles are re-rasterized
4. **Cached tile reuse**: Unchanged tiles are blitted from the GPU cache

### Copy-on-Write Scene Graph

Figma uses an **immutable scene graph with copy-on-write mutation**:
- The scene graph is stored in WebAssembly memory
- Mutations create new versions rather than modifying in place
- This enables efficient undo/redo (storing deltas, not full snapshots)
- Multiplayer edits can be applied without corrupting the local state

### Delta-Based Updates

For multiplayer collaboration:
- Only **deltas** (changes) are transmitted, not full document state
- Example: `{ dx: 20 }` instead of a full snapshot of a 10,000-object document
- This keeps network traffic minimal and memory usage bounded
- Undo history stores deltas, not full states — 500-step undo doesn't consume 500x memory

### Layers Panel Caching

The layers panel (which displays the layer tree) was rearchitected with:
- **Incremental computation**: Only compute data for expanded nodes, not all nodes
- **Virtualization**: Only render the 20–30 visible rows, not thousands
- **Memoization**: Cache expensive computations and only recompute when inputs change
- **Result**: 30–50% faster interactions in large files

---

## Handling Large Documents (100k+ Layers)

### Dynamic Page Loading

Figma files can contain dozens of pages with hundreds of frames each. Rather than loading everything:

1. **Initial load**: Only the selected page and its dependencies are loaded
2. **On-demand loading**: Additional pages are fetched as the user navigates
3. **QueryGraph**: A dependency-tracking system (bidirectional graph) determines what to send to each client
4. **Write dependencies**: For editors, the system tracks both read and write dependencies to ensure changes propagate correctly to unloaded content

**Results:**
- 33% speedup for slowest file loads
- 70% reduction in nodes in memory
- 33% reduction in out-of-memory errors

### Incremental Frame Loading (Prototypes)

For prototype viewing:
- Only the current frame and adjacent frames are loaded
- Desktop: Background loading continues for smooth navigation
- Mobile: Frames are loaded on-demand and old frames are evicted
- Rendering metadata (layout, boolean operations) is computed lazily only when needed

### Parallel Decoding

Server-side file decoding was optimized:
- **Raw offsets** persisted in the binary file format
- Decoding split into chunks processed by multiple CPU cores
- **40% reduction** in decoding time for large files
- Preloading begins before WebSocket connection is established (saves 300–500ms at p75)

### Instance Sublayer Deferral

Component instances no longer materialize all sublayers on load:
- Sublayers are derived from the backing component + overrides
- Only materialized when the user interacts with them
- Required updating dozens of subsystems to support lazy materialization

### Memory-Efficient Data Structures (Rust)

Server-side optimizations in Rust:
- **Property map**: Changed from `BTreeMap` to a flat, sorted vector
- **Memory savings**: ~25% for large files
- **Performance**: 20% faster deserialization at p99
- **Trick**: Pack field ID and pointer into a single 64-bit number

---

## Memory Management Techniques

### WebAssembly Memory Control

By using C++ compiled to WebAssembly, Figma avoids JavaScript's garbage collection:
- **No GC pauses**: Predictable performance without GC-related stutters
- **Manual memory management**: Full control over allocation and deallocation
- **Compact numeric types**: 32-bit floats instead of 64-bit where possible
- **Linear memory**: Wasm's contiguous memory model enables cache-friendly data layouts

### Delta Storage for Undo/Redo

Instead of storing full document snapshots:
- Store only the **diff** (e.g., `{ dx: 20 }` for a position change)
- 500-step undo history doesn't consume 500x memory
- Enables bounded memory regardless of edit history length

### Tile Cache Management

- **LRU eviction**: Least-recently-used tiles are evicted from GPU memory when memory pressure increases
- **Resolution scaling**: Tiles at zoomed-out levels use lower resolution textures
- **Shared textures**: Common elements (component instances) share texture resources

### Mobile Memory Strategies

- **Aggressive eviction**: Screens are evicted from memory when not visible
- **Image sampling**: Lower-resolution images used on mobile devices
- **Chunked processing**: Large operations split into smaller chunks to avoid lockups
- **Result**: 50% reduction in prototype crash rates on iOS

### Lazy Materialization

- **Instance sublayers**: Not materialized until needed
- **Rendering metadata**: Layout and boolean operations computed only when visible
- **Deferred computation**: Non-urgent work postponed until idle time

---

## GPU Acceleration Usage

### WebGL Era (2015–2025)

Figma was an early adopter of WebGL for 2D graphics:
- **All rendering on GPU**: No CPU rasterization for the canvas
- **Fully anti-aliased**: GPU-based anti-aliasing for all geometry
- **Custom shaders**: Written in GLSL for masking, blurring, blend modes, gradients
- **Retained mode**: Geometry uploaded to GPU once, reused across frames

### WebGPU Migration (2025–Present)

In September 2025, Figma completed migration to WebGPU:

**Key improvements:**
- **Compute shaders**: Move blur/filter work from CPU to GPU
- **MSAA**: Multi-sample anti-aliasing without hacks
- **RenderBundles**: Reduce CPU overhead of draw call submission
- **Explicit state**: No more bug-prone global state
- **Better error handling**: Asynchronous, informative error messages

**Migration challenges:**
- **Shader translation**: Custom processor converts GLSL → WGSL using `naga`
- **Uniform batching**: All uniforms for multiple draw calls uploaded in a single buffer
- **Dynamic fallback**: System can switch from WebGPU to WebGL mid-session if issues arise
- **Device compatibility**: Blocklist system for devices with buggy WebGPU implementations

### Draw Call Optimization

- **Batching**: Multiple draw calls with the same material are batched together
- **Bind group caching**: WebGPU bind groups are cached and reused
- **Render pass batching**: Draw calls grouped into render passes to minimize state changes
- **Uniform buffer sharing**: Single uniform buffer for multiple draw calls

### GPU Feature Usage

| Feature | Usage |
|---------|-------|
| **Masking** | Stencil buffer operations |
| **Blur** | Multi-pass Gaussian blur shaders |
| **Blend modes** | Custom fragment shaders |
| **Dithered gradients** | Shader-based dithering |
| **Nested opacity** | Layer compositing on GPU |
| **Anti-aliasing** | MSAA (WebGPU) / hardware AA (WebGL) |

---

## Maintaining 60fps During Pan/Zoom

### The 16ms Frame Budget

At 60fps, each frame must complete in ~16ms. Figma's approach:

1. **Prioritize local edits**: Local user changes are processed before remote multiplayer updates
2. **Time-slicing**: Rendering work is split across frames when necessary
3. **Predictive loading**: Adjacent frames/tiles are pre-fetched before they're needed
4. **GPU command buffering**: CPU prepares next frame's commands while GPU renders current frame

### Pan/Zoom Optimizations

- **Tile caching**: Panning reuses cached tiles; only new tiles are rendered
- **Transform-only updates**: Zoom changes often only require matrix transforms, not re-rasterization
- **Progressive refinement**: Lower-detail rendering during interaction, full detail when idle
- **Viewport culling**: Only visible objects are processed

### Time-Slicing of Rendering

When frames would exceed 16ms:
- **Split rendering work** across multiple frames
- **Prioritize visible region**: Center of viewport rendered first
- **Defer non-essential work**: Off-screen tiles, metadata computation
- **Progressive loading**: File chunks processed incrementally in background

### Comment System Optimization

The comment system was optimized from 15fps to 60fps:
- **Removed viewport from Redux**: Used event emitter instead to avoid re-rendering all comment components
- **Functional components with hooks**: Memoized expensive computations
- **Virtualized rendering**: Only render visible comment pins
- **Result**: 60fps regardless of comment count

### Performance Regression Detection

Figma's testing infrastructure catches regressions before they reach production:
- **Cloud-based testing**: GPU-enabled VMs run tests on every pull request
- **Hardware lab**: Real devices (including older machines) for precise benchmarking
- **20% regression margin**: Accounts for VM noise
- **10-minute feedback cycle**: Performance checks complete within CI budget
- **CPU profiling**: Detailed profiles for bottleneck identification

---

## Performance Testing Infrastructure

### Dual-System Approach

1. **Cloud-based system**:
   - GPU-enabled virtual machines
   - Headless Chromium
   - Runs on every pull request
   - 20% pass margin for noise
   - Catches large regressions (e.g., O(n) → O(n²))

2. **Hardware system**:
   - Array of test laptops (including older machines)
   - On-demand scheduling via CI
   - For bisecting subtle regressions
   - Day-over-day performance comparison

### Test Scenarios

- **Local edits**: Simulating single-user editing
- **Multiplayer stress**: 50+ simultaneous editors
- **Rapid panning**: Stress-testing viewport culling
- **Large files**: 100k+ layer documents
- **Comment-heavy files**: 5,000+ comment pins
- **FigJam scenarios**: Sticky note clustering, real-time collaboration

### Metrics Tracked

- Frame rate (fps)
- Frame time (ms)
- CPU instruction count
- GPU memory usage
- Load time (p50, p75, p99)
- Memory footprint (RSS)

---

## Key Takeaways and Lessons Learned

### 1. Treat the Browser as a Game Console
Figma's most important architectural decision was recognizing that the browser is a constrained platform with fixed resources, similar to a game console. This mindset enables the kind of optimization that web frameworks typically abstract away.

### 2. C++ + WebAssembly is the Key
- Full control over memory (no GC pauses)
- Predictable performance
- Near-native speed in the browser
- LLVM-optimized code generation

### 3. Custom Rendering Engine Beats Web Primitives
- DOM/SVG/Canvas 2D cannot deliver 60fps for complex vector graphics
- A retained-mode GPU renderer is essential
- "Browser inside a browser" architecture provides full control

### 4. Tile-Based Rendering is Essential
- Enables infinite canvas
- Supports partial invalidation
- Allows GPU-friendly batching
- Makes pan/zoom performant

### 5. Incremental Loading is Non-Negotiable
- Never load more than needed
- Lazy materialization of instance sublayers
- Dynamic page/frame loading
- Delta-based multiplayer updates

### 6. Performance Testing Must be Automated
- Every pull request should trigger performance tests
- Test on real hardware, not just VMs
- Catch regressions before they reach users
- 10-minute feedback cycle maximum

### 7. WebGPU Unlocks New Optimizations
- Compute shaders for blur/filter operations
- Reduced CPU overhead via RenderBundles
- Better anti-aliasing via MSAA
- More explicit, less bug-prone API

---

## References and Sources

### Primary Sources (Figma Engineering Blog)

1. **"Building a professional design tool on the web"** — Evan Wallace, 2015
   - https://www.figma.com/blog/building-a-professional-design-tool-on-the-web/
   - Original architecture description, tile-based renderer rationale

2. **"Figma, faster"** — Jamie Wong, 2018
   - https://www.figma.com/blog/figma-faster/
   - WebAssembly migration, 3x speedup

3. **"WebAssembly cut Figma's load time by 3x"** — 2018
   - https://www.figma.com/blog/webassembly-cut-figmas-load-time-by-3x/
   - Wasm vs asm.js performance analysis

4. **"React at 60fps: improving scrolling comments in Figma"** — Kiko Lam, 2020
   - https://www.figma.com/blog/improving-scrolling-comments-in-figma/
   - Comment system optimization, 15fps → 60fps

5. **"Keeping Figma fast"** — Slava Kim, Laurel Woods, 2023
   - https://www.figma.com/blog/keeping-figma-fast/
   - Performance testing infrastructure, time-slicing

6. **"How Figma draws inspiration from the gaming world"** — Alice Ching, 2023
   - https://www.figma.com/blog/how-figma-draws-inspiration-from-the-gaming-world/
   - Game engine parallels, tech stack philosophy

7. **"Improving performance with incremental frame loading"** — Matthew Huang, Andrew Chan, 2024
   - https://www.figma.com/blog/incremental-frame-loading/
   - Prototype loading optimization

8. **"Speeding up file load times, one page at a time"** — 2024
   - https://www.figma.com/blog/speeding-up-file-load-times-one-page-at-a-time/
   - Dynamic page loading, QueryGraph

9. **"Supporting faster file load times with memory optimizations in Rust"** — 2025
   - https://www.figma.com/blog/supporting-faster-file-load-times-with-memory-optimizations-in-rust/
   - Server-side memory optimization

10. **"Figma rendering: Powered by WebGPU"** — Alex Ringlein, Luke Anderson, 2025
    - https://www.figma.com/blog/figma-rendering-powered-by-webgpu/
    - WebGPU migration details, shader processing, uniform batching

11. **"Improving performance in the layers panel"** — 2024
    - https://www.figma.com/blog/improving-performance-in-the-layers-panel/
    - Layer panel rearchitecture, incremental computation

### Conference Talks

12. **"A Tour of the C++ Engine which Powers That Design MMO Called Figma"** — Joey Liaw, Config 2022
    - https://www.youtube.com/watch?v=opGoe7yHHkk
    - C++ engine architecture, scene graph, memory optimization

### Community and Secondary Sources

13. **"Figma is a Game Engine, Not a Web App"** — Nikethana N
    - https://medium.com/@nike_thana/figma-is-a-game-engine-not-a-web-app-how-c-and-wasm-broke-the-react-ceiling-8ed991bea48f
    - C++/Wasm architecture analysis

14. **"How Figma Renders in the Browser: WebGL and WebAssembly"** — Codezup, 2026
    - https://codezup.com/how-figma-renders-in-the-browser-webgl-webassembly/
    - Rendering pipeline summary

15. **"Figma System Design Interview: Design the Canvas Rendering Engine"** — InterviewLegend
    - https://www.interviewlegend.com/guides/companies/figma/system-design/design-rendering-engine
    - System design perspective on Figma's renderer

16. **antvis/infinite-canvas-tutorial** — GitHub
    - https://github.com/antvis/infinite-canvas-tutorial
    - Comparison of infinite canvas rendering approaches

17. **"Figma's Rendering Architecture"** — Kaelan, 2025
    - https://kaelan.fyi/research/figma-architecture/
    - Architecture analysis and summary

---

*Report compiled from public Figma engineering blog posts, conference talks, and community analysis. All information is based on publicly available sources as of October 2026.*
