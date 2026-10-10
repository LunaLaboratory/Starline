import os

content = """# Notion Real-Time Collaboration System — Research Report

**Agent:** not-02
**Date:** 2026-10-10
**Status:** Complete

---

## Executive Summary

Notion's real-time collaboration system underwent a fundamental architectural transformation in 2025. Prior to July 2025, Notion used a **Last-Write-Wins (LWW)** model for concurrent edits to the same block, meaning one user's changes could be silently overwritten by another's. To solve this — and to enable Offline Mode — Notion redesigned its underlying data model around a **Conflict-free Replicated Data Type (CRDT)** based on the **Replicated Growable Array (RGA)** algorithm, extended with **Peritext** for rich-text annotation merging.

The system was deployed to production in **July 2025** and is described as one of the largest CRDT deployments in the world, processing **millions of CRDT operations per minute**.

---

## 1. Synchronization Protocol

### 1.1 From LWW to CRDT

**Before 2025:** Notion stored each block as a separate database record. When two users edited the same block concurrently, the server processed updates as they arrived — whichever arrived last determined the final state. This "Last-Write-Wins" approach meant one user's edits could be completely lost.

**After July 2025:** Notion replaced this with a CRDT-based system that guarantees convergence — all clients that receive the same set of operations will end up with identical state, regardless of the order in which those operations arrive.

### 1.2 RGA (Replicated Growable Array)

The core CRDT is based on the classic **Replicated Growable Array** sequence CRDT:

- **Tree structure:** RGA is a tree data structure containing all characters ever inserted, each represented as a node with a **unique, stable ID**.
- **Text items:** Each node in the tree is called a "text item." Operations reference these items by their IDs (called "origins").
- **Initialization:** The tree starts with `start` and `end` sentinel items.
- **Insert operations:** To insert text, the client specifies the new content and the origin ID after which it should be placed.
- **Delete operations:** Deletions mark items as removed but keep them as **tombstones** in the tree. This is critical because in-flight or offline operations may still reference the IDs of deleted characters.

### 1.3 Unique ID Scheme

Each character (or run of characters) receives a unique ID composed of:

| Component | Description |
|-----------|-------------|
| **Session ID** | Identifies the client session (e.g., A, E, C). Differentiates clients. |
| **Lamport clock** | An increasing logical timestamp (e.g., @6, @18). Tracks causality. |

Together, `SessionID@LamportClock` (e.g., `A@6`, `E@18`) forms a globally unique identifier. Two clients may collide on Lamport clock values but not on session IDs. A single client always increments its Lamport clock based on its knowledge of the highest clock value seen.

**Ordering of concurrent inserts at the same origin:** Items pointing to the same origin are sorted so the one with the **most recent logical timestamp comes first**, with session ID used as a tie-breaker.

### 1.4 Run-Length Optimization

Notion does not assign every single character its own ID. Characters are usually grouped into words, so the system assigns an ID to a **contiguous run of characters** from the same session and Lamport clock, and additionally stores the **run length**. This significantly reduces storage overhead.

### 1.5 Real-Time Transport: MessageStore + WebSocket

Notion uses a service called **MessageStore** for real-time updates:

1. Every client maintains a **long-lived WebSocket connection** to MessageStore.
2. When a client renders a block (or page, or any record), it **subscribes** to changes of that record via the WebSocket connection.
3. After changes are committed via `/saveTransactions`, the API notifies MessageStore of new recorded versions.
4. MessageStore finds all client connections subscribed to those changing records and pushes the new version through their WebSocket connections.
5. Receiving clients verify the version against their local cache. If different, they send a `syncRecordValues` API request to fetch the latest data, update their local cache, and re-render.

---

## 2. Concurrent Edit Merging

### 2.1 Character-Level Merging

When two users insert text concurrently at the same position in a block:

1. Both insert operations reference the same origin ID.
2. Each operation carries a unique ID (SessionID + Lamport clock).
3. The RGA tree sorts concurrent inserts at the same origin by Lamport clock (most recent first), with session ID as tie-breaker.
4. Both edits are preserved — neither is lost.

**Example:** If Emma inserts "cool" after origin `A@6` and Charlie simultaneously inserts "quickly" after the same origin, the resulting tree contains both, ordered by their logical timestamps.

### 2.2 Tombstone-Based Deletion

Deletions do not remove items from the tree. Instead, they mark items as **tombstones** (deleted but retained). This ensures that:

- In-flight operations referencing deleted characters can still be applied correctly.
- Offline operations that depend on those IDs remain valid.
- The system can reconstruct the correct state regardless of operation arrival order.

### 2.3 Rich Text Annotation Merging (Peritext)

Notion supports rich formatting (bold, italics, mentions, hyperlinks, etc.) through an extension based on the **Peritext** algorithm:

- **Annotation operations:** The CRDT trees store operations to add and remove annotations on text items.
- **Anchor points:** Annotations use "start" and "end" anchor points that specify whether the annotation is **extendable** or not.
  - **Extendable annotations** (e.g., bold): If someone types at the end of bold text, the new text is also bold. The end anchor is placed "before" the next item.
  - **Non-extendable annotations** (e.g., hyperlink): New text after the annotation boundary does not inherit the annotation. The end anchor is placed "after" the last annotated item.
- **Overlapping annotations:** One text item may have multiple annotations. Each text item stores an array of annotation operations. An annotation spanning several items stores its operation only on the first item; the ID range identifies the rest.
- **Concurrent annotation conflicts:** If Charlie applies bold and Emma applies italics to the same range simultaneously, the final text includes **both** annotations.

### 2.4 Block Splitting (Enter Key)

When a user presses Enter in the middle of a block:

1. A new block is created after the current one.
2. The text is split across the two blocks.
3. The text slice in the original block is divided into two; the second slice moves to the new block.

**Concurrent split + edit scenario:** If Emma splits after "Build" while Charlie simultaneously appends "quickly" to the original block, the system ensures Charlie's addition lands in the **new block** (Block B), even though Charlie made it in the original block (Block A). This is achieved through the text instance + search label mechanism (see Section 2.5).

### 2.5 Text Instances, Text Slices, and Search Labels

To handle the complexity of text moving between blocks during concurrent edits, Notion developed several key concepts:

| Concept | Description |
|---------|-------------|
| **Text Slice** | The text items in a block belong to a text slice. Every block starts with an empty text slice. When a block is split, its text slice is divided. |
| **Text Slice Tree** | Text slices within a block organized as a tree. Can contain slices from different origins. |
| **Text Instance** | A conceptual grouping for all slices descended from the same initial slice, identified by the originating block ID. Slices always keep the same text instance even when split or moved. |
| **Instance-to-Block Mapping** | A mapping from text instances to blocks containing any slice from that instance. Updated when blocks receive new slices. |
| **Search Label** | A unique label for each text slice within a text instance. Starts empty; each split appends L or R. Used to limit which blocks need to be fetched. |

**The problem this solves:** Without search labels, splitting a block 99 times creates 100 blocks, each containing a slice from the same text instance. An operation targeting one slice would require fetching all 100 blocks. Search labels allow the system to fetch only the relevant subset.

**Prefix matching:** The system searches for blocks whose label *starts with* the provided label (not exact match), because the target slice may have been concurrently split further.

**Compact encoding:** Rather than storing literal string labels like `LRL`, Notion uses a compact encoding that improves storage efficiency **fivefold**.

---

## 3. Conflict Resolution Strategies

### 3.1 Convergence Guarantee

The CRDT approach guarantees **strong eventual consistency**:

- All clients that have received the same set of operations will converge to identical state.
- No central server is needed to arbitrate conflicts.
- The merge function is commutative, associative, and idempotent.

### 3.2 Intent Preservation

CRDTs preserve **convergence** but do not always perfectly preserve **user intent**. Notion acknowledges this:

> "Even if changes are not lost, each collaborator's intent is not always preserved perfectly. If Emma wanted the text to be exactly 'Build cool things,' the merged result would not meet that goal. But in longer documents, people are often changing more distant parts of the same text, and CRDTs work well to preserve intent in those cases."

### 3.3 Comparison with OT (Operational Transformation)

| Aspect | CRDT (Notion's choice) | OT |
|--------|------------------------|-----|
| **Architecture** | Decentralized; no central server required for merging | Typically requires a central server for transformation |
| **Offline support** | Native — clients can merge independently | Complex — requires server-side transformation logic |
| **Convergence** | Guaranteed by data structure design | Guaranteed by transformation functions |
| **Implementation complexity** | Data structure design is complex; merging is simple | Transformation functions are complex; data model is simpler |
| **Used by** | Notion, Figma (some layers) | Google Docs, ShareDB |

### 3.4 Server-Side Transaction Validation

While the CRDT handles text-level merging, Notion still uses server-side transaction validation for structural operations:

- Operations are batched into **transactions** committed (or rejected) by the server as a group.
- The `/saveTransactions` API endpoint validates and commits all created or changed records atomically.
- If validation fails, the entire transaction is rejected.

---

## 4. Presence System

### 4.1 Avatar-Based Presence

Notion provides real-time presence through:

- **Page-level avatars:** When multiple users view the same page, their avatars/profile photos appear at the top of the page.
- **Block-level avatars:** Users' avatars appear next to any block they clicked on or are currently editing.
- **Active vs. inactive:** Active users appear first in the avatar list; inactive users are moved to the end and slightly greyed out.
- **Click to navigate:** Clicking on a collaborator's avatar jumps to wherever they are reading or editing.

### 4.2 Real-Time Edit Visibility

- Edits, comments, and suggestions from other users appear in real-time.
- Users can edit the same block as someone else at the same time.
- Content is **not locked** when someone else is making changes to it.
- The most recent change is reflected on the page.

### 4.3 Database Board Presence

For database board views specifically:

- **Presence indicator:** Shows at a glance who is currently viewing the board.
- **Live cursors:** When multiple people are on a board, their cursors appear in real-time.
- **No activation needed:** Live cursors work automatically when more than one person is on the same board.

### 4.4 Page Locking (Safety Mechanism)

To prevent accidental edits in high-traffic workspaces:

- **Lock page:** Makes a page read-only for everyone (including the author) until explicitly unlocked.
- **Lock database:** Prevents changes to database properties and views while still allowing data edits.
- Anyone with full or edit access can toggle the lock.

---

## 5. Offline Editing

### 5.1 Offline Mode Architecture

Notion launched Offline Mode in **August 2025** (version 2.53). The architecture required solving several challenges specific to Notion's block-based model:

#### Storage Layer

- **SQLite** is used as a persistent local storage layer (evolved from a best-effort cache).
- The system tracks which pages are available offline, stores all data required to render each offline page, and records *why* each page is available offline.
- Pages marked as available offline are **dynamically migrated to the CRDT data model** for conflict resolution.

#### Offline Page Tracking

The system maintains a **forest of offline page trees** using two tables:

| Table | Purpose |
|-------|---------|
| `offline_page` | One row per page/database available offline (the offline set) |
| `offline_action` | One row per reason a page is available offline |

**`offline_action` columns:**

| Column | Description |
|--------|-------------|
| `origin_page_id` | The root page/database initially made available offline |
| `from_page_id` | Parent page in the offline tree (for databases and their pages) |
| `impacted_page_id` | The page kept offline as a result of the origin being made available |
| `type` | The reason: `toggled`, `favorite`, etc. |

**Invariant:** Every row in `offline_page` must have at least one corresponding row in `offline_action` where it appears as `impacted_page_id`. If no such rows exist, the page is removed from `offline_page`.

#### Offline Inheritance

- Pages can become available offline through **inheritance** (e.g., marking a database offline automatically downloads up to 50 pages in the current view).
- A page can have **multiple independent reasons** to be offline (explicitly toggled + auto-downloaded + favorited).
- A page is only removed from the offline set when the **last** reason disappears.

#### Keeping Pages Fresh

- **Push-based updates:** The server emits messages on a channel for each page when updates are applied. Clients subscribe to these channels for their offline pages.
- **Incremental sync on reconnect:** Each client tracks a `lastDownloadedTimestamp` per offline page. On reconnect, it compares with the server's `lastUpdatedTime` and only fetches pages where the server version is newer.
- **Tree pruning:** When refetching, the system compares the fresh snapshot with the `offline_action` table and applies minimal edits to keep the forest consistent.

### 5.2 Offline Conflict Resolution

When a user edits offline and reconnects:

1. Their local CRDT operations are sent to the server.
2. The server merges them with any concurrent operations from other users using the CRDT merge function.
3. All clients receive the merged state through MessageStore.
4. No data is lost — the CRDT guarantees convergence.

### 5.3 Auto-Download Behavior

- **Recents and Favorites** are automatically downloaded for offline use on Plus, Business, and Enterprise plans.
- Users can manage downloads through **Settings > Offline**.
- New pages can be created offline.

### 5.4 Limitations

- Some blocks (embeds, forms, buttons) require an internet connection.
- The most essential blocks work offline, with more being added over time.

---

## 6. Editing Transaction Model

### 6.1 Transaction Structure

Notion's editing model is based on **batched transactions**:

1. **Operation generation:** User actions (typing, deleting, formatting) generate individual operations.
2. **Transaction batching:** Multiple operations are grouped into a single transaction.
3. **Local application:** The client immediately applies operations to its local in-memory state (within milliseconds).
4. **TransactionQueue:** The transaction is saved into `TransactionQueue`, which stores transactions safely in IndexedDB or SQLite until persisted by the server or rejected.
5. **Server submission:** The transaction is serialized to JSON and posted to the `/saveTransactions` API endpoint.
6. **Server validation:** The API server validates the transaction and commits all created or changed records to the database.
7. **Confirmation:** A success HTTP response confirms the transaction was saved.
8. **Real-time notification:** The API notifies MessageStore, which pushes updates to subscribed clients.

### 6.2 Record Cache

- On native apps, all accessed records are cached locally in an **LRU (Least Recently Used) cache** on top of SQLite or IndexedDB, called **RecordCache**.
- When records are changed, local copies in RecordCache are updated immediately.
- The editor re-renders to reflect changes within milliseconds.

### 6.3 Operation Types

Operations in the transaction model include:

| Operation | Description |
|-----------|-------------|
| `update` | Modify properties of an existing block |
| `listAfter` | Add a block to a parent's content list after a specific block |
| `listRemove` | Remove a block from a parent's content list |
| `create` | Create a new block record |

Each operation references a record by ID, specifies a path within the record, and includes command-specific arguments.

### 6.4 CRDT Integration with Transactions

The CRDT data model operates at the **text content level** within blocks:

- Structural operations (creating blocks, moving blocks, changing block types) use the traditional transaction model.
- Text content operations (inserting characters, deleting text, applying formatting) use the CRDT model.
- The CRDT ensures that concurrent text edits within the same block merge correctly, while the transaction model ensures structural integrity.

---

## 7. Architecture Summary

```
+-----------------------------------------------------------+
|                        Client                             |
|  +--------------+  +--------------+  +------------------+ |
|  |  Editor UI   |  |  RecordCache |  | TransactionQueue | |
|  |  (React)     |  |  (LRU+SQLite)|  | (IndexedDB/       | |
|  |              |  |              |  |  SQLite)         | |
|  +------+-------+  +------+-------+  +--------+---------+ |
|         |                  |                   |           |
|  +------+------------------+-------------------+---------+ |
|  |              CRDT Engine (RGA + Peritext)               | |
|  |  - Text items with unique IDs                           | |
|  |  - Tombstones for deletions                             | |
|  |  - Text slices + search labels                          | |
|  |  - Annotation merging                                   | |
|  +----------------------------+---------------------------+ |
+-----------------------------+-------------------------------+
                              | WebSocket
                              v
+-----------------------------------------------------------+
|                     MessageStore                          |
|  - Real-time update service                                |
|  - Pub/sub for record changes                              |
|  - Pushes updates to subscribed clients                    |
+-----------------------------+-------------------------------+
                              |
                              v
+-----------------------------------------------------------+
|                       API Server                          |
|  - /saveTransactions endpoint                              |
|  - Transaction validation and commit                       |
|  - Source-of-truth databases (PostgreSQL)                  |
|  - Notifies MessageStore of changes                        |
+-----------------------------------------------------------+
```

---

## 8. Key Design Decisions

| Decision | Rationale |
|----------|-----------|
| **CRDT over OT** | Native offline support; no central server needed for merging; simpler client-side logic |
| **RGA as base** | Well-understood sequence CRDT; efficient for text editing |
| **Peritext for rich text** | Preserves user intent for formatting; handles concurrent annotation conflicts |
| **Text slices + search labels** | Solves the block-splitting problem unique to Notion's block-based model |
| **Tombstones** | Enables correct merging of concurrent delete + edit operations |
| **Run-length encoding** | Reduces storage overhead for character IDs |
| **Compact search label encoding** | 5x storage efficiency improvement over literal string labels |
| **Offline page forest** | Handles complex inheritance and multiple reasons for offline availability |
| **Push-based offline sync** | Scales to millions of users vs. polling |

---

## 9. Scale and Performance

- **Millions of CRDT operations per minute** processed in production.
- **July 2025** deployment made it one of the largest CRDT deployments in the world.
- Supports **Offline Mode** and **agent collaboration**.
- Foundation for future features: real-time collaborator presence, batch suggestions.

---

## 10. References and Sources

### Primary Sources (Notion Engineering Blog)

1. **"How Notion handles concurrent editing with CRDTs"** — Angelique Nehmzow, Emma Guo, Fabricio Pontes Harsich, Stephan Boyer. Published September 18, 2026.
   https://www.notion.com/blog/how-notion-handles-concurrent-editing-with-crdts

2. **"How we made Notion available offline"** — Raymond Xu. Published December 11, 2025.
   https://www.notion.com/blog/how-we-made-notion-available-offline

3. **"The data model behind Notion's flexibility"** — Notion Engineering. Published May 18, 2021.
   https://www.notion.com/blog/data-model-behind-notion

4. **Notion 2.53 Release Notes** — August 19, 2025.
   https://www.notion.com/releases/2025-08-19

### Academic References

5. **"Peritext: A CRDT for Collaborative Rich Text Editing"** — Geoffrey Litt, Sarah Lim, Martin Kleppmann, Peter van Hardenberg. Proceedings of the ACM on Human-Computer Interaction (PACMHCI), Vol. 6, No. CSCW2, Article 531, November 2022. doi:10.1145/3555644
   https://dl.acm.org/doi/10.1145/3555644

6. **"Real Differences between OT and CRDT for Co-Editors"** — arXiv:1905.01518
   https://arxiv.org/pdf/1905.01518v1

7. **"Collabs: A Flexible and Performant CRDT Collaboration Framework"** — arXiv:2212.02618
   https://arxiv.org/pdf/2212.02618v2

### Additional Sources

8. **Peritext GitHub Repository** — inkandswitch/peritext
   https://github.com/inkandswitch/peritext

9. **Notion Help Center — Collaborate in a workspace**
   https://www.notion.com/help/collaborate-within-a-workspace

10. **TechCrunch — "Finally, Notion now works without an internet connection"** — August 20, 2025
    https://techcrunch.com/2025/08/20/finally-notion-now-works-without-an-internet-connection

---

## 11. Summary Table

| Aspect | Approach |
|--------|----------|
| **Sync Protocol** | CRDT (RGA-based) with WebSocket transport via MessageStore |
| **Conflict Resolution** | Deterministic merge via CRDT; no data loss; intent preservation best-effort |
| **Rich Text** | Peritext algorithm for annotation merging |
| **Block Splitting** | Text slices + search labels + text instance mapping |
| **Presence** | Avatar-based (page-level and block-level); live cursors on boards |
| **Offline** | SQLite persistent storage; CRDT migration; push-based sync; offline page forest |
| **Transaction Model** | Batched operations; server-validated; atomic commit; optimistic local apply |
| **Scale** | Millions of CRDT ops/minute; one of the largest CRDT deployments globally |

---

*Report compiled from publicly available sources including Notion's official engineering blog, academic papers, and technical documentation.*
"""

os.makedirs(r'C:\Users\neko-\OneDrive\ドキュメント\GitHub\Alice\dev\oss6\reports', exist_ok=True)
with open(r'C:\Users\neko-\OneDrive\ドキュメント\GitHub\Alice\dev\oss6\reports\not-02-realtime-collab.md', 'w', encoding='utf-8') as f:
    f.write(content)
print('Report written successfully.')
print(f'File size: {os.path.getsize(r"C:\Users\neko-\OneDrive\ドキュメント\GitHub\Alice\dev\oss6\reports\not-02-realtime-collab.md")} bytes')
