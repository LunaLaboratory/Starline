# Figma Auto Layout: Technical Deep Dive

**Agent:** fig-03  
**Date:** 2026-10-10  
**Status:** Complete

---

## Table of Contents

1. [Overview](#overview)
2. [Layout Model Description](#layout-model-description)
3. [Constraint Types and Behavior](#constraint-types-and-behavior)
4. [Algorithm Details](#algorithm-details)
5. [Comparison with CSS Flexbox](#comparison-with-css-flexbox)
6. [Nested Auto Layout](#nested-auto-layout)
7. [Performance Considerations](#performance-considerations)
8. [Edge Cases and Limitations](#edge-cases-and-limitations)
9. [Evolution: Legacy vs. New Auto Layout](#evolution-legacy-vs-new-auto-layout)
10. [References and Sources](#references-and-sources)

---

## 1. Overview

Figma's Auto Layout is a constraint-based layout system that enables responsive, content-aware designs. It allows frames to automatically resize and reposition their children based on content changes, spacing rules, and sizing constraints. The system was explicitly designed as "a thoughtful subset of CSS Flexbox" to bridge the gap between design and code.

Auto Layout was first announced in December 2019 and has undergone significant evolution, with a major update announced in 2020 introducing stretch/fill behavior, and a further update in 2026 bringing it into closer alignment with CSS Flexbox.

---

## 2. Layout Model Description

### 2.1 Core Concepts

Auto Layout transforms a frame into a **smart container** that manages the arrangement of its child layers according to a set of declarative rules:

| Property | Description |
|----------|-------------|
| **Direction** | Vertical, Horizontal, or Grid flow of children |
| **Padding** | Inner spacing between the frame's edges and its children (left, top, right, bottom) |
| **Gap** | Spacing between adjacent child elements (fixed value or Auto) |
| **Alignment** | How children are positioned along both the main and counter axes |
| **Sizing** | How each dimension (width/height) responds to content and container changes |

### 2.2 Direction Types

- **Vertical**: Children stack along the Y-axis (top to bottom)
- **Horizontal**: Children stack along the X-axis (left to right)
- **Grid**: Children are placed in a grid with configurable rows and columns (added in later versions)
- **Wrap**: Children flow in the chosen direction and wrap to a new row/column when space runs out

### 2.3 Spacing Model

The spacing model follows a box-model approach:

```
┌─────────────────────────────────────┐
│              Padding (Top)           │
│  ┌───────────────────────────────┐  │
│  │ Padding (Left)                │  │
│  │  ┌─────────────────────────┐  │  │
│  │  │                         │  │  │
│  │  │      Child Content      │  │  │
│  │  │                         │  │  │
│  │  └─────────────────────────┘  │  │
│  │              Padding (Right) │  │
│  └───────────────────────────────┘  │
│             Padding (Bottom)         │
└─────────────────────────────────────┘
```

- **Padding** is always fully respected (in the new version, it acts as a minimum size constraint)
- **Gap** can be a fixed pixel value or set to `Auto` (which distributes remaining space according to the auto-spacing mode: Between, Around, or Evenly)

---

## 3. Constraint Types and Behavior

### 3.1 Sizing Modes

Every layer in an Auto Layout frame has two independent sizing properties: one for width and one for height. Each can be set to one of three modes:

| Mode | Applies To | Behavior |
|------|-----------|----------|
| **Fixed** | Both parent and child | Size remains constant regardless of content or container changes |
| **Hug Contents** | Auto Layout frames only | Frame resizes to tightly fit its children's combined size plus padding |
| **Fill Container** | Child objects only | Child stretches to occupy all available space in the parent (minus padding and gaps) |

### 3.2 Detailed Behavior

#### Fixed
- The dimension is locked to a specific pixel value
- Content may overflow or underflow the fixed bounds
- If `clip content` is enabled, overflow is hidden
- Most common for defining consistent component widths (e.g., a card that should always be 320px wide)

#### Hug Contents
- The frame's size is determined by its children's intrinsic sizes plus padding
- If children grow, the frame grows; if children shrink, the frame shrinks
- Only available on Auto Layout frames (not on leaf nodes like text or shapes)
- Can be combined with min/max width/height constraints
- **Critical rule**: If any child is set to Fill Container on a given axis, the parent automatically becomes Fixed on that axis (it can no longer hug)

#### Fill Container
- The child expands to fill all available space in the parent on that axis
- Available space = parent's content area minus gaps and other children's sizes
- Multiple children set to Fill share the available space equally (by default)
- In the new version, Fill distribution uses the border-box model (content area is equalized, not outer size)

### 3.3 Min/Max Constraints

All sizing modes can be further constrained with:
- **Minimum width/height**: The dimension will never shrink below this value
- **Maximum width/height**: The dimension will never grow beyond this value

These work as clamps on top of the base sizing behavior.

### 3.4 Auto Spacing (Gap = Auto)

When gap is set to `Auto`, the remaining space in the container is distributed according to the selected auto-spacing mode:

| Mode | Behavior | CSS Equivalent |
|------|----------|----------------|
| **Between** | Space distributed between items; first/last items flush with edges | `justify-content: space-between` |
| **Around** | Equal space around each item (half-space at edges) | `justify-content: space-around` |
| **Evenly** | Equal space between all items and at edges | `justify-content: space-evenly` |

In the new version, auto gap never goes below 0 (no overlapping), and a single child in a Between stack aligns to the start (not center).

---

## 4. Algorithm Details

### 4.1 Layout Resolution Strategy

Figma's Auto Layout engine uses a **bidirectional constraint resolution** approach. The key insight from the engineering blog is:

> "In the first version of Auto Layout, containers only relied on the size of their components, so it was guaranteed that by laying out the components first, and containers last, you would end up with a valid layout. However, stretch meant that the components could also depend on the size of their containers, so our layout assumptions no longer held up. We had to develop a new engine that could handle these new relationships, with the ability to go back and forth between container and component to make sure all layout demands were met."

This describes a **fixed-point iteration** or **constraint satisfaction** approach:

1. **Intrinsic size calculation**: Each leaf node (text, shape) computes its intrinsic size based on content
2. **Bottom-up pass**: Hug-sized containers compute their sizes from children
3. **Top-down pass**: Fixed and Fill-sized children receive their sizes from the container
4. **Iteration**: The engine iterates between container and component until all constraints are satisfied (convergence)

### 4.2 Constraint Graph

The layout system can be modeled as a directed graph where:
- **Nodes** are layers with sizing properties
- **Edges** represent size dependencies (parent-child relationships)
- **Cycles** are introduced by Fill Container (child depends on parent) and Hug Contents (parent depends on children)

The engine must detect and resolve these cycles, which is why a simple bottom-up traversal is insufficient.

### 4.3 Yoga Layout Engine

Figma's web-based architecture (built on WebGL/Canvas with a C++ core compiled to WebAssembly) uses a layout engine inspired by **Yoga** (Facebook's cross-platform flexbox implementation). While Figma has not publicly confirmed using Yoga directly, the conceptual model is identical:

- **Flex direction** maps to Auto Layout direction
- **Flex grow/shrink** maps to Fill Container behavior
- **Padding and gap** map directly
- **Min/max constraints** map directly

The Yoga algorithm performs:
1. **Style resolution**: Determine flex properties for each node
2. **Layout calculation**: Compute sizes and positions using flexbox rules
3. **Absolute positioning**: Handle absolutely positioned children

### 4.4 Grid Auto Layout

The newer Grid flow introduces a more complex algorithm:
- Tracks (rows/columns) can be set to fixed, fractional (`fr`), or `Auto` sizes
- `Auto` tracks are proportional to each other (similar to CSS `fr` units)
- Children are placed in cells or spans
- The algorithm must resolve track sizes based on both content and container constraints

---

## 5. Comparison with CSS Flexbox

### 5.1 Conceptual Mapping

| Figma Auto Layout | CSS Flexbox | Notes |
|-------------------|-------------|-------|
| Auto Layout Frame | `display: flex` container | The parent that manages children |
| Direction: Horizontal | `flex-direction: row` | Left-to-right flow |
| Direction: Vertical | `flex-direction: column` | Top-to-bottom flow |
| Gap | `gap` / `row-gap` / `column-gap` | Spacing between items |
| Padding | `padding` | Inner spacing |
| Hug Contents | `width: fit-content` | Shrink-to-fit behavior |
| Fill Container | `flex: 1` or `flex-grow: 1` | Grow to fill available space |
| Fixed | `width: 100px` | Explicit size |
| Alignment | `justify-content` / `align-items` | Positioning within container |
| Auto Spacing: Between | `justify-content: space-between` | Distribute space between items |
| Auto Spacing: Around | `justify-content: space-around` | Equal space around items |
| Auto Spacing: Evenly | `justify-content: space-evenly` | Equal space everywhere |
| Wrap | `flex-wrap: wrap` | Multi-line flex container |
| Min/Max | `min-width` / `max-width` | Size constraints |

### 5.2 Key Differences

1. **No `flex-shrink`**: Figma does not have a direct equivalent to CSS `flex-shrink`. Children either Fill (grow), Hug (intrinsic), or are Fixed.

2. **No `flex-basis`**: Figma uses the combination of sizing mode + min/max instead of `flex-basis`.

3. **No `order` property**: Figma does not support reordering flex items via a property; order is determined by layer order.

4. **No `align-self`**: Alignment is set at the container level in Figma, not per-child. To achieve per-child alignment, you must wrap the child in an additional Auto Layout frame.

5. **No `flex-wrap: wrap-reverse`**: Figma's wrap only flows in one direction.

6. **Stroke handling**: Figma has special handling for strokes (borders) in layout, with inside strokes counted and outside/center strokes excluded (in the new version).

7. **Padding as minimum**: In the new version, padding acts as a minimum size constraint (matching CSS border-box behavior), which was not the case in the legacy version.

### 5.3 New Version Parity Improvements (2026)

The updated Auto Layout version brings several improvements for CSS parity:

- **Padding always respected**: A frame cannot be smaller than its total padding (matching CSS border-box)
- **Border-box fill distribution**: Fill children are sized so their content areas are equal, accounting for different stroke widths
- **Stroke independence**: Parent stroke settings no longer affect children
- **No negative auto gap**: Auto spacing never causes overlap
- **Single-child Between**: Aligns to start (not center), matching CSS

---

## 6. Nested Auto Layout

### 6.1 How Nesting Works

Nesting Auto Layout frames is the primary mechanism for building complex, multi-dimensional layouts. Each frame in the hierarchy operates as both:
- A **child** of its parent (subject to the parent's sizing and alignment rules)
- A **parent** to its own children (with independent padding, gap, and direction)

```
┌─ Parent Frame (Horizontal, Padding: 20, Gap: 16) ──────────────┐
│                                                                │
│  ┌─ Child A (Fill Container) ─────────────────────────────┐   │
│  │                                                        │   │
│  │  ┌─ Nested Frame (Vertical, Padding: 12, Gap: 8) ──┐ │   │
│  │  │                                                │ │   │
│  │  │  ┌─ Text (Hug) ─────────────────────────────┐  │ │   │
│  │  │  │  "Title"                                 │  │ │   │
│  │  │  └──────────────────────────────────────────┘  │ │   │
│  │  │                                                │ │   │
│  │  │  ┌─ Text (Hug) ─────────────────────────────┐  │ │   │
│  │  │  │  "Description text that wraps..."        │  │ │   │
│  │  │  └──────────────────────────────────────────┘  │ │   │
│  │  └────────────────────────────────────────────────┘ │   │
│  └────────────────────────────────────────────────────────┘   │
│                                                                │
│  ┌─ Child B (Fixed: 200px) ──────────────────────────────┐   │
│  │                                                        │   │
│  │  ┌─ Image (Fill Container) ────────────────────────┐ │   │
│  │  │                                                │ │   │
│  │  │           [Image Content]                      │ │   │
│  │  │                                                │ │   │
│  │  └────────────────────────────────────────────────┘ │   │
│  └────────────────────────────────────────────────────────┘   │
│                                                                │
└────────────────────────────────────────────────────────────────┘
```

### 6.2 Nesting Patterns

Common nesting patterns include:

1. **Card Layout**: Vertical parent with horizontal children (image + text stack)
2. **Navigation Bar**: Horizontal parent with mixed Fixed and Fill children
3. **Form Layout**: Vertical parent with horizontal rows of label + input
4. **Modal Dialog**: Fixed-size parent with vertical content stack and horizontal button row

### 6.3 Constraint Inheritance

When nesting:
- Each frame's padding and gap are **independent** (not inherited)
- Sizing modes cascade: a Fill child of a Hug parent will cause the parent to become Fixed on that axis
- Alignment is per-container; a child's alignment within its parent is determined by the parent's alignment settings

### 6.4 Interaction with Constraints (Legacy)

In the legacy constraint system (separate from Auto Layout resizing):
- Auto Layout frames nested within regular frames can have traditional constraints (left, right, top, bottom, center, scale)
- Children within an Auto Layout frame **cannot** have traditional constraints (they are managed by the Auto Layout engine)
- Children can "ignore auto layout" to escape the flow and be positioned absolutely

---

## 7. Performance Considerations

### 7.1 Computational Complexity

The layout algorithm's complexity depends on:
- **Tree depth**: Deeper nesting requires more iterations for constraint resolution
- **Node count**: More children per container increase the per-container calculation cost
- **Cycle complexity**: More Fill/Hug interactions create more complex dependency graphs

For a tree with depth D and average branching factor B:
- **Best case** (no cycles): O(N) where N = total nodes
- **Worst case** (many cycles): O(N × I) where I = iterations needed for convergence

### 7.2 Deep Nesting Impact

Community reports and documentation note that:
- Very deep nesting (many levels of Auto Layout frames) can impact Figma's performance
- Each level adds overhead for constraint resolution
- The rendering pipeline must recompute layout when any ancestor changes

**Practical recommendations:**
- Keep nesting to 3-4 levels where possible
- Use Grid Auto Layout for complex 2D arrangements instead of deep horizontal/vertical nesting
- Flatten unnecessary wrapper frames
- Use components to encapsulate and isolate layout complexity

### 7.3 Incremental Layout

Figma's engine likely uses **incremental layout** techniques:
- Only recompute layout for subtrees affected by a change
- Cache intrinsic sizes of unchanged subtrees
- Batch layout updates during rendering

### 7.4 Rendering Pipeline Integration

Auto Layout integrates with Figma's rendering pipeline:
1. **Style phase**: Resolve all Auto Layout properties
2. **Layout phase**: Compute sizes and positions
3. **Paint phase**: Render the computed layout
4. **Composite phase**: Combine layers for display

The layout phase is the most computationally expensive, especially for complex nested structures.

---

## 8. Edge Cases and Limitations

### 8.1 Known Edge Cases

1. **Fill + Hug Conflict**: When a child is set to Fill, the parent cannot Hug on that axis. This is automatically resolved by making the parent Fixed.

2. **Padding Exceeding Container Size**: In the legacy version, padding could be squeezed. In the new version, padding is always respected and acts as a minimum size.

3. **Auto Gap with Insufficient Space**: In the legacy version, auto gap could go negative and cause overlap. In the new version, gap never goes below 0.

4. **Stroke Width Variations**: Children with different stroke widths but Fill Container sizing will have different content areas in the legacy version. The new version equalizes content areas.

5. **Single Child with Auto Gap**: In the legacy version, a single child in a Between stack would be centered. In the new version, it aligns to start.

6. **Wrap with Fixed Dimensions**: When using wrap, the frame must have a fixed dimension on the wrap axis for wrapping to occur.

7. **Nested Component Overrides**: Deeply nested components with Auto Layout can exhibit unexpected behavior when overrides are applied, especially with variant changes.

8. **Direction Change Side Effects**: Changing the direction of an Auto Layout frame can sometimes reset sizing modes unexpectedly (e.g., Fixed becoming Hug).

### 8.2 Limitations

1. **No CSS Grid equivalence**: The Grid Auto Layout flow is not a full CSS Grid implementation (no `grid-template-areas`, no `auto-fill`/`auto-fit`, no `minmax()`).

2. **No `position: absolute` within Auto Layout**: Children cannot be absolutely positioned within an Auto Layout frame (they must "ignore auto layout" first).

3. **No `z-index` control**: Stacking order is determined by layer order, not a z-index property.

4. **No `overflow: scroll`**: Auto Layout frames can clip content but cannot scroll.

5. **No `visibility: hidden`**: Layers are either present in layout or removed; there's no hidden-but-occupies-space option.

6. **No `flex-shrink`**: Children cannot shrink below their intrinsic size (except via min-width/min-height).

7. **No `gap` inheritance**: Gap must be set on each Auto Layout frame individually.

8. **No `margin`**: Children cannot have margins; spacing is controlled entirely by the parent's gap and padding.

### 8.3 Migration Considerations

The transition from legacy to new Auto Layout (completing in January 2027) requires attention to:
- Frames where padding was previously squeezed
- Nested frames with mismatched stroke settings
- Fill children with different stroke widths
- Auto-gap stacks with single children
- Any designs relying on the legacy overlap behavior of auto gap

---

## 9. Evolution: Legacy vs. New Auto Layout

### 9.1 Timeline

| Version | Date | Key Changes |
|---------|------|-------------|
| **V1 (Initial)** | December 2019 | Basic vertical/horizontal layout, hug contents, fixed sizing |
| **V2 (Stretch)** | November 2020 | Fill container, alignment panel, resizing/constraints hybrid UI |
| **V3 (CSS Parity)** | July 2026 (default), January 2027 (mandatory) | Border-box model, stroke handling, auto gap fixes |

### 9.2 Key Architectural Changes

**V1 → V2**: Introduction of bidirectional constraint resolution (Fill Container created cycles in the dependency graph)

**V2 → V3**: Alignment with CSS box model semantics, stroke independence, gap behavior fixes

---

## 10. References and Sources

### Primary Sources

1. **Figma Blog - Behind the Feature: The Making of the New Auto Layout**
   - https://www.figma.com/blog/behind-the-feature-the-making-of-the-new-auto-layout/
   - Author: Willy Wu (Software Engineer, Figma)
   - Date: November 19, 2020
   - Key insights: Engine architecture, constraint resolution, design philosophy

2. **Figma Help Center - Guide to Auto Layout**
   - https://help.figma.com/hc/en-us/articles/360040451373-Guide-to-auto-layout-in-Figma
   - Comprehensive property reference

3. **Figma Help Center - Use Auto Layout with CSS Flexbox in Mind**
   - https://help.figma.com/hc/en-us/articles/42031586813719-Use-auto-layout-with-CSS-Flexbox-in-mind
   - Details on the 2026 CSS parity update

4. **Figma Blog - Announcing Auto Layout (2019)**
   - https://www.figma.com/blog/announcing-auto-layout/
   - Original announcement and design rationale

### Secondary Sources

5. **Figma Help Center - FD4B: Auto Layout Fundamentals**
   - https://help.figma.com/hc/en-us/articles/31351261703063-FD4B-Auto-layout-fundamentals

6. **Figma Help Center - Create a Responsive Card with Auto Layout and Constraints**
   - https://help.figma.com/hc/en-us/articles/18894664907287-Create-a-responsive-card-with-auto-layout-and-constraints

7. **Nearform - Figma's New Grid Auto-Layout: What It Does (and Doesn't Yet Do)**
   - https://nearform.com/digital-community/figmas-new-grid-auto-layout-what-it-does-and-doesnt-yet-do

8. **Medium - Techniques for Using Auto Layout in Figma**
   - https://medium.com/@joeyabanks/techniques-for-using-auto-layout-in-figma-fb2c874940ae

9. **Figma Community Forum** (various threads on edge cases and limitations)

### Technical Context

10. **Yoga Layout Engine** (Facebook/Meta)
    - https://www.yogalayout.projects/software/
    - Cross-platform flexbox implementation that informed Figma's approach

11. **CSS Flexbox Specification (W3C)**
    - https://www.w3.org/TR/css-flexbox-1/
    - The web standard that Auto Layout mirrors

---

## Appendix A: Quick Reference Card

```
┌─────────────────────────────────────────────────────────────┐
│                  AUTO LAYOUT QUICK REFERENCE                 │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  SIZING MODES                                               │
│  ┌─────────────┬──────────────────────────────────────┐    │
│  │ Fixed       │ Locked to specific pixel value        │    │
│  │ Hug Contents│ Shrink-wrap to children (frames only) │    │
│  │ Fill Container│ Grow to fill parent (children only) │    │
│  └─────────────┴──────────────────────────────────────┘    │
│                                                             │
│  DIRECTION          ALIGNMENT                               │
│  ┌──────────┐      ┌─────────────────────────────┐         │
│  │ Vertical │      │ Main Axis: Start/Center/End │         │
│  │ Horizontal│     │ Counter Axis: Start/Center/End│        │
│  │ Grid     │      │ (Set at container level)    │         │
│  │ Wrap     │      └─────────────────────────────┘         │
│  └──────────┘                                               │
│                                                             │
│  SPACING                                                    │
│  Padding: Inner gap (always respected in new version)       │
│  Gap: Between children (fixed or Auto)                      │
│  Auto: Between / Around / Evenly                            │
│                                                             │
│  CONSTRAINTS                                                │
│  Min/Max: Clamp any sizing mode                             │
│  Fill forces parent to Fixed on that axis                   │
│  Children cannot have traditional constraints               │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

---

*Report compiled from public Figma documentation, engineering blog posts, and community resources. Internal implementation details are inferred from available information and may not reflect Figma's actual proprietary implementation.*
