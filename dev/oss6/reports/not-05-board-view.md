# Notion Board (Kanban) View — Technical Research Report

**Agent:** not-05  
**Date:** 2026-10-10  
**Status:** Complete

---

## 1. Board Rendering Approach

### 1.1 Block-Based Data Model Foundation

Notion's board view is built on top of Notion's fundamental **block-based data model**. Everything in Notion — pages, database rows, text, images — is represented as a "block" with a unique ID, parent reference, type, and properties. A database is itself a block containing a schema (property definitions) and child blocks (rows/pages).

The board view is one of several **database view types** (alongside Table, List, Gallery, Calendar, Timeline). Each view is a different projection of the same underlying database block tree.

### 1.2 View Configuration

A board view is defined by a configuration object stored on the view block. The key fields include:

```json
{
  "type": "board",
  "group_by": {
    "type": "select",
    "property_id": "STATUS_PROPERTY_ID",
    "sort": { "type": "manual" },
    "hide_empty_groups": true
  },
  "sub_group_by": null,
  "properties": ["prop_id_1", "prop_id_2"],
  "cover": { "type": "page_cover" },
  "cover_size": "medium",
  "cover_aspect": "cover",
  "card_layout": "compact"
}
```

- **`group_by`**: Defines which property drives column creation. Supports discriminated unions by property type (select, status, date, person, formula, etc.).
- **`sub_group_by`**: Optional second-level grouping within columns.
- **`card_layout`**: `"compact"` (condensed cards) or `"list"` (full cards).
- **`cover`**: Card cover image source (page cover, page content, property image, or none).
- **`properties`**: Which properties are visible on the card face.

### 1.3 Rendering Architecture

The board view renders as a **horizontal scrollable container** of columns. Each column represents a unique value of the group-by property. Within each column, cards are rendered as a vertical list.

The rendering pipeline:

1. **Data Fetching**: Notion uses a sync-based architecture where the client receives a "sync record" of all blocks in the workspace. Database rows are loaded lazily as the user scrolls or navigates.
2. **View Query Engine**: The client-side view engine executes the view configuration against the loaded block set — filtering, grouping, and sorting in-memory.
3. **Column Layout**: Columns are laid out horizontally with fixed or auto-width. The board scrolls horizontally to reveal off-screen columns.
4. **Card List**: Each column contains a vertically scrollable list of card components.

---

## 2. Drag-and-Drop System

### 2.1 Column and Card Reordering

Notion's board view supports two primary drag operations:

- **Card movement**: Dragging a card to reorder within a column or move between columns.
- **Column reordering**: Dragging column headers to reorder columns horizontally.

### 2.2 Implementation Approach

Based on public information and Notion's known technology stack (React-based frontend), the drag-and-drop system likely uses a modern DnD library. The most probable candidates:

- **`@dnd-kit`** — The most popular modern React DnD library, used extensively in production applications. Provides sensors (PointerSensor, KeyboardSensor), collision detection (closestCenter, rectIntersection), and sortable contexts.
- **Custom implementation** — Notion may have built a custom DnD layer optimized for their specific use case.

Key characteristics of Notion's DnD:

1. **Drag Overlay**: When dragging, the card is rendered in a "drag overlay" layer above the DOM tree, decoupling the dragged element from the column's overflow constraints. This is the pattern recommended by `@dnd-kit` and `react-beautiful-dnd`.

2. **Collision Detection**: Uses **closest-center** or **rect-intersection** collision detection to determine which column/card the dragged item is hovering over.

3. **Sensor Configuration**: 
   - PointerSensor for mouse/touch
   - KeyboardSensor for accessibility (Space to lift, arrow keys to move, Space to drop)

4. **Auto-Scrolling**: The board auto-scrolls horizontally (for column movement) or vertically (for card reordering) when the dragged item approaches the edge of the viewport.

### 2.3 Drop Behavior

When a card is dropped:

1. The card's **group-by property** is updated to match the new column's value (e.g., changing Status from "Todo" to "In Progress").
2. The card's **position** within the column is determined by the drop index.
3. The change is **optimistically applied** to the local UI, then synced to the server.
4. If the drop is within the same column, only the position changes; if across columns, both the property value and position change.

### 2.4 Column Drag

Column headers can be dragged left/right. This reorders the **manual sort order** of the group-by property options. The change is persisted to the property configuration.

---

## 3. Grouping Mechanism

### 3.1 Group-by Property Types

The board view supports grouping by various property types, each with different behaviors:

| Property Type | Grouping Behavior |
|---|---|
| **Select** | Each select option becomes a column. Custom sort order definable. |
| **Status** | Special select type with built-in states (Not started, In progress, Complete). |
| **Multi-select** | Cards can appear in multiple columns (one per selected value). |
| **Date** | Groups by date ranges (day, week, month, quarter, year). |
| **Person** | Groups by assignee. |
| **Relation** | Groups by related database entries. |
| **Formula** | Groups by formula output, with optional numeric range bucketing. |
| **Checkbox** | Two groups (checked/unchecked). |

### 3.2 Group Configuration

Groups can be:

- **Sorted**: Manually (drag columns), alphabetically, ascending, descending, or by creation time.
- **Hidden/Shown**: Individual groups can be hidden via the group menu.
- **Empty groups**: Can be shown or hidden via `hide_empty_groups`.
- **Colored**: Columns are colored by default (matching select option colors), toggleable via Group settings.

### 3.3 Sub-Grouping

Board view supports a **second level of grouping** (`sub_group_by`). When enabled, each primary column is subdivided into sub-columns. This creates a two-dimensional board layout.

### 3.4 Hidden Columns

Notion provides a "Hidden Columns" feature where completed/archived cards can be dragged out of the main view. These are stored as special hidden groups.

---

## 4. Card Rendering

### 4.1 Card Structure

Each card in the board view represents a database page/row. The card displays:

1. **Cover Image** (optional): Can be the page cover, page content preview, a specific property image, or none.
2. **Title**: The page's title property (always shown).
3. **Properties** (optional): Selected properties displayed as key-value pairs below the title.
4. **Preview** (optional): A truncated preview of the page's content blocks.

### 4.2 Card Layouts

- **`compact`**: Condensed card showing only essential information. Minimizes vertical space.
- **`list`**: Full card with more property detail and content preview.

### 4.3 Card Preview

When enabled, the card preview renders a **truncated block tree** of the page's content. This includes:
- Text blocks (truncated)
- Image blocks (thumbnail)
- Toggle/list items (first few items)
- Callout blocks

The preview is lazily loaded — only fetched and rendered when the card becomes visible or when the user hovers/expands.

### 4.4 Cover Configuration

```json
{
  "cover": {
    "type": "page_cover" | "page_content" | "property" | "none",
    "property_id": "..." // when type is "property"
  },
  "cover_size": "small" | "medium" | "large",
  "cover_aspect": "cover" | "contain"
}
```

---

## 5. Real-Time Sync

### 5.1 Sync Architecture

Notion uses a **WebSocket-based real-time sync** system combined with **operational transformation (OT)** principles:

1. **WebSocket Connection**: The client maintains a persistent WebSocket connection to Notion's servers.
2. **Operation Broadcasting**: When a user moves a card, the client sends a small operation (e.g., `update_block` with new property values) to the server.
3. **Server Processing**: The server validates, applies, and broadcasts the operation to all connected clients viewing the same database.
4. **Client Application**: Each receiving client applies the operation to its local state, updating the board view in real-time.

### 5.2 Optimistic Updates

Card moves are applied **optimistically** — the UI updates immediately on the drag source before server confirmation. If the server rejects the change (e.g., due to permissions or conflicts), the UI rolls back and displays an error.

### 5.3 Conflict Resolution

- **Last-write-wins** for property changes (most common for board moves).
- **Operational transformation** for concurrent edits to the same block properties.
- The server maintains a version number on each block; stale operations are rejected.

### 5.4 Presence Indicators

When multiple users view the same board:
- Cursors/avatars of other users may be visible.
- Cards being dragged by others can show a visual indicator (border highlight or avatar).
- Real-time card position updates appear as smooth animations.

---

## 6. Performance Considerations

### 6.1 Virtualization

For large databases (thousands of rows), Notion employs **windowing/virtualization** techniques:

- Only cards within the viewport (plus a small overscan buffer) are rendered to the DOM.
- Off-screen columns may be lazily rendered as the user scrolls horizontally.
- Card previews and cover images are loaded lazily via IntersectionObserver.

### 6.2 Data Loading Strategy

- **Incremental Sync**: Notion uses a sync mechanism where the client receives changes incrementally rather than re-fetching entire databases.
- **Lazy Block Loading**: Page content (blocks inside a database row) is only fetched when the user opens or previews the card.
- **View-Specific Queries**: The view engine only processes blocks relevant to the current view's filter/sort/group configuration.

### 6.3 Rendering Optimizations

- **React.memo** on card and column components to prevent unnecessary re-renders.
- **useMemo** for computed view data (grouped/sorted card lists).
- **CSS transforms** for drag animations (GPU-accelerated, no layout thrashing).
- **Debounced filter/sort** application during rapid interactions.

### 6.4 Known Performance Limits

Based on community reports:
- Databases with **10,000+ rows** may experience lag, especially in board view with complex grouping.
- **Large video files** or many images in card previews can slow loading.
- **Complex formulas** used for grouping/sorting add client-side computation overhead.
- Notion's sync mechanism can experience latency under heavy concurrent load.

### 6.5 Scalability Architecture

Notion's backend uses:
- **Sharded PostgreSQL** for block storage (blocks distributed across shards by workspace).
- **CDN** for cover images and page content assets.
- **Edge caching** for frequently accessed database views.

---

## 7. Summary

Notion's Board view is a sophisticated Kanban implementation built on a block-based data model. Key architectural decisions include:

1. **Client-side view engine** that projects database blocks into columns/cards
2. **Modern DnD library** (likely `@dnd-kit`) with drag overlays and collision detection
3. **Flexible grouping** by any property type with sub-grouping support
4. **Lazy-loaded card previews** with cover image support
5. **WebSocket-based real-time sync** with optimistic updates
6. **Virtualization and incremental loading** for large dataset performance

---

## 8. References

1. [Notion Help: Board view (Kanban)](https://www.notion.com/help/boards)
2. [Notion Help: Reorder columns and cards](https://www.notion.com/help/boards#reorder-columns-and-cards)
3. [Notion Help: Display properties on cards](https://www.notion.com/help/boards#display-properties-on-cards)
4. [Notion Help: Display images on cards](https://www.notion.com/help/boards#display-images-on-cards)
5. [Notion Help: Groups](https://www.notion.com/help/views-filters-and-sorts#groups)
6. [Notion Help: Sorts](https://www.notion.com/help/views-filters-and-sorts#sorts)
7. [Notion Developers: Working with views](https://developers.notion.com/guides/data-apis/working-with-views)
8. [Notion Blog: The data model behind Notion's flexibility](https://www.notion.com/blog/data-model-behind-notion)
9. [Educative: Notion System Design Explained](https://www.educative.io/blog/notion-system-design)
10. [SDEpedia: How Notion syncs edits across devices in real time](https://sdepedia.com/situational/architecture/how-notion-real-time-sync-works)
11. [dnd kit – Modern drag and drop toolkit](https://dndkit.com/)
12. [Puck: Top 5 Drag-and-Drop Libraries for React in 2026](https://puckeditor.com/blog/top-5-drag-and-drop-libraries-react)
13. [Reddit: Can Notion handle large data](https://www.reddit.com/r/Notion/comments/1nza4db/can_notion_handle_large_data/)
14. [NotionApps: Board Layouts and Details Polish](https://docs.notionapps.com/how-to-guides/board-layouts-and-details-polish)
15. [Notion Help: Calculations (Hidden Columns)](https://www.notion.com/help/boards#calculations)
