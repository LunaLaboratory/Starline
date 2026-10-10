# Miro Frame System Research Report

**Agent**: mir-06  
**Date**: 2026-10-10  
**Status**: Complete

---

## 1. Frame Concept and Data Model

### 1.1 What Are Frames?

Frames are container objects in Miro that add structure to board content. They function as:

- **Organizational units** — group related content together on an infinite canvas
- **Navigation anchors** — enable quick jumping between sections of a board
- **Presentation slides** — serve as the basic unit for full-screen presenting
- **Export boundaries** — define what gets included when exporting as PDF/images

A frame is essentially a rectangular boundary with a title, background color, and the ability to contain other board items as children.

### 1.2 Data Model (API Perspective)

From the Miro REST API v2, a `FrameItem` has the following structure:

| Field | Type | Description |
|-------|------|-------------|
| `id` | string | Unique identifier (e.g., `"3458764517517819000"`) |
| `type` | string | Always `"frame"` |
| `data` | FrameData | Contains title, format, type, showContent |
| `style` | FrameStyle | Contains fillColor |
| `position` | Position | x, y coordinates with origin and relativeTo |
| `geometry` | Geometry | width, height, rotation |
| `createdAt` | date-time | Creation timestamp (ISO 8601 UTC) |
| `createdBy` | User reference | Who created the frame |
| `modifiedAt` | date-time | Last modification timestamp |
| `modifiedBy` | User reference | Who last modified |
| `links` | WidgetLinks | `self` and `related` URLs |

#### FrameData Object

| Field | Type | Values |
|-------|------|--------|
| `title` | string | Display name at top of frame |
| `format` | string | `custom`, `desktop`, `phone`, `tablet`, `a4`, `letter`, `ratio_1x1`, `ratio_4x3`, `ratio_16x9` |
| `type` | string | `freeform`, `heap`, `grid`, `rows`, `columns`, `unknown` |
| `showContent` | boolean | Hide/reveal content inside frame (Enterprise only) |

#### FrameStyle Object

| Field | Type | Description |
|-------|------|-------------|
| `fillColor` | string | Hex color value. Default: `#ffffffff` (transparent). Available palette: `#f5f6f8`, `#d5f692`, `#d0e17a`, `#93d275`, `#67c6c0`, `#23bfe7`, `#a6ccf5`, `#7b92ff`, `#fff9b1`, `#f5d128`, `#ff9d48`, `#f16c7f`, `#ea94bb`, `#ffcee0`, `#b384bb`, `#000000` |

#### Position Object

| Field | Type | Description |
|-------|------|-------------|
| `x` | number | X coordinate (board center = 0,0) |
| `y` | number | Y coordinate |
| `origin` | string | Only `"center"` supported |
| `relativeTo` | string | `"canvas_center"` or `"parent_top_left"` |

#### Geometry Object

| Field | Type | Description |
|-------|------|-------------|
| `width` | number | Width in pixels |
| `height` | number | Height in pixels |
| `rotation` | number | Degrees (positive = clockwise, negative = counter-clockwise) |

---

## 2. Frame Creation and Management

### 2.1 Creating Frames

**UI Methods:**

1. **Toolbar method**: Click the Frame icon in the left Creation toolbar, then drag and drop onto the board
2. **Hotkey method**: Press `F` and click anywhere on the board
3. **Drag method**: Click and drag directly on the board to draw a frame
4. **Wrap method**: Select existing objects → right-click → three dots (...) → "Create frame"

**Template-based creation:**
- Open the frames tool and click "View templates" to access pre-set presentation/slide templates

### 2.2 API Creation

```
POST /v2/boards/{board_id}/frames
```

**Required scope**: `boards:write`  
**Rate limit**: Level 2

**Request body** (FrameCreateRequest):

```json
{
  "data": {
    "format": "custom",
    "title": "My Frame",
    "type": "freeform",
    "showContent": true
  },
  "style": {
    "fillColor": "#ffffffff"
  },
  "position": {
    "x": 0,
    "y": 0
  },
  "geometry": {
    "width": 800,
    "height": 600
  }
}
```

**Note**: Only `format: "custom"` and `type: "freeform"` are currently supported for creation.

### 2.3 Deleting Frames

- **UI**: Select frame → three dots (...) → Delete. Hotkeys: `Backspace` or `Delete` when frame title is selected.
- **Bulk delete**: Multi-select frames (Shift+click or selection box) → filter to Frame → three dots → Delete
- **API**: `DELETE /v2/boards/{board_id}/items/{item_id}`

### 2.4 Renaming Frames

- Double-click the frame heading and type a new name
- Or: Context menu → three dots (...) → "Rename frame"

### 2.5 Moving Frames

- Switch to select tool
- Click and drag the frame's border or title
- Moving a parent frame moves all nested children

### 2.6 Duplicating Frames

- **Shortcut**: `Ctrl/Cmd + D`
- If the frame title contains a date, it auto-increments (years → next year, days → next day)
- Content inside the frame is also duplicated

### 2.7 Grouping and Locking

- **Group**: Multi-select frames → Group icon in context menu
- **Lock**: Lock prevents accidental movement. Can be applied to the frame itself or to all objects within a frame. Lock/unlock availability depends on plan type and access level.

### 2.8 Copy/Paste Between Frames

- Content pasted into a destination frame maintains its original x-y coordinates (aligned to top-left corner)
- If destination frame is different size, content may appear outside the frame edges

---

## 3. Containment System

### 3.1 Parent-Child Relationship

Frames implement a **parent-child hierarchy**:

- A **frame is a parent item**
- All items placed within the frame are **child items**
- Children reference their parent via `parent_item_id`

### 3.2 Adding Objects to Frames

Objects automatically become children of a frame when:
- They are created inside the frame boundaries
- They are dragged into the frame
- Objects already on the board are selected and "Create frame" is used to wrap them

**Important**: Sometimes objects placed under a frame don't immediately attach. Fix: select the objects and slightly move them to trigger the attachment.

### 3.3 API: Getting Items Within a Frame

```
GET /v2/boards/{board_id}/items?parent_item_id={frame_id}&limit={limit}&cursor={cursor}
```

**Parameters**:
- `parent_item_id` (required): The frame ID
- `limit`: 10-50 (default 10)
- `cursor`: For pagination
- `type`: Filter by item type (`app_card`, `card`, `document`, `embed`, `frame`, `image`, `shape`, `sticky_note`, `text`)

**Response** includes:
- `data[]`: Array of GenericItem objects
- `total`: Total count
- `cursor`: Next page cursor
- `links`: Pagination navigation (first, last, next, prev, self)

### 3.4 Nested Frames

- Frames can be placed inside other frames (unlimited nesting depth)
- Drag a frame onto another frame to nest it
- Hold `Cmd` (Mac) or `Ctrl` (Windows) while dragging to overlay without nesting
- Nested frames move with their parent
- Nested frames do NOT appear in the Frames panel or presentation mode
- Nested frame titles are hidden until hover/selection
- Only top-level (parent) frames appear in the Frames panel to preserve presentation experience

### 3.5 Frame Visibility (Hidden Frames)

- Available to: Board owners and co-owners (Education, Starter, Business, Enterprise)
- Hidden frame content is invisible to all board participants
- Participants see a blank frame with a closed eye icon
- Objects placed on top of a hidden frame go under the placeholder but remain editable
- Comments and titles of hidden frames are still visible
- Participants cannot copy/duplicate hidden frames until revealed

---

## 4. Frame Resizing and Scaling

### 4.1 Manual Resizing

- Select the frame by clicking its border or title
- Drag the frame borders/corners to adjust size
- Frame ratio can be changed via the context menu (three dots)

### 4.2 Frame Formats and Ratios

Preset formats available in the API data model:

| Format | Use Case |
|--------|----------|
| `custom` | User-defined dimensions |
| `desktop` | Desktop screen presentation |
| `phone` | Mobile portrait layout |
| `tablet` | Tablet layout |
| `a4` | A4 paper ratio |
| `letter` | US Letter paper ratio |
| `ratio_1x1` | Square (1:1) |
| `ratio_4x3` | Standard presentation (4:3) |
| `ratio_16x9` | Widescreen presentation (16:9) |

### 4.3 Precision Tools

- **Enable dimensions** in board settings to create frames with exact pixel measurements
- Dimensions display allows consistent frame sizing across the board

### 4.4 Frame Types (Layout Behavior)

| Type | Behavior |
|------|----------|
| `freeform` | No automatic layout — children positioned freely |
| `heap` | Children stack/heap automatically |
| `grid` | Children arranged in a grid pattern |
| `rows` | Children arranged in rows |
| `columns` | Children arranged in columns |
| `unknown` | Unspecified/legacy behavior |

**Note**: Only `freeform` is currently supported for API creation.

---

## 5. Frame Presentation Mode

### 5.1 Overview

Frames serve as the fundamental unit of Miro's presentation system. Each frame becomes a "slide" in presentation mode.

### 5.2 Starting a Presentation

- Click the **Present** button in the top-right Collaboration toolbar
- Or click Present from the Frames panel
- Available on: desktop browser, desktop app, tablet browser, mobile app
- Available for: Free, Starter, Business, Enterprise plans
- Who can present: Board owners, co-owners, and editors (not visitors)

### 5.3 Presentation Experience

- Full-screen view with frames displayed as slides
- Board tools and frame titles are hidden
- Navigate between frames using arrow keys or toolbar controls
- Exit with `Escape` key or "Stop" button

### 5.4 Frames Panel

Accessed from the bottom-right "Frames and Layers" icon → "Frames".

Features:
- View all top-level frames as thumbnails
- Drag-and-drop reordering of frames (sets presentation order)
- Multi-select frames (Ctrl/Cmd+click) for bulk operations
- List view toggle (three dots → List View) for text-based frame listing
- Per-frame options: Hide, Export, Copy link, Delete, Add frame

### 5.5 Organize Frames (Auto-Arrange)

- Automatically sorts frames by their board position: left-to-right, top-to-bottom
- Accessible from the three-dots menu in the Frames panel
- Undo button available to revert auto-arrangement

### 5.6 Interactive Presentation Mode Features

#### Presenter Notes
- Private notes visible only to the presenter
- Accessible from: board view (Frames panel → three dots → Presenter notes) OR during presentation (Preferences → Presenter notes)
- Appears in a separate window

#### Attention Management
- **Lightbox effect**: Dark background toggle creates a black border around the current frame; fades when panning away
- **Click to zoom**: Click any frame to spotlight/zoom into it during presentation

#### Audience Interaction
- Participants see a modal to join the presentation
- Once joined, they follow the presenter's view
- "Return to presenter" button to snap back to presenter's view
- Participants can use reactions and raise hands
- Participants can use creation tools if allowed by presenter

#### Activity Apps (Starter, Business, Enterprise, Education)
- **Breakout frames**: Split audience into groups
- **Timer**: Countdown for activities
- **Voting**: Poll the audience

#### Presenter Handoff/Takeover
- **Handoff**: Current presenter can pass control to another participant
- **Takeover**: Another editor can take control from the current presenter
- Both transition the previous presenter to audience view
- Audience is notified of presenter change

### 5.7 Frame Ordering in Presentation

- Presentation order = order in the Frames panel
- Drag-and-drop reordering in the Frames panel
- "Organize frames" auto-sorts by board position (left→right, top→bottom)
- Nested frames are excluded from presentation

### 5.8 Sharing Frame Links

- Select frame → three dots (...) → "Copy link"
- Links directly to a specific frame on the board
- Useful for directing collaborators to specific content sections

---

## 6. Frame Templates

### 6.1 Built-in Templates

Miro provides pre-set frame templates accessible via the Frames tool → "View templates". These include:

- Presentation slide templates (16:9, 4:3, square)
- Device mockup templates (desktop, phone, tablet)
- Paper format templates (A4, Letter)
- Custom ratio templates (1:1, 4:3, 16:9)

### 6.2 Template Categories

From Miro's template ecosystem:

| Category | Examples |
|----------|----------|
| **Presentation** | Title slides, Agenda slides, Content slides, Q&A slides |
| **Workshop** | Icebreakers, Brainstorming, Retrospectives, Prioritization |
| **Planning** | Roadmaps, Timelines, Kanban boards, Sprint planning |
| **Design** | Wireframes, User journeys, Empathy maps, Service blueprints |
| **Strategy** | SWOT, Business model canvas, OKR frameworks |

### 6.3 Miroverse Community Templates

- 7000+ community-published templates available at miro.com/templates/
- Templates include pre-configured frames with sample content
- Can be customized and saved for team use

### 6.4 Template Customization

- Templates can be modified after insertion
- Styles can be applied for brand consistency
- Custom templates can be saved and shared across teams
- Company-branded templates maintain consistent frame styling

---

## 7. Frame Export

### 7.1 Export Options

- **Single frame**: Select frame → three dots (...) → Export
- **Multiple frames**: Multi-select → filter to Frames → three dots → Export
- **Entire board**: Export all content as PDF/image

### 7.2 Export Formats

- PDF (presentation-style, one frame per page)
- Image formats (PNG/JPG of frame contents)

### 7.3 API Export Limitation

> **Note**: Miro's REST API does not currently support exporting frames as images. This feature is on the backlog but has no estimated release date.

---

## 8. Summary of Key Design Principles

1. **Container model**: Frames are parent containers that own their children
2. **Presentation-first**: The Frames panel IS the presentation outline
3. **Flexible nesting**: Unlimited depth, but only top-level frames present
4. **Non-destructive**: Deleting a frame doesn't delete its content
5. **Position-absolute**: Children use absolute coordinates; pasting between differently-sized frames may misalign content
6. **Visual hierarchy**: Color, size, and nesting communicate structure
7. **Collaborative**: Multiple presenters, handoff capability, audience interaction tools

---

## 9. References and Sources

| Source | URL | Access Date |
|--------|-----|-------------|
| Miro Help Center — Frames | https://help.miro.com/hc/en-us/articles/360018261813-Frames | 2026-10-10 |
| Miro Help Center — Interactive Presentation Mode | https://help.miro.com/hc/en-us/articles/8512850754962-Interactive-Presentation-Mode | 2026-10-10 |
| Miro Developer API — Create Frame | https://developers.miro.com/reference/create-frame-item | 2026-10-10 |
| Miro Developer API — Get Items Within Frame | https://developers.miro.com/reference/get-items-within-frame | 2026-10-10 |
| Miro Developer API — Overview | https://developers.miro.com/reference/overview | 2026-10-10 |
| Miro Presentations | https://miro.com/templates/presentations/ | 2026-10-10 |
| Miro Slides | https://help.miro.com/hc/en-us/articles/25542531289234-Miro-Slides | 2026-10-10 |
| Miro Template Gallery | https://miro.com/templates/ | 2026-10-10 |
| Miro Community — Frame ordering | https://community.miro.com/ask-the-community-45/ | 2026-10-10 |
| Miro Changelog | https://miro.com/changelog | 2026-10-10 |

---

## 10. API Endpoints Summary

| Method | Endpoint | Description | Scope |
|--------|----------|-------------|-------|
| POST | `/v2/boards/{board_id}/frames` | Create a new frame | `boards:write` |
| GET | `/v2/boards/{board_id}/items?parent_item_id={id}` | Get items within a frame | `boards:read` |
| GET | `/v2/boards/{board_id}/items/{item_id}` | Get a specific frame | `boards:read` |
| PATCH | `/v2/boards/{board_id}/items/{item_id}` | Update a frame | `boards:write` |
| DELETE | `/v2/boards/{board_id}/items/{item_id}` | Delete a frame | `boards:write` |

---

*Report generated by mir-06 for the Alice project OSS investigation series.*
