# Notion Permission Model — Research Report

**Agent:** not-10
**Date:** 2026-10-10
**Sources:** Notion official help center (notion.com/help), community discussions, third-party analyses

---

## 1. Overview

Notion's permission model is a layered, hierarchical access control system designed around **workspaces** as the top-level organizational unit. Permissions cascade downward through **teamspaces**, **pages**, **databases**, and **blocks**, with a core principle that **the broadest level of access always wins**. The model supports both internal collaboration (members) and external sharing (guests), with enterprise-grade controls for security-sensitive deployments.

---

## 2. Permission Hierarchy

```
Workspace
├── Teamspace (Default / Open / Closed / Private)
│   ├── Page
│   │   ├── Sub-page (inherits parent permissions by default)
│   │   │   └── Blocks (inherit page permissions)
│   │   └── Database
│   │       ├── Database structure (schema: properties, views, sorts, filters)
│   │       └── Database rows (pages within the database)
│   │           └── Page-level access rules (per-person)
│   └── Teamspace default permissions (applied to new pages)
├── Shared section (pages shared with individual members)
└── Private section (visible only to the owner)
```

### Key Entities

| Entity | Description |
|--------|-------------|
| **Workspace** | Top-level organizational container; all content lives within a workspace |
| **Teamspace** | Dedicated sub-space within a workspace for a team/function; has its own members and default permissions |
| **Page** | Fundamental content unit; can contain blocks, sub-pages, and databases |
| **Database** | Structured collection of pages sharing a common schema |
| **Block** | Atomic content element within a page (text, image, embed, etc.) |

---

## 3. Workspace-Level Permissions

### 3.1 Workspace Roles

| Role | Capabilities | Availability |
|------|-------------|--------------|
| **Workspace Owner** | Full control: add/remove members, manage all permissions, configure security settings, create permission groups, manage billing, disable public links | All plans |
| **Membership Admin** | Add members, edit permission groups; cannot change workspace settings | Enterprise plans only |
| **Member** | Create and edit content, invite guests (if permitted), access shared content | All plans (paid per seat) |
| **Guest** | Access only to specific pages they're invited to; cannot see workspace structure | All plans (guest limits apply) |
| **Temporary Member** | Time-limited member-level access (up to 1 year); does not consume a paid seat | Marketplace consultants |

### 3.2 Teamspace Permission Settings

Teamspaces control which workspace members can see and join them:

| Setting | Behavior |
|---------|----------|
| **Default** | All workspace members are automatically part of this teamspace; content is accessible to everyone in the workspace |
| **Open** | All workspace members can see and join the teamspace, but content is only visible to those who join |
| **Closed** | Only members explicitly added to the teamspace can see and access it |
| **Private** | Only teamspace owners and explicitly added members can see the teamspace |

Teamspace owners can set **default permissions** for new pages created within the teamspace, which apply automatically but can be overridden at the page level.

---

## 4. Page-Level Permissions

### 4.1 Access Levels

When sharing a page with any entity (person, group, teamspace, or workspace), you assign one of these access levels:

| Access Level | Capabilities | Scope |
|-------------|-------------|-------|
| **Full access** | Edit all content, share the page with anyone, change permissions | All pages |
| **Can edit** | Edit content; cannot share the page or change permissions | All pages |
| **Can edit content** | Create/edit pages within the database and edit property values; cannot change database structure, properties, views, sorts, or filters | Database pages only |
| **Can create** | Create new pages in the database; cannot view or edit existing pages not individually granted | Database pages only (Business/Enterprise) |
| **Can comment** | Comment only; cannot edit or share content | All pages |
| **Can view** | Read-only; cannot comment, edit, or share | All pages |

### 4.2 General Access (Share Menu)

The **General access** settings on a page control broad visibility:

- **Only people invited** — Default. Only the page owner and explicitly invited users can access.
- **Everyone at {workspace}** — All workspace members can access via search or link. Optionally toggle **Hide in search** to prevent discovery by users who haven't visited the page.
- **Anyone on the web with link** — Public link sharing; anyone with the link can view (no Notion account required for viewing). Visitors must log in to comment or edit. Link expiration dates can be set.

### 4.3 Enterprise Security Controls

Workspace owners on Enterprise plans can:

- Disable public sharing links entirely (`Settings → Security → Disable publishing sites, forms and public links`)
- Prevent members from inviting guests to pages
- Restrict email domains for guest invitations
- Require guest invite approval (per-page, per-guest)
- Allow or disallow page access requests from non-members

---

## 5. Database-Level Permissions

### 5.1 Database Structure vs. Content

Notion distinguishes between:

- **Database structure** (schema): properties, views, sorts, filters — controlled by those with **Full access** or **Can edit** on the database
- **Database content** (rows/pages): individual entries within the database — controlled by page-level access rules

### 5.2 Page-Level Access Rules (Database Row Permissions)

Available on Business and Enterprise plans. If a database has at least one **person property**, you can assign row-level permissions:

1. Open the source database (not a linked view)
2. Click **Share** → **Page-level access** → **Add a new rule**
3. Select a person property (e.g., "Assignee", "Created by")
4. Assign an access level (e.g., Can edit, Can view)
5. Create the rule

**Behavior:**
- Rules apply across **all views** of the database
- Rules reflect in **linked views**
- Each data source in a multi-source database can have its own rules
- People assigned via person properties get notifications
- Users without database access can still be granted access to specific rows via:
  - Direct notification links from the inbox
  - Linked views on pages they have access to

### 5.3 Database Permission Inheritance

- A **linked view** of a database inherits the permissions of its parent page (the page containing the linked view)
- The underlying database data source does **not** have its own permissions rules — it inherits from the database itself
- Sub-pages within a database inherit the database's permissions unless explicitly overridden

---

## 6. Sharing Model

### 6.1 Ways to Share

| Mechanism | Description |
|-----------|-------------|
| **Individual share** | Share a page with specific members, groups, or email addresses |
| **Teamspace share** | Drag a page into a teamspace; or create a new page directly inside a teamspace |
| **General access** | Set workspace-wide or public link visibility |
| **Guest share** | Invite external users by email to specific pages |
| **Web publishing** | Publish a page as a public Notion Site (no login required to view) |

### 6.2 Sidebar Organization

The Notion sidebar reflects the sharing model:
- **Teamspaces** — Dedicated team areas with their own permissions
- **Shared** — Pages shared with you but not inside a teamspace
- **Private** — Pages only you can see
- **Workspace** — General workspace content

### 6.3 Stop Sharing

- Drag a page to **Private** to remove all other access (only affects the parent page, not sub-pages)
- Use **Share → Remove** to revoke specific people/groups/teamspaces
- Removing a workspace member instantly hides all their private pages; re-joining within 30 days restores everything

---

## 7. Guest Access

### 7.1 Guest Definition

Guests are users **outside** the workspace — contractors, clients, or collaborators who don't need workspace-wide access. They are added to **individual pages**, not to the workspace.

### 7.2 Guest Constraints

- Guests **cannot** access workspace-wide settings or see the workspace structure
- Guests **cannot** see the "Everyone at workspace" or "Anyone with link" sharing settings
- If a page is set to **Anyone with the link** or **Everyone at workspace**, it remains accessible to members even if a guest removes everyone from the Share tab
- Guests need their own Notion account to access shared pages
- Guest limits vary by plan

### 7.3 Guest Invitation Flow

1. Open the page → **Share** → enter guest's email
2. Select access level → **Invite**
3. Choose **Skip for now** to add as guest (not member)
4. Guest receives email with link to page
5. Guest can access all sub-pages of the shared page by default (can be restricted)

### 7.4 Enterprise Guest Controls

- **Allow members to invite guests to pages**: When off, only workspace owners can invite guests
- **Allow members to request adding guests**: Members submit requests; owners approve/reject per-page, per-guest
- **Allowed email domains**: Restrict which email domains can be invited as guests
- **Guest → Member conversion**: Guests can be upgraded to members (consumes a paid seat)

### 7.5 Guest Access Requests

Non-members can request access to pages (enabled by default on all plans except Enterprise). Page creators receive a notification and can approve or deny with adjusted access levels.

---

## 8. Permission Inheritance Rules

### 8.1 Sub-page Inheritance

- Sub-pages **automatically inherit** the permissions of their parent page
- This can be overridden by setting different permissions on the sub-page
- Moving a shared page to **Private** removes access for everyone else on the **parent page only** — sub-page permissions remain unchanged

### 8.2 Broadest Access Wins

Notion respects the **broadest level of access** granted to a user across all permission paths:

> If Member A has `Can view` on a page via direct share, but the workspace has `Full access` on the same page via general access, Member A gets **Full access**.

This principle applies across:
- Direct page shares
- Teamspace membership
- Workspace general access
- Database page-level rules

### 8.3 Permission Overrides

| Scenario | Result |
|----------|--------|
| Move shared page to Private | Removes everyone else's access on that page only |
| Sub-page with different permissions | Sub-page permissions remain independent |
| Page-level rule grants access but user has no database access | User can only access specific rows, not the full database |
| Linked view on a page | Inherits the page's permissions, not the source database's |
| Public link page linked from another page | Users with access to the linking page can reach it |
| Page with two-way relation to shared page | Users with access to the related page can reach it |
| Page nested inside a shared page | Inherits the parent's broader access |

### 8.4 Database Permission Inheritance

- Database **schema** (properties, views): Controlled by database-level share permissions
- Database **rows** (pages): Controlled by page-level access rules
- **Linked views**: Inherit permissions from the page they're embedded in
- **Sub-pages in a database**: Inherit database permissions by default

---

## 9. Access Control Mechanism Summary

| Layer | Mechanism | Granularity |
|-------|-----------|-------------|
| Workspace | Role assignment (Owner, Admin, Member, Guest) | Per-user |
| Teamspace | Teamspace setting (Default/Open/Closed/Private) + default permissions | Per-teamspace |
| Page | Access level per entity (person/group/teamspace/workspace) + General access | Per-entity |
| Database | Database share permissions + Page-level access rules via person properties | Per-row |
| Block | Inherits page permissions | Per-page |
| Public | Web publishing + link expiration | Per-page |

**Core principle:** Access is evaluated by taking the **maximum** permission across all applicable rules. There is no "deny" that overrides a broader "allow."

---

## 10. References & Sources

1. **Notion Help Center — Sharing & permissions settings** — https://www.notion.com/help/sharing-and-permissions
2. **Notion Help Center — Manage members, admins & guests** — https://www.notion.com/help/add-members-admins-guests-and-groups
3. **Notion Help Center — Intro to Teamspaces** — https://www.notion.so/help/intro-to-teamspaces
4. **Notion Help Center — Understanding Notion's sharing settings** — https://www.notion.com/help/guides/understanding-notions-sharing-settings
5. **Thomas Frank — Notion Sharing & Permissions: The Ultimate Guide** — https://thomasjfrank.com/notion-sharing-permissions-the-ultimate-guide/
6. **Matthias Frank — Granular Database Permissions in Notion** — https://matthiasfrank.de/en/granular-database-permissions-in-notion/
7. **Permify — Implementing Notion Authorization Model** — https://permify.co/post/modeling-notion-access-management/
8. **Notion Help Center — Workspace settings (Security)** — https://www.notion.so/help/workspace-settings

---

## 11. Key Takeaways

1. **No true "deny"**: Notion uses an allow-only model where the broadest access always wins. You cannot use page-level rules to *restrict* someone who has broader access via another path.
2. **Guests are page-scoped**: Guests only see what they're explicitly invited to; they have no visibility into the workspace structure.
3. **Inheritance is default, not mandatory**: Sub-pages inherit parent permissions but can be overridden.
4. **Database row permissions are additive**: Page-level access rules grant additional access to specific rows; they do not restrict users who already have database-wide access.
5. **Enterprise controls are essential for security**: Workspace owners should carefully configure guest policies, domain restrictions, and public link controls on Enterprise plans.
6. **Linked views respect page permissions**: A linked view on a page is governed by the page's permissions, not the source database's — a critical consideration for sharing slices of data.

---

## 12. References/Sources

1. **Notion Help Center — Sharing & permissions settings** — https://www.notion.com/help/sharing-and-permissions (accessed 2026-10-10)
2. **Notion Help Center — Manage members, admins & guests** — https://www.notion.com/help/add-members-admins-guests-and-groups (accessed 2026-10-10)
3. **Notion Help Center — Intro to Teamspaces** — https://www.notion.so/help/intro-to-teamspaces
4. **Notion Help Center — Understanding Notion's sharing settings** — https://www.notion.com/help/guides/understanding-notions-sharing-settings
5. **Thomas Frank — Notion Sharing & Permissions: The Ultimate Guide** — https://thomasjfrank.com/notion-sharing-permissions-the-ultimate-guide/
6. **Matthias Frank — Granular Database Permissions in Notion** — https://matthiasfrank.de/en/granular-database-permissions-in-notion/
7. **Permify — Implementing Notion Authorization Model** — https://permify.co/post/modeling-notion-access-management/
8. **Notion Help Center — Workspace settings (Security)** — https://www.notion.so/help/workspace-settings
9. **Notion Help Center — Navigate with the sidebar** — https://www.notion.so/help/navigate-with-the-sidebar
