# Figma Boolean Operations: Technical Deep Dive

**Agent:** fig-06  
**Date:** 2026-10-10  
**Status:** Research Complete

---

## Table of Contents

1. [Overview](#overview)
2. [Operation Types and Semantics](#operation-types-and-semantics)
3. [Implementation Approach](#implementation-approach)
4. [Data Model](#data-model)
5. [Interaction with Vector Network](#interaction-with-vector-network)
6. [Performance Characteristics](#performance-characteristics)
7. [Comparison with Other Design Tools](#comparison-with-other-design-tools)
8. [References and Sources](#references-and-sources)

---

## 1. Overview

Boolean operations in Figma are a core vector graphics feature that allows designers to combine multiple shape layers into a single unified object called a **boolean group**. These operations are **non-destructive**, meaning the original child layers remain editable even after the operation is applied. Figma provides four boolean operations: **Union**, **Subtract**, **Intersect**, and **Exclude**.

Boolean operations can be applied to:
- Shape layers (rectangles, ellipses, polygons, stars)
- Vector paths (including those created with the Pen tool)
- Text layers

They **cannot** be applied to sections or frames.

---

## 2. Operation Types and Semantics

### 2.1 Union (OR)

**Semantics:** Combines all selected layers into a single shape. Overlapping areas are merged into one unified silhouette.

- **Visual result:** The outermost boundaries of all shapes form the resulting shape.
- **Properties:** The bottom layer in the hierarchy determines fill, stroke, and effect properties.
- **Use case:** Merging multiple shapes into one complex silhouette (e.g., creating a cloud from multiple circles).

### 2.2 Subtract (Difference / NOT)

**Semantics:** Removes the area of the top layer(s) from the bottom layer. Only the bottom layer remains as the base.

- **Visual result:** The top shape(s) are "cut out" from the bottom shape.
- **Properties:** The bottom layer determines fill, stroke, and effect properties.
- **Edge behavior:** If the resulting object has both an inner and outer edge, strokes and effects are applied along both edges.
- **Use case:** Creating cutouts, holes, or notches in shapes.

### 2.3 Intersect (AND)

**Semantics:** Creates a new object consisting only of the areas where **all** selected layers overlap.

- **Visual result:** Only the common overlapping region remains visible.
- **Properties:** The top layer in the hierarchy determines fill, stroke, and effect properties.
- **Edge case:** If applied to non-overlapping layers, the result is invisible (empty geometry) until layers are moved to overlap.
- **Use case:** Finding common areas, creating complex intersection shapes.

### 2.4 Exclude (XOR)

**Semantics:** Hides the overlapping areas and shows only the non-overlapping parts of the selected shapes.

- **Visual result:** The inverse of Intersect — overlapping regions become transparent/hidden.
- **Properties:** The top layer determines fill, stroke, and effect properties.
- **Use case:** Creating shapes with "holes" where overlaps occur, complex geometric patterns.

### 2.5 Operation Relationships

| Operation | Symbol | Inverse Of | Set Theory Equivalent |
|-----------|--------|------------|----------------------|
| Union | ∪ | — | A ∪ B |
| Subtract | − | — | A − B (or A ∩ B') |
| Intersect | ∩ | Exclude | A ∩ B |
| Exclude | ⊕ | Intersect | (A ∪ B) − (A ∩ B) |

Union and Subtract form one conceptual pair (additive vs. subtractive), while Intersect and Exclude form another (inclusive vs. exclusive overlap).

---

## 3. Implementation Approach

### 3.1 Algorithmic Foundation

Figma's boolean operations are built on **computational geometry** algorithms for polygon boolean operations. While Figma has not publicly disclosed the exact implementation details, the industry standard approach — and the one most likely used — involves:

#### Sweep-Line Algorithm (Plane Sweep)

The most common efficient approach for boolean operations on polygons:

1. **Event Queue:** All polygon edge endpoints are stored in a priority queue sorted lexicographically (left to right, then bottom to top).
2. **Sweep Line Status:** A vertical line sweeps from left to right across the plane. The status maintains the ordered sequence of edges intersecting the sweep line.
3. **Intersection Detection:** When edges cross during the sweep, they are subdivided at intersection points, and new events are added to the queue.
4. **Fragment Classification:** Each edge fragment is classified as inside/outside the other polygon.
5. **Result Construction:** Output contours are assembled from classified fragments based on the desired operation.

**Complexity:** O((n + k) log n) where n = number of edges, k = number of intersections.

#### Alternative Algorithms

- **Vatti's Algorithm (1992):** A general polygon clipping algorithm that handles polygons with holes. Uses a sweep-line approach with active edge lists.
- **Martínez-Rueda Algorithm (2009):** A newer algorithm that sweeps the plane and subdivides edges at intersection points, avoiding explicit intersection event handling.
- **Greiner-Hormann Algorithm:** Classic polygon clipping algorithm, though less robust for degenerate cases.

### 3.2 Curve Representation

Figma uses **cubic Bézier curves** for vector paths (consistent with SVG and PostScript standards). Boolean operations on Bézier curves require:

1. **Intersection finding:** Computing intersections between Bézier curves (either analytically for low-degree curves or via subdivision/flattening for higher degrees).
2. **Curve subdivision:** Splitting curves at intersection points using de Casteljau's algorithm.
3. **Winding number computation:** Determining inside/outside status using the non-zero winding rule or even-odd rule.

### 3.3 Fill Rules

Figma supports two winding rules for determining what is "inside" a path:

| Rule | Description | Behavior |
|------|-------------|----------|
| **Non-Zero** | Point is inside if the winding number (sum of signed crossings) is non-zero | Paths winding in the same direction reinforce each other |
| **Even-Odd** | Point is inside if a ray from the point crosses the path an odd number of times | Alternating in/out regardless of direction |

The `VectorPath.windingRule` property in the Figma Plugin API exposes this as `"NONZERO"` or `"EVENODD"`.

### 3.4 Stroke and Fill Geometry

A notable evolution in Figma's boolean operations: **modern Figma uses both stroke and fill to calculate the resulting geometry**. This means:

- Strokes are treated as geometric outlines (not just visual decorations)
- The boolean operation considers the full geometry including stroke extents
- Users may be prompted to "update" legacy boolean groups to include full geometry

---

## 4. Data Model

### 4.1 BooleanOperationNode

The core data model for boolean operations in Figma's document tree:

```
BooleanOperationNode
├── type: "BOOLEAN_OPERATION" (readonly)
├── booleanOperation: "UNION" | "INTERSECT" | "SUBTRACT" | "EXCLUDE"
├── children: ReadonlyArray<SceneNode> (sorted back-to-front)
├── expanded: boolean (layers panel state)
├── id: string (unique identifier)
├── parent: (BaseNode & ChildrenMixin) | null
├── clone(): BooleanOperationNode
├── remove(): void
├── getRelaunchData(): { [command: string]: string }
├── setRelaunchData(data): void
└── isAsset: boolean (readonly)
```

### 4.2 Key Properties

| Property | Type | Description |
|----------|------|-------------|
| `type` | `"BOOLEAN_OPERATION"` | Node type discriminator |
| `booleanOperation` | Enum | The operation type (UNION, INTERSECT, SUBTRACT, EXCLUDE) |
| `children` | `ReadonlyArray<SceneNode>` | Child layers, sorted back-to-front (first = bottommost) |
| `expanded` | `boolean` | UI state for layers panel |

### 4.3 Hierarchy and Nesting

Boolean groups can be **nested** — a BooleanOperationNode can be a child of another BooleanOperationNode, enabling hierarchical composition:

```
BooleanOperation (UNION)
├── BooleanOperation (SUBTRACT)
│   ├── Rectangle
│   └── Ellipse
├── Star
└── Text
```

This nesting allows designers to build complex shapes through successive operations.

### 4.4 Non-Destructive Nature

The non-destructive design means:
- Child layers retain their individual properties (position, size, rotation, corner radius)
- Children can be selected, moved, and resized within the group
- The boolean operation is re-evaluated when children change
- Ungrouping restores the original individual layers

### 4.5 Shared Properties

Once layers are in a boolean group:
- Individual fill, stroke, effect, and opacity properties are **not** applied to children
- The group itself has unified fill, stroke, effects, and opacity
- To edit individual layer properties, the layer must be removed from the group

---

## 5. Interaction with Vector Network

### 5.1 Vector Networks Overview

Figma's **Vector Networks** (introduced 2018 by Evan Wallace) are a fundamental departure from traditional path-based vector models:

- **Traditional paths:** Single-direction chains of segments that must form closed loops
- **Vector networks:** Graphs of vertices connected by edges, allowing branching, multiple paths, and complex topologies without requiring separate closed paths

### 5.2 Boolean Operations on Vector Networks

Vector networks and boolean operations interact in several important ways:

1. **Vector networks as inputs:** Boolean operations can combine vector network shapes just like traditional shapes. The vector network's graph structure is processed to extract contours for the boolean operation.

2. **Result as vector network:** The result of a boolean operation on vector networks is typically represented as a vector network, preserving the ability to edit individual vertices and edges.

3. **Splitting and recombination:** Vector networks make splitting and recombining geometry more natural. The graph structure allows edges to be split at intersection points and reconnected according to the boolean operation's result.

4. **Face extraction:** For boolean operations, the vector network's faces (regions bounded by edges) are extracted and processed. The winding number of each face determines its contribution to the boolean result.

### 5.3 Advantages Over Traditional Path Model

| Aspect | Traditional Paths | Vector Networks |
|--------|------------------|-----------------|
| Editing | Must maintain closed loops | Free-form graph editing |
| Boolean inputs | Requires path flattening | Direct graph processing |
| Result editing | Often becomes "dumb" paths | Remains editable |
| Complex topologies | Difficult (requires compound paths) | Natural representation |
| Vertex connectivity | Implicit (chain order) | Explicit (graph edges) |

### 5.4 Fill and Stroke Interaction

When boolean operations are applied:
- **Fills:** The fill area is computed from the combined geometry using the specified fill rule
- **Strokes:** Modern Figma includes stroke geometry in the boolean calculation, meaning strokes affect the resulting shape's boundaries
- **Stroke alignment:** Inner and outer edges of the resulting shape both receive strokes/effects

---

## 6. Performance Characteristics

### 6.1 Computational Complexity

| Operation | Time Complexity | Space Complexity |
|-----------|----------------|------------------|
| Union | O((n + k) log n) | O(n + k) |
| Subtract | O((n + k) log n) | O(n + k) |
| Intersect | O((n + k) log n) | O(n + k) |
| Exclude | O((n + k) log n) | O(n + k) |

Where:
- n = total number of edges/vertices across all input shapes
- k = number of intersection points between edges

### 6.2 Factors Affecting Performance

1. **Number of input shapes:** More children = more edges to process
2. **Geometric complexity:** More vertices and curves per shape
3. **Intersection density:** More overlapping edges = more intersection points
4. **Curve degree:** Higher-degree Bézier curves require more computation
5. **Nesting depth:** Deeply nested boolean groups require recursive evaluation

### 6.3 Figma's Performance Optimizations

Based on Figma's engineering blog and observable behavior:

1. **Caching:** Boolean results are cached and only recomputed when children change
2. **Incremental updates:** When a child is modified, only affected regions are recalculated
3. **Flattening option:** Users can "flatten" boolean groups to convert them to static vector paths, reducing runtime computation
4. **Layer panel optimization:** Figma has invested in performance for complex files (30-50% improvement in layer panel interactions)

### 6.4 Practical Performance Tips

- **Flatten when done:** Once a boolean group is finalized, flattening it improves rendering performance
- **Avoid excessive nesting:** Deeply nested boolean groups can slow down editing
- **Simplify inputs:** Reducing vertex count in input shapes speeds up boolean operations
- **Use appropriate complexity:** Don't use boolean operations for simple compositions that could be achieved with grouping

### 6.5 Comparison with Sketch

| Aspect | Figma | Sketch |
|--------|-------|--------|
| Boolean result | Non-destructive, editable | Can become complex after operation |
| Vector network integration | Native, seamless | Traditional path model |
| Performance at scale | Optimized for large files | Can slow with complex booleans |
| Nesting | Full support | Limited support |

---

## 7. Comparison with Other Design Tools

### 7.1 Feature Comparison

| Feature | Figma | Sketch | Adobe XD | Affinity Designer | Inkscape |
|---------|-------|--------|----------|-------------------|----------|
| Union | ✅ | ✅ | ✅ | ✅ | ✅ |
| Subtract | ✅ | ✅ | ✅ | ✅ | ✅ |
| Intersect | ✅ | ✅ | ✅ | ✅ | ✅ |
| Exclude | ✅ | ✅ | ✅ | ✅ | ✅ |
| Non-destructive | ✅ | Partial | Partial | Partial | No |
| Nested booleans | ✅ | Limited | Limited | Limited | No |
| Vector networks | ✅ | ❌ | ❌ | ❌ | ❌ |
| Stroke-aware booleans | ✅ | ❌ | ❌ | ❌ | ❌ |
| Live editing | ✅ | Partial | Partial | Partial | No |

### 7.2 Implementation Philosophy Differences

**Figma:**
- Non-destructive, graph-based vector model
- Boolean operations are "live" — results update as children change
- Vector networks provide flexible editing post-operation
- Stroke geometry included in calculations

**Sketch:**
- Traditional path-based model
- Boolean operations can create complex, hard-to-edit results
- Less flexible post-operation editing
- Some users report performance issues with complex booleans

**Adobe XD:**
- Discontinued (development paused late 2023)
- Had basic boolean operations
- Less sophisticated than Figma or Sketch

**Affinity Designer:**
- Professional-grade boolean operations
- Both destructive and non-destructive modes
- Strong performance for print design

**Inkscape:**
- Open-source, path-based
- Boolean operations are destructive (modify original paths)
- Uses GPC (General Polygon Clipper) library

### 7.3 Unique Figma Advantages

1. **Vector Networks + Boolean Operations:** The combination of vector networks with boolean operations is unique to Figma and provides superior editability
2. **Non-destructive workflow:** Full non-destructive editing without flattening
3. **Stroke-aware geometry:** Modern implementation considers strokes in boolean calculations
4. **Plugin API:** Full programmatic access to boolean operations via Plugin API
5. **Real-time collaboration:** Boolean operations work seamlessly in multiplayer editing

---

## 8. References and Sources

### Primary Sources

1. **Figma Developer Docs — BooleanOperationNode**
   - https://developers.figma.com/docs/plugins/api/BooleanOperationNode
   - Official API documentation for boolean operation nodes

2. **Figma Help Center — Boolean Operations**
   - https://help.figma.com/hc/en-us/articles/360039957534-Boolean-operations
   - Official user documentation

3. **Figma Help Center — Vector Networks**
   - https://help.figma.com/hc/en-us/articles/360040450213-Vector-networks
   - Official documentation on vector networks

4. **"Introducing Vector Networks" — Evan Wallace (Figma Design, Medium)**
   - https://medium.com/figma-design/introducing-vector-networks-3b877d2b864f
   - Original announcement of vector networks by Figma's co-founder

5. **"The Engineering behind Figma's Vector Networks" — Alex Harri**
   - https://alexharri.com/blog/vector-networks
   - Technical analysis of vector networks implementation

6. **Figma Blog — Improving Performance in the Layers Panel**
   - https://www.figma.com/blog/improving-performance-in-the-layers-panel
   - Performance optimization details relevant to boolean operations

### Algorithm References

7. **Vatti, B.R. (1992). "A generic solution to polygon clipping."** Communications of the ACM, 35(7), 56-63.
   - Foundational sweep-line algorithm for polygon clipping

8. **Martínez, F., Rueda, A.J., Feito, F.R. (2009). "A new algorithm for computing Boolean operations on polygons."** Computers & Geosciences, 35(6), 1177-1185.
   - Modern sweep-line approach for boolean operations

9. **"Boolean operations on polygons" — Wikipedia**
   - https://en.wikipedia.org/wiki/Boolean_operations_on_polygons
   - Overview of algorithms and software libraries

10. **"Non-zero winding rule" — Wikipedia**
    - https://en.wikipedia.org/wiki/Nonzero-rule
    - Fill rule theory relevant to boolean operations

### Plugin API References

11. **Figma Plugin API — figma.union/subtract/intersect/exclude**
    - https://developers.figma.com/docs/plugins/api/properties/figma-createbooleanoperation
    - API for creating boolean operations programmatically

12. **VectorPath.windingRule**
    - https://developers.figma.com/docs/plugins/api/properties/VectorPath-windingrule
    - Fill rule property documentation

### Community and Comparisons

13. **Paper.js Boolean Operations (GitHub Issue #761)**
    - https://github.com/paperjs/paper.js/issues/761
    - Discussion of sweep-line algorithm implementation for boolean operations

14. **Figma vs Sketch comparisons**
    - Various sources comparing boolean operation implementations

---

## Appendix: Keyboard Shortcuts

| Operation | Mac | Windows |
|-----------|-----|---------|
| Union | `Option` + `Shift` + `U` | `Alt` + `Shift` + `U` |
| Subtract | `Option` + `Shift` + `S` | `Alt` + `Shift` + `S` |
| Intersect | `Option` + `Shift` + `I` | `Alt` + `Shift` + `I` |
| Exclude | `Option` + `Shift` + `E` | `Alt` + `Shift` + `E` |

---

*Report compiled from public documentation, API references, computational geometry literature, and community resources. Figma's exact internal implementation details are proprietary and not publicly disclosed.*
