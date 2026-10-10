# Notion Block Architecture

**Agent:** [not-01](/agents/list/not-01.md)
**Date:** 2026/10/10
**Status:** Completed

---

## 1. Block Data Model

### 1.1 Everything Is a Block

Notion's foundational design principle is: **every unit of content is a block**. A paragraph, heading, image, database row, embed, even a page itself — all are the same kind of object. This uniformity is what gives Notion its structural flexibility.

### 1.2 Block Object Schema

Per the official Notion API reference, a block object has this shape:

```json
{
  "object": "block",
  "id": "block-uuid",
  "created_time": "2024-01-01T00:00:00.000Z",
  "last_edited_time": "2024-01-02T00:00:00.000Z",
  "created_by": { "object": "user", "id": "user-uuid" },
  "last_edited_by": { "object": "user", "id": "user-uuid" },
  "has_children": true,
  "archived": false,
  "type": "paragraph",
  "paragraph": {
    "rich_text": [
      {
        "type": "text",
        "text": { "content": "Hello world", "link": null },
        "annotations": { "bold": false, "italic": false, "strikethrough": false, "underline": false, "code": false, "color": "default" },
        "plain_text": "Hello world",
        "href": null
      }
    ],
    "color": "default"
  }
}
```

Key fields:

| Field | Purpose |
|---|---|
| `object` | Always `"block"` — discriminates type in the API |
| `id` | UUIDv4 identifying the block |
| `type` | Discriminant that determines how properties are interpreted |
| `has_children` | Whether child blocks exist |
| `created_time` / `last_edited_time` | Audit timestamps (ISO 8601) |
| `archived` | Soft-delete flag |
| `<type>` property bag | Type-specific payload (e.g. `paragraph`, `heading_1`) |

### 1.3 Block Hierarchy

The overall hierarchy is a tree:

```
Workspace
└── Page (type: "page")
    ├── Paragraph
    ├── Heading 1
    │   └── Toggle List Item
    │       └── Child Paragraph
    ├── Bulleted List Item
    │   └── Nested Bulleted List Item
    ├── Child Database (type: "child_database")
    │   └── Page (row)
    │       └── Paragraph
    └── Column List
        ├── Column
        │   ├── Paragraph
        │   └── Image
        └── Column
            └── Paragraph
```

Every block has a `parent` (implicit via the retrieval context) and optionally `children`. Pages and databases are special "container" blocks that act as roots of sub-trees.

---

## 2. Storage and Serialization

### 2.1 API Serialization

Blocks are serialized as **JSON trees** over the REST API. Each block is a self-contained JSON object; nesting is expressed through a `children` array on container blocks (retrieved separately or expanded in responses).

### 2.2 Internal Storage

Internally, Notion does not store blocks as JSON documents. According to engineering analyses:

- Blocks are stored in **SQLite** (embedded, local-first) and synced to the cloud via **Redis-backed sync infrastructure**.
- The internal format is a **record/property store** — each block is a record with typed properties, similar to a schema-less columnar store.
- A **versioned, operation-based sync log** (similar to a replicated operation log / CRDT-lite approach) tracks edits and resolves conflicts.

### 2.3 Sync Mechanism

- Local edits are appended to an **outbox** of operations (insert block, update properties, move, delete).
- Operations are replayed server-side; the server assigns monotonic version numbers.
- Clients periodically **pull incremental changes** (`save_events`/`load_page_chunk` style endpoints) and reconcile against local state.
- Real-time updates are pushed over **WebSocket** for collaborative sessions; presence and cursors are separate from block data.

---

## 3. Block Rendering Pipeline

### 3.1 Type-Driven Rendering

The block `type` field is the **single source of truth** for rendering. The renderer:

1. Reads `block.type`.
2. Looks up the corresponding **React component** for that type.
3. Passes the type-specific property bag as props.
4. Recursively renders `children` if `has_children` is true.

### 3.2 Custom Render Queue

Notion does **not** rely on React's default rendering pipeline. Instead:

- Components call `forceUpdate()` which enqueues work into a **custom render queue**.
- The queue **batches** updates (typically on `requestAnimationFrame` or microtask boundaries) to avoid redundant re-renders during rapid edits.
- A **mutable store** (similar to an observable model) holds the block tree; components subscribe to specific block IDs rather than re-rendering the whole tree.

### 3.3 Editor Architecture

The editor uses a **Slate.js-inspired custom model** (Notion migrated from Slate to a custom solution):

- The document model is a tree of **Value → Block → Text/Range** nodes.
- Rendering and editing are unified: the same component that renders a paragraph also handles cursor, selection, and input events.
- **Decorations** (syntax highlighting, mention pills, search matches) are computed as ranges over the text, not as separate DOM nodes.

---

## 4. Nested Blocks

### 4.1 Parent-Child Relationships

Nesting is expressed through two complementary mechanisms:

1. **`parent` field**: Each block implicitly knows its parent (page, database, or another block). This is set on creation and updated on move.
2. **`children` array**: Container blocks hold an ordered array of child block references.

### 4.2 Block Types That Support Children

Per the API docs, these block types can have children:

- `bulleted_list_item`
- `numbered_list_item`
- `to_do`
- `toggle`
- `callout`
- `quote`
- `column_list` → `column`
- `child_page`
- `child_database`
- `table` → `table_row`
- `synced_block`
- `breadcrumb`
- `table_of_contents`

### 4.3 Depth Limits

Notion enforces a **nesting depth limit** (approximately 6–7 levels in practice) to prevent performance degradation and UI breakage.

### 4.4 Retrieval

Children are **lazy-loaded**: `GET /v1/blocks/{block_id}/children` returns a paginated array (default page size 100). Clients fetch children on demand as the user expands toggles or scrolls.

---

## 5. Block Types and Capabilities

### 5.1 Categories

| Category | Types |
|---|---|
| **Text** | `paragraph`, `heading_1`, `heading_2`, `heading_3` |
| **Lists** | `bulleted_list_item`, `numbered_list_item`, `to_do`, `toggle` |
| **Media** | `image`, `video`, `audio`, `file`, `pdf` |
| **Rich** | `callout`, `quote`, `code`, `equation`, `divider`, `breadcrumb`, `table_of_contents`, `link_to_page`, `embed`, `bookmark` |
| **Layout** | `column_list` → `column`, `table` → `table_row` |
| **Containers** | `child_page`, `child_database` |
| **Data Sources** | `database`, `table` (new data model) |
| **AI/Advanced** | `ai_block`, `html_block` (newer), `chart` |

### 5.2 Capability Model

Each block type declares capabilities via its property schema:

- **Content types**: which rich text inline elements are allowed (mentions, equations, links).
- **Color support**: text color, background color.
- **Nesting support**: whether children are permitted.
- **Interaction model**: editable text, drag handle, type conversion rules.

### 5.3 Type Conversion

Blocks can be **converted** between compatible types (e.g., `paragraph` → `heading_1`, `bulleted_list_item` → `numbered_list_item`). The conversion preserves children and rich text where semantically valid.

---

## 6. How the Architecture Enables Flexibility

### 6.1 Uniformity

Because every entity is a block, the same APIs, rendering components, and interaction patterns apply everywhere. Adding a new content type is primarily a matter of:

1. Defining a new `type` string and its property schema.
2. Writing a React component for rendering.
3. Registering the type in the block registry.

No changes to the core data model, sync protocol, or API structure are required.

### 6.2 Composability

Blocks compose freely: a database row is a page, a page contains blocks, a block can contain a database. This enables patterns like:

- **Wiki pages** with nested child pages.
- **Dashboards** built from linked database views.
- ** relational structures** via relation properties that point to other pages (which are themselves blocks).

### 6.3 Extensibility

- **API**: Third-party integrations can read and write blocks using the same primitives as the native UI.
- **Templates**: Block trees are serializable, so templates are just pre-populated block JSON.
- **AI/Automation**: The uniform block structure makes it straightforward for AI agents to generate content — they emit block JSON, and the editor renders it.

### 6.4 Local-First Performance

The sync architecture decouples rendering from network state. The editor reads from local SQLite, renders immediately, and syncs asynchronously. This makes the editor feel instant even on slow connections.

---

## 7. Key Architectural Insights

1. **The `type` field is the linchpin** — it drives rendering, editing, validation, and conversion.
2. **Nesting is explicit and lazy** — children are loaded on demand, keeping initial page loads fast.
3. **The data model is a tree, not a graph** — relations between pages are stored as property values (foreign keys), not as structural links, keeping the core model simple.
4. **Rendering is decoupled from React's reconciler** — a custom render queue provides fine-grained control over update batching.
5. **Sync is operation-based** — edits are operations that can be replayed, enabling collaboration, undo, and offline support.

---

## 8. References

| # | Source | URL |
|---|---|---|
| 1 | Notion Blog: The data model behind Notion's flexibility | https://www.notion.com/blog/data-model-behind-notion |
| 2 | Notion API Reference: Block object | https://developers.notion.com/reference/block |
| 3 | Notion API Reference: Retrieve block children | https://developers.notion.com/reference/get-block-children |
| 4 | Notion API Reference: Append block children | https://developers.notion.com/reference/patch-block-children |
| 5 | Notion Help: Types of content blocks | https://www.notion.com/help/guides/types-of-content-blocks |
| 6 | Educative: Notion System Design Explained | https://www.educative.io/blog/notion-system-design |
| 7 | How Notion Was Built: Block Model, Architecture, and Sync | https://howworks.ai/blog/how-notion-was-built |
| 8 | TechAhead: The Tech Stack Behind Notion | https://www.techaheadcorp.com/blog/tech-stack-powering-notion-block-based-editor/ |
| 9 | ultimate-notion: Block API reference | https://ultimate-notion.com/0.9/reference/ultimate_notion/blocks/ |

---

*Report generated by [not-01](C:\Users\neko-\OneDrive\ドキュメント\GitHub\Alice\agents\list\not-01.md) on 2026/10/10.*
