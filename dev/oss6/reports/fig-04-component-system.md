# fig-04: Figma Component System — Research Report

**Agent:** fig-04
**Date:** 2026-10-10
**Status:** Complete

---

## Table of Contents

1. [Overview](#overview)
2. [Component Data Model](#component-data-model)
3. [Component Instances and Overrides](#component-instances-and-overrides)
4. [Component Variants and Properties](#component-variants-and-properties)
5. [Instance Swapping](#instance-swapping)
6. [Component Sets and Variants Relationship](#component-sets-and-variants-relationship)
7. [Team Library Distribution and Versioning](#team-library-distribution-and-versioning)
8. [Internal Architecture (Materializer)](#internal-architecture-materializer)
9. [Summary](#summary)
10. [References](#references)

---

## 1. Overview

Figma's component system is the foundation for building and maintaining design systems at scale. Introduced shortly after Figma's public release in 2016, the system allows designers to create reusable design elements (components) that stay in sync across files, projects, and teams. Over the past decade, the system has evolved dramatically — gaining variants (2020), component properties (2022), variables (2023), and a complete architectural rewrite (2025–2026) called **Materializer**.

The core principle is simple: create a **main component** that defines the structure and properties, then create **instances** — linked copies that receive updates from the main component while allowing local customizations called **overrides**.

---

## 2. Component Data Model

### 2.1 Core Entities

| Entity | Description |
|--------|-------------|
| **Main Component** | The source-of-truth definition. Defines structure, properties, and design tokens. Every component has exactly one main component. |
| **Instance** | A linked copy of a main component placed on the canvas. Receives updates from its main component. |
| **Component Set** | A container that groups related variants of a component. Appears as a single asset in the library. |
| **Variant** | An individual component within a component set. Represents a unique combination of variant property values. |

### 2.2 Hierarchy

```
Library (Team Library)
├── File A (published library source)
│   ├── Component Set "Button"
│   │   ├── Variant: Primary / Large / Default
│   │   ├── Variant: Primary / Small / Default
│   │   ├── Variant: Secondary / Large / Hover
│   │   └── Variant: Secondary / Small / Disabled
│   ├── Main Component "Icon"
│   └── Style "Primary/Blue"
└── File B (consumer file)
    ├── Instance of Button (variant: Primary / Large / Default)
    │   ├── [inherited layers from main component]
    │   ├── [local overrides: text color changed]
    │   └── [nested instance of Icon]
    └── Instance of Button (variant: Secondary / Small / Hover)
        └── [local overrides: icon swapped]
```

### 2.3 Naming Convention

Figma uses a **slash-based naming system** to organize components in the Assets panel:

- Each `/` in a component name creates a hierarchy level.
- `Button/Primary/Large/Default` becomes:
  - Component Set: `Button`
  - Variant Property 1: `Primary`
  - Variant Property 2: `Large`
  - Variant Property 3: `Default`

This convention drives both visual organization in the UI and the ability to convert existing components into variants automatically.

---

## 3. Component Instances and Overrides

### 3.1 Instance Mechanics

An instance is a **linked copy** of a main component. Key characteristics:

- **Automatic Sync:** When the main component changes, all instances update automatically.
- **Override Preservation:** Local overrides on instances are preserved across updates.
- **Deep Nesting:** Instances can contain nested instances, creating complex trees.
- **Linked Identity:** Each instance maintains a reference to its main component, enabling swap operations and property inheritance.

### 3.2 What Can Be Overridden

Overridable properties on an instance include:

| Property Type | Overridable? | Notes |
|---------------|-------------|-------|
| Text content | Yes | Can change text strings in any text layer |
| Fill colors | Yes | Color overrides on shapes and frames |
| Stroke properties | Yes | Color, weight, dash pattern |
| Layer visibility | Yes | Show/hide individual layers |
| Effects (shadows, blur) | Yes | Per-layer effect overrides |
| Border radius | Yes | Corner rounding values |
| Instance swap | Yes | Replace nested instances with alternatives |
| Exported assets | Yes | Override exported images |

### 3.3 What Cannot Be Overridden

- **Layer order (z-index)** within the instance
- **Number of layers** — can't add or remove structural layers
- **Layer types** — can't change a rectangle to an ellipse
- **Auto layout properties** of the instance root (unless exposed)

These structural constraints ensure that main component updates don't break instance consumers.

### 3.4 Override Resolution

At render time, Figma resolves each instance by:

1. Starting with the main component's full layer tree
2. Applying the instance's overrides on top
3. Resolving any nested instances recursively
4. Computing auto layout if the instance uses it
5. Applying variable bindings (if connected to a variable system)

This resolution is handled by the **Materializer** system (see [Section 8](#internal-architecture-materializer)).

### 3.5 Detaching Instances

Instances can be **detached** from their main component, converting them into a standalone group of layers. Once detached:
- The link to the main component is severed
- All inherited properties become local
- The instance no longer receives updates

---

## 4. Component Variants and Properties

### 4.1 Component Properties Overview

Component properties define **what can change** on a component. They expose controls in the right sidebar, reducing the need for documentation and making design systems self-describing.

There are **five types** of component properties:

| Property Type | Purpose | Values |
|---------------|---------|--------|
| **Boolean** | Toggle layer visibility | `true` (visible) / `false` (hidden) |
| **Text** | Editable text content | Any string value |
| **Instance Swap** | Replace nested instances | Any component from file or libraries |
| **Variant** | Define variant dimensions | Property-specific string values |
| **Slot** | Flexible content areas | Free-form nested content |

### 4.2 Boolean Properties

- Controls layer visibility (`true` = visible, `false` = hidden)
- Can be bound to boolean variables
- Applied to any layer within a component
- Use case: toggling an icon on/off in a button component

### 4.3 Text Properties

- Expose editable text fields in the right sidebar
- Support plain text only (no rich text formatting via properties panel)
- Can be bound to string variables
- Use case: customizing button label text

### 4.4 Instance Swap Properties

- Designate which nested instances can be swapped
- Support **preferred instances** — a curated list of allowed replacements
- Set a default component
- Use case: allowing icon replacement in an icon button

### 4.5 Variant Properties

- Define the dimensions along which variants differ
- Values are user-defined strings
- The combination of values must be **unique** per variant within a set
- Use case: `State` property with values `Default`, `Hover`, `Pressed`, `Disabled`

### 4.6 Slot Properties

- Newest property type (2026, built on Materializer)
- Create flexible regions in components where content can be freely added
- Maintain design system adherence while allowing customization
- Use case: task list items, card content, modal body

### 4.7 Property Panel UI

When an instance is selected, the right sidebar shows all applicable properties in a consolidated panel:

```
┌─ Button / Primary ─────────────────┐
│ Properties                        │
│ ───────────────────────────────── │
│ ○ State      [Default ▾]          │
│ ○ Size       [Large ▾]           │
│ ───────────────────────────────── │
│ ☑ Icon                           │
│ ○ Label      [Click me]          │
│ ○ Icon       [Search ▾]          │
│ ───────────────────────────────── │
│ From nested instances:            │
│ ↳ Avatar / Small                 │
└───────────────────────────────────┘
```

The "From nested instances" section shows exposed nested instances (see [Section 4.8](#48-exposing-nested-instances)).

### 4.8 Exposing Nested Instances

Designers can choose to **expose** nested instances at the top level. This means:

- Selecting the top-level instance reveals properties from nested components
- No need to deep-select into layers to customize
- Hovering over a property row highlights the corresponding layer on canvas
- Hidden nested instances also hide their properties

---

## 5. Instance Swapping

### 5.1 Manual Swap

Users can swap any instance with a related component:

1. Right-click on the instance in the canvas
2. Hover over **Swap Instance**
3. Select from the list of related components

The swap preserves:
- All existing overrides on the instance
- Position and layout in the canvas
- Prototyping connections

### 5.2 Instance Swap Property

The **instance swap property** formalizes swapping:

1. Define an instance swap property on the main component
2. Set a default component (from file or libraries)
3. Optionally define **preferred instances** — a curated whitelist
4. Users see only the preferred list when swapping (with option to browse all)

### 5.3 Swap Behavior

- **Same-family swap:** Swapping between variants within the same component set is instant and seamless
- **Cross-family swap:** Swapping between different component sets preserves overrides when property names match
- **Nested swap:** Instance swap properties control which nested instances can be replaced

---

## 6. Component Sets and Variants Relationship

### 6.1 Component Set Structure

A **component set** is a special container that:

- Has a dashed-purple stroke and no fill (by default)
- Can only contain components (no annotations, text, or nested frames)
- Uses the variant in the top-left corner as the **default variant**
- Appears as a single asset in the Assets panel

### 6.2 Creating Component Sets

There are three primary methods:

1. **Combine as variants:** Select multiple components → right-click → "Combine as variants"
2. **Add variant:** Click the `+` button below a component set or in the Properties panel
3. **Slash naming conversion:** Name components `Set/Property1/Property2` → select → Combine as variants

### 6.3 Variant Property Constraints

- All variants in a set must use the **same property names**
- Each variant must have a **unique combination of values**
- Conflicts (duplicate value combinations) are flagged as errors
- Properties and values can be renamed/reordered after creation
- Deleting a component set's only variant property deletes the entire set

### 6.4 Publishing Component Sets

Component sets are published to libraries alongside individual components. When a consumer adds a component set:

- All variants are imported
- The default variant (top-left) is instantiated by default
- Consumers switch between variants via property dropdowns
- Large component sets impact file performance — Figma warns about this

---

## 7. Team Library Distribution and Versioning

### 7.1 Library Architecture

Figma's Team Library is the distribution mechanism for shared components and styles:

```
Organization
├── Team Library (published files)
│   ├── "Design System — Core"
│   │   ├── Components (sets + individual)
│   │   ├── Variables (design tokens)
│   │   └── Styles (color, text, effect, grid)
│   └── "Design System — Marketing"
│       └── ...
└── Consumer Files (reference library)
    └── Use instances from any published library
```

### 7.2 Publishing

- Only users with `can edit` access to a file can publish it as a library
- Publishing makes all main components, component sets, variables, and styles available
- Consumers see published libraries in their Assets panel
- A single file can serve as a library source

### 7.3 Update Mechanism

1. **Source file changes:** When a library author publishes changes, consumers receive a notification
2. **Consumer choice:** Consumers decide whether to accept or dismiss updates
3. **Granular review:** The update dialog shows exactly which components changed, allowing selective acceptance
4. **Rollback:** Consumers can dismiss updates to stay on the current version

### 7.4 Version Management

**Figma does not have built-in semantic versioning for libraries.** Instead:

- Updates are **atomic and continuous** — there's no version number to reference
- The update dialog shows a changelog of changed components
- Consumers accept all or selectively dismiss changes
- There is no way to "pin" a consumer to a specific library version
- **Branching** (Figma's version control feature) allows isolation of major changes

### 7.5 Library Versioning Workarounds

Teams use several strategies to manage versioning:

| Strategy | Description |
|----------|-------------|
| **Multiple published files** | Separate files for "v1.0", "v2.0", etc. |
| **Branching** | Major changes on branches, merge when stable |
| **Design System Analytics** | Track adoption of new components before deprecating old |
| **Documentation links** | Component properties include links to external docs with version info |
| **Naming conventions** | `Button`, `Button v2`, `Button v3` as separate component sets |

### 7.6 Organization-Level Libraries

In Figma Organizations:
- Libraries can be shared org-wide
- Design system analytics track component usage across all files
- Centralized administration controls which files are published
- Cross-team library dependencies are supported

### 7.7 Simplified Instances Deprecation

Starting **March 23, 2026**, Figma is deprecating simplified instances:
- All component properties will be visible by default
- Previously hidden layers will appear in the Layers panel
- This improves consistency across files

---

## 8. Internal Architecture (Materializer)

### 8.1 The Problem

The original **Instance Updater** runtime (2016) was a self-contained system that handled:
- Instance property resolution
- Structure management
- Layout coordination
- Variable evaluation

As features grew (auto layout, variants, component properties, variables, slots), this monolithic approach became a bottleneck:
- Cascading updates locked the editor
- Different systems "fought" over the same subtree
- Simple operations took seconds in complex files

### 8.2 The Solution: Materializer

Figma built **Materializer** — a generic system for creating and maintaining **derived subtrees** (subtrees computed from other sources of truth).

**Key concepts:**

- **Blueprint:** Feature code defines how a subtree should be derived from its source of truth. For components: "resolve instance properties, apply overrides, determine children."
- **Materializer:** Executes blueprints, tracks dependencies, and recomputes only what changed.

### 8.3 Push-Based Invalidation

Materializer uses **push-based invalidation** with automatic dependency tracking:

1. When a node reads data during materialization, the system records the dependency
2. When a source changes, dependents are marked dirty
3. Only dirty subtrees are recomputed
4. No manual dependency declaration needed

This replaced the old "check if stale on read" (pull-based) approach, which was too slow for Figma's cross-tree references.

### 8.4 Runtime Orchestration

A shared orchestration layer coordinates Materializer with other runtime systems:

```
Before:  Instance Updater → Variable Evaluator → Layout Enforcer
                ↑                                    │
                └──────── "back-dirty" loop ──────────┘

After:   Materialize → Variable Evaluator → Layout Enforcer
         (one-directional, predictable flow)
```

The result is:
- **40–50% faster** common operations (variable mode changes, instance swaps)
- Clear separation of concerns (layout in layout systems, variables in variable systems, instances in Materializer)
- Elimination of "back-dirty" feedback loops
- A generic framework reusable for other features (rich text nodes, slots)

### 8.5 Migration

The migration involved:
- Months of side-by-side validation across hundreds of thousands of real files
- Comparing both data models and rendered output
- Tracking performance metrics (file load time, memory usage, interaction latency)
- Gradual rollout only after correctness and performance matched

---

## 9. Summary

Figma's Component System is a mature, deeply-integrated design system infrastructure:

- **Data Model:** Main components, instances, component sets, and variants form a clean hierarchy with slash-based naming for organization.
- **Overrides:** Granular property-level overrides with structural constraints (no z-index, layer count, or type changes) to ensure safe updates.
- **Properties:** Five property types (Boolean, Text, Instance Swap, Variant, Slot) expose customizable controls in a unified panel.
- **Variants:** Component sets group related variants with unique property value combinations; the default variant is top-left.
- **Swapping:** Manual swaps and instance swap properties with preferred instance lists provide controlled flexibility.
- **Distribution:** Team Libraries publish atomically with a notification/accept/dismiss update flow; no built-in semantic versioning.
- **Architecture:** The Materializer rewrite (2025–2026) replaced the monolithic Instance Updater with a reactive, push-based derived-subtree framework, delivering 40–50% performance improvements and enabling future features like slots.

---

## 10. References

### Primary Sources
1. [How We Rebuilt the Foundations of Component Instances](https://www.figma.com/blog/how-we-rebuilt-the-foundations-of-component-instances/) — Figma Engineering Blog, March 17, 2026
2. [Guide to Components in Figma](https://help.figma.com/hc/en-us/articles/360038662654-Guide-to-components-in-Figma) — Figma Help Center
3. [Explore Component Properties](https://help.figma.com/hc/en-us/articles/5579474826519-Explore-component-properties) — Figma Help Center
4. [Create and Use Variants](https://help.figma.com/hc/en-us/articles/360056440594-Create-and-use-variants) — Figma Help Center
5. [Team Library 1.0](https://www.figma.com/blog/team-library-1-0/) — Figma Blog, September 19, 2017
6. [Swap Components and Instances](https://help.figma.com/hc/en-us/articles/360039150413-Swap-components-and-instances) — Figma Help Center
7. [Apply Changes to Instances (Overrides)](https://help.figma.com/hc/en-us/articles/360039150733-Apply-changes-to-instances) — Figma Help Center
8. [Edit Instances with Component Properties](https://help.figma.com/hc/en-us/articles/8883757553943-Edit-instances-with-component-properties) — Figma Help Center
9. [The Difference Between Slots, Instance Swaps, and Variants](https://help.figma.com/hc/en-us/articles/38741465279895-The-difference-between-slots-instance-swaps-and-variants) — Figma Help Center

### Secondary Sources
10. [Component Architecture Best Practices](https://www.figma.com/best-practices/component-architecture/) — Figma Best Practices
11. [Creating and Organizing Variants](https://www.figma.com/best-practices/creating-and-organizing-variants/) — Figma Best Practices
12. [Components, Styles, and Shared Library Best Practices](https://www.figma.com/best-practices/components-styles-and-shared-libraries/) — Figma Best Practices
13. [Component Property Fundamentals](https://help.figma.com/hc/en-us/articles/39636407507735-Components-collection-Component-property-fundamentals) — Figma Help Center
14. [Share Libraries in an Organization](https://help.figma.com/hc/en-us/articles/360040529593-Share-libraries-in-an-organization) — Figma Help Center
15. [A Tale of Two Parameter Architectures](https://www.figma.com/blog/a-tale-of-two-parameter-architectures/) — Figma Engineering Blog, July 2025
16. [Supercharge Your Design System with Slots](https://www.figma.com/blog/supercharge-your-design-system-with-slots/) — Figma Blog, 2026

### Community Resources
17. [Reddit: How do you manage release versions with Figma libraries?](https://www.reddit.com/r/DesignSystems/comments/1bjj95r/how_do_you_manage_release_versions_with_figma/) — r/DesignSystems
18. [Figma Forum: How do you manage library versions?](https://forum.figma.com/ask-the-community-7/how-do-you-manage-library-versions-8089) — Figma Community
19. [Figma Forum: Versioning Figma Libraries](https://forum.figma.com/ask-the-community-7/versioning-figma-libraries-35923) — Figma Community

---

*End of report.*
