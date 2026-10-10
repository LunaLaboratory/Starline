# Notion Database Engine — Research Report

**Agent:** not-03  
**Date:** 2026-10-10  
**Scope:** Publicly documented architecture of Notion's database engine

---

## 1. Data Model

### 1.1 Block-Based Foundation

Notion's entire data model is built on a single abstraction: **the Block**. Everything in Notion — text, images, list items, database rows, and even pages themselves — is a block. This unified model is the key to Notion's flexibility.

Every block has these core attributes:

| Attribute | Description |
|-----------|-------------|
| **ID** | Randomly-generated UUID v4, uniquely identifying the block |
| **Type** | Defines rendering and property interpretation (e.g., `to_do`, `paragraph`, `page`, `database`) |
| **Properties** | A data structure containing custom attributes. The most common is `title` |
| **Content** | An ordered array of child block IDs (the "render tree") |
| **Parent** | The parent block ID, used for permissions (upward pointer) |

The **content** array creates a tree structure (the "render tree"), while the **parent** pointer enables permission inheritance. These two pointers mirror each other in most cases.

### 1.2 Database = Block + Schema

A database in Notion is itself a block (type: `database`) with an attached **schema** — a collection of property definitions. Each row in a database is a **page block** (type: `page`) whose properties conform to the database's schema.

```
Database Block
├── Schema: { "Name": title, "Status": select, "Due": date, ... }
├── Content: [page_id_1, page_id_2, page_id_3, ...]
│
├── Page Block 1 (row)
│   ├── Properties: { "Name": "Task A", "Status": "In Progress", "Due": "2026-10-15" }
│   ├── Content: [text_block_1, text_block_2, ...]  ← page body
│   └── Parent: database_block_id
│
├── Page Block 2 (row)
│   └── ...
```

### 1.3 The RecordCache and Storage Layer

On the client side, Notion uses a **RecordCache** — an LRU cache backed by SQLite (native apps) or IndexedDB (web). All accessed records are stored locally for offline access and fast rendering.

On the server side, the source of truth is **PostgreSQL**, sharded into **15 logical shards**. The block data is stored in a unified schema where metadata about any block fits into the same structure regardless of block type.

### 1.4 Multi-Source Databases (2025-09-03 API)

In September 2025, Notion introduced a major architectural change: **databases can now contain multiple data sources**. Previously, a database was a single data source. Now:

- A **Database** is a container that holds one or more **Data Sources**
- Each **Data Source** has its own independent schema (properties) and rows (pages)
- Each data source maintains its own set of properties and permissions
- This enables a form of UNION-like views across differently-structured data sources

The API hierarchy changed accordingly:
```
Database (container)
├── Data Source A (schema + rows)
├── Data Source B (schema + rows)
└── Data Source C (schema + rows)
```

---

## 2. Property System

### 2.1 Property Structure

Each property in a data source schema has:

| Field | Type | Description |
|-------|------|-------------|
| `id` | String | Stable ID (unchanged when renamed). The `title` property always has ID `"title"` |
| `name` | String | Display name in Notion |
| `description` | String or null | Property description |
| `type` | String | Property type (see below) |
| Type-specific key | Object | Settings for that type (often empty `{}`) |

### 2.2 Property Types

Notion supports **25+ property types**, organized into categories:

#### Text & Content Types
| Type | Storage | Notes |
|------|---------|-------|
| `title` | Rich text array | Required, exactly one per data source. ID is always `"title"` |
| `rich_text` | Rich text array | Standard text with annotations (bold, italic, etc.) |
| `url` | String | URL value |
| `email` | String | Email address |
| `phone_number` | String | Phone number |
| `files` | Array of file objects | Named files (external URLs or uploads) |

#### Numeric Types
| Type | Storage | Notes |
|------|---------|-------|
| `number` | Number | With display format (30+ formats: dollar, percent, yen, bitcoin, etc.) |
| `unique_id` | Object `{number, prefix}` | Auto-incrementing with configurable prefix (e.g., "TASK-42") |

#### Date & Time Types
| Type | Storage | Notes |
|------|---------|-------|
| `date` | Object `{start, end, time_zone}` | Date, timestamp, or range |
| `created_time` | ISO 8601 timestamp | Read-only, auto-set |
| `last_edited_time` | ISO 8601 timestamp | Read-only, auto-set |

#### People & Organization Types
| Type | Storage | Notes |
|------|---------|-------|
| `people` | Array of user/group objects | Workspace members or groups |
| `created_by` | User object | Read-only, auto-set |
| `last_edited_by` | User object | Read-only, auto-set |

#### Choice Types
| Type | Storage | Notes |
|------|---------|-------|
| `select` | Single option object | One option from a defined set |
| `multi_select` | Array of option objects | Zero or more options |
| `status` | Single option object | Grouped by progress (To-do, In progress, Complete) |

Options for select/multi-select/status have: `id`, `name`, `color` (10 colors), `description`.

#### Boolean Types
| Type | Storage | Notes |
|------|---------|-------|
| `checkbox` | Boolean | Simple true/false |

#### Relational Types
| Type | Storage | Notes |
|------|---------|-------|
| `relation` | Array of page IDs | Links to pages in another data source |
| `rollup` | Computed value | Aggregation over a relation |

#### Computed Types
| Type | Storage | Notes |
|------|---------|-------|
| `formula` | Computed value | Expression-based, read-only |
| `button` | Empty object | Action trigger, configured in Notion UI only |

#### Special Types
| Type | Storage | Notes |
|------|---------|-------|
| `place` | Object `{lat, lon, name, address, ...}` | Geographic location |
| `verification` | Object `{state, date, verified_by}` | Wiki page verification status |

### 2.3 Rich Text Format

Text properties (`title`, `rich_text`) store data as arrays of rich text objects:

```json
[
  {
    "type": "text",
    "text": {
      "content": "Launch checklist",
      "link": null
    },
    "annotations": {
      "bold": false,
      "italic": false,
      "strikethrough": false,
      "underline": false,
      "code": false,
      "color": "default"
    },
    "plain_text": "Launch checklist",
    "href": null
  }
]
```

This enables inline formatting, links, and mentions within a single text property.

### 2.4 Schema Evolution

Properties can be added, renamed, removed, or changed at any time. The `id` remains stable across renames. Changing a property's type preserves the underlying data (decoupled storage from type interpretation). Deleted properties go to a trash (up to 1.5MB) and can be restored.

---

## 3. Query Engine

### 3.1 Query API

The primary query endpoint is `POST /v1/data_sources/{data_source_id}/query` (new) or `POST /v1/databases/{database_id}/query` (legacy). It accepts:

- **filter**: Compound filter object
- **sorts**: Array of sort criteria
- **start_cursor**: Pagination cursor
- **page_size**: Results per page (default 100, max 100)
- **filter_properties**: Property IDs to include in response
- **archived**: Whether to include archived pages

### 3.2 Filter System

Filters operate on property values and can be nested with boolean logic.

#### Simple Filters

Each filter specifies a property and a type-specific condition:

```json
{
  "property": "Status",
  "select": {
    "equals": "In Progress"
  }
}
```

#### Filter Conditions by Property Type

| Property Type | Supported Conditions |
|---------------|---------------------|
| `title`, `rich_text`, `url`, `email`, `phone_number` | `equals`, `does_not_equal`, `contains`, `does_not_contain`, `starts_with`, `ends_with`, `is_empty`, `is_not_empty` |
| `number` | `equals`, `does_not_equal`, `greater_than`, `less_than`, `greater_than_or_equal_to`, `less_than_or_equal_to`, `is_empty`, `is_not_empty` |
| `checkbox` | `equals`, `does_not_equal` |
| `date`, `created_time`, `last_edited_time` | `equals`, `before`, `after`, `on_or_before`, `on_or_after`, `is_empty`, `is_not_empty`, `past_week`, `past_month`, `past_year`, `next_week`, `next_month`, `next_year` |
| `select`, `status` | `equals`, `does_not_equal`, `is_empty`, `is_not_empty` |
| `multi_select` | `contains`, `does_not_contain`, `is_empty`, `is_not_empty` |
| `people`, `created_by`, `last_edited_by` | `contains`, `does_not_contain`, `is_empty`, `is_not_empty` |
| `relation` | `contains`, `does_not_contain`, `is_empty`, `is_not_empty` |
| `formula` | Same as the formula's output type |
| `rollup` | Same as the rollup's output type |
| `files` | `is_empty`, `is_not_empty` |
| `unique_id` | `equals`, `does_not_equal`, `greater_than`, `less_than`, etc. |

#### Compound Filters

Filters can be combined with `and` / `or` logic, nested arbitrarily:

```json
{
  "and": [
    {
      "property": "Done",
      "checkbox": { "equals": true }
    },
    {
      "or": [
        { "property": "Tags", "multi_select": { "contains": "A" } },
        { "property": "Tags", "multi_select": { "contains": "B" } }
      ]
    }
  ]
}
```

### 3.3 Sort System

Sorts are applied in order (earlier sorts take precedence):

```json
[
  {
    "property": "Status",
    "direction": "ascending"
  },
  {
    "property": "Due",
    "direction": "descending"
  }
]
```

Sorts can operate on any property type, plus `created_time` and `last_edited_time`. Sorting on `title`, `text`, `formula`, and `rollup` properties is slower due to computation overhead.

### 3.4 Pagination

Queries use cursor-based pagination. A `next_cursor` in the response indicates more results are available. There is no offset-based pagination.

### 3.5 Formula Properties

Formula properties compute values from other properties using Notion's formula syntax:

```
prop("Price") * 1.1
if(prop("In stock"), "yes", "no")
dateBetween(prop("Due"), prop("Start"), "days")
```

Key characteristics:
- Expressions reference properties by name via `prop("Name")`, but are stored by property ID
- Formulas can operate on: string, number, Boolean, date, list, person, and page types
- Formula values are **read-only** and computed at read time
- Parse errors return `validation_error`

### 3.6 Query Performance Characteristics

- Filters on simple properties (select, multi-select, status, number, date) are fastest
- Filters and sorts on `title`, `text`, `formula`, and `rollup` are slower
- Complex reference chains (formula → formula → rollup) add latency
- The system uses multiple layers of caching for page loading

---

## 4. Relations and Rollups

### 4.1 Relation Properties

A **relation** property links pages in one data source to pages in another (or the same) data source.

#### Schema

```json
{
  "Projects": {
    "id": "proj",
    "type": "relation",
    "relation": {
      "data_source_id": "6c4240a9-a3ce-413e-9fd0-8a51a4d0a49b",
      "type": "single_property"
    }
  }
}
```

#### Relation Types

| Type | Behavior |
|------|----------|
| `single_property` | One-way relation. Only the source database has the relation property |
| `dual_property` | Two-way relation. Both databases get a linked relation property |

#### Page Value

```json
{
  "Projects": {
    "id": "proj",
    "type": "relation",
    "relation": [
      { "id": "dd456007-6c66-4bba-957e-ea501dcda3a6" }
    ],
    "has_more": false
  }
}
```

Relations store arrays of page IDs. A relation can be limited to 1 page or have no limit.

#### Self-Relations

A database can relate to itself. With a single property, the relation works bidirectionally. With two-way relations, two separate properties are created (e.g., "Next task" and "Previous task").

#### Display Customization

When viewing a relation, you can choose which properties of the related page are displayed alongside the page title (via "Shown in relation" / "Hidden in relation" settings).

### 4.2 Rollup Properties

A **rollup** aggregates data from related pages through a relation.

#### Schema

```json
{
  "Total estimate": {
    "id": "roll",
    "type": "rollup",
    "rollup": {
      "relation_property_id": "proj",
      "relation_property_name": "Projects",
      "rollup_property_id": "estM",
      "rollup_property_name": "Estimate",
      "function": "sum"
    }
  }
}
```

A rollup requires:
1. A **relation property** (in the current data source)
2. A **target property** (in the related data source)
3. A **function** (the aggregation to apply)

#### Rollup Functions

**Universal functions** (work on any property type):
| Function | Description |
|----------|-------------|
| `show_original` | Shows all related pages |
| `show_unique` | Shows unique values |
| `count` | Total count of values |
| `count_values` | Count of non-empty values |
| `unique` | Count of unique values |
| `empty` | Count of empty values |
| `not_empty` | Count of non-empty values |
| `percent_empty` | Percentage empty |
| `percent_not_empty` | Percentage non-empty |

**Number-only functions:**
| Function | Description |
|----------|-------------|
| `sum` | Sum of numeric values |
| `average` | Average of numeric values |
| `median` | Median of numeric values |
| `min` | Minimum value |
| `max` | Maximum value |
| `range` | Max - Min |

**Date-only functions:**
| Function | Description |
|----------|-------------|
| `earliest_date` | Earliest date |
| `latest_date` | Latest date |
| `date_range` | Span between earliest and latest |

**Checkbox-only functions:**
| Function | Description |
|----------|-------------|
| `checked` | Count checked |
| `unchecked` | Count unchecked |
| `percent_checked` | Percentage checked |
| `percent_unchecked` | Percentage unchecked |

**Status-only functions:**
| Function | Description |
|----------|-------------|
| `count_per_group` | Count per status group |
| `percent_per_group` | Percentage per status group |

#### Rollup Limitations

- Rollups can only be **sorted** when they output a numeric value
- If a formula depends on a relation with more than **25 references**, only 25 are evaluated
- Rollups and formulas depending on **multiple layers of relations** may not return correct results
- Rollup values are **read-only**

### 4.3 Relation + Rollup Architecture

```
Database A (Tasks)                    Database B (Projects)
┌─────────────────────┐               ┌─────────────────────┐
│ Title               │               │ Title               │
│ Status              │               │ Budget              │
│ → Projects (relation)│──┐        ┌──│ ← Tasks (relation)  │
│   [page_id_1, ...]  │  │        │  │   [page_id_3, ...]  │
│                     │  └────────┘  │                     │
│ Total Budget        │               │ Task Count          │
│ (rollup: sum of     │               │ (rollup: count of   │
│  Budget via relation)│              │  Tasks via relation)│
└─────────────────────┘               └─────────────────────┘
```

Relations are stored as page ID arrays on the source page. The reverse lookup (which pages reference a given page) is maintained by the dual_property relation on the target side.

---

## 5. Performance Considerations

### 5.1 Documented Limits

| Limit | Value |
|-------|-------|
| **Rows per database** | 250,000 |
| **Properties per database** | 500 |
| **Page property data size** | 2.5 MB per page (all properties combined) |
| **Database schema size** | 1.5 MB (all property definitions + options) |
| **Deleted properties trash** | 1.5 MB |
| **Relation references** | 10,000 per page (two-way sync limit) |
| **Formula relation references** | 25 max evaluated |
| **API page size** | 100 results per page |

### 5.2 Performance Factors

**Things that slow down databases:**
- Large number of pages (approaching 250K)
- Many visible properties (approaching 500)
- Complex sorts/filters on `title`, `text`, `formula`, or `rollup` properties
- Deep reference chains (formula → formula → rollup)
- Multiple inline databases on high-traffic pages
- Simultaneous views of many databases

**Optimization strategies:**
- Use linked database views instead of multiple inline databases
- Filter on simple properties (select, multi-select, status, number, date) first
- Hide unnecessary properties in views
- Delete unused pages and properties
- Add `Created time` filters to exclude old pages
- Minimize formula/rollup complexity
- Avoid deeply nested formula dependencies

### 5.3 Backend Infrastructure

Notion's data infrastructure has evolved significantly:

**Pre-2022:** Single PostgreSQL database for everything.

**2022–Present:** 
- **15 logical PostgreSQL shards** for the live product
- **Apache Hudi** lakehouse for analytics and AI workloads
- **Debezium CDC** → **Kafka** → **Hudi** pipeline for data sync
- **Apache Spark** for ETL and batch processing
- **Snowflake** retained for smaller datasets and third-party sources

Key metrics:
- Data doubles every 6–12 months
- Tens of billions of blocks under management
- ~1% of blocks are upserted at any time (near-random access pattern)
- Hudi's Bloom filter indexing is critical for efficient random upserts
- Historical re-syncs: 1 week → 2 hours (84x improvement)
- Incremental sync cadence: every 4 hours
- Cost savings: $1M+/year from the Hudi migration

### 5.4 Client-Side Performance

- **RecordCache**: LRU cache on SQLite/IndexedDB for offline access
- **TransactionQueue**: Batches operations, persists to IndexedDB/SQLite before server confirmation
- **WebSocket subscriptions**: Real-time updates via MessageStore
- **loadPageChunk**: Recursive tree descent with multi-layer caching
- **Local-first**: Optimistic UI updates within milliseconds of user action

---

## 6. Architecture Summary

```
┌─────────────────────────────────────────────────────────┐
│                      Client                              │
│  ┌──────────┐  ┌──────────────┐  ┌───────────────────┐  │
│  │  React   │  │ RecordCache  │  │ TransactionQueue  │  │
│  │   UI     │  │ (SQLite/IDB) │  │  (IndexedDB/SQL)  │  │
│  └──────────┘  └──────────────┘  └───────────────────┘  │
└────────────────────────┬────────────────────────────────┘
                         │ HTTP / WebSocket
┌────────────────────────┴────────────────────────────────┐
│                    API Layer                             │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │ loadPageChunk│  │saveTransactions│ │ MessageStore │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
└────────────────────────┬────────────────────────────────┘
                         │
┌────────────────────────┴────────────────────────────────┐
│              PostgreSQL (15 logical shards)              │
│  ┌──────────────────────────────────────────────────┐  │
│  │  Unified Block Schema                             │  │
│  │  ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐    │  │
│  │  │Block   │ │Page    │ │Database│ │User    │    │  │
│  │  │Metadata│ │Properties│ │Schema │ │Records │    │  │
│  │  └────────┘ └────────┘ └────────┘ └────────┘    │  │
│  └──────────────────────────────────────────────────┘  │
└────────────────────────┬────────────────────────────────┘
                         │ Debezium CDC → Kafka
┌────────────────────────┴────────────────────────────────┐
│              Data Lake (Apache Hudi)                    │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │ DeltaStreamer│  │ Spark ETL    │  │ Vector DB    │  │
│  │ (4h sync)    │  │ Pipelines    │  │ (AI embeddings)│ │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
└─────────────────────────────────────────────────────────┘
```

---

## 7. Key Design Insights

1. **Everything is a Block**: The unified block model enables extreme flexibility — any block can become any other type, and properties are interpreted differently based on type.

2. **Decoupled storage and type**: Property storage is independent of block type, enabling "Turn into" transformations without data migration.

3. **Graph-like structure**: Content (downward) and parent (upward) pointers create a flexible graph that can represent any document structure.

4. **Schema-on-read**: The database schema is applied at read time, not enforced at write time. This allows schema evolution without migrations.

5. **Multi-source databases**: The 2025 data sources architecture separates the container (database) from the data (data sources), enabling heterogeneous data in unified views.

6. **Relation as first-class citizen**: Relations are not foreign keys in a traditional RDBMS sense — they are property types that store page ID arrays, with optional dual-property synchronization.

7. **Rollup as computed aggregation**: Rollups are read-time aggregations over relation-connected pages, not materialized views. This means they are always fresh but can be expensive.

8. **Performance by convention**: Notion optimizes for the common case (small to medium databases) and provides guidance for large datasets, but hard limits exist (250K rows, 500 properties).

---

## 8. References

1. [The data model behind Notion's flexibility](https://www.notion.com/blog/data-model-behind-notion) — Notion Engineering Blog, 2021
2. [Notion API: Data source properties](https://developers.notion.com/reference/property-object) — Official API docs
3. [Notion API: Query a data source](https://developers.notion.com/reference/post-database-query) — Official API docs
4. [Notion API: Filter data source entries](https://developers.notion.com/reference/post-database-query-filter) — Official API docs
5. [Notion Help: Relations & rollups](https://www.notion.com/help/relations-and-rollups) — Official help docs
6. [Notion Help: Optimize database load times & performance](https://www.notion.com/help/optimize-database-load-times-and-performance) — Official help docs
7. [Notion Help: Formula syntax & functions](https://www.notion.com/help/formula-syntax) — Official help docs
8. [Notion's Journey Through Different Stages of Data Scale](https://www.onehouse.ai/blog/notions-journey-through-different-stages-of-data-scale) — Onehouse blog, 2024
9. [Notion Data Sources Explained (2025)](https://www.notionapps.com/blog/notion-data-sources-update-2025/) — Notion Apps
10. [Notion API Upgrade Guide 2025-09-03](https://developers.notion.com/guides/get-started/upgrade-guide-2025-09-03) — Official upgrade guide
11. [Sharding Postgres at Notion](https://www.notion.so/blog/sharding-postgres-at-notion) — Notion Infrastructure Blog
12. [Notion Database Filters and Sorts](https://github.com/intellectronica/agent-skills/blob/main/skills/notion-api/references/filters-and-sorts.md) — Community reference

---

*Report generated from publicly available documentation and engineering blog posts. Notion's internal implementation details are proprietary; this report reflects only publicly disclosed architecture.*
