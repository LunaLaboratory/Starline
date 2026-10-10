# Miro Smart Drawing — Research Report

**Agent:** mir-07  
**Date:** 2026-10-10  
**Status:** Complete

---

## 1. Overview

Miro's **Smart Drawing** is a real-time shape recognition feature that automatically converts freehand pencil strokes into clean, accurate geometric shapes, sticky notes, and connection lines. It is available across all major platforms (browser, desktop app, tablet app, mobile app) and operates as a mode within the pen tool.

**Key value proposition:** Users draw naturally with a mouse or stylus, and the system instantly replaces their rough sketches with polished, editable diagram elements — eliminating the need to switch between drawing and shape tools.

---

## 2. How Hand-Drawn Shapes Are Recognized

### 2.1 Input Capture

- **Single-stroke model:** One continuous stroke counts as one object. The user draws without lifting the pen (or mouse button), and the stroke is captured as a sequence of coordinate points.
- **Pen/stylus input:** Supports mouse, touch, and stylus input. Apple Pencil with Scribble is recognized on certain iPad models for handwriting-to-text conversion.
- **Zoom recommendation:** Miro recommends working at 100% zoom for optimal recognition accuracy.
- **Real-time feedback:** The system processes the stroke as it is being drawn, providing immediate visual feedback.

### 22.2 Recognition Trigger

The recognition process is triggered when:
1. The user activates Smart Drawing mode (via the pen toolbar)
2. A stroke is completed (pen/mouse lifted)
3. The captured point sequence is sent to the recognition engine

The system analyzes the stroke's geometric properties — curvature, closure, aspect ratio, symmetry, and vertex patterns — to classify it into a known shape category.

---

## 3. Shape Recognition Algorithm

### 3.1 Algorithmic Approach

Miro's shape recognition uses **geometric pattern matching** rather than pure machine learning classification. The algorithm analyzes:

| Property | Description |
|----------|-------------|
| **Closure detection** | Determines if the stroke forms a closed loop (shape) vs. an open path (line/arrow) |
| **Curvature analysis** | Measures the radius of curvature at each point to distinguish circles from irregular shapes |
| **Aspect ratio** | Width-to-height ratio of the bounding box |
| **Symmetry detection** | Checks for reflective symmetry (rectangles, circles, diamonds) |
| **Vertex/corner detection** | Identifies sharp direction changes to count polygon vertices |
| **Stroke direction** | Direction of drawing for arrow detection |
| **Proximity to endpoints** | Whether start and end points are close (closed shape) |

### 3.2 Classification Pipeline

```
Stroke Input → Point Sequence → Feature Extraction → Shape Classification → Clean Shape Output
```

1. **Preprocessing:** The raw stroke is normalized (scaled, centered) and simplified (noise reduction, point decimation)
2. **Feature extraction:** Geometric features are computed from the point sequence
3. **Classification:** The feature vector is matched against known shape templates using distance metrics
4. **Refinement:** The best-matched shape is fitted to the stroke's bounding box and adjusted for proportions
5. **Output:** A clean vector shape is rendered, replacing the original sketch

### 3.3 Real-Time Performance

- **Latency:** Recognition happens in near real-time — the shape appears as the user finishes the stroke
- **Local processing:** Based on the feature's availability in browser and mobile apps without requiring server round-trips for basic recognition, the algorithm likely runs client-side
- **Frame rate:** No specific FPS published, but the feature is designed for interactive use with no perceptible lag

---

## 4. Supported Shape Types

### 4.1 Shapes Recognized by Smart Drawing

The Smart Drawing tool can recognize the following object types from freehand strokes:

**Basic geometric shapes:**
- Rectangle / Rounded rectangle
- Circle / Oval
- Triangle
- Diamond (rhombus)
- Arrows (left, right, bidirectional)
- Lines (straight, with arrowheads)

**Diagram-specific shapes:**
- Sticky notes
- Connection lines (straight, elbow/angled, curved)

**Note:** The Smart Drawing tool recognizes a *subset* of all available shapes. For the full set (3,900+ shapes and icons), users need the Shape Tool. Double-clicking the Smart Drawing icon shows a preview of all recognizable objects.

### 4.2 Full Shape Library (for reference)

Miro's shape library (accessible via the Shape Tool, not Smart Drawing) includes:

| Category | Shapes |
|----------|--------|
| **Basic** | rectangle, round_rectangle, circle, triangle, rhombus, parallelogram, trapezoid, pentagon, hexagon, octagon, star, cloud, cross, can (cylinder) |
| **Arrows** | right_arrow, left_arrow, left_right_arrow |
| **Braces** | left_brace, right_brace |
| **Callout** | wedge_round_rectangle_callout |
| **Flowchart (experimental)** | flow_chart_process, flow_chart_decision, flow_chart_terminator, flow_chart_input_output, flow_chart_document, flow_chart_multidocument, flow_chart_preparation, flow_chart_manual_input, flow_chart_manual_operation, flow_chart_merge, flow_chart_delay, flow_chart_display, flow_chart_connector, flow_chart_offpage_connector, flow_chart_or, flow_chart_summing_junction, etc. |

---

## 5. Machine Learning Involvement

### 5.1 Smart Drawing (Stroke-to-Shape)

The core Smart Drawing feature appears to use **classical geometric algorithms** rather than deep learning:

- The recognition is based on geometric feature matching (curvature, closure, symmetry, vertex detection)
- It runs locally in the browser/app without network dependency
- The deterministic, rule-based approach ensures consistent, predictable results
- **No neural network training data or model architecture has been publicly disclosed** for this specific feature

### 5.2 Miro AI — Digitize Diagram (Beta)

A separate but related feature uses ML/AI for more complex recognition:

| Feature | Model | Description |
|---------|-------|-------------|
| **Digitize Diagram** | Claude Sonnet 4.6 + Claude Haiku 4.5 | Converts images of hand-drawn diagrams into fully editable diagrams |
| **Create diagram — Flow chart** | GPT-5.4 + GPT-5.4 mini + Claude Sonnet 4.6 | Generates flowcharts from text prompts |
| **Edit diagram — ERD** | GPT-5.4 + GPT-5.4 mini + Claude Sonnet 4.6 | Edits ERDs from prompts |
| **Create Prototype** | GPT-5.4 + Claude Opus 4.6 + Gemini 2.5 Flash Image | Converts sketches to editable prototypes |
| **Remove background** | Miro proprietary model | Removes image backgrounds |

**Key distinction:** Smart Drawing (real-time stroke recognition) ≠ Digitize Diagram (AI-powered image-to-diagram conversion). The former is geometric/local; the latter uses cloud-based LLMs.

### 5.3 AI Model Stack (2026)

Miro's AI features use a multi-model approach:
- **OpenAI:** GPT-5.4, GPT-5.4 mini, GPT-5 mini, GPT-4o-mini
- **Anthropic:** Claude Sonnet 4.6, Claude Opus 4.6, Claude Haiku 4.5, Claude Sonnet 4.5
- **Google:** Gemini 2.5 Flash Image, Gemini 2.5 Pro
- **Miro proprietary:** Custom models for specific tasks (e.g., background removal)

---

## 6. Conversion Process

### 6.1 Real-Time Smart Drawing Flow

```
1. User selects Pen tool → activates Smart Drawing mode
2. User draws a stroke (e.g., rough circle)
3. System captures stroke as point sequence
4. Geometric algorithm analyzes features
5. Shape is classified (e.g., "circle")
6. Clean vector shape replaces the sketch
7. Shape is fully editable (resize, rotate, restyle, add text)
```

### 6.2 Styling and Customization

- **Presets:** Up to 3 presets for color and thickness
- **Border style:** Color, opacity, thickness, corner radius, border type (normal, dotted, dashed)
- **Fill:** Color and opacity
- **Text:** Font family, size, color, alignment, vertical alignment
- **Default shape size:** 100 dp (when only width or height is set)

### 6.3 Post-Recognition Editing

Once a shape is recognized:
- It behaves identically to a shape created with the Shape Tool
- Can be resized via corner handles
- Can be rotated
- Can have text added (up to 6,000 characters)
- Can be converted to other shapes, cards, or sticky notes via context menu
- Can be connected to other shapes using connection lines

### 6.4 Erasing Smart Objects

- Smart objects are erased by scribbling over them (must cover ≥50% of the object)
- The default eraser only works on standard pen drawings, not smart objects
- Precision eraser can remove parts of drawings

---

## 7. Performance Characteristics

| Aspect | Detail |
|--------|--------|
| **Recognition latency** | Near real-time (sub-second, no perceptible delay) |
| **Processing location** | Client-side (browser/app) for Smart Drawing; cloud for AI features |
| **Network dependency** | None for Smart Drawing; required for Digitize Diagram and AI features |
| **Platform support** | Browser, Desktop (Windows/Mac), Tablet (iPad with Apple Pencil), Mobile |
| **Zoom optimization** | Recommended at 100% zoom |
| **Stroke limit** | One stroke = one recognized object |
| **Accuracy** | High for clear, intentional shapes; may require clean strokes for best results |

---

## 8. Comparison: Smart Drawing vs. Alternatives

| Feature | Miro Smart Drawing | Traditional Shape Tool | Miro AI Digitize Diagram |
|---------|-------------------|----------------------|-------------------------|
| Input | Freehand stroke | Click/select then click canvas | Upload image of sketch |
| Speed | Real-time | Manual placement | Seconds (cloud processing) |
| Shape count | ~10 basic types | 3,900+ shapes | Full diagram conversion |
| ML involvement | Minimal/none | None | Claude Sonnet/Haiku |
| Platform | All | All | Browser, Desktop, Mobile |
| Cost | Free (included) | Free | AI credits required |
| Editability | Full | Full | Full (after conversion) |

---

## 9. Technical Implementation Notes

### 9.1 API Integration

Smart Drawing shapes can be created programmatically via:
- **Web SDK:** `miro.board.createShape({ shape: 'rectangle', ... })`
- **REST API:** Shape creation via `/v2/boards/{boardId}/shapes`

The API supports the same shapes that Smart Drawing recognizes, plus many more.

### 9.2 Shape Types in the API

The Web SDK and REST APIs support:
- **Stable shapes:** rectangle, round_rectangle, circle, triangle, rhombus, parallelogram, trapezoid, pentagon, hexagon, octagon, star, cloud, cross, can, arrows, braces, callout
- **Experimental flowchart shapes:** flow_chart_process, flow_chart_decision, flow_chart_terminator, etc.

### 9.3 Data Model

```typescript
interface ShapeItem {
  type: 'shape';
  shape: ShapeType;  // 'rectangle', 'circle', 'triangle', etc.
  content: string;   // Text inside shape (max 6000 chars)
  style: {
    fillColor: string;
    fillOpacity: number;    // 0.0 - 1.0
    borderColor: string;
    borderOpacity: number;  // 0.0 - 1.0
    borderWidth: number;
    borderStyle: 'normal' | 'dotted' | 'dashed';
    fontFamily: string;
    fontSize: number;
    color: string;
    textAlign: string;
    textAlignVertical: string;
  };
  x: number;
  y: number;
  width: number;
  height: number;
  rotation: number;
}
```

---

## 10. Limitations

1. **Limited shape vocabulary:** Smart Drawing recognizes only ~10 basic shape types, not the full 3,900+ library
2. **No handwriting-to-text:** Handwriting conversion is only available via Apple Pencil/Scribble on iPad
3. **No 3D shapes:** Recognition is limited to 2D geometric shapes
4. **Stroke quality matters:** Very messy or ambiguous strokes may not be recognized correctly
5. **AI credit gating:** Some advanced AI diagram features require paid plans or AI credits
6. **No partial stroke recognition:** The system waits for stroke completion; there is no mid-stroke shape suggestion

---

## 11. Summary

Miro's Smart Drawing is a **client-side, geometrically-driven shape recognition system** that converts freehand strokes into clean diagram elements in real time. It is distinct from Miro's AI-powered Digitize Diagram feature, which uses cloud-based LLMs (Claude Sonnet/Haiku) to convert sketch images into full diagrams.

The core recognition algorithm relies on **classical computer vision techniques** — geometric feature extraction, template matching, and rule-based classification — rather than deep learning. This approach ensures fast, deterministic, offline-capable performance suitable for interactive whiteboarding.

For complex diagram generation from sketches, Miro layers on **multi-model AI** (OpenAI GPT-5.4, Anthropic Claude Sonnet 4.6, Google Gemini 2.5) that can understand semantic content and produce structured, editable diagrams.

---

## 12. References

| # | Source | URL |
|---|--------|-----|
| 1 | Miro Help Center — Smart Drawing | https://help.miro.com/hc/en-us/articles/360017572014-Smart-drawing |
| 2 | Miro Help Center — Pen | https://help.miro.com/hc/en-us/articles/360017730573-Pen |
| 3 | Miro Help Center — Shapes | https://help.miro.com/hc/en-us/articles/360017730713-Shapes |
| 4 | Miro Help Center — Miro AI with Diagrams | https://help.miro.com/hc/en-us/articles/28782102127890-Miro-AI-with-Diagrams-and-mindmaps |
| 5 | Miro Help Center — Miro AI reference | https://help.miro.com/hc/en-us/articles/20970362792210-Miro-AI-reference |
| 6 | Miro Help Center — Miro AI overview | https://help.miro.com/hc/en-us/articles/28765406244498-Miro-AI-overview |
| 7 | Miro Developer Platform — Shape API | https://developers.miro.com/docs/shape-1 |
| 8 | Miro Developer Platform — Shape (Web SDK) | https://developers.miro.com/docs/websdk-reference-shape |
| 9 | Miro Developer Platform — Experimental Shapes | https://developers.miro.com/docs/websdk-reference-shape-experimental |
| 10 | Miro Blog — How we built Diagramming | https://miro.com/blog/how-we-built-diagramming |
| 11 | Miro Blog — AI Diagram Generator | https://miro.com/blog/ai-diagramming-miro |
| 12 | Miro AI — Diagram Generator | https://miro.com/ai/diagram-ai |
| 13 | Miro AI Developer Tools (GitHub) | https://github.com/miroapp/miro-ai |
| 14 | Miro API Clients (GitHub) | https://github.com/miroapp/api-clients |
| 15 | Microsoft Store — Miro | https://apps.microsoft.com/detail/9n236hqqtvnh |

---

*Report compiled from public documentation, developer resources, and community sources. Miro's internal implementation details are not publicly disclosed; inferences about the algorithm are based on observed behavior and industry-standard approaches to real-time sketch recognition.*
