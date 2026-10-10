# Miro Sticky Notes Engine — Research Report

**Agent:** mir-05  
**Date:** 2026-10-10  
**Scope:** Data model, rendering, text editing, clustering, drag-and-drop, real-time sync

---

## 1. Data Model

### 1.1 Core Entity: Sticky Note Item

A sticky note in Miro is a **board item** — a first-class entity on the infinite canvas. It is represented by the `StickyNoteItem` class in the Miro API client library and follows the standard board item hierarchy.

```
StickyNoteItem extends BaseStickyNoteItem
├── id: string                    // Unique identifier (e.g., "3074457345627244742")
├── type: 'sticky_note'           // Discriminator
├── boardId: string               // Parent board reference
├── data: StickyNoteData          // Content payload
│   ├── content: string           // HTML-formatted text (max ~6000 chars)
│   └── shape: 'square' | 'rectangle'
├── style: StickyNoteStyle        // Visual styling
│   ├── fillColor: FillColorEnum  // 16 predefined colors
│   ├── textAlign: 'left' | 'center' | 'right'
│   └── textAlignVertical: 'top' | 'middle' | 'bottom'
├── geometry: Geometry            // Position & dimensions
│   ├── x: number                 // Board-relative coordinates
│   ├── y: number
│   ├── width: number             // dp (density-independent pixels)
│   └── height: number
├── position: Position            // Relative to canvas_center or parent
├── tagIds: string[]              // Associated tag IDs (max 8)
├── parentId: string | null       // Parent item (e.g., frame)
├── relativeTo: 'canvas_center' | 'parent_center'
├── createdAt: Date               // ISO 8601 UTC
├── createdBy: CreatedBy          // User reference
├── modifiedAt: Date
├── modifiedBy: CreatedBy
├── links: WidgetLinks
└── metadata: ItemMetadata        // Key/value pairs (string, number, boolean, Object, Array, null)
```

### 1.2 Dimensions

| Property | Square (default) | Rectangle |
|----------|-----------------|-----------|
| Default width | 199 dp | 350 dp |
| Default height | 228 dp (includes shadow) | 228 dp (includes shadow) |

- Only one dimension needs to be set; the other is computed to preserve aspect ratio.
- Height includes the sticky note's drop shadow.
- Dimensions are in **dp** (density-independent pixels), not raw screen pixels.

### 1.3 Content Format

The `content` field accepts a **restricted HTML subset**:

**Supported tags:**
- `<p>` — paragraph
- `<a>` — hyperlink
- `<strong>`, `<b>` — bold
- `<em>`, `<i>` — italic
- `<u>` — underline
- `<s>` — strikethrough
- `<br>` — line break

**Unsupported tags** are automatically escaped and rendered as plain text literals (not interpreted as HTML). This is a security measure against XSS.

**Character limits:**
- API maximum: 6,000 characters
- Practical limit: ~3,000 symbols (depending on text size and auto-font-size setting)

### 1.4 Color System

Miro provides **16 predefined fill colors** (no custom colors):

```
gray, light_yellow, yellow, orange,
light_green, green, dark_green, cyan,
light_pink, pink, violet, red,
light_blue, blue, dark_blue, black
```

Default: `light_yellow`

These colors are "thoroughly selected to ensure the best text readability and consistency in the design of your boards."

### 1.5 Tags

Sticky notes can have up to **8 tags** each. Tags are separate board items with:
- `title` (string, max 120 chars, case-sensitive, unique per board)
- `color` (12 options: red, magenta, violet, light_green, green, dark_green, cyan, blue, dark_blue, yellow, gray, black)

Boards can have up to **100 tags** total.

### 1.6 Board Hierarchy

Sticky notes can be children of other items (e.g., frames, mind map nodes). The `parentId` and `relativeTo` properties control this nesting. The board hierarchy tree mimics the DOM of a web page.

---

## 2. Rendering Approach

### 2.1 WebGL-Based Canvas Engine

Miro uses a **WebGL-accelerated rendering engine** for its infinite canvas. The `miroapp/render-playground` repository confirms Miro's investment in WebGL experiments including:
- Simple batching
- Instancing
- Shader branching

The canvas engine:
- Acquires viewport width/height from the display device
- Supports infinite panning and zooming
- Renders all board items (shapes, text, sticky notes, connectors, etc.) in a unified pipeline

### 2.2 Sticky Note Visual Structure

A sticky note renders as:
1. **Shadow layer** — drop shadow beneath the note (included in height)
2. **Fill layer** — colored background (one of 16 colors)
3. **Text layer** — HTML-rendered content with alignment
4. **Tag indicators** — visual tags attached to the note
5. **Author label** — optional label showing who created/last edited the note

### 2.3 Coordinate System

- Board coordinates are **relative to the center of the board** (`canvas_center`)
- Items with a parent are relative to the parent's center (`parent_center`)
- The board is infinite — no fixed boundaries
- Zoom level affects rendering scale but not logical coordinates

---

## 3. Text Editing System

### 3.1 Editing Model

Text editing in sticky notes uses a **contenteditable-like approach** within the canvas:

- **Single-click** selects the sticky note
- **Double-click** (or select + start typing) enters edit mode
- Text is edited inline on the canvas (not in a separate panel)
- The editor supports the restricted HTML subset described above

### 3.2 Auto Font Size

Miro provides an **Auto font size** feature (enabled via context menu):
- Text automatically resizes to fit within the sticky note boundaries
- This is a dynamic adjustment — as the user types, the font shrinks to accommodate content
- The practical symbol limit (~3,000) depends on the font size at which text becomes unreadable

### 3.3 Text Alignment

Two independent alignment axes:
- **Horizontal** (`textAlign`): left, center (default), right
- **Vertical** (`textAlignVertical`): top, middle (default), bottom

### 3.4 Author Labels

- Display the name of the user who created the sticky note
- If another user replaces the text, the author label updates to the new editor
- Visitors (unauthenticated users) show as "visitor"
- Disabled by default; can be enabled per-sticky-note
- Cannot be enforced board-wide by admins

### 3.5 Bulk Mode

A specialized editing mode for rapid entry:
1. Open Bulk mode from Tools panel
2. Enter content for each sticky note
3. Press Enter to separate ideas
4. Click Done — all notes are created on the board at once

### 3.6 Spreadsheet Paste

- Copy cells from Google Sheets/Excel
- Paste on canvas → "Paste as sticky notes"
- Each cell becomes one sticky note
- Max: 5,000 cells (≤50 rows × 100 columns), max 6,000 characters total

---

## 4. Clustering Mechanism

### 4.1 Overview

Miro's clustering system arranges sticky notes into **container groups** based on various criteria. This is a core feature for organizing brainstorming output.

### 4.2 Clustering Methods

| Method | Description | Title Generation |
|--------|-------------|------------------|
| **By Color** | Groups notes by their fill color | Manual (user adds titles) |
| **By Tag** | Groups notes by attached tags | Automatic (tag titles); notes with multiple tags appear in multiple clusters; untagged notes go to "no tag" cluster |
| **By Author** | Groups notes by creator | Automatic (author names) |
| **By Keywords** | AI-powered semantic clustering | Automatic (suggested keywords); uncategorized notes go to "#uncategorized" |
| **By Sentiment** | AI-powered sentiment analysis | Three containers: Positive, Neutral, Negative (renamable) |
| **Create a Cluster** | Manual grouping of selected notes | User-defined |

### 4.3 Cluster Behavior

- Clusters are **movable containers** on the board
- Notes within a cluster are arranged in a **grid layout**
- Clusters can be repositioned as a unit
- **Keyword clustering** supports all Miro in-app languages and can cluster notes with text in different languages
- **Sentiment clustering** groups similar opinions; dissimilar notes typically fall into Neutral

### 4.4 AI-Powered Clustering

- **Keyword clustering**: Uses AI to identify patterns and themes across sticky notes. Suggests keyword titles for each cluster.
- **Sentiment clustering**: Classifies notes into Positive/Neutral/Negative based on content analysis.
- Both features consume AI credits (available on all plans via credit system)
- Processing happens within Miro's infrastructure (data not used for training)

### 4.5 Limitations

- Clustering is a **one-time action** — adding/removing notes from a cluster does not auto-rearrange
- No persistent "smart grid" that maintains alignment as notes are added/removed (feature request since 2023, not yet implemented)
- The Grid widget (from Shapes panel) provides a static container with snap-to-cell behavior, but is not the same as dynamic clustering

---

## 5. Drag-and-Drop Behavior

### 5.1 Creation via Drag

Sticky notes can be created by:
1. **Toolbar drag**: Drag the sticky note icon from the toolbar onto the board
2. **Click + drag**: Click the board and drag while holding left mouse button to create a sticky of desired size
3. **Keyboard shortcut**: Press `N` to create a sticky at cursor position
4. **Sticky Stack**: Drag blank stickies from a stack onto the board

### 5.2 Sticky Stack

- A stack of blank sticky notes can be placed on the board
- Users drag individual stickies from the stack onto the canvas
- Serves as a "dispenser" for rapid note creation

### 5.3 Movement and Alignment

- **Free drag**: Sticky notes can be dragged anywhere on the infinite canvas
- **Snap to grid**: When enabled, objects snap to nearest grid lines or dots
- **Smart alignment**: Alignment guides appear during drag to help align with other items
- **Multi-select alignment**: Select multiple stickies → use Align feature to arrange in row/column
- **Quick Arrange**: Automatically arranges selected stickies into a grid layout

### 5.4 Context Menu Operations

Right-clicking a sticky note provides:
- Change shape (square ↔ rectangle)
- Change color (16 options)
- Auto font size toggle
- Align options
- Add/remove tags
- Delete
- Cluster objects

### 5.5 Selection

- **Single click**: Select one sticky
- **Shift/Ctrl + click**: Multi-select
- **Drag selection field**: Marquee selection across multiple stickies
- Selected stickies can be bulk-modified (size, color, tags)

---

## 6. Real-Time Sync Strategy

### 6.1 Architecture

Miro uses a **server-centric real-time collaboration architecture**:

```
Client A ←──WebSocket──→ Server ←──WebSocket──→ Client B
                         ↓
                   Persistence Layer
                   (async write)
```

- **WebSocket** is the primary transport for real-time updates
- The server is the **single source of truth** for board state
- Changes are broadcast to all connected clients on the same board
- Late joiners receive full state replay on connection

### 6.2 Web SDK Real-Time Events

The Web SDK provides `miro.board.events` for real-time communication:

```javascript
// Broadcast event to all users on the board
await miro.board.events.broadcast('message', 'hello');

// Listen for events
miro.board.events.on('message', async (message) => {
  // handle event
});
```

Events propagate across:
- Headless (main iframe)
- Panel
- Modal

### 6.3 Item-Level Sync

Individual board items support a `sync()` method:

```javascript
// Update sticky note properties
stickyNote.content = 'Updated text';
stickyNote.style.fillColor = 'light_blue';
await stickyNote.sync(); // Pushes changes to server → broadcasts to all clients
```

The `sync()` method:
- Pushes local changes to the server
- Server broadcasts changes to all other connected clients
- Other clients receive updated item state
- Requires `boards:write` scope

### 6.4 Collaboration Session

The `miro.board.collaboration` namespace provides:
- `sessionStart()`: Initialize collaborative session
- `getSessions()`: List active sessions
- `zoomTo()`: Zoom to specific items
- `on()/off()`: Subscribe to collaboration events

### 6.5 Conflict Resolution

Miro uses **server-centric Operational Transformation (OT)-like sequencing**:
- Operations are sent to the server
- Server sequences and transforms concurrent operations
- Version-based: each operation increments the item version
- Conflicting operations are resolved by the server (last-writer-wins or transformation)
- Per-user undo: maintains per-user operation stacks

### 6.6 REST API vs Real-Time

**Important distinction**: REST API updates are **NOT reflected in real-time** on the board. Users must refresh the board to see REST API changes. This applies to:
- Tag attach/detach via REST
- Tag updates/deletes via REST
- Any item CRUD via REST API

The **Web SDK** (`sync()` method) is required for real-time updates.

### 6.7 Presence and Cursors

- User cursors are broadcast in real-time (ephemeral, not persisted)
- Cursor updates are fire-and-forget (no persistence, no acknowledgment)
- Throttled to ~30fps for cursor movement
- Author labels show who created/last edited a sticky

### 6.8 Offline and Async

- Boards support **asynchronous collaboration** — users can edit at different times
- Changes are persisted and visible on next board load
- Board history tracks all modifications
- Undo/redo is per-user (not global)

---

## 7. API Summary

### 7.1 REST API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/v2/boards/{board_id}/sticky_notes` | Create sticky note |
| GET | `/v2/boards/{board_id}/sticky_notes/{item_id}` | Get sticky note |
| PATCH | `/v2/boards/{board_id}/sticky_notes/{item_id}` | Update sticky note |
| DELETE | `/v2/boards/{board_id}/sticky_notes/{item_id}` | Delete sticky note |

### 7.2 Web SDK Methods

```javascript
// Create
const sticky = await miro.board.createStickyNote({
  content: '<p>Hello</p>',
  style: { fillColor: 'light_yellow', textAlign: 'center', textAlignVertical: 'middle' },
  shape: 'square',
  tagIds: [tag.id],
  position: { x: 0, y: 0 }
});

// Update
sticky.content = 'Updated';
await sticky.sync();

// Tags
await sticky.attachTag(tagId);
await sticky.removeTag(tagId);
const tags = await sticky.getAllTags();

// Delete
await sticky.delete();
```

### 7.3 Rate Limits

| Operation | Level |
|-----------|-------|
| Create sticky note | Level 2 |
| Update sticky note | Level 2 |
| Delete sticky note | Level 3 |
| Attach tag | Level 1 |
| Get tags | Level 1 |

---

## 8. Key Design Decisions

1. **Restricted HTML, not rich text**: Security-first approach — only whitelisted tags, everything else escaped
2. **16 fixed colors**: Curated palette for readability and visual consistency; no custom colors
3. **Server-centric sync**: Single source of truth enables reliable conflict resolution
4. **Web SDK for real-time, REST for bulk**: Clear separation — REST is not real-time, Web SDK is
5. **AI clustering as a service**: Consumes credits, runs server-side, supports multilingual input
6. **One-time clustering**: Clusters are snapshots, not live views — no auto-rearrange on modification
7. **Density-independent pixels**: Ensures consistent sizing across display densities
8. **Parent-child hierarchy**: Sticky notes can nest inside frames, mind maps, etc.

---

## 9. References

| Source | URL |
|--------|-----|
| Miro Developer Platform — Sticky Note Web SDK | https://developers.miro.com/docs/websdk-reference-sticky-note |
| Miro Developer Platform — Sticky Note REST API | https://developers.miro.com/reference/sticky-note-items |
| Miro Developer Platform — Sticky Note Overview | https://developers.miro.com/docs/stickynote-1 |
| Miro Help Center — Sticky Notes | https://help.miro.com/hc/en-us/articles/360017572054-Sticky-notes |
| Miro Help Center — Clustering | https://help.miro.com/hc/en-us/articles/4409706795410-Clustering |
| Miro Developer Platform — Tags | https://developers.miro.com/docs/websdk-reference-tag |
| Miro Developer Platform — Realtime Events | https://developers.miro.com/docs/websdk-reference-events |
| Miro Developer Platform — Board | https://developers.miro.com/docs/websdk-reference-board |
| Miro API Client (Node.js) — StickyNoteItem | https://miroapp.github.io/api-clients/node/classes/index.StickyNoteItem.html |
| Miro render-playground (WebGL experiments) | https://github.com/miroapp/render-playground |
| Miro REST API OpenAPI Spec | https://raw.githubusercontent.com/api-evangelist/miro/refs/heads/main/openapi/miro-sticky-note-items-api-openapi.yml |
| Miro Community — Clustering by tag/color announcement | https://community.miro.com/product-news-31/new-cluster-sticky-notes-by-tag-or-color-9438 |
| Miro — Online Sticky Notes with AI | https://miro.com/online-sticky-notes |
| Miro — Whiteboard collaboration features | https://miro.com/whiteboard/ |
| System Design: Real-Time Collaborative Whiteboard | https://www.techinterview.org/post/3233462792/system-design-collaborative-whiteboard |

---

## 10. Open Questions / Unverified

- **Exact OT algorithm**: Miro's specific OT implementation is not publicly documented. The general pattern (server sequencing, version vectors) is inferred from system design resources and observed behavior.
- **CRDT vs OT**: Some sources suggest Miro may use CRDT-inspired approaches for certain data types. Unconfirmed.
- **Rendering pipeline details**: The exact WebGL shader pipeline, batching strategy, and culling algorithms are proprietary.
- **Clustering algorithm**: The specific AI/ML models used for keyword and sentiment clustering are not disclosed.
- **Offline support**: The extent of offline editing and reconnection sync is not fully documented.
- **WebSocket protocol**: The exact message format and framing for real-time events is not public.

---

*Report compiled from public documentation, API references, help center articles, and community resources. Internal implementation details are inferred where direct sources are unavailable.*
