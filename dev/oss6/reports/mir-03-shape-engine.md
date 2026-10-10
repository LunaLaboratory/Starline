# Miro Shape Engine — Research Report

**Agent:** mir-03  
**Date:** 2026-10-10  
**Scope:** Miro's shape engine: data model, rendering, manipulation, snapping/alignment, grouping, and performance.

---

## 1. Shape Data Model

### 1.1 Object-Level Granularity

Miro's board is not a monolithic document — it is a collection of **independently addressable objects** distributed across a 2D coordinate space. Each shape is a first-class board item with its own identity, geometry, style, and metadata.

### 1.2 Core Shape Properties

Every shape item carries the following properties:

| Property | Type | Description |
|----------|------|-------------|
| `id` | UUID | Globally unique identifier |
| `type` | enum | Shape discriminator (e.g., `rectangle`, `circle`, `triangle`, `flow_chart_decision`, etc.) |
| `x`, `y` | number | Center-based position on the infinite canvas (in canvas units) |
| `width`, `height` | number | Bounding-box dimensions |
| `rotation` | number | Rotation in degrees around the center point |
| `z-index` | number | Stacking order |
| `style` | object | Fill color, border color/width, opacity, corner radius, font properties |
| `content` | string | Text payload (up to 6,000 characters for shapes) |
| `metadata` | object | `created_by`, `modified_by`, `modified_at`, `version` |

### 1.3 Center-Based Geometry

Miro uses a **center-based coordinate system**: `x` and `y` represent the center of the shape's bounding box, not the top-left corner. This has important implications:

- Resizing recalculates the bounding box while keeping the center fixed (unless Alt/Option is held).
- Rotation naturally pivots around the center.
- Connectors reference shapes by ID and attach to bounding-box edges.

### 1.4 Shape Type Hierarchy

Miro supports a rich taxonomy of shape types:

**Basic shapes (production):**
- `rectangle`, `round_rectangle`, `circle`, `triangle`, `rhombus`, `parallelogram`, `trapezoid`
- `pentagon`, `hexagon`, `octagon`, `star`, `cloud`, `cross`, `can`
- `wedge_round_rectangle_callout`
- Arrows: `right_arrow`, `left_arrow`, `left_right_arrow`
- Braces: `left_brace`, `right_brace`
- `flow_chart_predefined_process`

**Flowchart shapes (experimental):**
- `flow_chart_connector`, `flow_chart_magnetic_disk`, `flow_chart_input_output`, `flow_chart_decision`, `flow_chart_delay`, `flow_chart_display`, `flow_chart_document`, `flow_chart_magnetic_drum`, `flow_chart_internal_storage`, `flow_chart_manual_input`, `flow_chart_manual_operation`, `flow_chart_merge`, `flow_chart_multidocument`, `flow_chart_note_curly_left`, `flow_chart_note_curly_right`, `flow_chart_note_square`, `flow_chart_offpage_connector`, `flow_chart_or`, `flow_chart_predefined_process_2`, `flow_chart_preparation`, `flow_chart_process`, `flow_chart_online_storage`, `flow_chart_summing_junction`, `flow_chart_terminator`

**Shape packs (Business/Enterprise/Education):**
- BPMN, Data flow, AWS architecture icons, and other domain-specific shape libraries.

### 1.5 Style Model

Shapes support comprehensive styling:

- **Fill:** color (hex), opacity (0-1)
- **Border:** color, thickness, dash pattern, corner radius (0-100+)
- **Text:** font family, size, weight, color, alignment, highlight
- **Transparency:** overall shape opacity slider

### 1.6 Parent/Child Relationships

Shapes can be nested inside parent items (currently only **Frame** is a supported parent via the API). Key behaviors:

- Child `x`/`y` are **relative to the parent's coordinate system**.
- Moving the parent moves all children without affecting their internal layout.
- Resizing a parent fails if children would fall outside the new bounds.
- Unsupported parents (Kanban, Mind Map, Table, USM) return `-Infinity` for child coordinates.

---

## 2. Rendering Approach

### 2.1 Rendering Technology

Miro renders shapes using **Canvas 2D API** and **WebGL**, not DOM-based SVG. This is a deliberate performance choice:

| Technology | Performance | Use Case |
|------------|-------------|----------|
| DOM/SVG | Slowest | Small boards, simple shapes |
| Canvas 2D | Fast | Most shape rendering |
| WebGL | Fastest | Complex visual effects (shadows, gradients), large boards |

The rendering pipeline operates on a tight cycle:
1. Check for new remote operations and local input events
2. Update the in-memory object graph
3. Determine which objects intersect the current viewport (spatial query)
4. Draw only visible objects to the canvas
5. Overlay presence data (cursors, selections)

### 2.2 Viewport Virtualization

Only shapes within the user's current viewport (plus a buffer zone) are rendered. As the user pans or zooms:

- New shapes entering the viewport are loaded from the server
- Shapes leaving the viewport are discarded from the render loop
- Small pan movements are served entirely from local cache

This keeps frame times constant regardless of total board size — a board with 50 shapes and a board with 50,000 shapes render at the same framerate when viewing the same region.

### 2.3 Shape Primitives

Each shape type is rendered as a vector primitive. Basic shapes (rectangle, circle, triangle, etc.) are defined by parametric geometry:

- **Rectangle:** 4 corner points with optional corner radius
- **Circle/Ellipse:** center + radii
- **Polygon shapes** (pentagon, hexagon, octagon, star): computed vertex positions
- **Arrows/Braces:** composite paths with specific geometric rules
- **Cloud:** bezier-curve-based outline

### 2.4 Custom Shapes

Custom shapes can be created via:

1. **Shape packs** — pre-built libraries (AWS, BPMN, etc.) available on higher-tier plans
2. **Web SDK apps** — developers can build custom shape renderers using the Web SDK
3. **Save as template** — users can group shapes and save them as reusable templates
4. **Draw.io integration** — for technical diagrams

---

## 3. Manipulation System

### 3.1 Resize

**Interactive resize:**
- White handles on shape corners/edges allow drag-to-resize
- **Shift:** Constrain aspect ratio (proportional resize)
- **Alt/Option:** Resize from center (keep center fixed, change ratio freely)

**Precise resize (numeric):**
- Available in Focus mode for Diagramming, Prototypes, and Slides formats
- Enter exact pixel dimensions for width and height
- Text boxes: only width is specified; height auto-adjusts

**API resize:**
- Update `width` and `height` properties via Web SDK or REST API
- Center-based geometry means the shape grows/shrinks around its center

### 3.2 Rotate

- Drag the rotation handle (arrow icon above the shape) to rotate freely
- Rotation is stored in degrees around the shape's center
- No snap-to-angle by default (smooth rotation)

### 3.3 Reshape (Shape Conversion)

Shapes can be converted to other shapes:
- Right-click then Shape icon, then choose a different shape type
- Shape can also be converted to: card, text box, sticky note
- Geometry is preserved during conversion where possible

### 3.4 Move

- Drag to reposition on the infinite canvas
- Position updates stream at 30-60Hz during drag (throttled)
- Optimistic local application: the shape moves immediately, server confirms asynchronously

### 3.5 Z-Order Management

- **Bring to front / Send to back** via context menu
- Keyboard: `PgUp` / `PgDn` (Windows), `fn + Up` / `fn + Down` (Mac)
- `z-index` property controls stacking order

---

## 4. Snapping and Alignment

### 4.1 Smart Alignment (Auto Layout)

Miro provides a **drag-to-align** smart alignment system:

1. Select multiple widgets
2. Click the grey icon in the upper-right corner of the selection
3. Drag horizontally to auto-align and distribute

This automatically:
- Aligns shapes along a common axis
- Distributes spacing evenly between shapes
- Works with mixed object types (shapes, stickies, images, etc.)

### 4.2 Manual Alignment

Via the context menu's **Align objects** button:
- Align left, center, right (horizontal)
- Align top, middle, bottom (vertical)
- Objects align relative to each other

**Limitations:** Cannot align grouped objects or objects within tables.

### 4.3 Pixel Ruler

- Select objects, hold **Option**, then hover over another object
- Rulers appear showing vertical and horizontal distances between objects
- Enables pixel-perfect positioning

### 4.4 Object Dimensions

- Optional display of shape dimensions on the board
- Can be enabled in board settings
- Helps create same-size shapes with precision

### 4.5 Grid Snapping

- Board grid can be enabled for alignment
- Shapes snap to grid intersections when grid is active
- Zoom up to 2000% for precise adjustments

### 4.6 Quick Diagram Creation (Smart Connectors)

- Blue dots appear on shape edges when selected
- Click a dot to auto-create a connected shape or connection line
- Drag a dot to manually connect to another object
- The system suggests connection points automatically

---

## 5. Grouping Mechanism

### 5.1 Grouping

- **Shortcut:** `Ctrl+G` (Windows) / `Cmd+G` (Mac)
- **UI:** Select objects, then click "Group objects" in context menu
- Grouped objects behave as a single unit for:
  - Moving (drag the group)
  - Resizing (scale all children proportionally)
  - Rotating (rotate around group center)
  - Z-order operations

### 5.2 Ungrouping

- Select the group, then context menu, then "Ungroup"
- Children retain their absolute positions after ungrouping

### 5.3 Editing Within Groups

- **Double-click** a grouped object to enter it
- Drag individual children to reposition within the group
- Style individual children independently

### 5.4 Grouping Limitations

Cannot group:
- Mind map nodes
- Objects within tables
- Kanban items
- USM (User Story Mapping) items
- Objects located in different frames

### 5.5 Frames as Persistent Groups

Frames provide a more persistent grouping mechanism:
- Frames are first-class board items with their own geometry
- Children's coordinates are relative to the frame
- Frames can be resized, moved, exported, and linked
- Frames support presentation mode (each frame = one slide)
- Only frames are supported as API-accessible parents

### 5.6 Custom Templates from Groups

- Select a group, click three dots, then "Save as template"
- Templates become available in the shape library for reuse

---

## 6. Performance with Complex Shapes

### 6.1 Spatial Indexing

Miro uses **quad-trees** (or R-trees for dense boards) to index all objects:

- Enables O(log n) spatial queries for viewport culling
- Incrementally updated as objects are created, moved, or deleted
- Cross-region object migration is handled by the sync engine

### 6.2 Viewport-Loading Architecture

- Only objects intersecting the current viewport are loaded from the server
- A buffer zone around the viewport is pre-fetched
- Analogous to map tile loading, but with structured interactive data

### 6.3 Rendering Performance

- **Target:** 60fps for all interactions
- **Degradation:** Graceful fallback to 30fps on boards with extreme object density
- **WebGL** used for complex visual effects (shadows, gradients)
- **Canvas 2D** used for simpler elements (lower overhead)

### 6.4 Sync Performance

- High-frequency updates (dragging) are throttled to 30-60Hz
- Discrete mutations (create, delete, style change) are sent immediately
- Presence data (cursors) is fully separated from board operations
- Presence traffic can exceed board operation traffic by 10x — separation prevents backpressure

### 6.5 Scale Limits

| Dimension | Typical Limit | Notes |
|-----------|---------------|-------|
| Objects per board | 50,000+ | With spatial partitioning |
| Concurrent editors | 100-300 | Per board, with fan-out servers |
| Board size | "Infinite" | Spatially sharded at extreme scale |
| Shape text | 6,000 characters | Per shape |
| Zoom | 2000% | For precision work |

### 6.6 Client-Side Optimizations

- Local caching of viewport + buffer zone
- Optimistic local application (render immediately, reconcile later)
- Interpolation of remote cursor positions (15Hz to 60fps visual)
- Operation deduplication via unique operation IDs

---

## 7. Key Design Decisions

1. **Center-based geometry** — Simplifies rotation and resize math; avoids corner-case drift.
2. **Object-level granularity** — Each shape is independently stored, synced, and versioned.
3. **Operation-based sync** — Small deltas, not full snapshots; enables fine-grained conflict resolution.
4. **Field-level merge (LWW)** — Concurrent edits to different properties of the same shape do not conflict.
5. **Viewport virtualization** — Only visible shapes are rendered and loaded.
6. **Presence separation** — Ephemeral cursor data never blocks durable board operations.
7. **Canvas/WebGL rendering** — Bypasses DOM limitations for large boards.
8. **Quad-tree spatial indexing** — O(log n) queries for viewport culling and spatial operations.

---

## 8. References

| # | Source | URL |
|---|--------|-----|
| 1 | Miro Developer Platform — Shape | https://developers.miro.com/docs/shape-1 |
| 2 | Miro Developer Platform — Board Items | https://developers.miro.com/docs/board-items |
| 3 | Miro Developer Platform — Children Inside Parent Items | https://developers.miro.com/miro-ea/docs/children-inside-parent-items |
| 4 | Miro Help Center — Shapes | https://help.miro.com/hc/en-us/articles/360017730713-Shapes |
| 5 | Miro Help Center — Structuring Board Content | https://help.miro.com/hc/en-us/articles/360017730973 |
| 6 | Miro Help Center — Precise Resizing | https://help.miro.com/hc/en-us/articles/32903445474706-Precise-resizing |
| 7 | Educative.io — Miro System Design Explained | https://www.educative.io/blog/miro-system-design |
| 8 | Miro Community — Custom Shape Packs | https://community.miro.com/ask-the-community-45/how-to-create-a-custom-shape-pack-9383 |
| 9 | Miro Community — Geometry on REST API | https://community.miro.com/developer-platform-and-apis-57/how-does-the-geometry-work-for-widgets-on-the-rest-api-7709 |
| 10 | Atlassian — Rendering like Butter (Confluence Whiteboards) | https://www.atlassian.com/blog/how-we-build/rendering-like-butter-a-confluence-whiteboards-story |

---

*Report generated by agent mir-03. Based on publicly available documentation and community resources. Miro's internal implementation details are proprietary; this report synthesizes publicly documented behavior and architecture patterns.*
