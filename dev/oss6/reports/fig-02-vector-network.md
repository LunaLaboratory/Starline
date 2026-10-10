# Figma Vector Network — Research Report

**Agent**: hotaru (fig-02)  
**Date**: 2026-10-10  
**Status**: Complete

---

## 1. Executive Summary

Figma's **Vector Network** is a graph-based geometry model that replaces the traditional path-based approach used by virtually all other vector graphics tools (Adobe Illustrator, Sketch, Inkscape, etc.). Instead of representing shapes as a single continuous chain of segments (a "path"), a vector network represents geometry as a **graph** of **vertices** (nodes) connected by **edges** (segments), where any number of edges can meet at any vertex.

The system was introduced by Figma co-founder **Evan Wallace** in February 2016. It was designed to eliminate the friction inherent in path-based editing: splitting, merging, and modifying geometry becomes a natural graph operation rather than a fragile path-manipulation exercise.

---

## 2. Background: The Traditional Path Model

### 2.1 What is a Path?

A **path** is a sequence of nodes (points) connected by edges (lines or curves), forming a single continuous unbroken chain. Each node in a path connects to at most **two** other nodes (one predecessor, one successor), except for the two endpoints of an open path.

```
Path:  n0 —— n1 —— n2 —— n3 —— n4
       (each node has at most 2 neighbors)
```

Paths are the fundamental data structure of SVG, PostScript, PDF, and every major vector graphics application. They originate from the metaphor of a **pen plotter**: put the pen down, drag it around, lift it up.

### 2.2 Limitations of Paths

| Limitation | Consequence |
|------------|-------------|
| Max 2 edges per node | Cannot represent T-junctions or intersections in a single path |
| Single continuous chain | Complex shapes require multiple paths, grouped and positioned |
| Fill depends on winding direction | Users must understand non-zero winding rule; direction is invisible |
| Splitting/merging is fragile | Path boolean operations often produce unexpected results |
| Stroke caps/joins at 3+ way junctions | Impossible to represent in a single path |

**Example**: A simple cube (isometric box) requires **at minimum 3 separate paths** in a path-based system. Modifying the cube's proportions means editing multiple paths in coordination.

---

## 3. The Vector Network Model

### 3.1 Core Concept

A vector network lifts the "single continuous chain" restriction. It allows **any two nodes** to be connected by an edge, and **any number of edges** can meet at a single node. The underlying data structure is a **graph** (specifically, an undirected multigraph with optional edge geometry).

> "A vector network improves on the path model by allowing lines and curves between any two points instead of requiring that they all join up to form a single chain."
> — Evan Wallace, Figma co-founder

### 3.2 Key Properties

- **Superset of paths**: Every path can be represented as a vector network, but not vice versa
- **Non-directional edges**: Segments are undirected graph edges; `start`/`end` is a rendering convention, not a topological constraint
- **Multi-edge support**: Two nodes can be connected by multiple distinct edges (e.g., a lens shape)
- **Arbitrary degree**: A vertex can have any number of incident edges (3-way, 4-way, N-way junctions)

---

## 4. Data Model

### 4.1 Graph Structure

The vector network is stored as three parallel arrays:

```
VectorNetwork
├── vertices: Array of {x, y} points
├── segments: Array of {start, end, tangentStart?, tangentEnd?}
└── regions:  Array of {windingRule, loops, fills?}  (optional)
```

### 4.2 Vertices (Nodes)

Each vertex is a point in 2D space:

```typescript
interface VectorVertex {
  x: number;           // x position relative to node origin
  y: number;           // y position relative to node origin
  strokeCap?: StrokeCap;    // optional per-vertex override
  strokeJoin?: StrokeJoin;  // optional per-vertex override
  cornerRadius?: number;    // optional per-vertex override
  handleMirroring?: HandleMirroring;
}
```

Vertices are stored in a flat array. All other structures reference vertices by **index**.

### 4.3 Segments (Edges)

Each segment connects two vertices and carries optional bezier control data:

```typescript
interface VectorSegment {
  start: number;              // index into vertices array
  end: number;                // index into vertices array
  tangentStart?: Vector;      // control handle at start (default: {x:0, y:0})
  tangentEnd?: Vector;        // control handle at end (default: {x:0, y:0})
}
```

- When `tangentStart` and `tangentEnd` are both `{x: 0, y: 0}`, the segment is a **straight line**.
- When either tangent is non-zero, the segment is a **cubic bezier curve**.
- Segments are **non-directional**: swapping `start`/`end` and their tangents produces the same geometry.

### 4.4 Regions (Fill Areas)

Regions define which enclosed areas should be filled:

```typescript
interface VectorRegion {
  windingRule: WindingRule;           // "NONZERO" or "EVENODD"
  loops: Array<Array<number>>;        // each loop is a list of segment indices
  fills?: Array<Paint>;               // fill paints for this region
  fillStyleId?: string;               // style reference
}
```

- Each **loop** is a sequence of segment indices forming a closed chain.
- A region may have multiple loops (e.g., the letter "o" has an outer and inner loop).
- If no regions are specified, **all enclosed space is filled** (Figma's default behavior).

### 4.5 Complete Example: Triangle

```typescript
const triangle: VectorNetwork = {
  vertices: [
    { x: 0, y: 100 },
    { x: 100, y: 100 },
    { x: 50, y: 0 },
  ],
  segments: [
    { start: 0, end: 1, tangentStart: {x:0, y:0}, tangentEnd: {x:0, y:0} },
    { start: 1, end: 2 },
    { start: 2, end: 0 },
  ],
  regions: [
    { windingRule: "NONZERO", loops: [[0, 1, 2]] }
  ],
};
```

---

## 5. Algorithm: Finding Enclosed Regions (Minimal Cycle Basis)

### 5.1 The Problem

To fill a vector network, the system must identify all **visually distinct enclosed areas** (faces). In graph theory, these are the **minimal cycles** that form a **cycle basis** — the set of "smallest" cycles that cannot be decomposed into smaller cycles.

For a graph with many possible cycles (e.g., a rectangle with a diagonal has 3 possible cycles but only 2 minimal ones), we need an algorithm that finds exactly the minimal set.

### 5.2 The Algorithm (CW-CCW Traversal)

The algorithm works by traversing the graph and selecting edges based on clockwise/counter-clockwise ordering:

1. **Start** at the leftmost node (or bottom-most if tied).
2. **First step**: Choose the **clockwise-most** edge relative to a virtual "previous edge" pointing downward.
3. **Subsequent steps**: At each node, choose the **counter-clockwise most** edge relative to the edge just traversed.
4. **Cycle found**: When the traversal returns to the starting node, a minimal cycle has been identified.
5. **Cleanup**: Remove the first edge of the found cycle from the graph. Remove any **filaments** (dead-end nodes with only one adjacent edge) connected to the first two nodes of the cycle.
6. **Repeat**: Continue until no edges remain.

### 5.3 Determining "Clockwise-ness"

The key mathematical tool is the **determinant** of two vectors:

```
det(v1, v2) = v1.x * v2.y - v1.y * v2.x
```

- `det > 0`: v2 is **counter-clockwise** (left) of v1
- `det < 0`: v2 is **clockwise** (right) of v1
- `det = 0`: vectors are parallel

To determine which of two candidate edges `a` or `b` is more CCW relative to the current direction:

1. Compute vectors `da = a - curr`, `db = b - curr`, `dcurr = curr - prev`
2. Check if the angle from `dcurr` to `db` is **convex** or **concave**
3. If **convex**: `a` is better than `b` if `det(dcurr, da) > 0` **OR** `det(db, da) > 0`
4. If **concave**: `a` is better than `b` if `det(dcurr, da) > 0` **AND** `det(db, da) > 0`

This "green zone" method is rotation-independent and computationally cheap.

### 5.4 Handling Curved Edges

For cubic bezier edges, the initial direction of the curve at a node is given by the tangent vector `(controlPoint - nodePosition)`. The algorithm uses this tangent as the "direction" of the edge for CW/CCW comparisons.

**Parallel edge disambiguation**: When two edges are parallel (same tangent direction), a "laser" method is used:
1. Tessellate each bezier into N points
2. For each point, cast a ray from the node and check intersection with the other edge
3. Use the point just before intersection as the effective direction
4. If no intersection, cast a laser in the direction of the previous edge and check which side of the laser each point falls on

### 5.5 Graph Expansion for Intersections

Before finding cycles, the graph must be **expanded**: all edge intersections are computed, new vertices are created at intersection points, and edges are split accordingly.

**Process**:
1. For each pair of edges, compute intersection points (bezier-bezier: up to 9 intersections; bezier-line: up to 3)
2. Create a new vertex at each intersection
3. Split each intersecting edge at the intersection `t` values
4. Build an **intersection map**: for each original edge, store sorted `(t, nodeId)` pairs
5. Reconstruct the graph with all intersections as explicit vertices

**Self-intersecting beziers** are handled by finding the two `t` values where the curve crosses itself, inserting a hidden node, and splitting.

**Partial expansion**: When a user hovers/clicks an area defined by intersections, only the intersections needed for that specific area are expanded, preserving the original graph structure as much as possible.

---

## 6. Fill Model

### 6.1 Default Behavior

Figma's fill model is deliberately simple:
- **All enclosed space is filled by default** — no need to understand winding direction
- The **paint bucket tool** toggles fill for any enclosed region on click
- No need to manually create "holes" by drawing shapes in the opposite direction

### 6.2 Winding Rules

For explicit region definition (via API or complex geometry):
- **NONZERO**: A point is inside if the winding number is non-zero (direction matters)
- **EVENODD**: A point is inside if a ray from it crosses an odd number of edges (direction doesn't matter)

### 6.3 Nested Cycles and Subcycles

Cycles can be nested (a cycle inside another cycle). The rendering rule is:
- Start with the outermost cycle
- If a subcycle has the **same** fill state as its parent, skip drawing it (it's "inside" the parent's fill)
- If a subcycle has the **opposite** fill state, draw it (it "punches a hole")

This creates intuitive hole behavior: draw a shape inside another shape, and the inner shape automatically creates a hole.

### 6.4 Contiguous Cycles

Cycles that share edges form **contiguous groups**. A depth-first traversal (avoiding "crossing" edges that connect different nesting levels) identifies these groups. All cycles in a group share the same "inside" relationship with respect to external cycles.

---

## 7. Boolean Operations

### 7.1 Overview

Figma supports four boolean operations on vector networks:
- **Union**: Combine shapes
- **Subtract**: Cut one shape from another
- **Intersect**: Keep only overlapping area
- **Exclude**: Keep only non-overlapping areas (XOR)

### 7.2 Implementation Approach

Boolean operations on vector networks use a **graph-based approach** rather than traditional path-based boolean operations:

1. **Expand both operand graphs**: Compute all intersections between edges of the two shapes
2. **Classify each resulting region**: For each minimal cycle in the expanded graph, determine if it's inside shape A, shape B, both, or neither
3. **Select regions based on operation**:
   - Union: regions inside A OR B
   - Subtract: regions inside A AND NOT B
   - Intersect: regions inside A AND B
   - Exclude: regions inside A XOR B
4. **Reconstruct the result**: Build a new vector network from the selected regions

This approach is more robust than path-based boolean operations because:
- The graph structure naturally handles self-intersections and overlapping edges
- No need for complex path-sorting and winding-direction corrections
- The minimal cycle basis provides a clean set of "atomic" regions to operate on

### 7.3 Non-Destructive Nature

Figma's boolean operations are **non-destructive**: the original shapes remain editable within a boolean group. The system stores the operation type and operand references, recomputing the result when operands change.

---

## 8. User Interaction Model

### 8.1 Pen Tool

The pen tool in Figma creates vector networks by:
- **Click**: Create a vertex, connect to previous vertex with a straight edge
- **Click + Drag**: Create a vertex with bezier control handles, connect with a curved edge
- **Close path**: Click on the first vertex to close the loop
- **Auto-fill**: Newly created enclosed areas are automatically filled

### 8.2 Bend Tool (Direct Manipulation)

The bend tool (hold `Cmd`/`Ctrl` while dragging) allows **direct manipulation** of curve geometry:
- Drag any point on a curve to reshape it
- The system automatically computes new bezier control handles
- This eliminates the need to drag control handles "off in space"

### 8.3 Selection and Editing

- **Vertex selection**: Click to select individual vertices; drag to move
- **Edge selection**: Click on an edge to select it; drag to move (connected edges follow)
- **Region selection**: Click inside an enclosed area to select it for fill toggling
- **Multi-select**: Shift-click for multiple selection

### 8.4 Splitting and Joining

- **Split**: Use the scissors tool or `Cmd+X` to cut an edge at a point, creating two edges and a new vertex
- **Join**: Select two vertices and join them, merging into a single vertex
- **Delete**: Remove a vertex or edge; connected edges are preserved (unlike path deletion which breaks the chain)

### 8.5 Fill Toggling

The paint bucket tool toggles fill state for any enclosed region:
- Click a filled region to unfill it
- Click an unfilled region to fill it
- Works on any enclosed area, regardless of how it was created

---

## 9. Comparison with Traditional Approaches

### 9.1 vs. Adobe Illustrator (Path-Based)

| Feature | Illustrator (Paths) | Figma (Vector Networks) |
|---------|---------------------|------------------------|
| T-junctions | Requires multiple paths | Single vertex with 3+ edges |
| 3-way intersections | Multiple paths, grouped | Single vertex, natural |
| Fill creation | Must draw closed path; winding direction matters | Auto-fills enclosed space; toggle with paint bucket |
| Hole creation | Draw inner path in opposite direction; use pathfinder | Draw inner shape; auto-creates hole |
| Shape splitting | Pathfinder operations (destructive) | Delete edge; geometry stays connected |
| Boolean ops | Pathfinder panel (destructive) | Non-destructive boolean groups |
| Curve editing | Drag control handles | Drag curve directly (bend tool) |
| Stroke at junctions | Requires careful path planning | Works naturally at any vertex degree |

### 9.2 vs. Sketch (Path-Based)

Sketch uses a path model similar to Illustrator but with a more modern API. The same fundamental limitations apply:
- No native T-junctions in a single path
- Boolean operations are destructive (baked into the path)
- Fill requires closed paths with correct winding

### 9.3 Advantages of Vector Networks

1. **Natural editing**: Connect anything to anything; delete anything anywhere
2. **Robust geometry**: No fragile path chains that break on modification
3. **Intuitive fills**: No winding direction concept for users
4. **Non-destructive booleans**: Original shapes remain editable
5. **Better stroke handling**: Caps and joins work at any vertex degree
6. **Simpler data model**: Graph theory is well-understood; many algorithms exist

### 9.4 Disadvantages

1. **Non-standard**: Not compatible with SVG/PostScript/PDF without conversion
2. **Conversion overhead**: Must flatten to paths for export
3. **Complexity**: Graph algorithms (cycle finding, intersection) are more complex than path traversal
4. **User learning curve**: Designers trained on paths may need time to adapt (though Figma's user studies showed most didn't notice the difference)

---

## 10. Technical Implementation Notes

### 10.1 Computational Complexity

- **Intersection detection**: O(n²) for n edges (naive); can be optimized with spatial indexing
- **Cycle finding**: O(V + E) for the CW-CCW traversal after expansion
- **Fill rendering**: O(F) where F is the number of faces (minimal cycles)

### 10.2 Numerical Stability

- Bezier intersection requires solving cubic equations; numerical precision is critical
- Degenerate cases (collinear edges, tangent curves) need special handling
- The "laser" method for parallel edges uses tessellation, introducing approximation

### 10.3 Rendering Pipeline

1. **Expand graph** (compute intersections, split edges)
2. **Find minimal cycle basis** (CW-CCW traversal)
3. **Classify regions** (inside/outside for each fill state)
4. **Tessellate curves** (convert beziers to line segments for rendering)
5. **Rasterize fills** (scan-line or GPU-based polygon filling)
6. **Render strokes** (miter/round/bevel joins at each vertex)

---

## 11. References and Sources

### Primary Sources
1. **Evan Wallace** (Figma co-founder). "Introducing Vector Networks." *Figma Design* (Medium), Feb 9, 2016.  
   https://medium.com/figma-design/introducing-vector-networks-3b877d2b864f

2. **Alex Harri**. "The Engineering behind Figma's Vector Networks." *Personal Blog*, Nov 24, 2019.  
   https://alexharri.com/blog/vector-networks

3. **Figma Developer Documentation**. "VectorNetwork."  
   https://developers.figma.com/docs/plugins/api/VectorNetwork/

4. **Figma Help Center**. "Vector Networks."  
   https://help.figma.com/hc/en-us/articles/360040450213-Vector-networks

5. **Figma Help Center**. "Boolean Operations."  
   https://help.figma.com/hc/en-us/articles/360039957534-Boolean-operations

### Academic References
6. **de Pina, J.C.** "Applications of the Minimal Cycle Basis." *Geometric Tools Documentation.*  
   https://www.geometrictools.com/Documentation/MinimalCycleBasis.pdf

### Additional Reading
7. **Arcol**. "Vector Networks: Reinventing CAD Geometry."  
   https://arcol.io/blog/reinventing-cad-with-vector-networks

8. **Paper.js**. Open-source path boolean operations library.  
   http://paperjs.org/

---

## 12. Summary

Figma's Vector Network is a fundamental rethinking of vector graphics geometry. By replacing the path (a linear chain) with a graph (arbitrary connections), it eliminates many of the pain points that have plagued vector graphics tools since 1987. The system is built on well-understood graph theory (minimal cycle basis, graph expansion) and provides a more intuitive, robust, and flexible editing experience. While it requires conversion for standard export formats, the editing experience benefits are significant enough that it has become a key differentiator for Figma in the design tool market.

---

*Report generated by agent hotaru as part of the fig-02 investigation.*
