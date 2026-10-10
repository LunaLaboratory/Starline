# Miro Infinite Canvas Architecture — Research Report

**Agent:** mir-01
**Date:** 2026-10-10
**Scope:** How Miro implements its infinite canvas — coordinate system, transforms, rendering, memory, and performance at scale.

---

## 1. Executive Summary

Miro's infinite canvas is a GPU-accelerated 2D scene graph rendered with **PIXI.js (WebGL)**. The canvas is mathematically an unbounded 2D Euclidean plane; objects live in a **world coordinate system** centered on the board origin `(0,0)`, and the viewport is a movable, scalable window onto that plane. Pan and zoom are implemented as a single **affine transformation** applied to the scene root — objects themselves never move when the camera moves. Off-screen objects are handled through **viewport culling**, **spatial indexing**, and **level-of-detail (LoD) rendering**, while memory is kept in check with **typed-array geometry storage** and **curve merging**. Miro officially supports up to **100,000 objects per board**, though performance can degrade from ~1,000 and they recommend staying under ~5,000 for the best experience.

---

## 2. Canvas Implementation Approach

### 2.1 Rendering stack

- **PIXI.js** is the core 2D rendering engine (confirmed by Miro's own engineering blog, which references `PIXI.Point`, `PIXI.Point[]`, and the PIXI.js widget pipeline).
- PIXI.js renders via **WebGL/WebGL2** (with WebGPU and Canvas 2D as fallbacks in v8). This gives GPU-accelerated batching, texture management, and a scene-graph `Container` hierarchy.
- The board is a **scene graph**: a root `Container` holds widget containers, each of which holds child display objects. This mirrors the DOM-like hierarchy described in Miro's developer docs (board → parent items → child items).

### 2.2 Scene graph / hierarchy

Miro's board hierarchy is explicitly modeled like a DOM tree:

```
Board (root)
├── Frame (parent item)
│   ├── Sticky note (child)
│   └── Text item (child)
├── Shape
├── Image
└── ...
```

- **Parent items** (e.g., frames) group children. Children's coordinates are relative to the parent's top-left corner, so moving the parent moves all children without recomputing child layout.
- This hierarchical grouping is the same pattern used by DOM/SVG and is what makes complex boards composable.

### 2.3 Camera model

The viewport is a **camera** with three parameters:

| Parameter | Meaning |
|-----------|---------|
| `x, y` | World-space coordinate of the viewport's **top-left corner** (relative to board center) |
| `width, height` | Viewport size in dp (device-independent pixels) |
| `zoom` | Scale factor (1.0 = 100%) |

The camera is applied as a single transform to the scene root. Panning changes `x/y`; zooming changes `zoom`. Objects' world coordinates are **never modified** by camera movement.

---

## 3. Coordinate System

### 3.1 World coordinates

- **Origin `(0,0)`** is the **center of the board**, established when the board is first created (the center of the initial viewport becomes the reference center).
- **Orientation:** x increases to the right, y increases downward (standard screen-space convention, right-handed with y-down).
- **Item position:** An item's `x, y` mark its **center point**, relative to the board center.
- **Child item position:** A child's `x, y` mark its center relative to the **top-left corner of its parent**.
- **Units:** dp (device-independent pixels) at zoom 1.0.

### 3.2 Viewport coordinates

- The viewport's `x, y` define the **top-left corner** of the visible rectangle, relative to the board center `(0,0)`.
- The board engine reads the actual viewport width/height from the display device and recalculates on pan/scroll/resize.

### 3.3 Screen ↔ world conversion

The transform between world and screen space is a standard affine mapping:

```
# World → Screen (render)
screenX = worldX * zoom + panX
screenY = worldY * zoom + panY

# Screen → World (hit-testing / input)
worldX = (screenX - panX) / zoom
worldY = (screenY - panY) / zoom
```

Where `panX, panY` is the screen-space translation derived from the viewport position. In matrix form (homogeneous coordinates):

```
P' = T · P

T = | sx  0   tx |      P = | x |
    | 0   sy  ty |          | y |
    | 0   0   1  |          | 1 |
```

- `sx, sy` = zoom scale (uniform, so `sx = sy = zoom`)
- `tx, ty` = translation (pan offset in screen space)

This is the same `viewportTransform` model used by Fabric.js and other canvas libraries, and it is what allows the entire infinite plane to be navigated by changing a single matrix.

### 3.4 Hit-testing

Pointer events are converted from screen space to world space using the inverse transform, then the scene graph is traversed to find the topmost widget under the point. Because the scene graph is hierarchical, hit-testing respects parent-child relationships and clipping.

---

## 4. Transformation Handling

### 4.1 Single scene-root transform

The key architectural decision: **pan and zoom modify one transform on the scene root, not per-object transforms.** This means:

- Panning/zooming is O(1) — no object state changes.
- No floating-point drift accumulates in object positions during navigation.
- The GPU applies the matrix during rendering, so it is essentially free.

### 4.2 Widget-level transforms

Individual widgets have their own local transforms (position, rotation, scale) relative to their parent. The final world transform is the **concatenation** of ancestor transforms:

```
worldTransform = boardTransform ∘ parentTransform ∘ ... ∘ widgetLocalTransform
```

This is handled by PIXI.js's `Container` hierarchy, which computes and caches world transforms each frame.

### 4.3 Rotation and scaling of content

- Widgets can be rotated and scaled. The canvas engine composes these with the camera transform.
- For embedded HTML content (e.g., a code editor widget), Miro applies a CSS `transform: scale($scale)` where `scale = boardZoom × widgetScale`. They found that editors like Ace and Monaco handle CSS transforms correctly, while CodeMirror's `getBoundingClientRect()` does not account for CSS transforms, causing misaligned mouse events.

### 4.4 Zoom-to-fit and viewport API

The Web SDK exposes:
- `viewport.get()` — returns `{ x, y, width, height }` of the current viewport.
- `viewport.set({ x, y, width, height })` — programmatically moves the viewport.
- `viewport.zoomTo(items)` — computes a bounding box around the given items and animates the camera to fit them.

---

## 5. Zoom Levels and Precision Handling

### 5.1 Zoom range

- Miro's zoom range is approximately **0.1× to 10×** (10% to 1000%), based on SDK documentation and third-party analysis. Some sources cite a lower bound around 0.05×–0.1×.
- Zoom is a floating-point scale factor stored as a `float64` (double precision).

### 5.2 Floating-point precision

- All coordinates and transforms use **64-bit floating point** (`float64` / JavaScript `number`). This gives ~15–17 significant decimal digits, which is sufficient for the coordinate ranges Miro supports.
- **Precision drift:** Because pan/zoom only modify the camera transform (not object coordinates), objects do not accumulate floating-point error during navigation. However, **cumulative pans** can eventually push coordinates toward the limits of float64 precision. Third-party SDK analysis notes that "widget positions exceed float safe range" can occur after many cumulative pans without a viewport reset, and recommends periodically resetting the viewport to `(0,0)` to re-center.
- **Safe integer range:** For hit-testing and snapping, Miro (like most canvas apps) relies on `float64` well beyond `Number.MAX_SAFE_INTEGER` for coordinate math, but snapping and grid alignment use rounded values to avoid sub-pixel jitter.

### 5.3 Level of Detail (LoD)

- Miro uses **LoD caching**: at certain zoom levels, a widget's rendered content is replaced by a cached simplified representation (historically raster images, later vector LoDs).
- LoDs are triggered when the on-screen size of a widget shrinks relative to its natural size (i.e., when zoomed out).
- Each widget historically had 1 LoD image (iPad) or 2 (desktop/web). Vector LoDs replaced raster ones to save ~20% memory.
- LoD is the primary mechanism for keeping frame rates stable when zoomed out over thousands of objects — instead of rendering full detail for 10,000 tiny widgets, it renders simplified representations.

---

## 6. Memory Management

Miro's engineering blog ("Fighting for bytes in the frontend", 2021) details several memory optimizations:

### 6.1 Typed arrays for geometry

- Curve/drawing widgets store points as `PIXI.Point[]` (object arrays) originally. Each point is an object with overhead.
- **Optimization:** Store points in `Float64Array` typed arrays — 2 `float64` per point (16 bytes), no per-object overhead.
- Custom `Points` and `ControlPoints` wrapper classes provide a convenient interface over the typed arrays.
- **Result:** ~3× reduction in memory for curve point data, ~20% total heap reduction (165 MB → 130 MB in their test with 4,000 curves × ~100 points).

### 6.2 Curve merge

- Drawing with the pen creates a new widget for each stroke. Each widget carries metadata (points, styles, scale, sizes, position).
- **Optimization:** Merge consecutive curves into a single widget based on time-since-last-stroke or distance-on-board criteria.
- **Result:** ~35% memory reduction (160 MB → 105 MB with 1,000 squares).

### 6.3 Vector LoDs

- Replaced raster LoD images with vector representations.
- **Result:** ~20% memory reduction (316 MB → 256 MB with 4,000 curves).

### 6.4 Combined impact

- LoD + curve merge + typed arrays together reduced memory consumption by **~40–50%** in their benchmarks.
- Memory-limit alerts dropped from 21K/month to 15K/month; related tickets dropped by ~50%.

### 6.5 Off-screen object memory

- Objects outside the viewport are **not rendered** (culled), but their data is retained in the in-memory scene graph (they may be needed when panning back).
- The client caches object state for the current viewport **plus a buffer zone**; small pans are served from cache without network requests.
- For very large boards, the server uses **spatial partitioning** so the client only downloads objects in/near the viewport.

---

## 7. Performance with Thousands of Objects

### 7.1 Official limits and recommendations

| Metric | Value |
|--------|-------|
| Maximum objects per board | 100,000 |
| Performance degradation begins | ~1,000 objects |
| Recommended for best experience | < 5,000 objects |
| Target frame rate | 60 fps (graceful degradation to 30 fps on dense boards) |

### 7.2 Viewport culling

- Only objects intersecting the current viewport (plus a margin) are rendered.
- Culling is a spatial query: given the viewport rectangle, find all objects whose bounding boxes intersect it.
- Without a spatial index, culling is O(n) per frame. Miro uses **spatial indexing** to make this sub-linear.

### 7.3 Spatial indexing

- **Quad-tree** is the primary spatial index for object lookup. Objects are indexed by their bounding boxes; the viewport query returns only objects in intersecting quadrants.
- For dense boards with many overlapping bounding boxes, an **R-tree** variant may be used (R-trees handle overlap more efficiently).
- The index is updated incrementally as objects are created, moved, or deleted.
- This is the same approach used by tldraw (RBush R-tree) and other infinite-canvas tools.

### 7.4 Viewport virtualization / lazy loading

- The client does not load the entire board at once. It requests objects for the visible region from the server.
- As the user pans/zooms, new regions are fetched and distant objects can be evicted from the client cache.
- This is analogous to map tiling (Google Maps), but the tiles contain **structured interactive object data**, not pre-rendered images.
- **Result:** Per-client memory and bandwidth are proportional to **visible** objects, not total board size. A user zoomed into one corner of a 50,000-object board uses roughly the same resources as a user on a 50-object board.

### 7.5 Rendering performance techniques

1. **GPU batching** — PIXI.js batches draw calls by texture/state, minimizing GPU state changes.
2. **LoD rendering** — Simplified representations at low zoom reduce vertex/texture load.
3. **Culling** — Off-screen objects are not submitted to the GPU.
4. **Typed-array geometry** — Compact, cache-friendly data layout for curves.
5. **Curve merging** — Fewer widgets = fewer scene-graph nodes = less traversal overhead.
6. **Incremental updates** — Only dirty regions are re-rendered where possible.

### 7.6 Network / collaboration performance

- High-frequency positional updates (dragging) are **batched and throttled** to 30–60 Hz.
- Discrete mutations (create, delete, style) are sent immediately.
- Presence data (cursors, viewports) updates at 10–30 Hz and is ephemeral (loss-tolerant).
- For very large boards, **spatial sharding** splits the board across multiple collaboration server partitions; cross-partition moves are atomic delete+create pairs.
- A single collaboration server handles ~50–200 concurrent WebSocket connections per board; beyond that, multiple servers coordinate via a shared operation log.

### 7.7 Known performance pain points

- **High-resolution images and PDFs** are the heaviest objects (raster decoding, large textures).
- **Pen drawings** are vector and expensive to render at full detail.
- **Zooming out** over many objects is the worst case (everything is visible, LoD helps but has limits).
- **Bulk operations** (selecting/moving 500–1,000+ objects) can cause multi-second freezes, especially in Firefox.
- **Tables, Timeline, Kanban** implement their own preview mode: simplified data when zoomed out, full detail when zoomed in.

---

## 8. Architecture Diagram

```
┌─────────────────────────────────────────────────────────────┐
│                        Browser Client                        │
│                                                             │
│  ┌─────────────┐    ┌──────────────────────────────────┐   │
│  │  Web SDK /  │    │         PIXI.js (WebGL)           │   │
│  │  REST API   │    │  ┌────────────────────────────┐  │   │
│  └──────┬──────┘    │  │      Scene Graph            │  │   │
│         │           │  │  Board Container            │  │   │
│  ┌──────▼──────┐    │  │  ├── Frame                  │  │   │
│  │  Spatial    │    │  │  │   ├── StickyNote        │  │   │
│  │  Index      │◄───┼──┤  │   └── Text               │  │   │
│  │ (Quad-tree/ │    │  │  ├── Shape                 │  │   │
│  │  R-tree)    │    │  │  └── Image                │  │   │
│  └─────────────┘    │  └────────────────────────────┘  │   │
│                     │                                   │   │
│  ┌─────────────┐    │  Camera Transform:                │   │
│  │  LoD Cache  │    │  T = | zoom  0    panX |         │   │
│  │  (vector/   │    │      | 0    zoom  panY |         │   │
│  │   raster)   │    │      | 0    0     1    |         │   │
│  └─────────────┘    └──────────────────────────────────┘   │
│                                                             │
│  Viewport Culling: query spatial index → render visible only │
└──────────────────────────────┬──────────────────────────────┘
                               │ WebSocket (ops + presence)
                               │ REST (object data)
┌──────────────────────────────▼──────────────────────────────┐
│                     Collaboration Server(s)                  │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │ Operation   │  │ Spatial     │  │ Presence            │ │
│  │ Log (CRDT/  │  │ Sharding    │  │ (cursors, viewports)│ │
│  │  OT)        │  │ (per region)│  │                     │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

---

## 9. Key Design Principles

1. **Objects don't move when the camera moves.** Pan/zoom is a single scene-root transform. This is the foundational decision that makes an infinite canvas tractable.

2. **Separate world and screen space.** World coordinates are stable and unbounded; screen coordinates are derived via the camera transform. This cleanly separates content from view.

3. **Render only what's visible.** Viewport culling + spatial indexing means rendering cost is proportional to visible objects, not total objects.

4. **Cache aggressively at multiple levels.** LoD caches (rendered content), viewport buffer zones (object data), and spatial indexes (visibility queries) all avoid redundant work.

5. **Compact data matters at scale.** Typed arrays, curve merging, and vector LoDs are all about reducing per-object memory so that thousands of objects fit in RAM.

6. **Degrade gracefully.** 60 fps target, 30 fps floor. LoD, culling, and batching keep interactions smooth even when the board is large.

---

## 10. References / Sources

| # | Source | Type |
|---|--------|------|
| 1 | [Miro Developer Docs — Boards](https://developers.miro.com/docs/boards) | Official — coordinate system, hierarchy, viewport |
| 2 | [Miro Developer Docs — Viewport API](https://developers.miro.com/docs/websdk-reference-viewport) | Official — viewport get/set, zoomTo |
| 3 | [Miro Engineering — Fighting for bytes in the frontend](https://medium.com/miro-engineering/fighting-for-bytes-in-the-frontend-419c48103ef8) | Official blog — typed arrays, LoD, curve merge, memory benchmarks |
| 4 | [Miro Engineering — How we integrated a code editor on the Miro canvas](https://medium.com/miro-engineering/how-we-integrated-a-code-editor-on-the-miro-canvas-a41e0eff7f21) | Official blog — CSS transform scaling, widget scale |
| 5 | [Miro Help Center — Board performance and loading issues](https://help.miro.com/hc/en-us/articles/360013588560-Board-performance-and-loading-issues) | Official — 100K limit, 1K/5K thresholds, heavy objects |
| 6 | [Educative — Miro System Design Explained](https://www.educative.io/blog/miro-system-design) | Third-party — quad-tree, R-tree, viewport virtualization, spatial sharding, CRDT/OT |
| 7 | [johal.in — Miro Python SDK: Infinite Canvas 2025](https://johal.in/miro-python-sdk-boards-widgets-frames-infinite-canvas-2025) | Third-party — affine transform matrix, zoom range, float drift |
| 8 | [tldraw — RBush spatial index integration](https://github.com/tldraw/tldraw/pull/3439) | Reference — R-tree culling approach used by comparable tools |
| 9 | [xNet — Canvas Optimization exploration](https://github.com/crs48/xNet/blob/main/docs/explorations/0068_%5B-%5D_CANVAS_OPTIMIZATION.md) | Reference — multi-layer canvas architecture, chunked storage |
| 10 | [PixiJS documentation](https://pixijs.com/) | Reference — WebGL/WebGPU rendering, scene graph, batching |

---

## 11. Open Questions / Areas for Further Research

- **Exact spatial index implementation:** Miro has not publicly disclosed whether they use a quad-tree, R-tree, or a hybrid. The Educative analysis infers quad-tree with R-tree fallback, but this is not confirmed.
- **CRDT vs. OT:** The collaboration sync algorithm is not publicly documented. Miro likely uses a variant of CRDT or operation-based sync with a central operation log, but details are unknown.
- **Server-side rendering / snapshot format:** How boards are serialized and transmitted (binary? JSON? custom?) is not public.
- **WebGPU migration:** PIXI.js v8 supports WebGPU; it is unclear whether Miro has migrated from WebGL to WebGPU in production.
- **Precision limits:** The exact coordinate range at which float64 precision becomes problematic is not documented; third-party analysis suggests it is reachable only after extreme cumulative pans.

---

*Report compiled from public sources. Miro's internal implementation details are proprietary; some architectural inferences are drawn from third-party analysis and comparable open-source implementations.*
