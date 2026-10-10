# Notion Table View Rendering — Investigation Report

**Agent:** not-04  
**Date:** 2026-10-10  
**Scope:** Notion's Table view rendering architecture, virtualization, cell editing, column operations, real-time updates, and performance characteristics.

---

## Executive Summary

Notion's Table view is a hybrid rendering system that combines a block-based document model with a virtualized grid renderer. Rather than using a traditional HTML `<table>` element, Notion renders each row as a block-based "page" with cells mapped to database properties. The system uses cursor-based pagination on the backend and windowing/virtualization on the frontend to handle large datasets. Real-time collaboration is achieved through WebSocket-based synchronization with conflict resolution.

---

## 1. Rendering Approach

### 1.1 Block-Based Document Model

Notion's fundamental architecture is **block-based**. Every piece of content — paragraphs, headings, images, table rows — is a "block" stored in a sharded PostgreSQL database. A database in Notion is essentially a collection of page blocks, where each page has properties (columns).

**Key characteristics:**
- Each table row is a **page block** with associated property values
- The table view is a **visual projection** of the underlying block data
- Notion built a **custom contenteditable codebase** rather than using libraries like Tiptap or Slate, giving full control over independent block rendering
- Blocks are independent contenteditable DOM nodes

### 1.2 DOM Structure (Hybrid Approach)

Notion uses a **DOM-based hybrid rendering** approach, not pure canvas:

- **Rows** are rendered as DOM elements (divs with flexbox/grid layout), not `<table>` elements
- **Cells** within rows are individual DOM nodes mapped to property types
- The table container uses a **virtualized list** pattern where only visible rows are mounted in the DOM
- Each cell renders based on its property type (text, number, select, date, relation, rollup, etc.)

**Evidence from reverse engineering:**
- Notion's DOM contains block-level elements with `data-block-id` attributes
- Table rows are rendered as `div` elements with role="row" or similar ARIA attributes
- The editor uses `contenteditable` for text input within cells
- CSS Grid or Flexbox is used for column layout rather than native table layout

### 1.3 Why Not Canvas?

Notion likely chose DOM over canvas for:
- **Accessibility**: Screen readers can navigate block-based content
- **Text editing**: Native `contenteditable` support for rich text editing
- **Copy/paste**: Native clipboard operations
- **SEO/content extraction**: Text content is in the DOM
- **Block drag-and-drop**: Notion's block-based drag system works with DOM elements

---

## 2. Virtualization Strategy

### 2.1 Backend Pagination (Cursor-Based)

Notion's API uses **cursor-based pagination** for database queries:

```
POST /v1/databases/{database_id}/query
{
  "page_size": 100,
  "start_cursor": "...",
  "filter": {...},
  "sorts": [...]
}
```

**Key parameters:**
- `page_size`: Number of results per request (default ~100)
- `start_cursor`: Opaque cursor for pagination position
- `has_more` + `next_cursor`: Indicates more data available

This means Notion **never loads an entire large database at once** — it fetches pages of ~100 rows as needed.

### 2.2 Frontend Windowing/Virtualization

The frontend implements **row virtualization** (also called "windowing"):

- Only rows visible in the viewport (plus a small overscan buffer) are rendered in the DOM
- As the user scrolls, new rows are fetched and rendered, while off-screen rows are unmounted
- A spacer element maintains the correct scroll height for the full dataset
- Row heights are measured dynamically (variable height support)

**Evidence:**
- Notion 2.16 release (April 2022) specifically mentions "Large databases load 2.5× faster" — the server no longer loads the entire database at once
- The release notes state this improvement is "even more noticeable on databases with over 1,000 rows"
- Community reports confirm smooth scrolling with thousands of rows when the database is well-structured

### 2.3 Data Loading Flow

```
1. User opens table view
   ↓
2. Frontend requests first page (~100 rows) via API
   ↓
3. Render visible rows in viewport
   ↓
4. User scrolls → detect rows needed
   ↓
5. Fetch next page via cursor pagination
   ↓
6. Append to data store, render new rows
   ↓
7. Unmount off-screen rows (virtualization)
```

---

## 3. Cell System

### 3.1 Cell Rendering

Each cell in a Notion table is a **property value renderer** that adapts to the property type:

| Property Type | Rendering Approach |
|---|---|
| Title | `contenteditable` text input |
| Text | `contenteditable` rich text |
| Number | Input with number formatting |
| Select | Dropdown/picker with color |
| Multi-select | Tag picker with colors |
| Date | Date picker |
| Checkbox | Toggle checkbox |
| URL | Link with preview |
| Email | Mailto link |
| Phone | Tel link |
| Relation | Linked page reference |
| Rollup | Computed value display |
| Formula | Computed expression |
| Created time | Read-only timestamp |
| Last edited | Read-only timestamp |

### 3.2 Cell Editing

Notion uses a **custom contenteditable implementation** for cell editing:

- **Text cells**: `contenteditable` div with rich text support (bold, italic, links, mentions)
- **Property-specific editors**: Custom pickers for select, date, relation, etc.
- **Selection model**: Custom selection handling for block-level operations
- **Keyboard navigation**: Arrow keys move between cells, Enter edits, Tab moves right
- **Slash commands**: `/` triggers block type menu within cells

**Key implementation details:**
- Notion built their own contenteditable layer rather than using ProseMirror or Slate directly
- Each block is an independent contenteditable DOM node
- The editor handles complex cases like nested blocks, drag handles, and block transformations
- Cell editing is **inline** — clicking a cell activates the editor in place

### 3.3 Cell State Management

- Cell values are stored as **property values** on the page block
- Edits are debounced and synced to the backend
- Optimistic UI updates show changes immediately before server confirmation
- Conflict resolution handles concurrent edits from multiple users

---

## 4. Column Operations

### 4.1 Column Resizing

- **Interaction**: Hover over column header edge → drag to resize
- **Implementation**: CSS Grid or Flexbox column widths stored as pixel values
- **Persistence**: Column widths are saved to the view configuration
- **Behavior**: 
  - Minimum width enforced (content-based or fixed)
  - Maximum width may be set
  - "Wrap text" option affects cell content flow
  - Resizing is smooth with immediate visual feedback

### 4.2 Column Reordering

- **Interaction**: Click and hold column heading → drag left/right
- **Implementation**: Drag-and-drop with visual indicator showing drop position
- **Persistence**: Column order is saved to the view configuration
- **Behavior**:
  - Title column is typically fixed (cannot be reordered)
  - Other columns can be freely reordered
  - Drag shows a ghost/preview of the column being moved

### 4.3 Column Types and Schema

- Column types are defined at the database level (schema)
- Adding a column creates a new property on the database
- Column type can be changed (with data conversion where possible)
- Column deletion removes the property (with confirmation)

---

## 5. Real-Time Updates

### 5.1 WebSocket-Based Synchronization

Notion uses **WebSocket connections** for real-time collaboration:

- Persistent WebSocket connection replaces polling
- Edits, comments, and suggestions appear in real-time
- Multiple users can edit the same block simultaneously
- Conflict resolution ensures deterministic merging without data loss

### 5.2 Update Propagation

```
User A edits cell → 
  Client sends operation via WebSocket →
    Server applies operation to block →
      Server broadcasts update to all connected clients →
        Clients update local state and re-render affected cells
```

### 5.3 Conflict Resolution

Notion uses **Operational Transformation (OT)** or **CRDT-like** algorithms:
- Concurrent edits are transformed to be applicable regardless of order
- The system ensures all clients converge to the same state
- No manual conflict resolution prompts for most edits
- Last-write-wins for simple text, structural merge for complex changes

### 5.4 Table-Specific Real-Time Behavior

- Cell edits appear instantly for all viewers
- Row additions/removals are reflected immediately
- Property changes (rename, type change) propagate to all views
- Relation and rollup updates cascade in real-time
- Presence indicators show who's viewing/editing

---

## 6. Performance with Thousands of Rows

### 6.1 Performance Characteristics

| Database Size | Performance | Notes |
|---|---|---|
| < 1,000 rows | Excellent | Smooth scrolling, fast interactions |
| 1,000–10,000 rows | Good | Noticeable but manageable with virtualization |
| 10,000–50,000 rows | Degraded | Lag possible, especially with many properties |
| 50,000+ rows | Poor | Significant performance issues reported |

### 6.2 Performance Bottlenecks

1. **Property count**: More properties = more cells to render per row = slower
2. **Relation/Rollup chains**: Computed properties require resolution on load
3. **Complex formulas**: Formula properties add computation overhead
4. **Inline databases**: Multiple inline databases on one page compound issues
5. **Large page content**: Rows with heavy content slow rendering

### 6.3 Optimization Techniques Used

- **Virtualization**: Only visible rows in DOM
- **Pagination**: Backend fetches data in chunks
- **Lazy loading**: Cell content loaded on demand
- **Memoization**: React.memo or similar for cell components
- **Debounced sync**: Edits batched before server sync
- **Optimistic UI**: Immediate feedback without waiting for server

### 6.4 User-Reported Issues

- Databases with 5,000+ rows and 30+ properties can feel sluggish
- Gallery view is slower than table view for large databases
- Initial load time increases with database size
- Scrolling can stutter with complex cell types
- Relation-heavy databases are particularly slow

---

## 7. Interaction Model

### 7.1 Keyboard Navigation

| Key | Action |
|---|---|
| Arrow keys | Move between cells |
| Enter | Edit cell / Confirm edit |
| Tab | Move to next cell |
| Shift+Tab | Move to previous cell |
| Escape | Cancel edit / Close menu |
| Ctrl/Cmd+A | Select all (within cell) |
| Ctrl/Cmd+C/X/V | Copy/Cut/Paste |
| Space | Toggle checkbox |
| / | Open block type menu |

### 7.2 Mouse/Touch Interactions

- **Single click**: Select cell
- **Double click**: Edit cell (for some property types)
- **Right click**: Context menu
- **Drag column header**: Reorder column
- **Drag column edge**: Resize column
- **Drag row handle**: Reorder row (in some views)
- **Hover**: Reveal cell actions (duplicate, delete, etc.)

### 7.3 Selection Model

- **Cell selection**: Single cell, range of cells
- **Row selection**: Click row number/handle
- **Column selection**: Click column header
- **Block selection**: For drag-and-drop operations
- **Text selection**: Within contenteditable cells

---

## 8. Architecture Summary

```
┌─────────────────────────────────────────────────────┐
│                    Frontend (React)                  │
│  ┌─────────────┐  ┌──────────────┐  ┌────────────┐ │
│  │ Table View  │  │ Virtualized  │  │ Cell       │ │
│  │ Component   │──│ List         │──│ Renderers  │ │
│  └─────────────┘  └──────────────┘  └────────────┘ │
│         │                │                  │       │
│  ┌─────────────┐  ┌──────────────┐  ┌────────────┐ │
│  │ WebSocket   │  │ Data Store   │  │ Content    │ │
│  │ Client      │  │ (Blocks)    │  │ Editable   │ │
│  └─────────────┘  └──────────────┘  └────────────┘ │
└─────────────────────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────┐
│                    Backend                           │
│  ┌─────────────┐  ┌──────────────┐  ┌────────────┐ │
│  │ API Server  │  │ WebSocket    │  │ PostgreSQL │ │
│  │ (REST)      │  │ Server       │  │ (Sharded)  │ │
│  └─────────────┘  └──────────────┘  └────────────┘ │
└─────────────────────────────────────────────────────┘
```

---

## 9. Key Findings

1. **Notion does NOT use canvas rendering** for tables — it uses DOM-based rendering with virtualization
2. **Virtualization is critical** — only visible rows are mounted in the DOM
3. **Backend pagination** prevents loading entire databases at once
4. **Custom contenteditable** provides rich text editing in cells
5. **WebSocket-based real-time sync** enables collaborative editing
6. **Performance degrades around 10,000 rows** especially with many properties
7. **Notion 2.16 (April 2022)** was a major milestone for large database performance
8. **Block-based architecture** means each row is a page, not a simple table row

---

## 10. References & Sources

### Official Notion Sources
- [Notion Help: Table view databases](https://www.notion.com/help/tables)
- [Notion Help: Optimize database load times & performance](https://www.notion.com/help/optimize-database-load-times-and-performance)
- [Notion Blog: The data model behind Notion's flexibility](https://www.notion.com/blog/data-model-behind-notion)
- [Notion Releases: 2.16 faster databases (April 2022)](https://www.notion.com/releases/2022-04-14)
- [Notion API: Post database query](https://developers.notion.com/reference/post-database-query)
- [Notion API: Query a data source](https://developers.notion.com/reference/query-a-data-source)

### Technical Analysis
- [3perf: Case study — Analyzing Notion app performance](https://3perf.com/blog/notion/)
- [TechAhead: The Tech Stack Behind Notion](https://www.techaheadcorp.com/blog/tech-stack-powering-notion-block-based-editor/)
- [Frontend System Design: Build a High-Performance Data Explorer (Like Notion Tables)](https://medium.com/@rahul.dinkar/frontend-system-design-build-a-high-performance-data-explorer-like-notion-tables-3e60fbf1326e)

### Community Reports
- [Reddit: Slow Notion databases](https://www.reddit.com/r/Notion/comments/1ddjmvi/slow_notion_databases_make_me_want_to_scream_here/)
- [Fabric: Why Notion is slow](https://fabric.so/blog/why-notion-is-slow)
- [Sparkco: Optimizing Notion Databases for Large Datasets](https://sparkco.ai/blog/optimizing-notion-databases-for-large-datasets-in-2025)

### Related Technologies
- [dev.to: Rendering Massive Tables at Lightning Speed — Virtualization](https://dev.to/lalitkhu/rendering-massive-tables-at-lightning-speed-virtualization-with-virtual-scrolling-2dpp)
- [Basedash: How virtualization increased our table performance by 500%](https://www.basedash.com/blog/how-virtualization-increased-our-table-performance-by-500)
- [Handsontable: Row virtualization docs](https://handsontable.com/docs/javascript-data-grid/row-virtualization/)

---

## 11. Open Questions & Limitations

1. **Exact virtualization library**: Notion likely uses a custom solution, but the specific implementation details are not public
2. **Row height measurement**: How Notion handles variable-height rows with complex content is not fully documented
3. **Canvas usage**: Some reports suggest Notion may use canvas for certain views (e.g., board/kanban), but table view appears to be DOM-based
4. **Internal data store**: The exact client-side state management (likely a normalized block store) is not publicly documented
5. **Conflict resolution algorithm**: Whether Notion uses OT, CRDTs, or a hybrid approach is not confirmed

---

*Report generated by not-04. Based on publicly available information, reverse engineering efforts, and community reports. Notion's internal implementation details are proprietary and some inferences are made from observable behavior.*
