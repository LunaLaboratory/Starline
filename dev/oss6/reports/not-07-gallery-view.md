# Notion Gallery View — Technical Research Report

**Agent**: not-07
**Date**: 2026/10/10
**Scope**: Public documentation and community sources on Notion's Gallery view implementation

---

## 1. Gallery Rendering Approach

### Overview

Notion's Gallery view is a database view type that displays each page/row in a database as a **card** arranged in a **responsive grid layout**. Each card functions as a visual summary of the underlying page and is itself a navigable page container.

### Grid Structure

The gallery renders as a multi-column grid:

- **Responsive column count**: The number of columns adjusts based on viewport width and the user-selected card size (Small / Medium / Large).
- **Card sizing**: Users can choose card dimensions via `Layout` -> `Card size`. Options typically include Small, Medium, and Large.
- **Gap/spacing**: Cards are evenly spaced with consistent gutters.
- **Pagination/Lazy-load**: Notion implements progressive loading -- additional cards load as the user scrolls, rather than rendering all database entries at once.

### Inline vs Full-Page Databases

A gallery view can be embedded in two modes:

| Mode | Description |
|------|-------------|
| **Inline** | Embedded within a parent page as a block. Shares page context and layout flow. |
| **Full-page** | Top-level database page accessible from the sidebar. Takes up the full content area. |

Both modes share identical rendering logic; only the container context differs.

---

## 2. Card Content System

### Anatomy of a Gallery Card

Each gallery card is composed of three primary regions:

```
+-----------------------------+
|                             |
|        COVER / PREVIEW      |  <- Card preview (configurable)
|                             |
+-----------------------------+
|  Page Title                 |  <- Always shown (database title property)
+-----------------------------+
|  Property 1: Value          |  <- User-configured properties
|  Property 2: Value          |
|  Property 3: Value          |
|  ...                        |
+-----------------------------+
```

### Card Preview (Cover Image)

The card preview is configurable via `Layout` -> `Card preview`:

| Option | Behavior |
|--------|----------|
| **Page cover** | Displays the page's designated cover image (set via `Add cover`). Supports Unsplash integration for built-in imagery. |
| **Page content** | Renders a live preview of the first content block inside the page. If the first block is an image or video, that media is shown. Subsequent text blocks may appear as a truncated snippet. |
| **Files & media property** | If the database has a property of type `Files & media`, its name appears in the menu. Selecting it shows the uploaded image file(s) as the card preview. |
| **None** | No image/media area; the card shows only title and properties. |

### Cover Image Sources

- **Uploaded files**: User uploads directly to the page cover or Files & media property.
- **External URLs**: Images linked from external sources.
- **Unsplash integration**: Notion's built-in Unsplash picker allows selecting stock photography without leaving the app.
- **Focal point**: Users can adjust the focal point of a cover image (drag to reposition), ensuring the important area is visible across different card sizes.

### Properties Display

- **Visibility toggle**: Each property can be shown or hidden via the eye icon in the Properties menu.
- **Ordering**: Properties can be dragged to control display order on the card.
- **Supported property types**: Text, Number, Select, Multi-select, Date, Person, URL, Email, Phone, Checkbox, Formula, Relation, Rollup, Files & media, and more.
- **Rich rendering**: Select/Multi-select render as colored tags; Person renders as avatar + name; Date renders with calendar icon; Checkbox renders as a check indicator; Files & media renders thumbnail(s).

### Title

The page title (database's Title property) is always displayed prominently on the card. It is not optional.

---

## 3. Virtualization for Large Galleries

### Problem Statement

Notion databases can contain tens of thousands of entries. Rendering all gallery cards simultaneously would cause severe performance degradation -- excessive DOM nodes, memory consumption, and image loading.

### Implemented Strategy

Notion employs **lazy loading / progressive rendering** for gallery views:

1. **Viewport-based rendering**: Only cards visible in (or near) the viewport are fully rendered. As the user scrolls, additional cards are fetched and mounted.
2. **Progressive image loading**: Cover images and media are loaded lazily -- placeholders or blurred versions appear first, with full resolution loading as the card enters the viewport.
3. **Card recycling**: DOM nodes for cards that scroll out of view may be recycled and repopulated with new data, reducing total DOM node count.

### Performance Thresholds

Based on community reports and Notion's own documentation:

| Database Size | Performance |
|---------------|-------------|
| < 1,000 rows | Smooth, no issues |
| 1,000 - 50,000 rows | Generally smooth with virtualization |
| 50,000 - 100,000 rows | Noticeable slowdown, initial load delay |
| > 100,000 rows | Significant performance degradation; Notion recommends splitting into multiple databases |

### Notion's Official Guidance

> "If you have a large workspace, avoid having lots of inline databases, like dashboards, in high-traffic pages. The more simultaneously viewed databases, the more it can slow down your workspace."
> -- Notion Help Center: *Optimize database load times & performance*

### Architectural Implications

- **Image-heavy galleries**: Galleries with many large cover images are more performance-sensitive. Notion likely uses thumbnail/resize pipelines for card previews rather than full-resolution originals.
- **Multiple inline databases**: Embedding multiple gallery views on a single page multiplies the rendering and network load, compounding performance issues.

---

## 4. Sort and Filter

### Sorting

Gallery views support the full suite of Notion database sort options:

- **Property-based sorting**: Sort by any property in ascending or descending order.
- **Multi-level sorting**: Multiple sort criteria can be added (e.g., first by `Status` ascending, then by `Date` descending).
- **Manual sort**: Drag-and-drop reordering of cards (when no sort is applied, or when a manual sort property exists).

Sort configuration is accessed via the `Sort` option in the view's three-dot menu.

### Filtering

- **Property filters**: Filter by any property value (contains, does not contain, is empty, etc.).
- **Compound filters**: Multiple filter conditions with AND/OR logic.
- **Filter groups**: Nested filter conditions for complex queries.

Filters are configured via the `Filter` option in the view menu. Filters apply to the gallery grid, hiding non-matching cards.

### Grouping (Gallery-Specific)

While grouping is more commonly associated with Board and Table views, gallery views can also leverage grouped data when used with certain database configurations. The primary organization mechanism in gallery views, however, remains **sorting + filtering** rather than visual grouping.

### View Configuration Persistence

All sort, filter, and layout settings are **per-view**, not per-database. The same database can have multiple gallery views with different configurations (e.g., "All Projects" unfiltered, "Active Projects" filtered by status).

---

## 5. Real-Time Updates

### Collaborative Sync

Notion uses a real-time synchronization engine (similar to operational transforms or CRDT-based systems) that propagates changes across all connected clients:

- **Property changes**: When a user edits a property value, all gallery cards reflecting that property update in real-time.
- **Cover image updates**: Adding or changing a page cover or Files & media property immediately updates the card preview.
- **New pages**: When a new entry is added to the database, it appears in the gallery (subject to current filter/sort) without requiring a manual refresh.
- **Deleted pages**: Cards disappear in real-time when their underlying page is deleted.
- **Page open state**: Opening a card opens the full page; changes made inside the page propagate back to the gallery view.

### Offline Behavior

Notion supports offline editing:

- Changes made locally are queued and synced when connectivity is restored.
- Conflict resolution is handled server-side during reconnection.

### Update Propagation Mechanism

While Notion's internal implementation is proprietary, the observable behavior suggests:

- **Event-driven architecture**: Changes generate events that are broadcast to all subscribers of the database/view.
- **Incremental sync**: Only changed blocks/properties are transmitted, not full page reloads.
- **WebSocket or long-polling**: Real-time updates likely use persistent connections (WebSocket or similar) for low-latency propagation.

---

## 6. Performance Considerations

### Rendering Performance

| Factor | Impact |
|--------|--------|
| **Number of visible cards** | Primary factor; virtualization keeps this bounded |
| **Image sizes** | Large cover images increase load time and memory; use compressed/web-optimized images |
| **Number of properties displayed** | More properties = more DOM nodes per card |
| **Card size (Small/Medium/Large)** | Larger cards show more content but reduce cards-per-viewport |
| **Number of inline databases** | Multiple galleries on one page compound rendering cost |

### Network Performance

- **Image delivery**: Notion serves images through its CDN with automatic resizing. Requesting smaller dimensions returns thumbnails suitable for card previews.
- **Data pagination**: Database data is fetched in chunks, not all at once.
- **Block data**: Page content for "Page content" preview is fetched lazily -- only the metadata/first block is needed for card rendering.

### Optimization Best Practices

1. **Use appropriate card preview**: `Page cover` with optimized images is faster than `Page content` (which requires parsing page blocks).
2. **Limit displayed properties**: Show only essential properties to reduce per-card DOM complexity.
3. **Avoid excessive inline databases**: Split across multiple pages if needed.
4. **Compress images before upload**: Reduces bandwidth and rendering load.
5. **Archive old entries**: Keep active databases under 50,000 rows for optimal performance.
6. **Use filters to scope views**: Multiple filtered views are more performant than one massive unfiltered gallery.

### Known Limitations

- Gallery views do **not** support sub-grouping/un-grouping within the gallery layout (unlike Board views).
- Very large databases (>100K rows) may experience multi-second load times.
- Real-time sync may have 1-3 second latency under heavy concurrent load.

---

## 7. Summary: Architecture at a Glance

```
+------------------------------------------------------------+
|                     NOTION CLIENT                          |
|                                                            |
|  +-------------+    +--------------+    +-------------+   |
|  | View Config | -> |  Sort/Filter | -> | Data Store  |   |
|  | (per-view)  |    |   Engine     |    | (per-db)    |   |
|  +-------------+    +--------------+    +------+------+   |
|                                                |           |
|  +---------------------------------------------v------+    |
|  |           Gallery Grid Renderer                   |    |
|  |  +------+ +------+ +------+ +------+ +------+     |    |
|  |  |Card  | |Card  | |Card  | |Card  | |Card  | ... |    |
|  |  |  1   | |  2   | |  3   | |  4   | |  5   |     |    |
|  |  +------+ +------+ +------+ +------+ +------+     |    |
|  |     |       |       |       |       |               |    |
|  |     v       v       v       v       v               |    |
|  |  Virtualized (only viewport +/- buffer rendered)   |    |
|  +---------------------------------------------------+    |
|                                                            |
|  +---------------------------------------------------+    |
|  |           Real-Time Sync Layer                     |    |
|  |  (WebSocket / Operational Transform / CRDT)        |    |
|  +---------------------------------------------------+    |
+------------------------------------------------------------+
```

---

## 8. References and Sources

### Official Notion Documentation

1. **Notion Help: Gallery view databases**
   https://www.notion.com/help/galleries
   *Official documentation on creating and customizing gallery views.*

2. **Notion Help: Gallery view databases (Guide)**
   https://www.notion.com/help/guides/gallery-view-databases
   *Step-by-step guide including card preview, Unsplash integration, and property display.*

3. **Notion Help: Database views, filters, sorts & groups**
   https://www.notion.com/help/views-filters-and-sorts
   *Documentation on sort, filter, and group functionality applicable to all database views including galleries.*

4. **Notion Help: Optimize database load times & performance**
   https://www.notion.com/help/optimize-database-load-times-and-performance
   *Official performance guidance for large databases.*

5. **Notion Help: When to use each type of database view**
   https://www.notion.com/help/guides/when-to-use-each-type-of-database-view
   *Comparison of view types including gallery use cases.*

### Community and Third-Party Sources

6. **Super.so: Notion Gallery View Guide (2026)**
   https://super.so/blog/notion-gallery-view-a-comprehensive-guide
   *Detailed third-party guide covering setup, card preview, sizing, and FAQs.*

7. **Notionland: Gallery View Guide -- Master Visual Organization (2026)**
   https://www.notionland.co/post/notion-gallery-view
   *Covers card customization, property display, and layout options.*

8. **NotionApps: Cover Size Guide (2025)**
   https://www.notionapps.com/blog/notion-cover-size-guide
   *Specifications for cover image dimensions and gallery card previews.*

9. **Reddit r/Notion: Huge database experience thread**
   https://www.reddit.com/r/Notion/comments/1i7q8zi/
   *Community reports on performance thresholds (50K-100K rows).*

10. **Reddit r/Notion: Card preview / Page content discussion**
    https://www.reddit.com/r/Notion/comments/1rpl611/
    *Discussion on card preview behavior changes and image property workarounds.*

11. **Sparkco: Optimizing Notion Databases for Large Datasets (2025)**
    https://sparkco.ai/blog/optimizing-notion-databases-for-large-datasets-in-2025
    *Strategies for performance optimization with large datasets.*

---

*Report compiled from publicly available documentation and community sources. Notion's internal implementation details are proprietary; this report synthesizes observable behavior and official documentation.*
