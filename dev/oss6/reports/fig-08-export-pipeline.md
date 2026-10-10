# fig-08: Figma Export Pipeline — Research Report

**Agent:** fig-08  
**Date:** 2026-10-10  
**Scope:** Publicly documented information about Figma's export architecture, SVG/PDF rendering, and performance characteristics.

---

## 1. Executive Summary

Figma's export pipeline is a multi-path system that converts the same scene graph rendered on the canvas into discrete file formats (SVG, PNG, JPG, PDF, video). Unlike the interactive canvas renderer (now WebGPU-based), export rendering is primarily CPU-based serialization for vector formats and GPU-accelerated rasterization for bitmap formats. Figma has invested heavily in building custom exporters — particularly for PDF — to avoid the quality loss of rasterizing complex design elements like gradients, blurs, and shadows.

---

## 2. Export Formats

Figma supports the following export formats (via UI, Plugin API, and REST API):

| Format | Plugin API `format` | REST API `format` | Scale Support | Notes |
|--------|---------------------|-------------------|---------------|-------|
| **SVG** | `SVG` (Uint8Array) / `SVG_STRING` (string) | `svg` | 1x only (native); scalable via width/height attrs | Text outlines by default |
| **PNG** | `PNG` | `png` | 0.01x–4x | Default bitmap format |
| **JPG** | `JPG` | `jpg` | 0.01x–4x | |
| **PDF** | `PDF` (Uint8Array) | `pdf` | 1x only | Custom-built from scratch |
| **MP4** | `MP4` | — | 0.5x–4x | Animated top-level frames only |
| **GIF** | `GIF` | — | 0.5x–4x | Animated top-level frames |
| **WebM** | `WEBM` | — | 0.5x–4x | Animated top-level frames |
| **JSON** | `JSON_REST_V1` | — | N/A | Serializes node tree as REST API response |

**Key constraint:** SVG and PDF exports are only supported at 1x scale. To export at different scales, users must choose PNG/JPG. Video exports are capped at 3840×2160 (4K); larger requests are scaled down.

---

## 3. Rendering Pipeline: Canvas vs. Export

### 3.1 Canvas Rendering (Interactive)

- **Engine:** C++ compiled to WebAssembly (Wasm) for the browser, and natively (x64/arm64) for desktop/server-side rendering.
- **Graphics API:** Migrated from WebGL to **WebGPU** (announced September 2025). WebGL fallback is maintained with dynamic switching.
- **Shaders:** Written in GLSL (WebGL 1 compatible), automatically translated to WGSL via a custom processor + the `naga` open-source tool.
- **Uniform handling:** Batched and uploaded to a single buffer per `submit()` call in WebGPU mode; individual uniform sets in WebGL mode.
- **Pixel readback:** Asynchronous in WebGPU (vs. synchronous in WebGL) — affects export workflows that need pixel data.

### 3.2 Export Rendering (Non-interactive)

Export rendering is fundamentally different from canvas rendering:

1. **Vector export (SVG, PDF):** The scene graph is **serialized** to markup (SVG) or PDF drawing commands. No GPU rasterization occurs for vector content. The C++ rendering engine runs natively (not in Wasm) during server-side export operations.
2. **Bitmap export (PNG, JPG):** The scene graph is **rasterized** — rendered to a pixel buffer by the same C++ engine, then encoded to the target bitmap format. This can leverage GPU acceleration via the same graphics interface used for canvas rendering.
3. **Video export (MP4, GIF, WebM):** The top-level animated frame is rendered across its animation duration (frame by frame), then encoded by a video encoder.

**Critical architectural insight:** The export pipeline reuses the same C++ rendering engine but runs it in **native mode** (not Wasm). This is the same engine compiled to x64/arm64, using the **Dawn** WebGPU implementation (the same one used by Chromium). This means export rendering can be performed server-side without a browser.

### 3.3 Server-Side Rendering (SSR)

Figma's C++ renderer is compiled natively for server-side use. This powers:
- REST API image exports
- Thumbnail generation
- Plugin API exports when running in certain contexts
- The "copy as PNG/SVG" clipboard operations

The SSR path uses Dawn (WebGPU over native graphics APIs) or falls back to a native OpenGL path.

---

## 4. SVG Export Implementation Details

### 4.1 The 2018 SVG Exporter Redesign

In August 2018, Figma overhauled its SVG exporter with the principle **"less is more"** ([source: Figma blog](https://www.figma.com/blog/with-figmas-new-svg-exports-less-more/)). The old exporter produced bloated, overly complex SVG markup that was poorly compatible with third-party tools (notably Android Studio, which choked on `<use>` elements referencing `<defs>`).

**Key changes:**

| Feature | Old Approach | New Approach |
|---------|-------------|--------------|
| Simple shapes | Cryptic `<path>` data | SVG primitives (`<rect>`, `<circle>`, etc.) |
| Inside/outside strokes | Center stroke at 2x width + mask to hide half | Adjust path points to approximate inside/outside stroke with center stroke at original width |
| Deduplicated elements | `<use>` referencing `<defs>` | Inlined elements (loses dedup, but smaller after gzip) |
| Informational markup | Always output `<title>`, `<desc>`, `id`, `version` | Omit unless requested; `id` available as option |
| Clip paths | Always output for clipped frames | Only output when clipping is actually necessary |

**Example — before/after for a black rectangle with grey inside stroke:**

Old (bloated):
```xml
<svg width="100" height="100" viewBox="0 0 100 100" version="1.1" ...>
  <title>Frame</title>
  <desc>Created using Figma</desc>
  <g id="Canvas">
    <clipPath id="clip-0" ...><path d="..." fill="#FFFFFF"/></clipPath>
    <g id="Frame" clip-path="url(#clip-0)">
      <g id="Rectangle">
        <use xlink:href="#path0_fill" transform="translate(10 10)"/>
        <mask id="mask0_outline_ins">...</mask>
        <g mask="url(#mask0_outline_ins)">
          <use xlink:href="#path1_stroke_2x" .../>
        </g>
      </g>
    </g>
  </g>
  <defs>...</defs>
</svg>
```

New (minimal):
```xml
<svg width="100" height="100" viewBox="0 0 100 100" fill="none" ...>
  <rect x="15" y="15" width="70" height="70" fill="black" stroke="#CCCCCC" stroke-width="10"/>
</svg>
```

### 4.2 SVG Export Settings

The `ExportSettingsSVG` type controls:

- **`svgOutlineText`** (default: `true`): Text rendered as vector outlines (paths) — guarantees visual fidelity but makes text non-selectable. When `false`, outputs `<text>` elements — selectable but rendering varies by browser/OS.
- **`svgIdAttribute`** (default: `false`): Include layer names as `id` attributes. IDs are always included for elements that require them (masks, gradients).
- **`svgSimplifyStroke`** (default: `true`): Use simplified stroke approximation. When `false`, uses the older, more precise but bloated masking technique.
- **`contentsOnly`** (default: `true`): Only export the node's contents, not overlapping layers.
- **`useAbsoluteBounds`** (default: `false`): Export full node dimensions regardless of cropping.

### 4.3 SVG_STRING vs. SVG

`ExportSettingsSVGString` (format `SVG_STRING`) returns the SVG as a JavaScript string rather than a `Uint8Array`. Figma's documentation notes this is **"significantly more performant if you need to serialize large groups of nodes and their children"** because it avoids the overhead of byte array encoding.

---

## 5. PDF Export Implementation

### 5.1 Custom PDF Library

Figma built its PDF exporter **from scratch** rather than using existing libraries ([source: Figma blog](https://www.figma.com/blog/our-path-to-creating-the-highest-quality-pdf-exporter/)). After reviewing 1,300 pages of PDF documentation and evaluating existing tools, they concluded that existing libraries forced unacceptable compromises — primarily the temptation to **rasterize** complex content (shadows, gradients, blurs) into embedded images.

**Design philosophy:** "The fight against rasterization" — represent everything as vector drawing commands wherever possible.

### 5.2 Feature Handling in PDF

| Feature | Approach |
|---------|----------|
| **Shadows (drop/inner)** | Finely rasterize the blurry region and create a **soft mask** (PDF Form XObject with SMask). The shape behind the shadow remains vector-sharp. Shadow boundaries are clipped with vector methods to prevent cracks between blur and parent path. |
| **Gradients (linear/radial)** | Use PDF's native shading techniques (Type 2/3 shadings, function-based). |
| **Gradients (angular/diamond)** | PDF lacks native support. Figma stitches together a **patchwork of smaller, simpler colored regions** — vastly superior to rasterization but requires careful mathematical work to control approximation error. |
| **Angular gradient viewer compatibility** | Multiple PDF solutions exist, but only one approach is supported by all major viewers (including macOS Preview). |
| **Text** | Embedded as vector text with font embedding. |
| **Images** | Embedded as image XObjects. |

### 5.3 Multi-Page PDF Export

The "Export Frames to PDF" feature places each top-level frame on its own page, ordered by canvas position (top-left to bottom-right).

---

## 6. Feature Mapping: Canvas to Export Format

### 6.1 Effects

| Canvas Feature | SVG Export | PDF Export | PNG/JPG Export |
|---------------|-----------|-----------|----------------|
| Drop shadow | Rasterized as filter or soft mask | Soft mask with rasterized blur region | Full GPU rasterization |
| Inner shadow | Filter primitive or approximation | Synthesized in code with vector clipping | Full GPU rasterization |
| Layer blur | `<filter>` with feGaussianBlur | Shading-based approximation | GPU compute shader (WebGPU) |
| Background blur | `<filter>` | Shading-based approximation | GPU compute shader |

### 6.2 Masks

| Mask Type | SVG Export | PDF Export |
|-----------|-----------|-----------|
| Vector mask | `<mask>` element | PDF mask (Form XObject) |
| Layer opacity mask | `<mask>` with gradient | Soft mask (SMask) |
| Clip path (frame bounds) | `<clipPath>` | PDF clipping path |

Figma supports vector masks — a gradient can be used to create a fade mask effect.

### 6.3 Gradients

| Gradient Type | SVG Export | PDF Export |
|--------------|-----------|-----------|
| Linear | `<linearGradient>` | PDF axial shading (Type 2) |
| Radial | `<radialGradient>` | PDF radial shading (Type 3) |
| Angular | Conic approximation or segmented path | Patchwork of small colored regions |
| Diamond | Segmented path approximation | Patchwork of small colored regions |

### 6.4 Blend Modes

Figma's canvas supports blend modes (multiply, screen, overlay, etc.). In SVG export, these map to `<mix-blend-mode>` or CSS `blend-mode` properties. In PDF export, blend modes are represented using PDF's blend mode operators (BM operators in the content stream).

---

## 7. Batch Export and API-Based Export

### 7.1 Plugin API: `exportAsync()`

The primary programmatic export method:

```typescript
// Single node export
const bytes = await node.exportAsync({ format: 'PNG', constraint: { type: 'SCALE', value: 2 } });

// SVG string (more performant for large trees)
const svgString = await node.exportAsync({ format: 'SVG_STRING' });

// JSON serialization (fastest for data extraction)
const json = await node.exportAsync({ format: 'JSON_REST_V1' });
```

**Batch pattern:** Plugins iterate over selected nodes and call `exportAsync()` on each. There is no built-in batch export API — the plugin orchestrates individual calls.

### 7.2 REST API: GET /v1/images/:key

```
GET /v1/images/:key?ids=1:2,1:3,1:4&format=png&scale=2
```

- Returns a map of node IDs to **temporary image URLs** (expire after 30 days).
- Supports `jpg`, `png`, `svg`, `pdf` formats.
- Scale range: 0.01 to 4.
- Images up to **32 megapixels** can be exported; larger images are automatically scaled down.
- Failed renders return `null` in the response map (doesn't fail the entire request).

### 7.3 REST API: GET /v1/files/:key/images

Returns download URLs for all image fills in a document (expire after 14 days).

### 7.4 `JSON_REST_V1` Format

This format returns the same JSON structure as the REST API's file nodes endpoint. It is **significantly more performant** for serializing large node trees because it avoids rendering entirely — it only serializes the scene graph data.

### 7.5 Rate Limits

The REST API has tiered rate limits:
- **Tier 1** (file content reads, image exports): Standard rate limits apply.
- **Tier 2** (image fills): Higher cost per request.
- **Tier 3** (metadata): Lower rate limits.

---

## 8. Performance Optimization for Large Exports

### 8.1 SVG Optimization

- **Simplified markup:** The 2018 redesign dramatically reduced file size and improved parse performance in downstream tools.
- **Inlining vs. deduplication:** Counter-intuitively, inlining all elements (even at the cost of losing `<defs>` deduplication) produces smaller files after gzip compression, because the simplified structure compresses better.
- **`SVG_STRING` format:** More performant than `SVG` (Uint8Array) for large node trees because it avoids byte encoding overhead.

### 8.2 PDF Optimization

- **Vector-first approach:** Avoiding rasterization keeps file sizes small and quality high at any zoom level.
- **Soft masks for blurs:** Only the blurry region is rasterized; the shape itself remains vector.
- **Patchwork gradients:** Angular gradients are composed of many small vector regions rather than a single rasterized image.

### 8.3 Bitmap Export Optimization

- **WebGPU compute shaders:** Blur rendering and other effects can be computed on the GPU using compute shaders, offloading work from the CPU.
- **Batched draw calls:** The renderer batches uniform uploads and draw calls to minimize CPU→GPU communication.
- **MSAA (Multi-Sample Anti-Aliasing):** Leveraged via WebGPU for high-quality edges without supersampling.
- **Asynchronous readback:** WebGPU's async pixel readback prevents blocking the rendering thread during export.

### 8.4 Video Export Constraints

- Exports are capped at 3840×2160 (4K).
- Frame rate options: 12, 24, 30, 60 fps (MP4/WebM); 8, 12, 15, 24, 30 fps (GIF).
- Quality presets: LOW, MEDIUM, HIGH.
- Only top-level animated frames can be exported as video.

### 8.5 General Export Performance Considerations

- **`contentsOnly: true`** (default): Excludes overlapping layers from rendering, reducing processing time.
- **REST API image exports:** Rendering is performed server-side; the client only downloads the result. This is more performant than client-side export for large files.
- **32-megapixel cap:** REST API automatically scales down images exceeding 32MP to prevent memory issues.
- **Dynamic WebGPU→WebGPU fallback:** If WebGPU rendering fails mid-session (e.g., device lost), the renderer falls back to WebGL. This ensures export reliability across diverse hardware.

---

## 9. Known Limitations and Community Feedback

- **SVG at 1x only:** SVG and PDF exports cannot be scaled. Users needing 2x/3x SVG must post-process or use the REST API's scale parameter (which supports SVG at scale via the images endpoint).
- **Text rendering divergence:** SVG `<text>` elements (when `svgOutlineText: false`) may render differently across browsers due to differing text layout engines.
- **Gradient edge cases:** Complex gradients (especially angular/diamond) may show banding or approximation artifacts in PDF exports due to the patchwork approach.
- **Plugin API vs. REST API discrepancies:** Users have reported that the same node may export differently via Plugin API vs. REST API (likely due to different rendering contexts or version skew).
- **Large file exports:** Exporting very large pages as PDF can be slow and memory-intensive, especially with many embedded images and complex effects.
- **Color profiles:** Plugin API supports `colorProfile: 'DOCUMENT' | 'SRGB' | 'DISPLAY_P3_V4'` (default: DOCUMENT). Mismatches between canvas color profile and export profile can cause visible color shifts.

---

## 10. Architecture Summary Diagram

```
┌─────────────────────────────────────────────────────┐
│                   Figma Document                     │
│              (Scene Graph / Node Tree)               │
└──────────────┬──────────────────────────────────────┘
               │
    ┌──────────┼──────────────┐
    │          │              │
    ▼          ▼              ▼
┌────────┐ ┌────────┐  ┌──────────┐
│Canvas  │ │SVG     │  │PDF       │
│Renderer│ │Exporter│  │Exporter  │
│(Wasm/  │ │(Native │  │(Native   │
│WebGPU) │ │ C++)   │  │ C++)     │
└───┬────┘ └───┬────┘  └────┬─────┘
    │          │             │
    │          │   ┌─────────┤
    │          │   │         │
    │          ▼   ▼         ▼
    │     ┌──────────────────────┐
    │     │  Vector Serialization │
    │     │  (SVG markup / PDF   │
    │     │   drawing commands)  │
    │     └──────────────────────┘
    │
    ▼
┌────────────────────┐
│ Bitmap Rasterizer  │
│ (GPU via WebGPU/   │
│  WebGL, or CPU)    │
└────────┬───────────┘
         │
         ▼
┌────────────────────┐
│ PNG/JPG Encoder    │
└────────────────────┘
```

---

## 11. References

1. **Figma Blog — "With Figma's new SVG Exports, less = more"** (Aug 2018)  
   https://www.figma.com/blog/with-figmas-new-svg-exports-less-more/

2. **Figma Blog — "Our path to creating a precise PDF Exporter"** (Dec 2018)  
   https://www.figma.com/blog/our-path-to-creating-the-highest-quality-pdf-exporter/

3. **Figma Blog — "Figma rendering: Powered by WebGPU"** (Sep 2025)  
   https://www.figma.com/blog/figma-rendering-powered-by-webgpu/

4. **Figma Plugin API — `exportAsync()`**  
   https://developers.figma.com/docs/plugins/api/properties/nodes-exportasync/

5. **Figma Plugin API — `ExportSettings`**  
   https://developers.figma.com/docs/plugins/api/ExportSettings/

6. **Figma REST API — File Endpoints (GET image)**  
   https://developers.figma.com/docs/rest-api/file-endpoints/

7. **Figma Help Center — Export formats and settings**  
   https://help.figma.com/hc/en-us/articles/13402894554519

8. **Figma Help Center — Export static designs**  
   https://help.figma.com/hc/en-us/articles/360040028114

9. **Hicks Design — "Exporting Mask Groups in SVGs from Figma"**  
   https://hicks.design/journal/exporting-figma-svgs-with-masks

10. **Figma Plugin API — REST API rate limits**  
    https://developers.figma.com/docs/rest-api/rate-limits/

---

*Report compiled from publicly available documentation and blog posts. Internal implementation details not disclosed by Figma are not included.*
