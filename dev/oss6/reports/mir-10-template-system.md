# Miro Template System — Research Report

**Agent:** mir-10  
**Date:** 2026-10-10  
**Scope:** Miro's Template system — creation, storage, categories, marketplace, application, custom templates, rendering performance, and third-party ecosystem.

---

## 1. Executive Summary

Miro's Template system is a core productivity layer that enables users to bootstrap boards with pre-built content. It comprises three distinct template sources: (1) Miro-made templates, (2) community-made Miroverse templates, and (3) user-created Custom Templates. Templates can be applied to new or existing boards via the template picker or dashboard. Custom templates support Personal, Team, and Company access levels. Notably, Miro does not currently expose a Template API for programmatic CRUD on templates — a gap the community has repeatedly requested. Third-party ecosystems have emerged to fill this gap via the REST API and Web SDK.

---

## 2. Template Data Model

### 2.1 Conceptual Structure

A Miro template is fundamentally a **board snapshot** — a collection of board items (widgets, connectors, frames, shapes, sticky notes, etc.) stored in a serializable format. The internal data model includes:

| Property | Description |
|----------|-------------|
| `id` | Unique template identifier |
| `name` | Template title (default: "New template") |
| `description` | Rich-text description |
| `items[]` | Array of board items (shapes, stickies, frames, connectors, text, etc.) |
| `items[].x`, `items[].y` | Position coordinates |
| `items[].type` | Widget type (shape, sticky_note, frame, connector, text, image, etc.) |
| `items[].content` | Text/HTML content |
| `items[].style` | Styling (fill color, font, border, opacity) |
| `items[].parentId` | Container reference (frame grouping) |
| `items[].metadata` | Application metadata for integrations |
| `thumbnail` | Preview image |
| `author` | Creator info (Miro team, community user, or org member) |
| `category` | Classification tag |
| `accessLevel` | Personal / Team / Company |
| `usageCount` | Number of times applied |
| `likes` | Community rating |
| `tags` | Searchable keywords |
| `plan` | Minimum plan requirement |

### 2.2 Template Types

| Type | Source | Storage | Visibility |
|------|--------|---------|------------|
| **Miro-made** | Miro's internal design team | Hosted on miro.com/templates | All users |
| **Miroverse (Community)** | Community creators | Hosted on miro.com/miroverse | All users |
| **Custom (Personal)** | End-user | Team library (tied to board's team) | Creator only |
| **Custom (Team)** | End-user | Team library | All team members |
| **Custom (Company)** | End-user / Admin | Company-wide library | All teams in subscription |

### 2.3 Access Levels for Custom Templates

- **Personal**: Visible only to the creator. Available on Starter, Business, Enterprise, Education.
- **Team**: Shared with all members of the team where the template was created. Available on all paid plans.
- **Company**: Shared across all teams within the subscription. Available on Business, Enterprise, Education plans. Company Admins can manage these.

On Enterprise plans with Content Admin permissions, admins can hide templates that should not be shared outside specific teams.

---

## 3. Template Categories and Marketplace

### 3.1 Template Picker Categories

Miro's template picker organizes templates into browsable categories:

| Category | Description |
|----------|-------------|
| Agile & Scrum | Sprint planning, retrospectives, kanban |
| Brainstorming | Idea generation, mind mapping |
| Design | Design thinking, wireframing, UX flows |
| Marketing | Campaign planning, calendars, personas |
| Strategy & Planning | OKRs, SWOT, business model canvas |
| Engineering | Architecture, flowcharts, ER diagrams |
| HR & People | Onboarding, org charts, team charters |
| Education | Lesson plans, study guides |
| Product Management | Roadmaps, user stories, feature prioritization |
| Mapping & Diagrams | Process maps, value stream mapping |
| Project Management | Gantt, timelines, risk matrices |
| Workshops | Facilitation activities, icebreakers |
| Meetings | Standups, agendas, decision logs |
| Diagrams | General diagramming |

### 3.2 Miroverse (Community Marketplace)

Miroverse is Miro's public template gallery at `miro.com/miroverse`:

- **Scale**: 7,000+ templates (as of 2026; some sources cite 10,000+)
- **Community-driven**: Published daily by Miro community members
- **Submission**: Users submit templates via Miro's submission flow
- **Curation**: Features trending templates, category browsing, keyword search
- **Metadata**: Title, author, usage count, likes, tags, description, thumbnail
- **Discovery**: Interactive previews, author profiles, educational resources

Miroverse templates are free for all users (including Free plan) and serve as a distribution channel for template creators.

### 3.3 Miro-made Templates

- 300+ templates crafted by Miro's internal design team
- Available at `miro.com/templates`
- Cover everyday use cases (workshops, frameworks, decision-making)
- Higher polish and consistency than community templates
- Some include smart diagramming shape packs (Business+ plans only)

### 3.4 Blueprints (Space-level Templates)

A distinct concept: Blueprints are templates for **Spaces** (not just boards). They pre-structure a Space with boards and formats suited to specific workflows. Blueprints appear in the template picker alongside board templates.

---

## 4. How Templates Are Applied to Boards

### 4.1 Application Flow

Templates can be applied in two ways:

#### A. Create New Board from Template
1. From dashboard, select a template or click "Explore templates"
2. Template picker opens with categories, search, featured templates
3. Select a template
4. A new board is created with the template content applied
5. Board is immediately editable; original template remains untouched

#### B. Add Template to Existing Board
1. Open an existing board
2. Click the Templates icon on the Creation toolbar
3. Template picker opens (can be searched)
4. Select a template
5. Template content is inserted onto the current board (wrapped in a frame for easy moving/deletion)
6. Multiple templates can be added to the same board

### 4.2 Application Mechanism

When a template is applied:
1. **Deserialization**: Template JSON is parsed into board items
2. **ID Regeneration**: New IDs are assigned to all items (no conflict with existing board items)
3. **Positioning**: Items are placed at their stored coordinates
4. **Grouping**: Template content is wrapped in a frame (when applied to existing board) for easy manipulation
5. **Rendering**: Items render using Miro's canvas engine (PIXI.js-based)

### 4.3 Template Linking Behavior

**Critical behavior**: Custom templates do NOT stay "linked" to their source board or to boards where they've been applied:
- Once placed, template content becomes independent board items
- Changes to the source template do NOT propagate to boards where it was applied
- Users must save a new version and re-add it manually
- This is a frequently requested feature (live-update/synced templates)

### 4.4 Template Preview

- Interactive previews show template content before application
- "Copy link" option generates a shareable preview link
- Preview page shows template details, author, and usage info
- Opening a shared link lands on the preview page (not the board)

---

## 5. Custom Template Creation

### 5.1 Creation Methods

#### Method 1: Save Board as Template
1. Open the board bar (three vertical dots)
2. Navigate to Board > Export > Save board as template
3. Complete on-screen instructions (name, description, access level)
4. Click "Save template"
5. Template appears in Custom Templates section

#### Method 2: Save Selection as Template
1. Select a group of objects (must be unlocked)
2. Click three dots on context menu
3. Choose "Save as template"
4. Update template details
5. Click "Save"
6. Saved with relative center coordinates for drag-and-drop placement

#### Method 3: Create from Scratch
1. Open template picker
2. Navigate to CUSTOM TEMPLATES section
3. Click "Create new template"
4. A new board opens for template design
5. Build the template content
6. Save and set access level

### 5.2 Custom Template Storage

- Custom templates are saved to the **team library** of the team to which the current board belongs
- Templates saved in one team are NOT accessible from another team (unless Company-shared on Business/Enterprise)
- Template boards can be duplicated to another team and re-saved as a separate template

### 5.3 Custom Template Sharing

| Method | Scope |
|--------|-------|
| Copy link (preview page) | Team and Company templates |
| Template picker search | Team templates (Business+) |
| Company-wide sharing | All teams (Enterprise, admin-controlled) |
| Direct board copy | Anyone with board access (if enabled) |

### 5.4 Admin Controls

- **Company Admins**: Create, edit, delete Company/Team templates; view usage analytics
- **Content Admins** (Enterprise): Hide templates from specific teams; manage shared templates
- **Usage Insights**: Enterprise admins can see template usage counts (past year and 30 days)
- **Board Content Settings**: Control whether boards/templates can be copied (paid plans)

### 5.5 Limitations

- Content in notes is NOT saved as part of custom templates
- Locked objects must be unlocked before saving as template
- When paid subscription expires, custom templates become unavailable (but already-inserted content stays intact)
- No live-sync between source and applied templates

---

## 6. Template Rendering Performance

### 6.1 Rendering Engine

Miro's canvas rendering is built on **PIXI.js** (WebGL-based 2D rendering engine). Templates render as standard board items — there is no special template rendering pipeline.

### 6.2 Performance Optimizations (Board-level)

From Miro engineering blog ("Fighting for bytes in the frontend"):

| Optimization | Impact | Description |
|-------------|--------|-------------|
| Vector LoD (Level of Detail) | ~20% memory reduction | Replaced raster image caches with vector representations at reduced zoom |
| Curve Merge | ~35% memory reduction | Combining multiple curve widgets into single widgets when created in sequence |
| Typed Arrays | ~20% memory reduction | Storing curve points in Float64Array instead of PIXI.Point objects |
| Combined | ~50% total memory reduction | All optimizations together |

### 6.3 Template Application Performance

- Template application is essentially a **bulk item creation** operation
- Performance scales with template complexity (number of items, connectors, images)
- Large templates (500+ items) may cause brief rendering lag
- Once applied, template items are indistinguishable from manually-created items

### 6.4 Large Board Performance

- Boards with 1,300+ objects show measurable degradation (0.5–1s freezes on edits)
- Synced groups provide minimal memory improvement
- Flattening image clusters to JPG is a manual workaround
- Miro uses cursor batching, view culling, and progressive load for real-time collaboration

---

## 7. Third-Party Template Ecosystem

### 7.1 API Gap

Miro does **not** provide a Template API for:
- Retrieving template lists
- Fetching template content by ID
- Programmatically creating/updating/deleting templates
- Inserting templates into boards via API

This is a confirmed gap acknowledged by Miro's engineering team (as of 2024-2025). Resources are focused on MCP Server and core developer tooling instead.

### 7.2 REST API Workarounds

The Miro REST API supports CRUD on **board items** (not templates). Third-party solutions use this to simulate templating:

**Approach**: Export board items as JSON → Store as template → Re-create items on new boards via API.

Supported item types for CRUD: App card, Board, Card, Connector, Document, Embed, Frame, Image, Shape, Sticky note, Text, Tag, and more.

Unsupported: Comments, Kanban, Mindmap, Stroke, Grid, Timeline, USM, Webscreen, Wireframe.

### 7.3 Open Source: miro-templating (Collaborne)

A prominent open-source library for API-based board templating:

**Repository**: `github.com/Collaborne/miro-templating`

**Features**:
- Create new boards via Miro API from JSON templates
- Placeholder substitution (e.g., `${PROJECT_NAME}`) at board creation time
- Query data from boards using metadata-based target areas
- Auto-generate templates from existing boards
- CLI tools for template creation and board generation

**Workflow**:
1. Design ideal board in Miro UI
2. Auto-create template from board
3. Create new board from template
4. Review and iterate (API supports subset of UI features)
5. Repeat until template works via API

**Limitations**:
- API supports only subset of UI features (e.g., labels unavailable)
- Export JSON sometimes incompatible with create API (e.g., `borderWidth=1`)
- Metadata markers only work on newly created boards (cannot add to existing boards)
- Query logic supports only rectangular target areas

### 7.4 Open Source: MiroDiagramming (fenrick)

A Vite-built React panel app for Miro that imports JSON/Excel and builds diagrams:

**Repository**: `github.com/fenrick/MiroDiagramming`

**Features**:
- Import graphs or cards from JSON or Excel
- Eclipse Layout Kernel (ELK) for automatic node/edge arrangement
- Shape templates with metadata-controlled appearance
- No backend required — runs entirely inside Miro

### 7.5 Web SDK Template Apps

Developers can build Miro apps using the Web SDK that:
- Save selected board items as templates to external databases (e.g., Firebase)
- Retrieve and apply templates via drag-and-drop
- Strip unnecessary properties (id, parentId, createdAt, etc.) before storing
- Recreate items from JSON with position adjustment

### 7.6 Miroverse Scraping (Apify)

Third-party scrapers exist for Miroverse:

**Apify Actor**: `crawlerbros/miroverse-template-scraper`
- Modes: trending, search, byCategory, byTemplateUrls
- Extracts: titles, authors, usage counts, likes, tags, descriptions, thumbnails
- 12+ categories available
- Max 2,000 items per run

### 7.7 Miro MCP Server

Model Context Protocol servers for Miro (e.g., `olgasafonova/miro-mcp-server`) provide:
- Board CRUD operations via MCP tools
- Bulk item creation for template-like workflows
- Response caching (2-min TTL)
- Go-based implementation for performance (14MB binary, ~50ms cold start)

---

## 8. Summary of Key Findings

| Aspect | Status |
|--------|--------|
| Template creation | UI-only (no API) |
| Template storage | Team library (internal) |
| Template marketplace | Miroverse (7,000+ community templates) |
| Template application | Dashboard or template picker |
| Custom templates | Personal/Team/Company access levels |
| Live-sync templates | NOT supported |
| Template API | NOT available (confirmed gap) |
| Third-party ecosystem | Active (miro-templating, scrapers, MCP servers) |
| Rendering performance | PIXI.js-based; ~50% memory reduction from optimizations |
| Board-level API | Full CRUD on board items (not templates) |

---

## 9. References and Sources

1. **Miro Help Center — Templates**: https://help.miro.com/hc/en-us/articles/360017572134-Templates
2. **Miro Help Center — Custom Templates**: https://help.miro.com/hc/en-us/articles/360019018899-Custom-templates
3. **Miroverse Template Gallery**: https://miro.com/templates/
4. **Miro REST API Introduction**: https://developers.miro.com/docs/miro-rest-api-introduction
5. **Miro Engineering Blog — Fighting for bytes**: https://medium.com/miro-engineering/fighting-for-bytes-in-the-frontend-419c48103ef8
6. **Collaborne/miro-templating** (GitHub): https://github.com/Collaborne/miro-templating
7. **Collaborne Engineering — Templating Miro boards**: https://medium.com/collaborne-engineering/templating-miro-com-boards-bac21271a7d9
8. **Miro Community — Fetch Custom Templates via API**: https://community.miro.com/developer-platform-and-apis-57/how-can-i-fetch-custom-templates-via-api-or-other-methods-18511
9. **Miro Community — Live update custom template**: https://community.miro.com/ask-the-community-45/live-update-custom-template-14310
10. **Miro Community — Performance issues on large pages**: https://community.miro.com/developer-platform-and-apis-57/performance-issues-on-large-pages-tried-the-recommendations-20982
11. **Apify — Miroverse Template Scraper**: https://apify.com/crawlerbros/miroverse-template-scraper/api/openapi
12. **fenrick/MiroDiagramming** (GitHub): https://github.com/fenrick/MiroDiagramming
13. **olgasafonova/miro-mcp-server** (GitHub): https://github.com/olgasafonova/miro-mcp-server
14. **Miro Community — Boards vs Templates**: https://community.miro.com/ask-the-community-45/boards-vs-templates-archiving-tips-24671
15. **Byteflow — Miro Automation Case Study**: https://byteflow.bot/miro-automation-case-study/

---

*Report compiled from public sources. Miro's internal implementation details are inferred from documentation, community discussions, and engineering blog posts. No proprietary or non-public information was used.*
