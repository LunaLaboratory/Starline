# Figma Multiplayer Presence System — Research Report

**Agent:** fig-09  
**Date:** 2026-10-10  
**Status:** Complete

---

## Executive Summary

Figma's multiplayer presence system is a sophisticated real-time collaboration infrastructure that enables hundreds of users to see each other's cursors, avatars, and selections simultaneously on an infinite canvas. The system is architecturally separated into two distinct channels: **authoritative document state** (synced via a custom multiplayer protocol over WebSockets) and **ephemeral presence data** (cursors, viewport positions, and user identity). This separation allows presence updates to be fast and lossy while document changes remain consistent and ordered.

---

## 1. Cursor Rendering Approach

### 1.1 Rendering Technology

Figma renders cursors as part of its **WebGL/WebGPU canvas rendering pipeline**, not as DOM elements. The entire canvas — including design objects, UI chrome, and multiplayer cursors — is rendered on the GPU through a custom tile-based rendering engine.

- **WebGL (2015–2025):** Figma's original renderer used WebGL for all canvas rendering, including cursors. This was a bold choice at the time, as no other design tool used WebGL for complex 2D applications.
- **WebGPU (2025–present):** Figma migrated to WebGPU, unlocking compute shaders for blur rendering, MSAA (Multi-Sample Anti-Aliasing), and reduced CPU overhead via RenderBundles. This migration improved cursor rendering performance as part of the overall canvas pipeline.

### 1.2 Cursor Visual Design

Each multiplayer cursor consists of:
- **Arrow pointer** rendered in the user's assigned color
- **Name label** that appears on hover or during activity
- **Color coding** — each user has a distinct, deterministic color derived from their user ID

The cursor is rendered as a vector graphic within the WebGL scene, allowing it to scale smoothly with zoom and maintain crispness at any level.

### 1.3 Cursor States

| State | Visual | Trigger |
|-------|--------|---------|
| Idle | Cursor only | Default state |
| Active | Cursor + name label | Mouse movement or hover |
| Editing | Cursor + name + badge | User is actively editing an element |
| Away | Faded cursor (~50% opacity) | User idle or tab inactive |
| Hidden | Not rendered | User has cursors disabled or limit reached |

---

## 2. Avatar & User Identity System

### 2.1 Identity Model

Figma's identity system for multiplayer is built around the `User` and `ActiveUser` objects (exposed via the Plugin API):

```
User {
  id: string          // Unique user ID (persistent across sessions)
  name: string        // Display name ('Anonymous' for non-logged-in users)
  photoUrl: string    // Avatar image URL (from Gravatar or uploaded)
  color: string       // Multiplayer color (matches cursor and stamps)
  sessionId: number   // Unique per session (same user in different tabs = different sessionIds)
}

ActiveUser extends User {
  position: Vector | null   // Current cursor position on canvas
  viewport: Rect            // Current visible viewport bounds
}
```

### 2.2 Color Assignment

- **Deterministic from User ID:** A user's multiplayer color is derived from a hash of their user ID, ensuring the same color across all sessions and files.
- **Stable identity:** This allows users to track collaborators by color alone, even before reading name labels.
- **Color palette:** Figma uses a curated palette of distinct colors (red, coral, yellow, green, blue, purple, magenta) that are visually distinguishable and accessible.

### 2.3 Avatar Display

- **Top-right toolbar:** All active participants appear as avatar circles in the top-right corner of the editor.
- **Avatar sources:** User-uploaded photos, Gravatar integration, or auto-generated colored circles with initials.
- **Stacked avatar groups:** When many users are present, avatars stack with an overflow counter (+N).
- **Status indicators:** Avatars can show online/away/offline status dots.

### 2.4 Observation Mode

A unique Figma feature: clicking another user's avatar enters **Observation Mode**, which mirrors their viewport in real-time. This includes:
- Following their pan/zoom movements
- Seeing their cursor movements
- Watching their edits as they happen
- A colored border around the canvas in the followed user's color

---

## 3. Selection Highlighting for Other Users

### 3.1 Selection Sync

When a user selects objects on the canvas, their selection is broadcast to all other participants. This is rendered as:
- **Color-coded selection outlines** — each user's selection appears in their assigned multiplayer color
- **Selection rectangles** — showing which elements each person is working on
- **"Who is editing this" indicators** — tags on individual elements showing which user is interacting with them

### 3.2 Visual Differentiation

- Each user's selection is visually distinct through color coding
- Multiple users can have selections on the same canvas simultaneously
- Selections appear as overlaid highlights on top of the base design
- The system shows "important context: Who else is here? Where are they working?"

### 3.3 Conflict Prevention

- Selection highlighting serves as a soft conflict prevention mechanism
- Users can see what others are working on before making changes
- This reduces accidental overwrites and supports parallel work

---

## 4. Data Synchronization Strategy

### 4.1 Architecture Overview

Figma uses a **client/server architecture** with WebSockets:

```
Client A <-- WebSocket --> Multiplayer Server <-- WebSocket --> Client B
                                   |
                            In-Memory State
                                   |
                        Checkpoint (every 30-60s)
                                   |
                               S3 Storage
```

### 4.2 Two-Channel Design

Figma explicitly separates multiplayer into two independent channels:

| Channel | Data | Protocol | Persistence |
|---------|------|----------|-------------|
| **Document State** | Object properties, creation, deletion | Custom multiplayer protocol | Durable (checkpoints + journal) |
| **Presence** | Cursor position, viewport, user info | Ephemeral broadcast | None (transient) |

This separation is critical: presence data doesn't need to be stored permanently, doesn't need to be undoable, and doesn't need to be merged with a history of other changes.

### 4.3 Document State Sync

- **Server-authoritative:** The multiplayer server is the source of truth for document state
- **In-memory:** File state is held in memory on the server for fast access
- **Property-level sync:** Only changed properties are sent, not entire objects
- **Last-writer-wins:** For conflicting changes to the same property, the latest change wins
- **Object IDs:** Client-generated IDs include client ID to guarantee uniqueness
- **Transaction log:** A durable journal records all changes with sequence numbers for recovery
- **Checkpointing:** Full file state is serialized to binary, compressed, and uploaded to S3 every 30-60 seconds

### 4.4 Presence Data Sync

- **WebSocket broadcast:** Cursor positions are broadcast to all connected clients in real-time
- **No persistence:** Presence data is ephemeral and not stored
- **No ordering guarantees:** Presence updates are fire-and-forget
- **Lossy by design:** Dropped cursor updates are acceptable; the next update will correct the position

### 4.5 Offline Support

- Figma allows offline editing for arbitrary durations
- On reconnect: client downloads fresh document state, reapplies offline edits on top, then resumes WebSocket sync
- Presence is re-established on reconnect

---

## 5. Performance with Many Concurrent Users

### 5.1 Scale Limits

Figma enforces hard limits on multiplayer participation:

| Limit | Value | Behavior |
|-------|-------|----------|
| **Cursors displayed** | 200 | Additional cursors hidden; edit users prioritized |
| **People editing** | 200 | Additional users get view-only access |
| **Total participants** | 500 | Additional users get static view-only version |

### 5.2 Cursor Prioritization

When the 200-cursor limit is reached:
1. Cursors of users being **followed** are always shown (don't count toward limit)
2. Users with **edit access** are prioritized over view-only users
3. If a new user joins after the limit, their cursor is hidden (but they can still see others)

### 5.3 Server-Side Scaling

- **One process per document:** Each multiplayer document gets its own server process
- **Rust-based servers:** Figma rewrote multiplayer servers in Rust for dramatically improved performance
- **In-memory state:** All active file state is kept in memory for microsecond-level access
- **Connection partitioning:** All clients for a document connect to the same server instance

### 5.4 Client-Side Performance

- **WebGL/WebGPU rendering:** GPU-accelerated canvas rendering maintains 60fps
- **Tile-based rendering:** Only visible portions of the canvas are rendered
- **Viewport culling:** Off-screen objects are not rendered
- **WebAssembly:** Core logic and rendering engine use WASM for near-native performance
- **Dirty rectangle optimization:** Only changed regions are redrawn

### 5.5 Network Optimization

- **Binary protocol:** Figma overhauled its file format for efficient small message sizes
- **Delta updates:** Only changed properties are sent, not full objects
- **Batched changes:** Multiple changes can be batched into single messages
- **Throttling:** Cursor updates are throttled to prevent network flooding

---

## 6. Cursor Smoothing & Interpolation

### 6.1 The Problem

Mouse movement generates 60+ events per second. Broadcasting every event would:
- Overwhelm the network with excessive traffic
- Create unnecessary server load
- Cause rendering stutter from too many updates

### 6.2 Throttling Strategy

**Client-side throttling:**
- Sample mouse position at ~30Hz (every 33ms)
- Only send if position changed by >1 pixel
- Dispatch as small binary WebSocket messages

**Server-side throttling:**
- Aggregate cursor updates and broadcast batches every ~50ms
- Reduces fanout cost at high concurrency

### 6.3 Interpolation on Receiving Client

The receiving client gets cursor updates at ~30Hz but renders at 60fps. To bridge this gap:

1. **Buffer the last 2 received positions**
2. **Tween between them using `requestAnimationFrame`**
3. **If a new position arrives, smoothly transition to it**

This creates the perception of 60fps movement even though the server pushes at 30Hz.

### 6.4 Interpolation Techniques

Based on industry research and Figma's approach:

| Technique | Description |
|-----------|-------------|
| **Linear interpolation (lerp)** | Simple interpolation between last two known positions |
| **Spline interpolation** | Smooth curve through multiple recent positions (used by libraries like `perfect-cursors`) |
| **Dead reckoning** | Predict next position based on velocity, correct when new data arrives |
| **Buffer + replay** | Send batches of positions with timestamps, replay with fixed delay |

### 6.5 Latency Budget

| Latency | Perception |
|---------|------------|
| < 100ms | Feels real-time |
| 200-300ms | Noticeable but acceptable |
| > 500ms | Feels broken |

Figma targets sub-100ms latency for the entire round-trip (client -> server -> other clients).

### 6.6 Handling Edge Cases

- **Tab inactive:** `document.visibilityState` detects hidden tabs; pause sending updates and clear remote cursors
- **Network drops:** "Last seen" timeout (30 seconds) before declaring a user gone
- **Zombie cursors:** Server detects WebSocket close and broadcasts "user left" to all clients
- **Cursor fade-out:** 200ms fade transition when a user disconnects

---

## 7. Key Architectural Insights

### 7.1 Separation of Concerns

The most important architectural decision: **presence is separate from document state**. This allows:
- Presence to be fast and lossy
- Document state to be consistent and durable
- Independent scaling of each channel
- Different reliability guarantees

### 7.2 Server-Authoritative Design

The multiplayer server is authoritative for:
- Validation of all changes
- Ordering of operations
- Conflict resolution
- State persistence

### 7.3 Client-Side Optimism

For presence specifically:
- Cursor position is rendered locally immediately (optimistic)
- Remote cursors are rendered based on broadcast positions
- No acknowledgment needed for presence updates

### 7.4 Rendering Pipeline Integration

Cursors are not DOM overlays — they are integrated into the WebGL/WebGPU rendering pipeline, allowing:
- GPU-accelerated rendering
- Smooth zoom/pan with cursors
- Consistent visual style
- Better performance than DOM-based approaches

---

## 8. References & Sources

### Primary Sources (Figma Engineering Blog)

1. **"How Figma's multiplayer technology works"** — Figma Blog, 2019
   - https://www.figma.com/blog/how-figmas-multiplayer-technology-works/
   - Core architecture, WebSocket protocol, server design

2. **"Making multiplayer more reliable"** — Figma Blog, 2022
   - https://www.figma.com/blog/making-multiplayer-more-reliable/
   - Transaction log, checkpointing, journal consistency

3. **"Multiplayer Editing in Figma"** — Figma Blog, 2016
   - https://www.figma.com/blog/multiplayer-editing-in-figma/
   - Original multiplayer announcement, cursor/selection display

4. **"Figma rendering: Powered by WebGPU"** — Figma Blog, 2025
   - https://www.figma.com/blog/figma-rendering-powered-by-webgpu/
   - WebGPU migration, rendering pipeline

5. **"Building a professional design tool on the web"** — Figma Blog, 2015
   - https://www.figma.com/blog/building-a-professional-design-tool-on-the-web/
   - WebGL rendering engine, custom cursor implementation

6. **"Keeping Figma Fast"** — Figma Blog, 2023
   - https://www.figma.com/blog/keeping-figma-fast
   - Performance optimization, frame time metrics

7. **"File loading, dragging & zooming is up to 3x faster"** — Figma Blog, 2024
   - https://www.figma.com/blog/figma-faster
   - WebAssembly optimizations, renderer improvements

### Figma Developer Documentation

8. **ActiveUser API** — Figma Developer Docs
   - https://developers.figma.com/docs/plugins/api/ActiveUser
   - User identity model, position, viewport, color

9. **User API** — Figma Developer Docs
   - https://developers.figma.com/docs/plugins/api/User
   - User ID, name, photoUrl, color, sessionId

### Figma Help Center

10. **"How many people can be in a file at once?"** — Figma Help Center
    - https://help.figma.com/hc/en-us/articles/1500006775761
    - 200 cursor limit, 200 editors, 500 participants

11. **"Update your name or avatar"** — Figma Help Center
    - https://help.figma.com/hc/en-us/articles/360041034433
    - Avatar system, Gravatar integration

12. **"Present to collaborators using spotlight"** — Figma Help Center
    - https://help.figma.com/hc/en-us/articles/360040322673
    - Observation mode, follow system

### Secondary Sources

13. **"Build Real-Time Collaborative Cursors: Figma-Style Presence"** — techinterview.org, 2026
    - https://www.techinterview.org/post/3233475141/build-real-time-collaborative-cursors
    - Throttling, interpolation, presence layer architecture

14. **"How Real-Time Multiplayer Cursors Work in Figma and Google Docs"** — Plain English, 2026
    - https://javascript.plainenglish.io/how-real-time-multiplayer-cursors-work-in-figma-and-google-docs-ot-vs-crdt-fba591f3665c
    - Ephemeral presence channel, Awareness protocol comparison

15. **"perfect-cursors"** — GitHub (steveruizok)
    - https://github.com/steveruizok/perfect-cursors
    - Spline interpolation for multiplayer cursors (used in tldraw)

16. **"How to Animate Multiplayer Cursors"** — Hacker News discussion, 2022
    - https://news.ycombinator.com/item?id=31987713
    - Community discussion of interpolation techniques

17. **"Figma's Multiplayer Cursor Sync: A 2026 Architecture Update"** — ML Systems Review
    - https://mlsystemsreview.com/figma-multiplayer-2026-update
    - Hybrid architecture analysis

---

## 9. Summary for Implementation

When building a Figma-like multiplayer presence system, the key takeaways are:

1. **Separate presence from document state** — different channels, different guarantees
2. **Use WebSockets with binary messages** — efficient, low-latency transport
3. **Throttle cursor updates to ~30Hz** — don't send every mouse event
4. **Interpolate on the receiving client** — buffer last 2 positions, tween with rAF
5. **Derive color from user ID hash** — stable identity across sessions
6. **Render cursors in the canvas pipeline** — not as DOM overlays
7. **Enforce hard limits** — 200 cursors, prioritize editors and followed users
8. **Handle disconnections gracefully** — fade out cursors, use last-seen timeouts
9. **Target sub-100ms latency** — the threshold for "feels real-time"
10. **Use server-authoritative architecture** — for document state, not necessarily for presence
