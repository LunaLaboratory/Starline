# Miro Multiplayer Presence System — Research Report

**Agent:** mir-09  
**Date:** 2026-10-10  
**Scope:** Cursor rendering, avatar/identity, viewport synchronization, data broadcast architecture, performance optimization, and cursor smoothing/interpolation.

---

## Executive Summary

Miro's multiplayer presence system is the layer that makes collaborative boards feel alive: remote cursors gliding across the canvas, colored avatars with name tags, selection highlights, live viewport indicators in the minimap, and the ability to "follow" another user's view. Architecturally, Miro makes a deliberate and critical separation between **ephemeral presence data** (cursor positions, viewport bounds, selections) and **durable board state** (object creations, moves, style changes). Presence data flows through a fast, lossy, fire-and-forget channel — it is never persisted, never conflict-resolved, and tolerates packet loss because the next update simply overwrites the previous one. Board operations, by contrast, flow through a reliable, ordered pipeline with conflict resolution (CRDTs / Operational Transformation).

This separation is the foundational decision that allows Miro to scale to 100+ concurrent editors on a single board while maintaining sub-150ms perceived latency.

---

## 1. Cursor Rendering

### 1.1 Architecture Overview

Remote cursors in Miro are rendered as an **overlay layer** on top of the main canvas. The rendering pipeline operates in layers:

1. **Board objects layer** — shapes, sticky notes, connectors, frames, images rendered via Canvas 2D API or WebGL.
2. **Selection highlights layer** — visual indicators of what each remote user has selected.
3. **Cursor/avatar layer** — remote cursor pointers, name tags, and viewport outlines drawn on top of everything else.

This layered approach ensures that presence visuals never interfere with board object rendering performance.

### 1.2 Cursor Visual Design

Each remote cursor is rendered as:
- A **colored pointer arrow** (the cursor icon itself)
- A **name tag label** adjacent to the cursor showing the user's display name
- A **color-coded selection highlight** around objects the user currently has selected

The color is assigned per-user and remains consistent throughout the session, allowing users to track specific collaborators across the board.

### 1.3 Update Frequency

Cursor position updates are broadcast at **10–30Hz per user**. This is significantly higher than typical collaborative document editors because cursor movement is the primary "awareness" signal in a spatial canvas. The update rate balances:
- **Smoothness**: Higher rates produce more fluid cursor motion
- **Bandwidth**: Each update is small (position + user ID) but multiplies across all viewers
- **Server load**: Every connected client receives every other client's cursor updates

### 1.4 Client-Side Interpolation

Despite receiving updates at 10–30Hz, the client **renders cursors at 60fps** using interpolation. This is critical for perceived smoothness. The client buffers recent cursor positions and interpolates between them during each animation frame, creating the illusion of fluid motion even when network updates arrive in discrete steps.

---

## 2. Avatar System and User Identity

### 2.1 User Identity Model

Miro's presence system identifies users through an `OnlineUserInfo` structure:

```typescript
interface OnlineUserInfo {
  id: string;    // Unique user identifier
  name: string;  // Display name shown in cursor labels
}
```

This is the minimal identity payload — sufficient for presence display without transmitting sensitive profile data over the ephemeral channel.

### 2.2 Visual Identity Elements

User identity is conveyed through multiple visual channels:

| Element | Purpose | Persistence |
|---|---|---|
| **Cursor color** | Distinguish between users at a glance | Consistent per session |
| **Name tag** | Identify who is who | Shown near cursor |
| **Avatar/image** | Profile picture in UI chrome (toolbar, minimap) | Loaded from user profile |
| **Selection color** | See what each user is working on | Real-time highlight |
| **Viewport outline** | See where each user is looking | Real-time rectangle on canvas/minimap |

### 2.3 Online User Discovery

Clients retrieve the list of currently online users via:

```typescript
const onlineUsers = await miro.board.getOnlineUsers();
```

This returns all users currently viewing the board. The list is maintained by the presence service and updated as users join/leave.

---

## 3. Viewport Synchronization (Following Users)

### 3.1 Follow Mode

Miro provides a first-class "follow" mechanism through the `attention` namespace. When User A follows User B:
- User A's viewport mirrors User B's viewport in real-time
- User A sees exactly what User B sees (same pan position, same zoom level)
- If User B navigates to a different area, User A's view follows automatically

This is implemented through the Web SDK's attention API:

```typescript
// Start following a user
await miro.board.collaboration.attention.follow(followedUser);

// Check if currently following someone
const isFollowing = await miro.board.collaboration.attention.isFollowing();

// Get who you're following
const followedUser = await miro.board.collaboration.attention.getFollowedUser();

// Stop following
await miro.board.collaboration.attention.unfollow();
```

### 3.2 Session-Based Following

Following operates within the context of **collaboration sessions**. A session is a scoped collaborative experience on a board:

```typescript
// Start a collaborative session
const session = await miro.board.collaboration.startSession({
  name: 'My session',
  color: '#FF0000',       // optional
  description: 'Workshop'  // optional
});

// Have specific users follow a target user
await miro.board.collaboration.attention.follow(followedUser, {
  followers: [userA, userB]  // multiple followers
});
```

Key constraints:
- Users cannot follow themselves
- All followers must be in the same collaboration session
- The follow operation times out after 3 seconds if not acknowledged

### 3.3 Zoom-to-User Navigation

For scenarios where full viewport following is too restrictive, Miro provides `zoomTo()` — which navigates a user's viewport to center on specific board items:

```typescript
// Zoom a user to a specific sticky note
await miro.board.collaboration.zoomTo(user, stickyNote);

// Zoom a user to multiple items (may zoom out to fit all)
await miro.board.collaboration.zoomTo(user, [item1, item2, item3]);
```

This is particularly useful for facilitators who want to direct attention without forcing continuous following.

### 3.4 Viewport Broadcasting

Each user's current viewport bounds (visible rectangle of the canvas) are broadcast as part of presence data. This enables:
- **Minimap indicators**: Small rectangles on the minimap showing where each user is looking
- **Viewport outlines**: Optional rectangle overlays on the main canvas
- **Proximity awareness**: Knowing when another user is looking at the same area as you

---

## 4. Data Broadcast Architecture

### 4.1 Architectural Separation

Miro's most important architectural decision for presence is the **complete separation** of presence data from board operations:

```
┌─────────────────────────────────────────────────────────┐
│                    Board State Pipeline                  │
│  ┌──────────┐    ┌──────────────┐    ┌───────────────┐  │
│  │ Client   │───▶│ Conflict     │───▶│ Durable       │  │
│  │ Edit     │    │ Resolution   │    │ Operation Log │  │
│  └──────────┘    │ (CRDT/OT)    │    └───────────────┘  │
│                  └──────────────┘                        │
│  Reliable • Ordered • Persistent • Conflict-resolved    │
└─────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────┐
│                   Presence Pipeline                      │
│  ┌──────────┐    ┌──────────────┐    ┌───────────────┐  │
│  │ Client   │───▶│ In-Memory    │───▶│ All Subscribers│ │
│  │ Position │    │ Pub/Sub      │    │ (Fire & Forget)│ │
│  └──────────┘    └──────────────┘    └───────────────┘  │
│  Lossy • Unordered • Ephemeral • No conflict resolution │
└─────────────────────────────────────────────────────────┘
```

### 4.2 Presence Data Payload

Presence updates include:
- **Cursor position** (x, y coordinates on the infinite canvas)
- **Selected objects** (list of object IDs the user currently has selected)
- **Viewport bounds** (visible rectangle: x, y, width, height or scale)
- **User identity** (id, name, color)

### 4.3 Broadcast Mechanism

Presence updates are broadcast via an **in-memory pub/sub system** (such as Redis Pub/Sub or a purpose-built broker) scoped to the board or viewport region:

1. Client sends presence update to the presence service
2. Presence service publishes to the board's channel
3. All subscribers (other clients viewing the same board) receive the update
4. The broker immediately discards the message — no persistence, no replay

This is a fire-and-forget pattern:
- **No acknowledgments**: The sender doesn't know if anyone received it
- **No ordering**: Updates may arrive out of order (acceptable because each update is a complete absolute position, not a delta)
- **No retransmission**: Lost packets are simply lost; the next update overwrites

### 4.4 Update Frequency and Throttling

| Data Type | Update Rate | Throttling |
|---|---|---|
| Cursor position | 10–30Hz | Client-side throttling; batch rapid movements |
| Selection changes | On change only | Sent immediately when selection changes |
| Viewport bounds | On change only | Sent when user pans/zooms |
| User join/leave | Event-driven | Sent once on session start/end |

For high-frequency updates like continuous dragging, Miro applies **client-side batching**: rather than sending every mouse movement event, the client samples the cursor position at a fixed rate (e.g., 30 samples per second) and sends those samples. This prevents network flooding while maintaining smooth cursor tracking.

### 4.5 Scaling Presence Traffic

At scale, presence traffic can exceed board operation traffic by **10x or more**. The separation prevents this high-volume ephemeral data from creating backpressure on the durable operation pipeline, which would directly degrade collaboration latency for actual board edits.

---

## 5. Performance with Many Users

### 5.1 Viewport Virtualization

The most critical performance optimization for rendering is **viewport virtualization**: only objects visible within the user's current viewport (plus a buffer zone) are rendered. This means:

- A board with 50,000 objects renders only the ~50–200 visible at any time
- Memory and GPU usage is proportional to visible objects, not total board objects
- Frame times remain constant regardless of board size

### 5.2 Spatial Indexing with Quad-Trees

Objects are indexed using a **quad-tree** data structure that recursively subdivides the 2D canvas into four quadrants. This enables efficient spatial queries:

- "Find all objects within this rectangular viewport" → O(log n + k) where k is the result count
- Objects are incrementally added/moved/deleted in the quad-tree as operations arrive
- For very dense boards, an R-tree variant may substitute for better overlapping bounding box handling

### 5.3 Rendering Technology

Miro renders the canvas using **Canvas 2D API or WebGL** rather than DOM-based SVG:

- **Canvas 2D**: Used for simpler elements, lower overhead
- **WebGL**: Used for complex visual effects (shadows, gradients, large object counts)
- Both bypass the DOM entirely, drawing directly to a GPU-backed bitmap
- SVG/DOM approaches fail at scale because browsers struggle with tens of thousands of DOM nodes

### 5.4 Client-Side Caching

The client maintains a local cache of:
- Full object state for the current viewport plus a buffer zone
- Presence data for all online users
- User profile information (avatars, names)

Small pan movements are served entirely from the local cache without server requests. Only when the user navigates beyond the buffer does the client request new data.

### 5.5 Performance Targets

| Metric | Target | Degradation Threshold |
|---|---|---|
| Frame rate | 60fps | Graceful degradation to 30fps on extreme boards |
| Remote propagation latency | < 150ms | > 300ms breaks collaboration illusion |
| Local edit response | < 16ms (one frame) | Immediate local optimistic application |
| Concurrent users per board | 100+ | Multiple collaboration servers beyond 200 |
| Board object count | 50,000+ | Spatial sharding for extreme boards |

### 5.6 Scaling Strategies

Miro scales across three distinct axes:

1. **Board size scaling** (object count): Spatial sharding splits very large boards across multiple collaboration server partitions. Cross-partition object moves are atomic delete-in-source + create-in-destination pairs.

2. **Concurrency scaling** (users per board): A single collaboration server handles 50–200 concurrent WebSocket connections. Beyond that, multiple servers serve the same board with a shared operation log for consistency.

3. **Organizational scaling** (total boards/users): Boards are distributed across clusters using consistent hashing. Standard database replication and caching for metadata.

---

## 6. Cursor Smoothing and Interpolation

### 6.1 The Interpolation Problem

Network-delivered cursor positions arrive at discrete intervals (10–30Hz), but displays refresh at 60Hz (or higher). Without interpolation, cursors would appear to "jump" between positions, creating a stuttering, unpleasant experience.

### 6.2 Client-Side Interpolation

Miro's client rendering pipeline interpolates remote cursor positions at display refresh rate:

1. **Buffer recent positions**: The client maintains a short history of recent cursor positions with timestamps
2. **Interpolate at render time**: For each animation frame, the client calculates an interpolated position between the two most recent received positions, based on the current time
3. **Render smoothly**: The interpolated position is used for drawing, creating fluid motion

This means even if presence updates arrive at 15Hz, the cursor appears to move at 60fps.

### 6.3 Dead Reckoning / Extrapolation

In addition to interpolation (which smooths between known positions), the client may use **extrapolation** (dead reckoning) to predict where the cursor is heading when network updates are delayed:

- If the last two positions show movement in a direction, the client can project forward
- This masks network latency but can cause overshooting if the user changes direction
- Miro likely uses a conservative extrapolation factor to avoid jarring corrections

### 6.4 Server-Side Throttling

To prevent presence flooding, the server (and client) apply rate limiting:

- **Client-side throttling**: Cursor position samples are capped at ~30 sends/second
- **Batching**: Rapid cursor movements are batched into periodic updates rather than sent as individual events
- **Delta compression**: If supported, only position changes are sent rather than absolute positions

### 6.5 Visual Smoothing Techniques

Beyond positional interpolation, Miro applies visual smoothing:

- **Easing curves**: Cursor movement between update points uses ease-in-out curves rather than linear interpolation
- **Trail effects**: Subtle motion trails can make cursor movement feel more natural
- **Faded transitions**: When a cursor teleports (e.g., user quickly pans to a different area), the cursor may fade out and fade in at the new position rather than visibly jumping

---

## 7. Presence Lifecycle

### 7.1 Session Lifecycle

```
User opens board
       │
       ▼
Presence service registers user ───▶ Broadcast "user joined" to all
       │
       ▼
User moves cursor / changes selection / pans viewport
       │
       ▼
Client sends presence updates (10-30Hz) ───▶ Broadcast to all other clients
       │
       ▼
User closes board / disconnects
       │
       ▼
Presence service removes user ───▶ Broadcast "user left" to all
```

### 7.2 Reconnection Handling

Presence is ephemeral by design, so reconnection is simple:
- On reconnect, the client re-registers with the presence service
- Current cursor position is sent as a fresh update
- No historical presence data needs to be replayed (it's gone by design)
- Board state is re-synced through the durable operation log (separate from presence)

### 7.3 Graceful Degradation

If the presence service is degraded:
- Users can still see and edit board objects normally
- Cursors may freeze or disappear temporarily
- No data loss occurs (presence is ephemeral)
- When presence recovers, cursors jump to current positions

---

## 8. Web SDK API Surface

### 8.1 Key Methods

| Method | Purpose |
|---|---|
| `miro.board.getOnlineUsers()` | Get list of users currently on the board |
| `miro.board.getUserInfo()` | Get current user's info |
| `miro.board.collaboration.startSession(props)` | Start a collaborative session |
| `miro.board.collaboration.getSessions()` | List active sessions |
| `miro.board.collaboration.attention.follow(user, options?)` | Start following a user |
| `miro.board.collaboration.attention.unfollow(options?)` | Stop following |
| `miro.board.collaboration.attention.isFollowing()` | Check follow status |
| `miro.board.collaboration.attention.getFollowedUser()` | Get followed user info |
| `miro.board.collaboration.zoomTo(user, items)` | Zoom user to board items |
| `miro.board.viewport.zoomTo(items)` | Zoom local viewport to items |

### 8.2 Events

| Event | Trigger |
|---|---|
| `sessions:started` | A collaboration session has started |
| `sessions:ended` | A collaboration session has ended |
| `user-joined` | A user joined the session |

### 8.3 Rate Limits

All collaboration/attention methods are subject to **Level 1 rate limits** as defined in Miro's developer documentation.

---

## 9. Comparison with Industry Patterns

| Aspect | Miro | Google Docs | Figma | Excalidraw |
|---|---|---|---|---|
| Presence channel | Separate fire-and-forget | Integrated with OT | Proprietary CRDT | Ephemeral (WebRTC) |
| Cursor update rate | 10–30Hz | ~10Hz | 60Hz | 30Hz |
| Interpolation | Client-side at 60fps | Minimal | 60fps native | Client-side |
| Follow mode | Full viewport sync | N/A | Observer mode | N/A |
| Avatar display | Color + name + cursor | Color + name | Color + avatar | Color + name |
| Scale (users/board) | 100+ | 50+ | 100+ | ~50 |

---

## 10. Key Takeaways

1. **Presence is architecturally separate from board state.** This is the single most important design decision. Board operations are reliable, ordered, and conflict-resolved. Presence is ephemeral, lossy, and fire-and-forget.

2. **Client-side interpolation makes 15Hz updates look like 60fps motion.** The rendering pipeline bridges the gap between network update rate and display refresh rate.

3. **Viewport virtualization keeps rendering performance constant** regardless of board size. Only visible objects are rendered.

4. **The follow mechanism is session-scoped and facilitator-controlled.** It enables presentation-style collaboration where one user leads and others follow.

5. **Presence traffic can be 10x board operation traffic at scale.** The separation prevents this from degrading the critical editing pipeline.

6. **Spatial indexing (quad-trees) enables efficient viewport queries** on boards with tens of thousands of objects.

7. **Graceful degradation is built in.** If presence fails, the board remains fully functional — you just can't see cursors temporarily.

---

## References and Sources

1. **Educative.io — Miro System Design Explained**  
   https://www.educative.io/blog/miro-system-design  
   *Comprehensive system design breakdown covering presence architecture, cursor interpolation, rendering pipeline, and scaling strategies.*

2. **Miro Developer Platform — Collaboration Reference**  
   https://developers.miro.com/docs/websdk-reference-collaboration  
   *Official Web SDK API documentation for sessions, zoomTo, and collaboration events.*

3. **Miro Developer Platform — Attention Reference**  
   https://developers.miro.com/docs/websdk-reference-attention  
   *Official API documentation for follow/unfollow viewport synchronization.*

4. **Miro Developer Platform — Board Reference**  
   https://developers.miro.com/docs/websdk-reference-board  
   *Board API including getOnlineUsers for presence discovery.*

5. **Canva Engineering — Real-time Mouse Pointers**  
   https://www.canva.projects/software/blog/engineering/realtime-mouse-pointers/  
   *Comparative industry perspective on cursor presence architecture (backend-centric vs. P2P).*

6. **Miro System Design Interview Guide**  
   https://www.systemdesignhandbook.com/guides/miro-system-design-interview/  
   *Additional context on presence requirements and message volume challenges.*

7. **Miro Web SDK Developer Q&A (YouTube)**  
   https://www.youtube.com/watch?v=9Rdyef8U69w  
   *Official developer relations content on building collaborative apps.*

---

*Report compiled from publicly available documentation and system design analyses. Miro's internal implementation details are proprietary; this report synthesizes publicly documented architecture and observable behavior.*
