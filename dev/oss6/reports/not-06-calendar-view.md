# Notion Calendar View — Research Report

**Agent:** not-06  
**Date:** 2026-10-10  
**Scope:** Notion's Calendar view (both the in-app Database Calendar View and the standalone Notion Calendar app)

---

## 1. Overview

Notion has **two distinct calendar products** that are often conflated:

| Product | What it is | Where it lives |
|---|---|---|
| **Database Calendar View** | A database view type that visualizes pages by a Date property | Inside the Notion workspace app (web/desktop/mobile) |
| **Notion Calendar** (acquired from Cron, Jan 2024) | A standalone calendar app that aggregates Google/Outlook/Apple calendars + Notion databases | Separate desktop (macOS/Windows), web, and mobile (iOS/Android) app |

Both share date-handling concepts but have very different rendering models, feature sets, and interaction patterns. This report covers both.

---

## 2. Calendar Rendering Approach

### 2.1 Database Calendar View (In-Notion)

The Database Calendar View is a **month-grid card layout**:

- **Monthly view (default):** 7-column grid (Sunday or Monday start), one row per week. Each day cell contains cards representing database pages whose Date property falls on that day.
- **Weekly view:** Available via the view settings (`Layout → Show calendar as → Week`). Shows a single week with the same card-based day cells.
- **No day/quarter/year view** in the Database Calendar View. (Notion's Timeline view covers Gantt-style hour-to-year timescales; mobile has a simple daily view by tapping a date.)
- **Infinite scroll:** Scrolling down advances to future months (cannot scroll back to past months). The calendar remembers the last-viewed date range.
- **Cards** display the page title plus any user-selected visible properties (e.g., Status, Assignee, Tags). Properties can be reordered via drag in the Property Visibility settings.
- **Multiple date properties:** If a database has more than one Date property, the user can pick which one drives the calendar (`Layout → Show calendar by`).
- **New entries:** Click the `+` on any day cell to create a new page pre-populated with that date.

**Rendering technology:** The Notion desktop/web client is a React-based single-page app. Database views are rendered from a `recordMap` (a normalized block/collection/page data structure) returned by the Notion API. The open-source `react-notion-x` renderer explicitly marks `collection_view` type `"calendar"` as **unsupported** (Missing) for custom rendering, indicating it is a proprietary in-house component.

### 2.2 Notion Calendar App (Standalone)

Notion Calendar (the former Cron) is a **time-grid calendar** with significantly more sophisticated rendering:

- **Views:** Day, Week, Month, plus custom multi-day views (2–9 days via number keys or the `±` button).
- **Time grid:** Vertical hour columns with a configurable hour density ("Zoom Hours In/Out" via `Shift+Ctrl+.` / `Shift+Ctrl+,`).
- **All-day section:** A collapsible top zone for all-day events (collapse via `Cmd/Ctrl+K > Collapse all-day section`).
- **Interface scale:** Global zoom (`Ctrl/Cmd +/-`) for the entire UI, independent of hour density.
- **Timezone columns:** Primary + up to 3 secondary timezones displayed as labeled columns on the left edge of the grid.
- **Keyboard-driven:** `T` (today), `J` (next week/month), `D/W/M` (day/week/month), `Z` (travel timezone), `S` (scheduling links), `O` (open Notion database).
- **Weekend/declined-event toggles**, week numbers, and start-of-day-of-week settings.

**Rendering technology:** Proprietary React/Electron (desktop) and native mobile apps. No public source or rendering library is available.

---

## 3. Date Handling and Timezone Support

### 3.1 Database Date Properties

Notion's Date property is the foundational date primitive:

- **Date-only or date+time:** Toggle "Include time" to store a timestamp or just a calendar date.
- **Date ranges:** Toggle "End date" to create a start–end range (spans multiple days in the calendar view).
- **Per-property timezone:** A "Date format & timezone" setting exists on the property.
- **Reminders:** Can be attached to a date (sends a notification at the specified date/time).
- **Recurring dates:** Not natively supported in the UI. Recurring database entries must be created via the API, integrations, or third-party tools (e.g., Make.com, Notion Automations).

### 3.2 Notion Calendar Timezones

Notion Calendar treats timezones as **first-class citizens**:

- **Primary timezone:** Initially sourced from Google Calendar at setup. Displayed on the left edge of the grid. All events render in the primary timezone.
- **Secondary timezones:** Up to 3 additional zones can be added (left of the primary), each with custom labels. Right-click to change/rename/make primary/remove.
- **Travel (Z key):** Temporarily promotes any timezone to primary. Can be made permanent via right-click → "Add as primary/secondary time zone."
- **Auto-travel prompt:** Optional setting to ask whether to change timezone when the user's location changes.
- **Independence:** Timezone changes in Notion Calendar do not sync back to Google Calendar, and vice versa.
- **DST handling:** Events anchored to IANA timezones (e.g., `America/New_York`) stay correct across daylight-saving transitions when the source calendar provides timezone data.

### 3.3 API-Level Date Filtering

The Notion API supports rich date filtering on database queries:

```json
{
  "filter": {
    "property": "Due date",
    "date": {
      "on_or_after": "today"
    }
  }
}
```

Supported operators: `after`, `before`, `equals`, `is_empty`, `is_not_empty`, `next_month`, `next_week`, `next_year`, `on_or_after`, `on_or_before`. Relative date strings (`today`, `yesterday`, `tomorrow`) are resolved at query time.

---

## 4. Event/Entry Rendering

### 4.1 Database Calendar View

- Each database page with a Date property becomes a **card** on the corresponding day cell.
- Cards show the page icon, title, and selected properties (text, select, multi-select, checkbox, person, etc.).
- **Overlapping entries:** Multiple cards stack vertically within a day cell. There is no side-by-side time splitting (unlike a time-grid calendar).
- **Multi-day entries:** A card with an end date spans the corresponding range, visually stretching across day cells.
- **Read-only dates:** If the date is derived from a `Formula`, `Created time`, or `Last edited time` property, it is read-only in Notion Calendar (cannot be dragged/rescheduled).
- **Click behavior:** Opens the full page as a modal or full page (configurable in view settings).

### 4.2 Notion Calendar App

- Events render as **blocks positioned on the time grid** by start/end time.
- **Overlapping events** are split side-by-side (columns) within the time slot — confirmed by user reports and the Cron heritage.
- **Event types:** Event, Focus time, Out of office, Birthday. Birthdays auto-recur yearly and are all-day.
- **All-day events** appear in the collapsible top zone, ordered by start date.
- **Calendar colors:** Each connected calendar has a color; events inherit it. Database views can have custom colors.
- **Event merging:** If the same event (by event ID) appears on multiple connected calendars, Notion Calendar merges it into one display entry.
- **Notion database items** appear as events on the grid; selecting one opens a context panel where title, date, time, status, select, multi-select, text, checkbox, and page icon can be edited inline.
- **Context panel / right sidebar:** Shows event details, participants, rooms, conferencing links, RSVP status, and linked Notion pages.

---

## 5. Drag-and-Drop Rescheduling

### 5.1 Database Calendar View

- **Drag card → another day:** Click and hold any card, drag to a different day cell. Updates the Date property on drop.
- **Stretch edges for multi-day:** Hover over the left or right edge of a card, then click and drag to extend or shrink the date range.
- **Shift+drag (Notion Calendar app only):** Select multiple events and drag them in bulk to new time slots.
- **Drop on `+` button:** Dragging a card to a day's `+` creates a new entry with that date.

### 5.2 Notion Calendar App

- **Drag event to new time slot:** Click and drag any event block vertically/horizontally to reschedule.
- **Multi-day creation:** Select a time slot and drag across days to create a multi-day event with start/end times.
- **Drag Notion tasks into calendar:** Drag database items from the sidebar/list directly onto time slots to time-block them (creates or updates the date property).
- **Bulk move:** Hold Shift to select multiple events, then drag to move them all.
- **Event blocking:** Busy time auto-blocks across connected calendars to prevent double-booking.

---

## 6. Recurring Events

### 6.1 Notion Calendar App

- **Supported from Outlook calendars:** Viewing and editing recurring events is fully supported.
- **Granularity:** Can edit individual occurrences or all future events in a series.
- **Birthday auto-recurrence:** If an event title contains "birthday," Notion Calendar automatically creates an all-day yearly-recurring Birthday event.
- **Recurring scheduling links:** Can create recurring availability links (e.g., "every Monday 9–10 AM") for booking.

### 6.2 Database Calendar View

- **No native recurring events in the UI.** A database entry has a single date or date range; there is no "repeat" option.
- **Workarounds:**
  - Use the Notion API to programmatically create recurring entries.
  - Use third-party tools (Make.com, Zapier, Notion Automations) to generate recurring database pages.
  - Use a `Formula` property to compute the next due date (though this is read-only for calendar placement).
- **Community demand:** Recurring tasks/events is one of the most requested Notion features (Reddit, Notion community forums).

---

## 7. Real-Time Sync

### 7.1 In-Notion (Workspace) Real-Time Architecture

Notion's real-time system is built on a **transactional sync model**:

1. **TransactionQueue (client-side):** User edits are encoded as transactions and persisted locally within milliseconds.
2. **Server persistence:** Transactions are sent to Notion's API and recorded as new record versions.
3. **MessageStore:** A real-time update service. After transactions are saved, the API notifies MessageStore of new versions.
4. **WebSocket fan-out:** Every client maintains a long-lived WebSocket connection to MessageStore. When a record changes, MessageStore pushes the new version to all subscribed clients.
5. **Client reconciliation:** The receiving client detects a version mismatch with its local cache, calls `syncRecordValues` with the outdated record IDs, gets the new data back, updates its cache, and re-renders.

This means calendar view cards (and all database views) update **live** when a collaborator edits a date property or page content — no manual refresh needed.

### 7.2 Webhooks (External Integrations)

For external systems, Notion provides **webhooks**:

- Connections can subscribe to `page` and `database` change events.
- When a page/database changes, Notion sends an HTTP POST to the configured webhook endpoint.
- The external system then calls the Notion API to fetch updated data (webhooks are notifications, not full payloads).

### 7.3 Notion Calendar App Sync

- Syncs bidirectionally with **Google Calendar**, **Microsoft Outlook/365**, and **Apple iCloud** calendars.
- Notion databases with date properties can be added as "calendars" inside Notion Calendar.
- Edits made in Notion Calendar (date changes, status changes, etc.) write back to the source (Notion database or connected calendar).
- **Sync limits:** Maximum 5 connected calendars (performance guard).
- **No direct import:** Google Calendar events cannot be imported directly into a Notion database (as of current docs). The integration is view-and-update, not one-way sync.
- **API rate limits:** Notion API enforces 3 requests/second, which constrains bulk calendar-sync implementations.

---

## 8. Key Architectural Observations

| Aspect | Database Calendar View | Notion Calendar App |
|---|---|---|
| **Rendering** | Month/week card grid, no time axis | Time-grid with hour columns, all-day zone |
| **Date source** | Date property on database page | Google/Outlook/Apple calendars + Notion databases |
| **Timezone** | Property-level timezone, no multi-zone grid | Multi-timezone columns, travel mode |
| **Drag-and-drop** | Card drag between days, edge stretch | Time-slot drag, multi-day span, bulk move |
| **Recurring** | None native | Outlook series editing, birthday auto-recurrence |
| **Real-time** | WebSocket (MessageStore) + syncRecordValues | Same + calendar-provider sync |
| **Extensibility** | API can query/filter by date; no create/update view via API | Public API for connections, webhooks |
| **Rendering code** | Proprietary (react-notion-x marks it Missing) | Proprietary (Electron/React desktop, native mobile) |

---

## 9. Limitations and Gaps

1. **No day view in Database Calendar View** — only month and week. Mobile has a basic daily view by tapping a date.
2. **No native recurring events in databases** — a significant gap vs. Google Calendar/Outlook.
3. **No side-by-side time overlap in Database Calendar View** — cards stack vertically; no column-splitting for simultaneous items.
4. **No travel-time support** in Notion Calendar.
5. **Max 5 calendars** in Notion Calendar (performance).
6. **No direct Google Calendar → Notion database import** — integration is view/update only.
7. **Calendar view not supported by react-notion-x** — third-party developers cannot render Notion calendar views outside the official client.
8. **Read-only formula-driven dates** — cannot drag/reschedule entries whose dates come from formulas or system timestamps.

---

## 10. References

### Official Notion Documentation
- [Calendar view databases in Notion](https://www.notion.com/help/calendars) — Official help doc for Database Calendar View
- [Calendar view databases (video guide)](https://www.notion.com/help/guides/calendar-view-databases) — 6-min walkthrough
- [Notion Calendar settings](https://www.notion.com/help/notion-calendar-settings) — View, timezone, menu-bar settings
- [Manage calendars & events in Notion Calendar](https://www.notion.com/help/manage-your-calendars-and-events) — Event creation, recurrence, RSVP, bulk edit
- [Time zones in Notion Calendar](https://www.notion.com/help/time-zones) — Multi-timezone, travel mode
- [Use Notion Calendar with Notion](https://www.notion.com/help/use-notion-calendar-with-notion) — Database integration
- [Notion Calendar keyboard shortcuts](https://www.notion.com/help/notion-calendar-keyboard-shortcuts) (referenced)
- [Notion 2.37: Notion Calendar (release notes)](http://notion.com/releases/2024-01-17) — Cron acquisition announcement

### Notion Developer / API
- [Notion View object](https://developers.notion.com/reference/view) — View types including `calendar`
- [Filter database entries](https://developers.notion.com/reference/post-database-query-filter) — Date filter operators
- [Webhooks](https://developers.notion.com/reference/webhooks) — Real-time external notifications
- [The data model behind Notion's flexibility](https://www.notion.com/blog/data-model-behind-notion) — TransactionQueue, MessageStore, WebSocket architecture

### Third-Party / Community
- [react-notion-x supported blocks](https://github.com/NotionX/react-notion-x) — Calendar view marked "Missing"
- [Notion Calendar Overlap Order? (Reddit)](https://www.reddit.com/r/Notion/comments/1jtqhkp/notion_calendar_overlap_order) — Overlap splitting behavior
- [Recurring tasks and calendar events in Notion (Reddit)](https://www.reddit.com/r/Notion/comments/f1xmls/recurring_tasks_and_calendar_events_in_notion) — Community demand for recurrence
- [Sync calendar events to Notion (Nylas)](https://developer.nylas.com/docs/cookbook/use-cases/sync/sync-calendar-notion) — Webhook-driven sync pattern
- [Cron/Notion Calendar view options](https://cronhq.notion.site/Calendar-view-options-329f8bc37d8f4c509f7fd56a220a584e) — Keyboard shortcuts, zoom, timezone features

---

*End of report.*
