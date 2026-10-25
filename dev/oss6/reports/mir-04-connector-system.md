# Miro Connector/Arrow System — Research Report

**Agent:** mir-04  
**Date:** 2026-10-10  
**Scope:** Miro's Connector (formerly "Line") system — data model, routing, attachment, styling, and performance

---

## 1. Overview

Miro's **Connector** system (renamed from "Lines" in REST API v2) provides the visual glue that links board items into diagrams, flowcharts, mind maps, and org charts. A connector is a line that connects exactly two board items via a **start item** and an **end item**. Connectors support three path shapes (straight, elbowed, curved), rich styling (stroke caps, colors, widths, captions), and dynamic attachment that follows shape movement.

Connectors are a first-class board item type with full CRUD support in both the **REST API v2** and the **Web SDK**.

---

## 2. Connector Data Model

### 2.1 REST API v2 Representation

A connector is a board item with `type: "connector"`. The canonical JSON structure:

```json
{
  "id": "3458764517517818001",
  "type": "connector",
  "startItem": {
    "id": "3458764517517818000",
    "snapTo": "auto"
  },
  "endItem": {
    "id": "3458764517517818002",
    "snapTo": "auto"
  },
  "shape": "elbowed",
  "captions": [
    {
      "content": "label text",
      "position": 0.5,
      "textAlignVertical": "bottom"
    }
  ],
  "style": {
    "color": "#1a1a1a",
    "endStrokeCap": "stealth",
    "fontSize": "14",
    "startStrokeCap": "none",
    "strokeColor": "#000000",
    "strokeStyle": "normal",
    "strokeWidth": "1.0",
    "textOrientation": "aligned"
  },
  "createdBy": { "id": "..." },
  "modifiedBy": { "id": "..." },
  "createdAt": "2026-01-01T00:00:00Z",
  "modifiedAt": "2026-01-01T00:00:00Z"
}
```

### 2.2 Key Fields

| Field | Type | Description |
|-------|------|-------------|
| `id` | string | Unique connector identifier |
| `type` | string | Always `"connector"` |
| `startItem` | Endpoint | The item the connector starts from |
| `endItem` | Endpoint | The item the connector ends at |
| `shape` | string | `"straight"` \| `"elbowed"` \| `"curved"` (default: `curved`) |
| `captions` | Caption[] | Text labels on the connector (max 20) |
| `style` | ConnectorStyle | Visual styling (see §5) |

### 2.3 Endpoint Structure

Each endpoint (`startItem` / `endItem`) contains:

```json
{
  "id": "3458764511234567890",
  "snapTo": "auto"
}
```

Or with explicit position:

```json
{
  "id": "3458764511234567890",
  "position": { "x": 1.0, "y": 0.5 }
}
```

**Constraints:**
- `snapTo` and `position` are **mutually exclusive** — you cannot specify both.
- If neither is provided, `snapTo: "auto"` is used by default.
- Frames are **not supported** as connector attachment targets.
- Loose (both ends disconnected) and dangling (one end disconnected) connectors **cannot** be created programmatically.

### 2.4 Web SDK Representation

In the Web SDK, connectors are created via `miro.board.createConnector()`:

```js
const connector = await miro.board.createConnector({
  shape: 'elbowed',
  style: {
    startStrokeCap: 'diamond',
    endStrokeCap: 'stealth',
    strokeStyle: 'dashed',
    strokeColor: '#ff00ff',
    strokeWidth: 2,
  },
  start: {
    item: start.id,
    position: { x: 1.0, y: 0.5 },  // right-middle
  },
  end: {
    item: end.id,
    snapTo: 'right',
  },
  captions: [{
    content: 'This connector links a start and an end shape.',
    position: 0.5,
    textAlignVertical: 'bottom',
  }],
});
```

### 2.5 REST API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| `POST` | `/v2/boards/{board_id}/connectors` | Create a connector |
| `GET` | `/v2/boards/{board_id}/connectors` | List all connectors on a board |
| `GET` | `/v2/boards/{board_id}/connectors/{connector_id}` | Get a specific connector |
| `PATCH` | `/v2/boards/{board_id}/connectors/{connector_id}` | Update a connector |
| `DELETE` | `/v2/boards/{board_id}/connectors/{connector_id}` | Delete a connector |

**Rate limiting:** Level 2 (~20 requests/second).  
**Required scope:** `boards:write` for create/update/delete; `boards:read` for reads.

---

## 3. Path Routing Algorithm

### 3.1 Connector Shapes

Miro supports three path shapes:

| Shape | Description | Use Case |
|-------|-------------|----------|
| `straight` | Completely straight line between endpoints | Simple relationships |
| `elbowed` | Orthogonal routing — bends at 90° angles | Flowcharts, process diagrams |
| `curved` | Smooth Bézier curves (default) | Mind maps, organic diagrams |

### 3.2 Orthogonal (Elbowed) Routing

The elbowed shape uses **orthogonal connector routing** — the path consists of horizontal and vertical segments joined by right-angle turns. This is a well-studied problem in graph drawing:

- The algorithm computes an **object-avoiding orthogonal path** that minimizes a monotonic function of connector length and number of bends (Wybrow, Marriott & Stuckey, 2009).
- The route is computed efficiently enough to **reroute connectors in real-time during interaction** (e.g., when a user drags a shape).
- The path avoids crossing through other board items where possible.

### 3.3 Curved Routing

The curved shape uses smooth Bézier curves between the start and end points. The curve control points are computed based on the relative positions of the two endpoints and their attachment sides.

### 3.4 Straight Routing

A single straight line segment from start point to end point. No intermediate routing.

### 3.5 Dynamic Re-routing

When `snapTo: "auto"` is used (the default), the connector's attachment points **dynamically update** based on the relative positions of the connected items. As a user drags a shape across the board, the connector re-routes to maintain the shortest/most sensible path.

When an explicit `snapTo` (top/right/bottom/left) or `position` is specified, the attachment point is **fixed to that side/position** on the shape, but the path still re-routes as the shape moves.

### 3.6 Center-to-Center Connection

In the Miro UI, dragging a connector to the body of a shape (indicated by a blue outline) creates a **center-to-center connection**. This mode finds the shortest path between the connected objects and is the recommended approach for clean auto-routing.

---

## 4. Shape Attachment Mechanism

### 4.1 Attachment Points

Connectors attach to shapes at **terminal points** located on the border of the connected item. There are two ways to define the attachment:

#### snapTo (Predefined Positions)

| snapTo value | Position | Equivalent position |
|-------------|----------|-------------------|
| `"top"` | Top center | `{x: 0.5, y: 0.0}` |
| `"left"` | Left center | `{x: 0.0, y: 0.5}` |
| `"bottom"` | Bottom center | `{x: 0.5, y: 1.0}` |
| `"right"` | Right center | `{x: 1.0, y: 0.5}` |
| `"auto"` | Dynamic | `undefined` (computed at render time) |

#### position (Custom Coordinates)

The `position` object specifies a point on the shape's border using normalized coordinates:
- `x: 0.0` = left edge, `x: 0.5` = horizontal center, `x: 1.0` = right edge
- `y: 0.0` = top edge, `y: 0.5` = vertical center, `y: 1.0` = bottom edge

### 4.2 Connector Following Shape Movement

When a connected shape is moved:
1. The connector's terminal point **stays attached** to the same side/position on the shape.
2. The path is **recomputed** based on the new positions of both endpoints.
3. With `snapTo: "auto"`, the attachment side may **change dynamically** to maintain the optimal route.
4. With explicit `snapTo` or `position`, the attachment side is **preserved** but the path geometry updates.

### 4.3 Automatic Removal

If either the start item or end item is **deleted**, the connector is **automatically removed** as well, since it loses a terminal point.

### 4.4 Connector List (Accessibility)

Miro provides a connector list for keyboard navigation and assistive technologies:
- **Shortcut:** `Cmd + .` (macOS) or `Ctrl + .` (Windows)
- **Categories:** Incoming, Outgoing, Circular (self-connecting), Bi-directional

### 4.5 Multiple Connectors Between Same Shapes

Miro supports **multiple connectors** between the same pair of shapes. Each connector is an independent item with its own ID, style, and path. This is commonly used for:
- Showing different relationship types between the same nodes
- Creating parallel edges in flowcharts
- Bi-directional relationships (one connector each direction)

There is no documented hard limit on the number of connectors between two items, though performance degrades with total board complexity (see §6).

---

## 5. Styling System

### 5.1 Style Properties

| Property | Type | Default | Description |
|----------|------|---------|-------------|
| `strokeColor` | string (hex) | `"#000000"` | Line color |
| `strokeWidth` | number (1–24) | `1.0` | Line thickness in dp |
| `strokeStyle` | string | `"normal"` | `"normal"` \| `"dashed"` \| `"dotted"` |
| `startStrokeCap` | string | `"none"` | Decoration at start point |
| `endStrokeCap` | string | `"stealth"` | Decoration at end point |
| `color` | string (hex) | `"#1a1a1a"` | Caption text color |
| `fontSize` | string (10–288) | `"14"` | Caption font size in dp |
| `textOrientation` | string | `"aligned"` | `"aligned"` \| `"horizontal"` |

### 5.2 Stroke Cap (Arrowhead) Types

Stroke caps are the decorative shapes at the start and end of a connector. Available values:

| Cap Value | Description |
|-----------|-------------|
| `none` | No decoration |
| `stealth` | Arrow shape (default for end) |
| `rounded_stealth` | Rounded stealth arrow |
| `arrow` | Standard arrow |
| `triangle` | Open triangle |
| `filled_triangle` | Filled triangle |
| `diamond` | Open diamond |
| `filled_diamond` | Filled diamond |
| `oval` | Open oval/circle |
| `filled_oval` | Filled oval/circle |
| `erd_one` | ERD: one (single line) |
| `erd_many` | ERD: many (crow's foot) |
| `erd_only_one` | ERD: only one |
| `erd_zero_or_one` | ERD: zero or one |
| `erd_one_or_many` | ERD: one or many |
| `erd_zero_or_many` | ERD: zero or many |

The ERD (Entity-Relationship Diagram) caps support crow's-foot notation for cardinality.

### 5.3 Captions

Connectors support up to **20 captions** each. A caption has:

```json
{
  "content": "label text (supports inline HTML)",
  "position": 0.5,
  "textAlignVertical": "bottom"
}
```

- `position`: 0.0–1.0 (percentage along the connector path; 0.5 = middle)
- `textAlignVertical`: `"top"` \| `"middle"` \| `"bottom"` (vertical alignment relative to the line)
- `content`: Supports inline HTML tags for rich text

### 5.4 Text Orientation

- `"aligned"`: Text follows the angle of the connector line at the caption position
- `"horizontal"`: Text is always horizontal regardless of line angle

---

## 6. Performance Considerations

### 6.1 Board-Level Limits

| Metric | Value |
|--------|-------|
| Maximum objects per board | 100,000 |
| Performance degradation starts at | ~1,000 objects |
| Recommended object count | Below 5,000 |

### 6.2 Connector-Specific Performance

- **Rendering:** Miro uses **WebAssembly** for board rendering. Connectors are rendered as vector paths and are generally lightweight compared to images or complex widgets.
- **Re-routing:** Orthogonal routing is computed efficiently enough for real-time interaction. The algorithm from Wybrow et al. (2009) is designed for interactive re-routing during shape movement.
- **Heavy objects:** High-resolution images, PDFs, and pen drawings (vector graphics) are the primary performance bottlenecks — not connectors per se.

### 6.3 API Performance

- **Rate limiting:** Level 2 (~20 req/sec) for connector endpoints.
- **Pagination:** Connector list endpoints use cursor-based pagination (same as items).
- **Bulk operations:** No bulk connector create/delete endpoint exists; each connector requires an individual API call.
- **Credit model:** 100,000 credits/minute/user/application (global), with each method assigned one of four weight levels.

### 6.4 Best Practices for Large Diagrams

1. **Use `snapTo: "auto"`** for dynamic re-routing that avoids manual adjustment.
2. **Keep total board objects below 5,000** for optimal performance.
3. **Split large boards** into multiple smaller boards when possible.
4. **Use frames and layers** to organize and hide sections of large diagrams.
5. **Avoid excessive connectors** between the same pair of shapes when a single styled connector would suffice.
6. **Use the Web SDK** for client-side operations to avoid API rate limits during bulk creation.

### 6.5 Real-Time Collaboration

Miro's real-time collaboration engine supports **thousands of diagram elements** and large groups of users simultaneously. Connector updates (creation, movement, re-routing) are synced in real-time via WebSockets.

---

## 7. v1 → v2 Migration Notes

| v1 (Lines) | v2 (Connectors) |
|-------------|-----------------|
| `type: "line"` | `type: "connector"` |
| `style.lineType` | `shape` (straight/elbowed/curved) |
| `style.lineStartType` | `style.startStrokeCap` |
| `style.lineEndType` | `style.endStrokeCap` |
| No captions | Captions supported |
| No explicit attachment point | `snapTo` or `position` |
| No GET all connectors endpoint | Full CRUD support |
| Free-form lines supported | Free-form lines NOT supported |

---

## 8. Workarounds and Limitations

### 8.1 Connecting to a Random Board Point

Connectors **must** connect two items. To connect an item to a random board location:
1. Create a tiny shape (e.g., 5×5 px) at the target location.
2. Make it transparent or nearly invisible.
3. Use that shape as the connector endpoint.

### 8.2 Loose/Dangling Connectors

Not supported programmatically. Both endpoints must be attached to existing items.

### 8.3 Frames as Endpoints

Frames are **not supported** as connector attachment targets (as of the latest API version).

### 8.4 Overriding Auto-Routing

Users report that Miro's auto-routing can sometimes produce suboptimal paths. Workarounds:
- Use explicit `snapTo` to force attachment to a specific side.
- Use `Ctrl/Cmd` while dragging to disable snapping to other objects.
- Use `Shift` while drawing to constrain to horizontal/vertical/diagonal.

---

## 9. References and Sources

### Official Documentation
- [Miro Developer Platform — Connector (Web SDK Reference)](https://developers.miro.com/docs/websdk-reference-connector)
- [Miro Developer Platform — Connector Introduction](https://developers.miro.com/docs/connector_intro)
- [Miro Developer Platform — Work with Connectors (REST API)](https://developers.miro.com/docs/work-with-connectors)
- [Miro Developer Platform — REST API Reference Guide](https://developers.miro.com/docs/rest-api-reference-guide)
- [Miro Developer Platform — REST API Comparison Guide](https://developers.miro.com/docs/rest-api-comparison-guide)
- [Miro Developer Platform — Update Connector (OpenAPI)](https://developers.miro.com/reference/update-connector-1)
- [Miro Help Center — Board Performance and Loading Issues](https://help.miro.com/hc/en-us/articles/360013588560-Board-performance-and-loading-issues)
- [Miro Help Center — Connection Lines](https://help.miro.com/hc/en-us/articles/4403634496402-Miro-for-mapping-diagramming)

### Academic References
- Wybrow, M., Marriott, K., & Stuckey, P.J. (2009). *Orthogonal Connector Routing.* International Symposium on Graph Drawing. [Semantic Scholar](https://www.semanticscholar.org/paper/Orthogonal-Connector-Routing-Wybrow-Marriott/9f606a3b611e6ab7c2bcd4c1f79fb8585dda8be2)
- Gutwenger, C., Rüegg, U., Spönemann, M., Hanxleden, R.V., & Mutzel, P. *Orthogonal Hyperedge Routing.*

### Community and Ecosystem
- [Miro Community — Connection Lines Discussion](https://community.miro.com/ask-the-community-45/has-something-changed-with-the-way-connection-lines-work-13586)
- [Miro Community — Adding Connection Points](https://community.miro.com/ask-the-community-45/adding-new-connection-points-to-a-shape-6358)
- [Miro PlantUML Sample App (GitHub)](https://github.com/miroapp/miro-plantuml)
- [Miro OpenAPI Spec (GitHub Gist)](https://gist.github.com/chad-atexpedient/e97ea4b869815216f6d53bd5be0c0ad4)
- [Miro MCP Server — Connector Handling](https://contextbolt.com/blog/miro-mcp)
- [Composio Miro Toolkit — Connector Definition](https://docs.composio.projects/software/toolkits/miro)

---

## 10. Summary

Miro's connector system is a mature, well-architected diagramming primitive with:

- **Flexible data model** supporting three path shapes, rich styling, and text captions
- **Dynamic attachment** via `snapTo` (auto/top/right/bottom/left) or explicit `position` coordinates
- **Real-time re-routing** that follows shape movement using orthogonal/curved/straight algorithms
- **Comprehensive styling** with 16+ stroke cap types (including ERD notation), stroke styles, and caption formatting
- **Full CRUD API** with cursor pagination and standard rate limiting
- **Good performance** for typical diagram sizes, with degradation only at very large board scales (1,000+ objects)

The system's main limitations are the inability to create loose/dangling connectors programmatically, lack of frame endpoints, and no bulk connector operations. These are partially mitigated by workarounds (tiny invisible shapes for endpoints, individual API calls for bulk operations).
