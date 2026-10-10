# Figma Real-Time Collaboration System — Research Report

**Agent:** fig-05  
**Date:** 2026-10-10  
**Status:** Complete

---

## Executive Summary

Figma's real-time multiplayer collaboration system is a **server-authoritative, CRDT-inspired** architecture that rejects both pure Operational Transformation (OT) and pure CRDTs in favor of a simplified approach: **property-level last-writer-wins (LWW) registers** with a central server defining operation ordering. The system supports up to 200 concurrent editors per document, uses fractional indexing for child ordering, and handles offline editing through a download-replay-resync model.

---

## 1. Synchronization Protocol

### 1.1 Architecture Overview

Figma uses a **client/server architecture** where:
- **Clients** are web pages (or desktop app) that communicate with a cluster of servers over **WebSockets**
- **Servers** are written in **Rust** (rewritten from TypeScript in 2018 for ~10x serialization performance improvement)
- Each open document gets its **own dedicated server process** — all editors of that document connect to the same process
- The server holds the document state **in-memory** for speed

### 1.2 Document Model

The document is modeled as a **tree of objects** (similar to the HTML DOM):

```
Map<ObjectID, Map<Property, Value>>
```

- Single root object representing the document
- Children are pages, frames, shapes, text — the hierarchy seen in the layers panel
- Each object has a unique ID and a set of properties with values
- **The property value is the unit of atomicity** for conflict resolution

### 1.3 Simplified CRDT Approach

Figma's protocol is inspired by CRDTs but simplified by the presence of a central server:

| Pure CRDT | Figma's Approach |
|-----------|-----------------|
| Each replica merges independently | Server is the single authority |
| Needs timestamps/vector clocks | Server defines event order |
| Needs tombstone garbage collection | Deleted objects remove all data |
| Complex merge algorithms | Simple LWW per property |

**Key insight:** Since every edit flows through a single server, Figma doesn't need the full machinery of CRDTs. The server acts as the serialization point, eliminating the need for vector clocks or distributed consensus.

### 1.4 Object Creation and Deletion

- **Creation:** Clients mint their own object IDs with a unique client ID embedded, so two clients never collide. Creation works offline.
- **Deletion:** Explicit action that deletes all data about the object from the server including all properties. No tombstones needed.
- Objects cannot be brought into existence by writing a property to an unassigned ID.

### 1.5 Fractional Indexing for Child Ordering

To maintain ordered sequences (children of a frame, layers, etc.), Figma uses **fractional indexing**:

- Each child's position is a **fraction strictly between 0 and 1** (exclusive)
- Stored as **arbitrary-precision base-95 encoded strings** (not 64-bit doubles)
- To insert between two siblings at positions 0.25 and 0.5, the new child gets position 0.375
- Only the moved node's property is updated — no renumbering of siblings
- Server detects and resolves collisions when two clients pick the same midpoint

**Trade-off:** Concurrent bulk insertions at the same position can produce interleaving, which Figma accepts as a reasonable trade-off.

---

## 2. Conflict Resolution

### 2.1 Server-Side: Last-Writer-Wins Per Property

The core conflict resolution rule:

> When two clients change the **same property** on the **same object**, the document ends up with the **last value that was sent to the server**.

The server keeps track of the latest value any client has sent for each property on each object. This means:
- Two clients changing **unrelated properties** on the same object → **no conflict**
- Two clients changing the **same property** on unrelated objects → **no conflict**
- Two clients changing the **same property** on the **same object** → **LWW conflict**

### 2.2 Client-Side Conflict Handling

- Property changes on the client are **applied immediately** without waiting for server acknowledgement (optimistic UI)
- When a conflicting server change arrives, the client **discards incoming changes that conflict with its own unacknowledged writes**
- The server is the **ultimate authority** on document state

### 2.3 Cycle Prevention

- The server **rejects parent property updates that would cause a cycle** in the object tree
- Clients cannot reject server changes, so cycles can only appear transiently on the client
- If a reparent is rejected, affected objects temporarily disappear from the visible tree until the server resolves the conflict

### 2.4 Undo/Redo in Multiplayer

A critical design principle:

> If you undo a lot, copy something, and redo back to the present, the document should not change.

Implementation:
- **Undo** modifies redo history at the time of the undo
- **Redo** modifies undo history at the time of the redo
- This prevents the single-player "put back what I did" behavior from overwriting others' concurrent edits

### 2.5 Known Limitations

- **Text editing:** Two users editing the same text layer simultaneously will see one user's entire text change overwrite the other's (no character-level merging)
- **Large merge conflicts:** The system handles small conflicts well but may produce messy results for large-scale concurrent structural changes
- **No user intent understanding:** The system cannot semantically merge changes; it relies on LWW

---

## 3. Presence System

### 3.1 Cursors and Selections

Figma's presence system provides real-time awareness of other editors:

- **Live cursors:** Each user's mouse cursor position is broadcast to all other clients in real-time
- **Selection highlighting:** A faded overlay shows another user's current selection
- **Color-coded outlines:** Each user gets a distinct color for their cursor and selection indicators
- **Cursor labels:** User names appear near their cursors for identification

### 3.2 Avatars

- Every active user in the document gets an **avatar in the top-right corner** of the UI
- Avatars show who is currently editing the file
- Presence is ephemeral — it disappears when a user disconnects

### 3.3 Implementation

Presence data is **separate from document state**:
- Document state sync uses the multiplayer server (authoritative, persistent)
- Presence uses a lighter-weight ephemeral channel over the same WebSocket connection
- Presence data doesn't need conflict resolution, undo history, or persistence
- Cursors are broadcast at high frequency but are transient by nature

### 3.4 Design Philosophy

The presence system is designed to:
- Provide important context: "Who else is here? Where are they working?"
- Reduce conflict by signaling intent and focus zones
- Enable social interactions (waving cursor to get attention, pointing at objects)

---

## 4. Offline Handling

### 4.1 Offline Editing Model

Figma supports **arbitrary-duration offline editing**:

1. When a document is opened, the client downloads a full copy
2. If the connection drops, the client continues editing locally
3. Changes are queued as **deltas** (the same delta format used for server sync)
4. When reconnected, the client:
   - Downloads a **fresh copy** of the document from the server
   - **Reapplies** all offline edits on top of the latest state
   - Opens a **new WebSocket connection** and resumes syncing

### 4.2 Autosave (2024 Expansion)

In 2024, Figma expanded autosave to persist offline changes to disk:

- Changes are saved to **browser storage** when disconnected
- Survives tab/browser closure and device shutdown
- On reload, changes are restored and uploaded to the server
- Works even with multiple users offline in the same file
- Works across multiple tabs editing the same document

### 4.3 Offline Limitations

- Only the **current page** and previously loaded pages are available offline
- No dedicated offline mode — Figma is designed as an online tool
- Browser storage quota limits how much can be saved
- Private/incognito browsing may prevent offline persistence
- Changes made on a different browser won't sync

### 4.4 Reconnection Simplicity

A key architectural benefit:

> Connecting and reconnecting are very simple — all the complexity is in dealing with updates to already-connected documents.

The download-replay-resync model means offline for 4 hours is architecturally identical to being disconnected for 4 seconds.

---

## 5. Server Architecture

### 5.1 Process Model

- **One Rust process per open document** — provides clean isolation
- All editors of a document are routed to the same process (via a routing layer)
- Infrastructure ensures no "split brain" (two instances serving the same file)
- Originally written in TypeScript/Node.js; rewritten in Rust in 2018

### 5.2 In-Memory State

- The server holds the **entire document state in memory**
- Updates are applied as changes arrive
- Enables extremely fast conflict resolution and broadcast

### 5.3 Persistence: Checkpointing

- Every **30–60 seconds**, the server creates a **checkpoint**
- The entire file is encoded into a **binary format** (Kiwi), compressed, and uploaded to **S3**
- Checkpoints are full-state snapshots

### 5.4 Persistence: Write-Ahead Log (Journal)

Introduced to reduce data loss from 60 seconds to **under 1 second**:

- A **DynamoDB-backed write-ahead log (WAL)** records incremental changes
- 95% of edits are persisted within **600ms**
- Journal entries contain sequence numbers for ordering
- On recovery: load latest checkpoint + replay journal entries with higher sequence numbers
- Enables future features: file webhooks, activity graphs, time-lapse

### 5.5 Locking and Consistency

- **DynamoDB lock table** prevents split-brain: `(lock UUID, file key)` entries
- Only one multiplayer instance can write to the journal at a time
- Journal writes are conditional on lock UUID matching
- Reads from the journal are strongly consistent
- Cross-region replication target: within 30 minutes

### 5.6 Two Sync Systems

| System | Data | Technology |
|--------|------|------------|
| **Multiplayer Server** | Document state (the design file) | Rust, WebSocket, in-memory |
| **LiveGraph** | Files, teams, comments, permissions | Go, PostgreSQL WAL, real-time subscriptions |

### 5.7 Message Flow (Steady State)

1. Client batches edits at ~30 FPS
2. Per-document Rust process applies them in arrival order
3. Server assigns a **sequence number** to each batch
4. Server **fan-out broadcasts** the delta to all other connected clients
5. In parallel, an async path appends the same delta to the **journal** (DynamoDB)

### 5.8 Client-Server Protocol

- WebSocket connection with ~33ms update intervals
- Binary serialization (Kiwi format) for efficiency
- Client edits are optimistic (applied immediately, async sync)
- Server broadcasts are authoritative

---

## 6. Key Design Decisions Summary

| Decision | Choice | Rationale |
|----------|--------|-----------|
| Sync protocol | Simplified CRDT (LWW per property) | Server makes full CRDT unnecessary |
| Ordering | Server-defined sequence numbers | No vector clocks needed |
| Child ordering | Fractional indexing | Minimal updates, no renumbering |
| Server language | Rust | 10x faster serialization, memory safety |
| Process model | One per document | Clean isolation |
| Offline model | Download-replay-resync | Simple, handles any offline duration |
| Persistence | S3 checkpoints + DynamoDB WAL | <1s data loss target |
| Presence | Separate ephemeral channel | No conflict resolution needed |

---

## 7. References & Sources

### Primary Sources (Figma Engineering Blog)

1. **"How Figma's multiplayer technology works"** — Figma Blog, 2019-10-16  
   https://www.figma.com/blog/how-figmas-multiplayer-technology-works/

2. **"Making multiplayer more reliable"** — Figma Blog, 2022-10-20  
   https://www.figma.com/blog/making-multiplayer-more-reliable

3. **"Rust in production at Figma"** — Figma Blog, 2018-05-02  
   https://www.figma.com/blog/rust-in-production-at-figma

4. **"Realtime editing of ordered sequences"** — Evan Wallace, Figma Blog, 2017-03-06  
   https://www.figma.com/blog/realtime-editing-of-ordered-sequences

5. **"Multiplayer editing in Figma"** — Evan Wallace, 2017-02-08  
   https://medium.com/figma-design/multiplayer-editing-in-figma-8f8076c6c3a6

6. **"Behind the feature: the hidden challenges of autosave"** — Figma Blog, 2024-04-29  
   https://www.figma.com/blog/behind-the-feature-autosave

### Secondary Sources

7. **"How Figma Built Multiplayer Editing on Simplified CRDTs"** — Hello Interview  
   https://www.hellointerview.com/learn/system-design/in-the-wild/figma-multiplayer

8. **"Figma: Building Multiplayer Infrastructure for Real-Time Design Collaboration"** — Sujeet Jaiswal  
   https://sujeet.pro/articles/figma-multiplayer-infrastructure

9. **"How CRDTs and sync engines keep realtime lists ordered with fractional indexing"** — Liveblocks Blog  
   https://liveblocks.io/blog/how-crdts-and-sync-engines-keep-realtime-lists-ordered-with-fractional-indexing

10. **"How Real-Time Multiplayer Cursors Work in Figma and Google Docs"** — JavaScript Plain English  
    https://javascript.plainenglish.io/how-real-time-multiplayer-cursors-work-in-figma-and-google-docs-ot-vs-crdt-fba591f3665c

11. **"Figma Architecture Map"** — Architecture Guide  
    https://ggprompts.com/architecture/figma

12. **"What can I do offline in Figma?"** — Figma Help Center  
    https://help.figma.com/hc/en-us/articles/360040328553-What-can-I-do-offline-in-Figma

---

## 8. Comparison with Alternatives

| Feature | Figma | Google Docs (OT) | Yjs/Automerge (CRDT) |
|---------|-------|------------------|----------------------|
| Conflict granularity | Per-property | Per-character | Per-operation |
| Server role | Authoritative ordering | Authoritative ordering | None (peer-to-peer) |
| Offline support | Download-replay | Limited | Native |
| Complexity | Low (simplified) | High (OT transforms) | Medium-High |
| Text merging | None (LWW) | Character-level | Character-level |
| Ordering | Fractional indexing | OT sequences | CRDT sequences |

---

*Report compiled from public Figma engineering blog posts, conference talks, and technical analyses. Figma's internal implementation details may differ from what is publicly documented.*
