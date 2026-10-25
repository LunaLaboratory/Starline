# Miro Real-Time Collaboration System — Research Report

**Agent**: mir-08 (v1)  
**Date**: 2026-10-10  
**Scope**: Miro's real-time collaboration architecture — sync protocol, conflict resolution, presence, offline editing, and server infrastructure.

---

## Table of Contents

1. [Executive Summary](#1-executive-summary)
2. [Synchronization Protocol](#2-synchronization-protocol)
3. [Concurrent Edit Merging](#3-concurrent-edit-merging)
4. [Conflict Resolution Strategies](#4-conflict-resolution-strategies)
5. [Presence System](#5-presence-system)
6. [Offline Editing Support](#6-offline-editing-support)
7. [Server Architecture](#7-server-architecture)
8. [Rendering Pipeline & Client-Side Performance](#8-rendering-pipeline--client-side-performance)
9. [Versioning & Board History](#9-versioning--board-history)
10. [Failure Handling & Resilience](#10-failure-handling--resilience)
11. [Scaling Strategies](#11-scaling-strategies)
12. [Key Architectural Decisions Summary](#12-key-architectural-decisions-summary)
13. [References & Sources](#13-references--sources)

---

## 1. Executive Summary

Miro is a real-time collaborative whiteboard platform that synchronizes fine-grained object manipulations across hundreds of concurrent users on an effectively infinite 2D canvas. Its architecture combines:

- **Operation-based syncing** (not state-based): Small, typed operations are streamed over WebSockets rather than full board snapshots.
- **Field-level conflict resolution**: Objects are treated as maps of independently mergeable fields, with CRDT-inspired merge semantics and last-writer-wins (LWW) tiebreaking via hybrid logical clocks.
- **Presence/ephemeral data separation**: Cursor, selection, and viewport data flow through a fast, lossy channel entirely separate from durable board mutations.
- **Spatial partitioning**: Quad-tree indexing and viewport virtualization ensure only visible canvas regions consume resources.
- **Snapshot + operation log versioning**: Periodic snapshots plus replayable operation histories enable undo, recovery, and audit.

The system targets:
- **< 150ms** remote propagation latency
- **99.95%+** availability for active collaboration sessions
- **100+** simultaneous editors per board
- **50,000+** objects per board

---

## 2. Synchronization Protocol

### 2.1 Connection Model

Clients establish **persistent WebSocket connections** to collaboration servers, scoped to a specific board. The connection lifecycle:

1. **Authenticate** → receive session token
2. **Open WebSocket** → connect to the collaboration server assigned to that board
3. **Receive initial state** → board snapshot filtered by viewport (spatial indexing)
4. **Stream operations** → begin sending local operations upstream, receiving remote operations downstream

Each collaboration server maintains an **in-memory "hot" copy** of the active board — the authoritative real-time state used for conflict resolution and fan-out.

### 2.2 Operation-Based Sync Model

Miro uses an **operation-based (op-based) sync model**, not state-based sync. Each user action is encoded as a small, typed operation:

```
create(object_type, properties)
move(object_id, {x: 120, y: 340})
update_style(object_id, {fill: "#FF0"})
delete(object_id)
```

**Key properties of operations:**
- **Idempotent**: Applying the same operation twice produces the same result (critical for safe retransmission)
- **Timestamped**: Carries a hybrid logical clock (HLC) value
- **Attributed**: Tied to a specific user ID
- **Small payload**: A single property change on one sticky note produces a tiny delta, not a full board rewrite

**Sync strategy comparison:**

| Sync Strategy | Advantages | Disadvantages |
|---|---|---|
| **Operation-based sync** (Miro's choice) | Small payloads; fine-grained conflict resolution | Requires ordered delivery; needs idempotency |
| State snapshot sync | Simple; guaranteed convergence | High bandwidth; poor for large boards |
| Delta-state sync | Compact diffs | Complex diff/merge logic |

### 2.3 Upstream & Downstream Channels

The protocol operates as **two logical channels over a single WebSocket**:

**Upstream (client → server):**
- Client sends locally generated operations
- Each operation carries a client-generated sequence number and logical timestamp
- Operations are applied locally immediately (optimistic local application) and marked "pending"
- When server acknowledges → promoted to "confirmed"
- If server rejects/transforms → client rolls back and reapplies

**Downstream (server → client):**
- Server broadcasts resolved operations to all subscribed clients
- Each operation carries a server-assigned global sequence number
- Ordered, reliable delivery for durable board mutations

### 2.4 High-Frequency Update Batching

For continuous interactions like dragging:
- Positional updates are **batched and throttled at 30–60 Hz**
- The server doesn't need every pixel — it needs intent and final position
- Backpressure prevents flooding the operation pipeline
- Intermediate positions are interpolated locally on the client

### 2.5 Reconnection & Catch-Up

When a client disconnects and reconnects:

1. Client sends its **last confirmed server sequence number**
2. Server replays all operations after that sequence from the **operation log**
3. Client is brought back to sync **without a full board reload**

**Fallback for large gaps** (e.g., offline for hours):
- If the operation log has been compacted beyond the gap, the server sends a **full snapshot + shorter operation tail**
- This is the rare case where state-based sync is used as a recovery mechanism

### 2.6 Optimistic Local Application & Rollback

The protocol supports **optimistic local application**:
- The client shows its own edit immediately (before server confirmation)
- If the server reorders or transforms the operation, the client must roll back smoothly
- **Pending operations are buffered** and rebased against incoming server state
- This creates a visual inconsistency window that must be handled without jarring glitches

---

## 3. Concurrent Edit Merging

### 3.1 Object-Centric Concurrency

Concurrency in Miro is **object-centric**:

- **Different objects** → operations commute naturally, no conflict
- **Same object, different fields** → no conflict (e.g., one user changes fill color while another moves the object)
- **Same object, same field** → requires conflict resolution

### 3.2 Field-Level Merge Strategy

The core insight is that an object is **not an atomic unit** — it is a **map of independently mergeable fields**:

```
StickyNote {
  id: "abc-123",
  position: { x, y },      // independently mergeable
  style: { fill, stroke },  // independently mergeable
  content: "text",         // independently mergeable
  z_index: 5               // independently mergeable
}
```

Two users can simultaneously change the **fill color** and **position** of the same sticky note without conflict because they affect different fields.

### 3.3 Merge Semantics by Field Type

| Field Type | Merge Strategy | Notes |
|---|---|---|
| **Position (x, y)** | LWW per field | Hybrid logical clock determines winner |
| **Style (fill, stroke, font)** | LWW per field | Independent property patches |
| **Content (text)** | Sequence CRDT (RGA/Yjs-style) | Character-level concurrent editing |
| **Z-index** | LWW with deterministic tiebreak | Actor ID as secondary sort |
| **Structural (group/ungroup)** | OT-like transformation | Rare, high-conflict operations |

### 3.4 Per-User Undo Stacks

Undo in collaborative Miro is **not a global rewind**:
- Each user maintains a **per-user undo stack** on the client
- "Undo" generates an **inverse operation** sent through the normal pipeline
- Undo operations are visible to all collaborators
- Undo can itself conflict with concurrent edits
- If the target object was deleted by another user, undo gracefully no-ops or notifies

---

## 4. Conflict Resolution Strategies

### 4.1 CRDTs vs. Operational Transformation

Miro's conflict resolution draws from **both** paradigms, with a preference for CRDT-inspired approaches for spatial objects:

**Operational Transformation (OT):**
- Pioneered by Google Docs
- Transforms incoming operations against previously applied concurrent operations
- Well-suited to sequential text editing
- Becomes **combinatorially complex** for arbitrary object graphs: O(n²) with operation type pairs
- Requires a central sequencer (server round-trip)
- Each new operation type needs a custom transformation function against every other type

**Conflict-free Replicated Data Types (CRDTs):**
- Data structures whose merge operations are mathematically **commutative, associative, and idempotent**
- Convergence is automatic regardless of ordering — no central authority needed
- Complexity grows **linearly** with new data types
- Enables local-first operation; changes merge deterministically on reconnection
- Naturally decomposes by property, minimizing additional logic

**Comparison:**

| Dimension | OT | CRDT |
|---|---|---|
| Convergence guarantee | Requires correct transform functions | Guaranteed by algebraic properties |
| Complexity scaling | O(n²) with operation type pairs | Linear with new data types |
| Latency | Requires central sequencer | Local-first, merge on reconnect |
| Spatial object fit | Moderate (extensive transforms needed) | Strong (decomposes by property) |

### 4.2 Hybrid Approach

Miro employs a **hybrid strategy**:

1. **Field-level CRDT semantics** for independent properties (position, style, z-index)
   - Commutative merges for non-overlapping fields
   - No custom transformation functions needed

2. **Sequence CRDT** (RGA or Yjs-style) for text content within sticky notes
   - Character-level concurrent editing
   - No data loss from simultaneous typing

3. **LWW with hybrid logical clocks** as the deterministic tiebreaker for same-field conflicts
   - HLC combines physical time + logical counter
   - Avoids clock skew issues across distributed clients
   - Actor ID as secondary tiebreaker for true simultaneity

4. **OT-like transformations** for rare structural operations (group/ungroup, frame operations)

### 4.3 Deterministic Convergence Guarantees

The system guarantees convergence through:
- **Unique operation IDs** for deduplication
- **Server-assigned global sequence numbers** for total ordering
- **Hybrid logical clocks** for causal ordering
- **Idempotent operations** for safe retries
- **Checksums and periodic reconciliation** — if client state hash diverges from server expectation, a forced resync (full snapshot) is triggered

---

## 5. Presence System

### 5.1 Architecture: Ephemeral vs. Durable Separation

Presence data is **architecturally separated** from board state — this is one of Miro's most important design decisions:

| Aspect | Board Operations | Presence Updates |
|---|---|---|
| Channel | Reliable, ordered pipeline | Fire-and-forget broadcast |
| Persistence | Durable operation log | None (ephemeral) |
| Conflict resolution | CRDT/OT merge | None needed |
| Delivery guarantee | Reliable, ordered | Lossy, unordered |
| Throughput | Moderate | Very high (10x board ops) |
| Ordering | Global sequence number | No ordering |

**Why separate?** At scale, presence traffic can exceed board operation traffic by **10x or more**. Routing presence through the same pipeline would create backpressure on durable operations, directly degrading collaboration latency.

### 5.2 Presence Data Types

Presence includes:
- **Cursor position** (x, y on canvas)
- **Selected objects** (object IDs)
- **Current viewport bounds** (visible rectangle)
- **User identity** (name, avatar, color)

Update frequency: **10–30 Hz per user**

### 5.3 Transport: In-Memory Pub/Sub

The presence service uses an **in-memory pub/sub system** (e.g., Redis Pub/Sub or purpose-built broker):
- Scoped to the board or viewport region
- Updates broadcast to all subscribers
- Immediately discarded by the broker — no persistence, no ordering
- If a packet is lost, the next one overwrites it anyway

### 5.4 Client-Side Rendering of Presence

- Remote cursors rendered at **60fps** using **interpolation**
- Even if presence updates arrive at 15Hz, the client interpolates cursor positions at display refresh rate
- Creates the illusion of fluid motion despite network jitter
- Selection highlights and viewport indicators overlaid on the canvas

### 5.5 Historical Context

Early collaborative systems (e.g., Google Wave) attempted to route **all** operations including presence through a single OT pipeline. The resulting complexity and latency led to the modern pattern of **separating ephemeral presence from durable board mutations** entirely. Miro follows this modern pattern.

---

## 6. Offline Editing Support

### 6.1 Local-First Architecture

Miro has been moving toward **local-first collaboration** where clients can operate fully offline and merge seamlessly on reconnection. This is powered by CRDT-based data structures.

**Key principles:**
- **Local-first**: The client always has a complete, writable copy of the board state
- **Async collaboration**: Sync happens opportunistically when connectivity is available
- **No blocking**: Offline edits never block the user interface
- **Deterministic merge**: CRDT guarantees convergence regardless of edit ordering

### 6.2 Offline Edit Flow

1. **User edits while offline** → operations applied locally immediately
2. **Operations buffered** in a local pending queue (with HLC timestamps)
3. **Reconnection detected** → client sends last confirmed server sequence number
4. **Server replays** all operations after that sequence from the operation log
5. **Client merges** pending local operations with server operations using CRDT merge
6. **Conflict resolution** happens automatically via field-level merge semantics
7. **State converges** — all clients eventually see the same board

### 6.3 Handling Large Offline Gaps

For extended offline periods:
- If the operation log has been compacted beyond the client's last sequence, the server sends a **full snapshot + shorter operation tail**
- The client rebases pending operations against this snapshot
- Per-user undo stacks are preserved locally and remain functional

### 6.4 CRDT Libraries for Offline-First

The CRDT ecosystem enabling Miro's offline support includes:
- **Yjs** — Most popular CRDT framework for collaborative editing
- **Automerge** — Rust-based CRDT library with strong correctness guarantees
- **RGA (Replicated Growable Array)** — Sequence CRDT for text editing

These libraries provide the mathematical foundation (commutativity, associativity, idempotence) that makes offline-first collaboration possible without a central server as the sole arbiter of truth.

---

## 7. Server Architecture

### 7.1 High-Level System Decomposition

Miro's backend decomposes into **six major subsystems**:

```
┌─────────────────────────────────────────────────────────┐
│                      Client (Browser)                    │
│  Canvas/WebGL Renderer  +  WebSocket  +  Local Cache     │
└──────────────────────┬──────────────────────────────────┘
                       │ WebSocket (persistent)
┌──────────────────────┴──────────────────────────────────┐
│              Load Balancer / API Gateway                 │
└──────┬───────────┬───────────┬───────────┬──────────────┘
       │           │           │           │
  ┌────▼────┐ ┌────▼────┐ ┌───▼─────┐ ┌──▼──────────┐
  │Collabor-│ │Version- │ │Access   │ │Presence     │
  │ation &  │ │ing &    │ │Control  │ │& Awareness  │
  │Sync     │ │Snapshot │ │Service  │ │Service      │
  │Engine   │ │Service  │ │         │ │             │
  └────┬────┘ └────┬────┘ └────┬────┘ └─────────────┘
       │           │           │
  ┌────▼───────────▼───────────▼────────────────────────┐
  │           Board Data & Object Storage                │
  │     (PostgreSQL / DynamoDB / S3 for snapshots)      │
  └──────────────────────────────────────────────────────┘
```

1. **Board Data & Object Storage Service** — Persists canonical state of every object
2. **Real-Time Collaboration & Sync Engine** — Receives, orders, and broadcasts operations
3. **Conflict Resolution & Operation Merge Layer** — Deterministically reconciles concurrent edits
4. **Versioning & Snapshot System** — Captures board history for undo, recovery, audit
5. **Sharing & Access Control Service** — Gates every mutation behind permission checks
6. **Presence & Awareness Service** — Distributes ephemeral cursor, selection, viewport data

Each subsystem scales independently:
- Collaboration engine = hottest path, most resources
- Versioning service = write-heavy but latency-tolerant
- Presence service = high-throughput but lossy by design

### 7.2 Board Data Model

Objects are stored with **object-level granularity** — not as monolithic board blobs:

```typescript
interface BoardObject {
  id: string;                    // globally unique
  type: 'sticky_note' | 'shape' | 'connector' | 'frame' | 'image';
  position: { x: number; y: number };
  dimensions: { width: number; height: number };
  rotation: number;
  z_index: number;
  style: { fill?, stroke?, font? };
  content: { type: 'text', value: string } | { type: 'media', url: string };
  refs: string[];                // e.g., connector → source/target IDs
  metadata: {
    created_by: string;
    modified_at: string;
    version: number;             // monotonically increasing
  };
}
```

**Critical design decision**: Object-level storage enables fine-grained conflict resolution, efficient delta syncing, and targeted cache invalidation.

### 7.3 Spatial Indexing: Quad-Trees

The canvas is indexed using a **quad-tree** for efficient spatial queries:

- Client reports viewport (visible rectangle)
- Server queries quad-tree → returns only intersecting objects
- Quad-tree updated incrementally as objects move
- For very dense boards, **R-tree** variants may substitute (better with overlapping bounding boxes)

**Challenge**: Cross-region object migration — if User B moves an object from Region 2 into User A's Region 1, User A must receive it even though it wasn't in their subscription set. The sync engine handles this gracefully.

### 7.4 Access Control

Every mutation is gated behind **server-side permission checks**:
- Permissions: view-only, comment-only, full edit
- Scoped to individual users, teams, or public via link
- Checked on every incoming operation (critical path — must be extremely fast)
- Permission table indexed by `(board_id, user_id)` with role enum
- Cached in memory on collaboration server, invalidated via pub/sub on changes
- If permission is downgraded during active session → server rejects edits + notifies client to switch to read-only UI

---

## 8. Rendering Pipeline & Client-Side Performance

### 8.1 Canvas/WebGL Rendering

Miro renders using **Canvas 2D API or WebGL**, not DOM-based SVG:
- SVG = DOM nodes → browsers struggle with tens of thousands of DOM nodes
- Canvas 2D / WebGL → bypass DOM, draw directly to GPU-backed bitmap
- Hardware-accelerated WebGL for complex effects (shadows, gradients)
- Simpler elements use Canvas 2D for lower overhead

### 8.2 Viewport Virtualization

- Only visible objects are rendered
- As user pans/zooms → client requests additional tiles from server
- Objects scrolled out of view are discarded
- Analogous to Google Maps tile loading, but with structured object data (not pre-rendered images)

### 8.3 Rendering Loop

1. Check for new remote operations + local input events
2. Update in-memory object graph
3. Spatial query against local quad-tree → visible objects
4. Draw only visible objects to canvas
5. Overlay presence data (cursors, selections)

**Target**: 60fps for all interactions, graceful degradation to 30fps on extreme boards.

### 8.4 Client-Side Caching

- Client retains full object state for current viewport + buffer zone
- Small pans served entirely from local cache
- Only when navigating beyond the buffer does the client request new data

---

## 9. Versioning & Board History

### 9.1 Snapshot + Operation Log Architecture

Dual strategy for versioning:

- **Operation Log**: Every confirmed operation appended to durable, ordered log (like a write-ahead log). Source of truth for fine-grained history.
- **Periodic Snapshots**: At regular intervals (every ~1,000 operations or ~5 minutes), full board state captured. Stored in object storage (e.g., S3).

**Reconstruction**: Load nearest preceding snapshot → replay operations up to target timestamp.

```
T_recovery = T_snapshot_load + k × T_op_replay
```

Where `k` = operations since last snapshot. Snapshot interval controls storage vs. replay latency trade-off.

### 9.2 Operation Log Compaction

- Log grows indefinitely without intervention
- Compaction discards operations preceding the oldest retained snapshot
- Long-history boards: older snapshots downsampled (e.g., one per day instead of one per 5 minutes)

### 9.3 Event Sourcing Pattern

This architecture is directly borrowed from **event sourcing** in distributed systems:
- Apache Kafka log compaction
- Database point-in-time recovery

---

## 10. Failure Handling & Resilience

### 10.1 Three Resilience Principles

1. **Durable acknowledgment**: Server doesn't acknowledge until persisted to operation log. If server crashes before ack → client retransmits.
2. **Idempotent operations**: Unique IDs → duplicate transmissions deduplicated server-side.
3. **Graceful degradation**: If real-time sync degrades → fall back to polling/deferred sync. Live collaboration lost temporarily, but local edits buffered and reconciled on reconnect.

### 10.2 Stateful Server Failover

Collaboration servers are **stateful** (hold hot board copy in memory) — the biggest single point of failure risk:

- **Operation log replicated** to durable store (Kafka / DynamoDB Streams) → replacement server can rebuild hot state
- **Consistent hashing** assigns boards to servers → failure only affects hosted boards
- **Standby servers** warm up from operation log within seconds
- **Target**: sub-10-second failover via aggressive log replication + prewarming

### 10.3 Data Integrity & Trust

Three pillars of user trust:
- **Convergence**: All clients eventually see the same state (divergence tolerable for milliseconds, not minutes)
- **Durability**: Acknowledged operations survive any single infrastructure failure
- **Predictability**: Conflict resolution is deterministic — users can reason about simultaneous edits

**Safety net**: Checksums + periodic reconciliation. If client state hash diverges from server expectation → forced resync (full snapshot).

---

## 11. Scaling Strategies

### 11.1 Three Scaling Axes

| Axis | Challenge | Strategy |
|---|---|---|
| **Board size** (object count) | 10,000+ objects, deep quad-tree | **Spatial sharding**: split board across multiple server partitions by canvas region. Cross-partition moves = delete-in-source + create-in-destination atomic pairs |
| **Concurrency** (users per board) | 50–200+ concurrent WebSockets | **Fan-out**: multiple collaboration servers per board, coordination layer via shared operation log |
| **Organization** (total boards/users) | Thousands of boards | **Consistent hashing**: distribute boards across clusters. Metadata services scale independently with standard DB replication + caching |

### 11.2 Elastic Resource Allocation

- Hot boards (sudden activity spikes, e.g., workshop starting) need elastic scaling
- System monitors WebSocket connection counts and operation throughput per board
- Auto-scale triggers when thresholds crossed
- Analogous to hot partition mitigation in distributed databases

### 11.3 Non-Functional Requirements

| Requirement | Priority | Acceptable Threshold |
|---|---|---|
| Latency | Critical | < 150ms remote propagation |
| Consistency | High | Eventual consistency within 1 second |
| Scalability | High | 10x increase in concurrent users |
| Availability | Critical | 99.99% uptime (~52 min downtime/year) |
| Durability | High | Zero acknowledged writes lost |

---

## 12. Key Architectural Decisions Summary

| Decision | Rationale |
|---|---|
| **Operation-based sync** (not state-based) | Small payloads, fine-grained conflict resolution, efficient delta syncing |
| **WebSocket persistent connections** | Low-latency bidirectional streaming without HTTP handshake overhead |
| **Object-level granularity** | Foundation for field-level conflict resolution, efficient delta syncing, targeted cache invalidation |
| **Presence separated from board state** | Prevents 10x presence traffic from degrading durable operation pipeline |
| **CRDT-inspired field-level merge** | Deterministic convergence without central authority; handles independent property edits naturally |
| **LWW + hybrid logical clock** | Simple, predictable tiebreaker for same-field conflicts; avoids clock skew |
| **Sequence CRDT for text** | Character-level concurrent editing within sticky notes |
| **Quad-tree spatial indexing** | Efficient viewport queries; caps per-client resource cost regardless of board size |
| **Snapshot + operation log** | Efficient versioning, undo, recovery; borrowed from event sourcing |
| **Optimistic local application** | Instant local feedback; rollback on server rejection |
| **Per-user undo stacks** | Undo reverses own actions, not global last action |
| **Canvas/WebGL rendering** | 60fps performance with tens of thousands of objects |
| **Stateful collaboration servers + replicated log** | Sub-10-second failover; consistent hashing for board assignment |
| **Local-first with CRDT** | Full offline editing support with deterministic merge on reconnect |

---

## 13. References & Sources

### Primary Sources

1. **Educative.io — "Miro System Design Explained"** (Mar 2026)  
   https://www.educative.io/blog/miro-system-design  
   *Comprehensive system design analysis covering data model, real-time sync engine, conflict resolution, spatial partitioning, rendering pipeline, versioning, and scaling.*

2. **Miro Blog — "Collaboration trends: How we're evolving our product"**  
   https://miro.com/blog/collaboration-trends/  
   *Product perspective on real-time collaboration usage patterns.*

3. **Reddit r/SoftwareEngineering — "Architecture of realtime collaborative web app like Google Slides / Miro?"**  
   https://www.reddit.com/r/SoftwareEngineering/comments/18shdan/architecture_of_realtime_collaborative_web_app/  
   *Community discussion on state management and conflict resolution strategies.*

4. **LinkedIn — Alex Martishin: "Operational Transformation (OT) Used in centralized systems like Miro"**  
   https://www.linkedin.com/posts/alex-martishin_imagine-youre-🦋🦋-activity-7261680869793230848  
   *Confirms Miro's use of OT in centralized architecture.*

5. **Dev.to — "Building Collaborative Interfaces: Operational Transforms vs. CRDTs"**  
   https://dev.to/puritanic/building-collaborative-interfaces-operational-transforms-vs-crdts-2obo  
   *Technical comparison of OT and CRDT approaches.*

6. **Hackernoon — "CRDTs vs Operational Transformation: A Practical Guide"**  
   https://hackernoon.com/crdts-vs-operational-transformation-a-practical-guide-to-real-time-collaboration  
   *Practical guidance on choosing between OT and CRDT.*

7. **TinyMCE Blog — "To OT or CRDT, that is the question"** (Jan 2020)  
   https://www.tiny.cloud/blog/real-time-collaboration-ot-vs-crdt/  
   *Analysis of OT edge cases and CRDT advantages.*

8. **arXiv — "Coordination-free Collaborative Replication based on Operational Transformation"** (Sep 2024)  
   https://arxiv.org/html/2409.09934v1  
   *Academic research on OT-based collaborative editing.*

9. **Miro — "Introducing Miro Live Embed"**  
   https://miro.com/blog/introducing-miro-live-embed/  
   *Official Miro blog post on real-time embedded collaboration.*

10. **Liveblocks — "Presence" Documentation**  
    https://liveblocks.io/docs/use-cases/presence  
    *Reference implementation patterns for presence systems (cursors, avatar stacks).*

### CRDT Libraries Referenced

- **Yjs** — https://yjs.projects/software/ — Most popular CRDT framework for collaborative editing
- **Automerge** — https://automerge.org/ — Rust-based CRDT library
- **RGA (Replicated Growable Array)** — Sequence CRDT for text editing

---

*Report compiled by mir-08 (v1) on 2026-10-10. All information derived from public sources. Miro's internal implementation details are proprietary; this report synthesizes publicly available system design analysis, engineering blog posts, and established distributed systems patterns as applied to Miro's architecture.*
