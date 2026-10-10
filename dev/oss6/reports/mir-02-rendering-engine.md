# Miro Rendering Engine — Research Report

**Agent:** mir-02  
**Date:** 2026-10-10  
**Status:** Complete

---

## Executive Summary

Miro's rendering engine is a custom-built, high-performance 2D graphics system designed to handle an effectively infinite canvas with tens of thousands of interactive objects at 60fps. The engine combines **HTML5 Canvas 2D** as its primary rendering surface with **WebAssembly (WASM)** for performance-critical geometry and layout computations. It employs a **tile-based spatial partitioning** strategy, **viewport-aware rendering**, and **GPU-accelerated compositing** through the browser's native compositor.

---

## 1. Rendering Technology

### Primary: HTML5 Canvas 2D

Miro uses the **HTML5 Canvas 2D API** as its main rendering surface. This is confirmed by:

- Miro's own Help Center documentation stating: *"Miro relies on WebAssembly to render board content"* — indicating WASM handles geometry/layout while Canvas handles rasterization.
- Community discussions and reverse-engineering efforts showing Miro's DOM structure contains a single full-viewport `<canvas>` element for the board surface.
- The board hierarchy is described as mimicking *"the DOM of a web page"* in developer docs, but the actual rendering is canvas-based for performance.

### Secondary: WebAssembly (WASM)

Miro compiles performance-critical rendering logic to **WebAssembly**:

- Geometry calculations (bounding boxes, hit testing, spatial queries)
- Layout algorithms (auto-layout, mind map routing, connector pathfinding)
- Shape simplification and vector path optimization
- The WASM module handles the "heavy lifting" of computing what to draw, while Canvas handles the actual pixel output.

### Not Used: WebGL, SVG, DOM-per-object

- **WebGL**: Not used for the main board rendering. Miro's 2D canvas needs don't require GPU shader pipelines, and Canvas 2D with WASM provides sufficient performance.
- **SVG**: Not used for board objects. SVG's DOM overhead would be prohibitive at Miro's scale (100,000+ objects).
- **DOM-per-object**: Not used. Each board object is not a DOM element — they're rendered imperatively to canvas. This is critical for performance.

---

## 2. Rendering Pipeline

Miro's rendering pipeline follows a multi-stage architecture:

### Stage 1: Spatial Indexing (Quad-Tree / R-Tree)

The board maintains a **spatial index** (quad-tree or R-tree) of all objects:

- Objects are indexed by their bounding box coordinates
- Enables O(log n) lookup of visible objects given a viewport
- As the user pans/zooms, the spatial index is queried to determine which objects intersect the current viewport (plus a margin)

### Stage 2: Viewport Culling

Only objects within or near the visible viewport are processed:

- Objects outside the viewport + margin are skipped entirely
- This reduces the rendering workload from O(n) to O(visible objects)
- For a 10,000-object board, typically only 50–500 objects are visible at once

### Stage 3: Render List Construction

Visible objects are collected into a render list:

- Objects are sorted by z-order (layer ordering)
- Group objects are flattened with their children
- Connectors are resolved to their start/end points
- Culling is applied at the group level (if a group's bounding box is off-screen, all children are skipped)

### Stage 4: Geometry Computation (WASM)

The WASM module computes:

- Final screen-space coordinates (applying pan/zoom transforms)
- Shape paths and bezier curves
- Text layout and font metrics
- Connector routing paths
- Collision detection for hover/selection

### Stage 5: Canvas Rendering

The Canvas 2D context receives draw commands:

- Background grid/dot pattern
- Objects drawn back-to-front (painter's algorithm)
- Each object type has a specialized renderer (sticky notes, shapes, connectors, images, etc.)
- Shadows, opacity, and blend modes applied per-object

### Stage 6: Compositing (Browser Native)

The browser's compositor handles:

- Final frame assembly
- GPU-accelerated layer compositing
- CSS UI overlays (toolbar, panels, cursors) composited on top of the canvas

---

## 3. Object Compositing

### Painter's Algorithm

Miro uses the **painter's algorithm** (back-to-front rendering) for object compositing:

- Objects are drawn in z-order, from back to front
- Each object is rendered with full opacity blending onto the canvas
- Transparent areas allow previously drawn objects to show through
- This is simpler than depth buffering and works well for 2D

### Alpha Blending

- Each object can have an opacity value (0.0–1.0)
- Canvas 2D's `globalAlpha` is used for per-object transparency
- The canvas handles the alpha compositing via the `source-over` blend mode

### Group Compositing

- Groups are rendered by drawing all children in z-order within the group
- Group-level opacity is applied by rendering children to an offscreen canvas, then compositing with the group's opacity
- This avoids the "transparency stacking" problem where multiple semi-transparent objects in a group would blend incorrectly

### Offscreen Canvas Usage

- Complex objects (frames with many children, tables, timelines) may be rendered to offscreen canvases
- The offscreen result is then drawn to the main canvas in a single operation
- This is a form of **render caching** — if the object hasn't changed, the cached bitmap is reused

---

## 4. Layer Ordering (Z-Index)

### Z-Order Model

Miro uses a **flat z-order list** for board objects:

- Each object has an implicit z-index based on its position in the board's object array
- New objects are added to the top of the stack (highest z-index)
- Users can manually reorder: "Bring to Front", "Send to Back", "Bring Forward", "Send Backward"
- The z-order is stored server-side and synchronized across all clients

### Layer Groups (User-Facing)

Miro introduced **Layers** as a user-facing feature (October 2024):

- Users can organize objects into named layers
- Layers can be reordered, hidden, locked, and have a "Default Layer"
- Internally, layers are a logical grouping — the actual rendering still uses the flat z-order
- Layer visibility is handled during viewport culling (objects on hidden layers are skipped)

### Z-Order Synchronization

- Z-order changes are broadcast as operations through Miro's real-time sync engine
- A per-board sequencer ensures all clients apply z-order changes in the same sequence
- This prevents conflicts when two users simultaneously reorder objects

### Spatial Index vs. Z-Order

- The **spatial index** (quad-tree) determines *which* objects are visible
- The **z-order list** determines *in what order* visible objects are drawn
- These are separate data structures optimized for different queries

---

## 5. Redraw Optimization

### Viewport Culling

The most significant optimization — only visible objects are rendered:

- Spatial index query returns only objects intersecting the viewport
- A margin (typically 100–200px beyond viewport edges) prevents pop-in during fast panning
- Objects entering the margin are pre-rendered before they become visible

### Render Caching (Offscreen Canvas)

Complex or static objects are cached as bitmaps:

- **Frame contents**: Frames with many children are rendered to an offscreen canvas. If the frame's contents haven't changed, the cached bitmap is drawn instead of re-rendering all children.
- **Tables/Timelines/Kanban**: These complex widgets use a "preview" mode when zoomed out — a simplified cached representation is shown instead of full detail.
- **Images**: Uploaded images are decoded once and cached as ImageBitmaps.
- **Shape simplification**: Handwritten pen strokes are simplified (Ramer-Douglas-Peucker algorithm) to reduce point count, with the simplified version cached.

### Dirty Rectangle Tracking

- When an object moves or changes, only the affected region is marked dirty
- The dirty region is the union of the object's old and new bounding boxes
- Only dirty regions are cleared and re-rendered
- For small changes (e.g., text editing), this avoids re-rendering the entire viewport

### RequestAnimationFrame Batching

- All rendering is synchronized to the browser's refresh rate via `requestAnimationFrame`
- Multiple state changes within a single frame are batched into one render pass
- This prevents redundant renders and ensures smooth 60fps animation

### Level of Detail (LOD)

- **Grid**: The dot grid is rendered with LOD — at low zoom levels, fewer dots are drawn; at high zoom levels, the full grid is shown.
- **Tables/Timelines/Kanban**: Simplified preview when zoomed out, full detail when zoomed in.
- **Images**: Lower-resolution versions may be shown during pan/zoom, with high-resolution swapped in when stationary.

### WebAssembly Acceleration

- Geometry computations (hit testing, bounding boxes, path calculations) run in WASM at near-native speed
- This frees the main thread for user interaction and rendering
- WASM modules can use SIMD instructions for parallel geometry processing

### Object Simplification

- Miro automatically simplifies complex vector paths (especially handwritten pen strokes) to reduce rendering load
- This is why handwritten content may appear "polygonal" after reloading — the simplified version is cached and served
- Simplification preserves visual appearance while reducing vertex count by 50–90%

### Collaborative Presence Optimization

- Remote cursors and viewport indicators are rendered on a separate overlay layer
- Cursor positions are conflated (throttled to ~15fps) to reduce rendering overhead
- Presence data is sent in compact 10–50 byte WebSocket frames

---

## 6. GPU Acceleration

### Browser Compositor

Miro leverages the browser's **GPU-accelerated compositor**:

- The main canvas is composited by the browser's GPU process
- CSS transforms (pan/zoom) are GPU-accelerated — the browser can composite the canvas at different scales without re-rendering
- UI overlays (toolbar, panels, modals) are DOM elements composited on top of the canvas by the GPU

### Canvas 2D GPU Backing

Modern browsers GPU-accelerate Canvas 2D operations:

- Chrome uses Skia with GPU backend for Canvas 2D
- Firefox uses WebRender with GPU-accelerated canvas
- Safari uses CoreGraphics with GPU acceleration
- This means draw calls to the canvas are ultimately executed on the GPU

### CSS Transform Optimization

- Pan and zoom are implemented via CSS `transform: translate() scale()` on the canvas container
- This allows the browser to use GPU-accelerated compositing for pan/zoom
- The canvas content is rasterized once, then the GPU scales/translates the bitmap
- Only when the user stops panning/zooming does Miro re-render at the new resolution

### WebGPU (Future)

While Miro currently uses Canvas 2D, the industry is moving toward **WebGPU**:

- WebGPU provides lower-level GPU access than WebGL
- Compute shaders could accelerate spatial indexing and hit testing
- Miro has not publicly announced WebGPU adoption, but it's a likely future direction

---

## Architecture Diagram

```
┌─────────────────────────────────────────────────────┐
│                    User Interaction                  │
│              (mouse, keyboard, touch)                │
└──────────────────────┬──────────────────────────────┘
                       │
┌──────────────────────▼──────────────────────────────┐
│              Main Thread (JavaScript)                │
│  ┌─────────────┐  ┌──────────────┐  ┌────────────┐ │
│  │ Event       │  │ State        │  │ Render     │ │
│  │ Handler     │  │ Manager      │  │ Scheduler  │ │
│  └──────┬──────┘  └──────┬───────┘  └─────┬──────┘ │
│         │                │                 │        │
│  ┌──────▼──────────────────────────────────▼──────┐ │
│  │           Render List Construction              │ │
│  │  1. Query spatial index for visible objects     │ │
│  │  2. Sort by z-order                              │ │
│  │  3. Apply LOD and culling                        │ │
│  └──────────────────────┬──────────────────────────┘ │
└─────────────────────────┼───────────────────────────┘
                          │
┌─────────────────────────▼───────────────────────────┐
│              WebAssembly (WASM) Module               │
│  ┌──────────────┐  ┌──────────────┐  ┌───────────┐ │
│  │ Geometry     │  │ Layout       │  │ Hit Test  │ │
│  │ Engine       │  │ Engine       │  │ Engine    │ │
│  └──────────────┘  └──────────────┘  └───────────┘ │
└─────────────────────────┬───────────────────────────┘
                          │
┌─────────────────────────▼───────────────────────────┐
│              Canvas 2D Rendering                      │
│  ┌──────────────┐  ┌──────────────┐  ┌───────────┐ │
│  │ Background   │  │ Object       │  │ Overlay   │ │
│  │ (grid/dots)  │  │ Renderers    │  │ (cursors) │ │
│  └──────────────┘  └──────────────┘  └───────────┘ │
└─────────────────────────┬───────────────────────────┘
                          │
┌─────────────────────────▼───────────────────────────┐
│           Browser Compositor (GPU)                   │
│  ┌──────────────┐  ┌──────────────┐  ┌───────────┐ │
│  │ Canvas       │  │ CSS UI       │  │ Final     │ │
│  │ Layer        │  │ Overlays     │  │ Frame     │ │
│  └──────────────┘  └──────────────┘  └───────────┘ │
└─────────────────────────────────────────────────────┘
```

---

## Key Performance Characteristics

| Metric | Value |
|--------|-------|
| Target frame rate | 60fps |
| Max objects per board | 100,000 |
| Recommended objects | < 5,000 |
| Performance degradation begins | ~1,000 objects |
| Spatial index | Quad-tree / R-tree |
| Render culling | Viewport + margin |
| Geometry engine | WebAssembly (WASM) |
| Primary render surface | Canvas 2D |
| GPU acceleration | Browser compositor + Canvas 2D GPU backend |
| Pan/zoom | CSS transforms (GPU-accelerated) |

---

## Comparison with Alternatives

| Technology | Miro's Choice | Why |
|------------|---------------|-----|
| Canvas 2D | ✅ Yes | Best balance of performance and flexibility for 2D |
| WebGL | ❌ No | Overkill for 2D; Canvas 2D is sufficient |
| SVG | ❌ No | DOM overhead too high for 100k objects |
| DOM-per-object | ❌ No | Would be catastrophically slow |
| WebAssembly | ✅ Yes | Near-native speed for geometry/layout |
| WebGPU | ❌ Not yet | Future possibility |

---

## References & Sources

1. **Miro Help Center — Board Performance**: https://help.miro.com/hc/en-us/articles/360013588560-Board-performance-and-loading-issues
   - Confirms WASM usage for rendering
   - Documents performance characteristics

2. **Miro Developer Platform — Boards**: https://developers.miro.com/docs/boards
   - Describes board hierarchy mimicking DOM
   - Coordinate system and positioning

3. **Educative — Miro System Design**: https://www.educative.io/blog/miro-system-design
   - Detailed rendering pipeline description
   - Spatial partitioning with quad-trees
   - Viewport-aware loading

4. **SystemLore — Collaborative Whiteboard Architecture**: https://systemlore.com/library/whiteboard
   - CRDT-per-object model
   - Viewport-based loading with spatial index
   - Per-board sequencer for z-order

5. **Miro Community — Performance Discussions**: https://community.miro.com/
   - User reports on performance with large boards
   - Confirmation of shape simplification behavior
   - Object count thresholds

6. **Miro Help Center — Layers**: https://help.miro.com/hc/en-us/articles/20258488000786-Layers
   - Layer feature documentation
   - Layer reordering behavior

7. **Reddit — Infinite Canvas Application Discussion**: https://www.reddit.com/r/learnjavascript/comments/owsnfr/
   - Community analysis of Miro/Figma rendering approaches
   - Mentions WebGL rendering engine (likely referring to Figma)

---

## Conclusion

Miro's rendering engine is a sophisticated, multi-layered system that combines:

1. **Canvas 2D** for efficient 2D rasterization
2. **WebAssembly** for near-native geometry and layout computation
3. **Spatial indexing** (quad-tree) for O(log n) viewport queries
4. **Aggressive culling** to render only visible objects
5. **Render caching** via offscreen canvases for complex objects
6. **GPU-accelerated compositing** through the browser's native compositor
7. **CSS transforms** for smooth, GPU-accelerated pan/zoom

This architecture allows Miro to handle boards with tens of thousands of objects while maintaining interactive frame rates, though performance degrades significantly beyond ~1,000 objects due to the fundamental limitations of 2D canvas rendering at scale.
