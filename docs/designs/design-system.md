# AstroGraphia — Design System

| Metadata | Value |
|---|---|
| Document ID | DS-001 |
| Specification Version | 1.0 |
| Status | Foundational Design Specification |
| Art Direction | Celestial Archive |
| Platform | Desktop |
| Current Scope | Scientific Workspace and Application Shell |

---

## 1. Overview

The AstroGraphia Design System establishes the visual identity, design principles and foundational UI conventions of the application.

AstroGraphia is a local-first, file-native worldbuilding tool designed to support scientific exploration and creative worldbuilding.

Its visual language should reflect the relationship between scientific knowledge and human imagination.

The application should feel like a contemporary celestial archive rather than a futuristic control panel, a commercial dashboard or a video game interface.

The Design System provides a consistent foundation while allowing individual screens and components to evolve according to their functional requirements.

---

## 2. Art Direction — Celestial Archive

### 2.1 Design Philosophy

**A celestial archive for worlds yet unwritten.**

AstroGraphia serves science fiction but is rooted in human curiosity, imagination and exploration.

Its visual identity draws inspiration from historical astronomical publications, celestial atlases, scientific illustrations and archival collections.

These influences should be expressed through a modern, restrained and functional desktop interface.

### 2.2 Design Characteristics

| Characteristic | Design Intent |
|---|---|
| Scientific | Communicate precision, clarity and structured knowledge. |
| Humanistic | Preserve the warmth and individuality of creative work. |
| Scholarly | Reflect the atmosphere of scientific archives and publications. |
| Timeless | Avoid dependence on short-lived visual trends. |
| Contemplative | Provide a calm environment for sustained concentration. |
| Exploratory | Encourage curiosity and the discovery of relationships. |

### 2.3 Visual Direction

AstroGraphia should favour:

- Clear information hierarchy.
- Restrained geometric forms.
- Muted colours.
- Thin borders.
- Flat surfaces.
- Comfortable typography.
- Subtle astronomical ornamentation.
- Functional rather than decorative complexity.

AstroGraphia should avoid:

- Cyberpunk aesthetics.
- Neon-heavy science-fiction interfaces.
- Excessive HUD elements.
- Steampunk ornamentation.
- Prominent glowing effects.
- Excessive gradients.
- Unnecessary floating cards.
- Highly rounded consumer-oriented interfaces.
- Decorative elements that interfere with content.

---

## 3. Core Design Principles

### 3.1 Content First

The user's creative content is the primary focus of the application.

Visual styling must support reading, editing, navigation and scientific reasoning rather than compete with them.

Decorative elements must not reduce the clarity of functional information.

### 3.2 Scientific Clarity

Scientific information must be presented in a structured, readable and predictable manner.

Values, units, labels, relationships and validation states must be clearly distinguishable.

Visual complexity must be justified by functional requirements.

### 3.3 Restrained Expression

AstroGraphia should establish a distinctive identity through carefully selected visual details rather than excessive decoration.

### 3.4 Consistency

Components performing similar functions should use consistent visual and interaction patterns.

New components should reuse existing design conventions wherever appropriate.

### 3.5 User Autonomy

The interface should support user-defined content and organisational structures.

Visual and interaction design must not unnecessarily constrain the user's creative decisions.

### 3.6 Local-first Experience

The core interface must remain functional without an internet connection.

Fonts, icons and essential visual resources must not depend on external runtime services.

---

## 4. Colour System

### 4.1 Theme Architecture

AstroGraphia supports multiple interchangeable visual themes.

Celestial Archive defines the overall art direction, while individual themes define its colour expression.

Themes must not be treated as separate application designs.

The same components, layout structures and interaction patterns should remain usable across all supported themes.

### 4.2 Supported Themes

#### Deep Space

The foundational dark theme of AstroGraphia.

Its visual identity combines:

- Deep blue and navy surfaces.
- Muted astronomical blue accents.
- Warm golden accents.
- Soft neutral text.
- Restrained contrast between interface surfaces.

Deep Space evokes the atmosphere of observing and documenting the universe.

#### Celestial Dawn

The light counterpart to Deep Space.

Its visual identity combines:

- Warm ivory and paper-like surfaces.
- Dark blue typography.
- Muted blue accents.
- Brass-inspired golden accents.
- Soft neutral borders.

Celestial Dawn should resemble a contemporary scientific archive rather than a direct colour inversion of Deep Space.

### 4.3 Colour Semantics

| Colour Role | Intended Usage |
|---|---|
| Background | Application surfaces and structural regions. |
| Primary Text | Main content and important labels. |
| Secondary Text | Supporting information. |
| Muted Text | Auxiliary information and metadata. |
| Primary Accent | Standard interaction, selection and scientific information. |
| Creative Accent | Creative emphasis, archival identity and selected decorative elements. |
| Success | Successful operations and positive feedback. |
| Warning | Conditions requiring attention. |
| Error | Invalid input, failures and destructive operations. |
| Information | Neutral informational feedback. |

Blue is the primary functional accent.

Warm gold expresses the humanistic and creative identity of AstroGraphia.

Gold must not be used indiscriminately as a general-purpose accent.

Decorative gold and semantic warning colours must remain distinguishable through context, text and iconography.

### 4.4 Design Tokens

The colour system uses two conceptual token layers:

1. Primitive colour tokens.
2. Semantic colour tokens.

Primitive tokens define the underlying theme palette.

Semantic tokens define how colours are used within the application.

Components must consume semantic tokens rather than directly reference theme-specific colour values.

### 4.5 Theme Implementation Rules

- Do not hardcode theme-specific colours in components.
- Do not create separate component implementations for light and dark themes.
- Reuse existing semantic CSS variables.
- Keep theme-specific values within the theme stylesheets.
- Ensure interactive states remain distinguishable in every supported theme.
- Do not communicate important information through colour alone.

The existing theme CSS files are the source of truth for concrete colour values.

---

## 5. Typography System

### 5.1 System Font First

AstroGraphia uses system-adaptive typography.

The application should rely on operating-system fonts and appropriate fallback font families rather than bundle large font libraries by default.

This approach supports:

- Reduced application size.
- Native desktop rendering.
- Offline operation.
- Multilingual compatibility.
- Familiar reading experiences.

### 5.2 Language Compatibility

The typography system must support English and Simplified Chinese.

Components must accommodate differences in character width, line height and text length between languages.

The interface must not assume that translated text occupies the same amount of space as English text.

### 5.3 Font Roles

| Role | Intended Usage |
|---|---|
| Sans-serif | General interface, navigation, forms and scientific content. |
| Serif | Selected display headings and archival branding. |
| Monospace | Code, technical identifiers and selected numerical content. |

Sans-serif typography is the default for functional interface content.

Serif typography may be used selectively to reinforce the Celestial Archive identity.

Monospace typography should be used where it improves technical readability rather than as a general decorative style.

### 5.4 Scientific Typography

Scientific content should distinguish clearly between:

- Property names.
- Numerical values.
- Measurement units.
- Mathematical expressions.
- Supporting explanations.

Use tabular numerical alignment where appropriate and supported by the selected font.

Scientific information must not require a monospace font in every context.

### 5.5 Typography Hierarchy

The interface should maintain a clear hierarchy between:

- Display titles.
- Page headings.
- Section headings.
- Body text.
- Interface labels.
- Metadata.
- Supporting captions.

Typography hierarchy should primarily be established through size, weight, spacing and semantic text colour.

Avoid excessive use of uppercase text, extreme font weights and unnecessarily small text.

### 5.6 Implementation Rules

- Reuse the existing typography tokens.
- Do not introduce additional font dependencies without approval.
- Do not load fonts from remote services.
- Avoid fixed layouts that cannot accommodate font fallback or localisation.
- Preserve readability when system display scaling is applied.

The existing `typography.css` file is the source of truth for font families and currently defined typography values.

---

## 6. Shape Language — Restrained Geometry

### 6.1 Design Direction

AstroGraphia uses restrained geometric forms inspired by scientific publications, archival documents and precision instruments.

The interface primarily consists of straight lines, rectangular surfaces and slightly rounded controls.

### 6.2 Border Radius

Use small border radii for standard interface controls.

Larger radii may be used only when justified by the component's function.

Avoid excessive rounding and unnecessary pill-shaped containers.

Circular geometry is appropriate for astronomical illustrations, celestial symbols and controls whose functions naturally require it.

### 6.3 Borders

Borders should be thin and visually restrained.

They may be used to:

- Separate structural regions.
- Define interactive controls.
- Distinguish adjacent surfaces.
- Communicate focus and validation states.

Avoid enclosing every information group within an individual bordered container.

Use spacing and typography to establish hierarchy where possible.

### 6.4 Implementation Rules

Reuse shared geometry tokens where available.

Component-specific geometry should be defined only when required by functional or visual considerations.

---

## 7. Surface and Elevation System

### 7.1 Flat by Default

AstroGraphia uses predominantly flat interface surfaces.

Structural hierarchy should primarily be communicated through:

- Background colour differences.
- Borders.
- Spacing.
- Typography.
- Alignment.

Shadows must not be the default mechanism for separating interface regions.

### 7.2 Surface Types

| Surface Type | Intended Usage |
|---|---|
| Flat Surface | Application shell, navigation and workspace regions. |
| Outlined Surface | Inputs, structured controls and selected panels. |
| Borderless Surface | Content areas that do not require explicit boundaries. |
| Elevated Surface | Temporary overlays and floating interface elements. |

These surface types describe design intent rather than mandatory component structures.

### 7.3 Minimal Shadow

Shadows should be minimised throughout the application.

Subtle shadows may be used where an element genuinely occupies a higher visual layer, such as:

- Context menus.
- Dropdown menus.
- Modal dialogs.
- Floating toolbars.
- Tooltips.

Avoid unnecessary shadows on ordinary buttons, static panels and workspace sections.

---

## 8. Spacing and Information Density

### 8.1 Spacing System

The proposed foundational spacing system uses a 4px grid, with smaller increments permitted for fine visual adjustments.

Spacing values should be shared across components through CSS tokens where practical.

The exact spacing scale may evolve during component implementation.

### 8.2 Spatial Hierarchy

Spacing should communicate relationships between interface elements.

Closely related elements should appear closer together.

Independent sections should have greater separation.

Spacing should be preferred over unnecessary borders and containers when it provides sufficient visual clarity.

### 8.3 Information Density

The current design target is:

**Compact but Breathable.**

The scientific workspace should support efficient browsing, editing and comparison of structured information without becoming visually crowded.

Higher information density is appropriate for:

- File trees.
- Property lists.
- Scientific data tables.
- Context menus.
- Navigation elements.

More generous spacing may be appropriate for:

- Application entry screens.
- Dialogs.
- Empty states.
- Section headings.
- Branding areas.

### 8.4 Current Scope

The current Design System focuses on scientific workspace requirements.

A separate editorial or humanities-oriented workspace is not included in the current scope.

No additional density modes are required at this stage.

---

## 9. Iconography

### 9.1 Icon Categories

AstroGraphia distinguishes three categories of graphical symbols.

| Category | Purpose | Source |
|---|---|---|
| Functional Icons | Communicate standard interface actions. | Open-source icon library |
| Domain Icons | Represent astronomical entities and scientific concepts. | Custom SVG |
| Celestial Motifs | Express visual identity and atmosphere. | Custom SVG |

These categories must remain conceptually distinct.

### 9.2 Functional Icons

General-purpose interface actions should use a consistent open-source icon library.

Examples include:

- Search.
- Edit.
- Delete.
- Settings.
- Navigation.
- File management.
- Window management.

Lucide is the recommended initial icon library.

The selected library should provide:

- Consistent visual geometry.
- SVG-based icons.
- React compatibility.
- Offline availability.
- An appropriate open-source licence.

Avoid mixing multiple functional icon libraries without a clear requirement.

### 9.3 Domain Icons

Astronomical and domain-specific icons should be designed specifically for AstroGraphia.

Domain icons may represent celestial entities, scientific structures and other concepts that are not adequately covered by general-purpose icon libraries.

Domain icons should prioritise:

- Scientific recognisability.
- Small-size readability.
- Consistent visual weight.
- Compatibility with functional icons.
- Distinguishability between related concepts.

Domain icons should be developed as corresponding product requirements emerge.

A complete domain icon library is not required before initial application development.

### 9.4 Icon Implementation

Functional and domain icons should generally:

- Use SVG.
- Support theme-adaptive colours.
- Inherit colour through `currentColor` where appropriate.
- Avoid unnecessary shadows and gradients.
- Maintain consistent proportions and visual weight.

Exact icon sizes and stroke widths will be established during component design.

---

## 10. Celestial Motifs and Decoration

### 10.1 Visual Inspiration

AstroGraphia draws decorative inspiration from historical astronomy and scientific publications.

Relevant visual references include:

- Classical celestial atlases.
- Armillary spheres.
- Orbital diagrams.
- Astronomical coordinate systems.
- Scientific engravings.
- Historical publication borders and dividers.

The application should abstract their geometric language rather than reproduce elaborate historical decoration.

### 10.2 Appropriate Usage

Celestial motifs may appear in:

- Application branding.
- Project Launcher.
- Welcome screens.
- Empty states.
- Selected page headings.
- Decorative section dividers.

### 10.3 Restricted Usage

Decorative motifs should generally not appear within:

- Routine data-entry controls.
- Dense property lists.
- File navigation trees.
- Context menus.
- Validation messages.
- Scientific tables.

Exceptions must be justified by a clear design purpose.

### 10.4 Design Rules

- Keep ornamentation subtle.
- Prefer thin geometric lines.
- Avoid visually dominant decorative elements.
- Maintain sufficient contrast with surrounding content.
- Do not assign functional meaning to purely decorative motifs.
- Keep decorative resources separate from functional icon assets.

Decorative elements must remain subordinate to user content.

---

## 11. Interaction and Component States

### 11.1 Interaction Principles

Interactive components should provide predictable and consistent feedback.

Primary actions should remain clearly identifiable.

Frequently used navigation and actions should occupy stable positions wherever practical.

Temporary overlays should be reserved for contextual operations, input and confirmation.

### 11.2 Component States

Interactive components should support the applicable states below.

| State | Purpose |
|---|---|
| Default | Normal interactive appearance. |
| Hover | Indicates pointer interaction. |
| Active | Indicates an action being performed. |
| Focus | Indicates keyboard focus. |
| Selected | Indicates the currently selected item. |
| Disabled | Indicates an unavailable action. |
| Loading | Indicates an operation in progress. |
| Error | Indicates invalid input or operation failure. |

Not every component requires every state.

State styling should use semantic design tokens and remain consistent across supported themes.

### 11.3 Validation

Validation messages should explain the specific problem rather than rely exclusively on visual changes.

Where practical, input validation should be displayed close to the relevant control.

Error states should use semantic error styling.

### 11.4 Destructive Actions

Destructive actions must be distinguishable from ordinary operations.

Operations that may affect user-owned files require appropriate confirmation and clear descriptions of their consequences.

Visual styling must not replace functional safety checks.

---

## 12. Accessibility and Readability

Accessibility should be considered throughout component development.

The interface should:

- Maintain readable text and control contrast.
- Provide visible keyboard focus indicators.
- Avoid communicating information through colour alone.
- Provide meaningful labels for icon-only controls.
- Support keyboard interaction for standard interface components.
- Accommodate system display scaling.
- Avoid clipping translated text.
- Preserve readability across supported themes.
- Distinguish disabled controls from available controls.

Accessibility requirements must be validated against actual rendered components.

This foundational specification does not constitute verified accessibility compliance.

---

## 13. Motion Design

Motion design is not yet fully specified.

Until a dedicated motion specification is established:

- Avoid unnecessary decorative animation.
- Avoid continuous ambient animation in functional workspaces.
- Use motion only where it improves feedback or communicates a meaningful state transition.
- Do not introduce an animation library without a clear requirement.
- Respect reduced-motion preferences where applicable.

Animation durations, easing curves and transition tokens will be defined when required by component development.

---

## 14. Design Token Architecture

### 14.1 Token Responsibilities

| Token Category | Responsibility |
|---|---|
| Colour | Theme palettes and semantic colour roles. |
| Typography | Font families, sizes, weights and line heights. |
| Geometry | Border radii and border widths. |
| Spacing | Shared spacing values. |
| Elevation | Shadow definitions and visual layering. |
| Motion | Transition durations and easing functions. |

### 14.2 Stylesheet Organisation

The current Design System foundation is organised as follows:

```text
styles/
├── themes/
│   ├── celestial-dawn.css
│   └── deep-space.css
├── geometry.css
├── spacing.css
└── typography.css
```

| File | Responsibility |
|---|---|
| `themes/celestial-dawn.css` | Light theme palette and semantic colour tokens. |
| `themes/deep-space.css` | Dark theme palette and semantic colour tokens. |
| `geometry.css` | Shared geometry tokens, including border radii and border widths. |
| `spacing.css` | Shared spacing tokens. |
| `typography.css` | System-adaptive font families and typography tokens. |

These stylesheets constitute the foundational design token layer of AstroGraphia.

Theme-independent design tokens must remain separate from theme-specific colour definitions.

Additional stylesheets may be introduced progressively when justified by actual implementation requirements.

Potential future additions include global styles, browser resets, motion tokens and reusable component styles.

Do not create empty stylesheets or introduce unnecessary architectural layers solely to complete a theoretical Design System structure.
### 14.3 Source of Truth

Concrete design values must be maintained in the corresponding CSS token definitions.

This document defines design principles, semantic responsibilities and usage conventions.

Do not duplicate complete colour palettes or numerical token definitions in this document.

If a required token does not exist, introduce it at the appropriate shared design-system layer rather than hardcode repeated values across components.

---

## 15. Component Design and Development

### 15.1 Progressive Component Development

AstroGraphia does not require a complete component library before application development begins.

Components should be designed progressively according to actual screen requirements.

Initial component categories may include:

- Buttons.
- Icon buttons.
- Text inputs.
- Select controls.
- Context menus.
- Dialogs.
- Tooltips.
- File tree nodes.
- List items.
- Tabs.
- Property editors.
- Data tables.

The existence of a component in this list does not constitute a requirement to implement it immediately.

### 15.2 Component Specifications

Reusable components should establish appropriate conventions for:

- Anatomy.
- Variants.
- Dimensions.
- Spacing.
- Typography.
- Interaction states.
- Keyboard behaviour.
- Accessibility.
- Theme compatibility.

Component-specific specifications may be documented separately as the component library grows.

### 15.3 Implementation Principles

- Use React and TypeScript within the existing application architecture.
- Prefer native CSS and shared design tokens.
- Do not introduce a CSS framework without explicit approval.
- Do not introduce unnecessary UI dependencies.
- Reuse existing components where appropriate.
- Separate presentation from business logic.
- Avoid premature abstraction.
- Do not create unused components solely to complete a theoretical design system.

---

## 16. Design Documentation

### 16.1 Documentation Structure

```text
docs/design/
├── design-system.md
├── screens/
├── wireframes/
└── components/
```

The `components/` directory may be introduced when reusable component specifications become necessary.

### 16.2 Design Responsibilities

| Source | Responsibility |
|---|---|
| `design-system.md` | Global visual principles and conventions. |
| Screen specifications | Screen-specific functional and interaction requirements. |
| Wireframes | Layout intent and information hierarchy. |
| Component specifications | Reusable component behaviour and appearance. |
| CSS design tokens | Concrete visual values. |
| `AGENTS.md` | Repository-level development instructions. |

### 16.3 Wireframe Interpretation

Wireframes are not pixel-perfect visual implementation targets.

They primarily communicate:

- Layout structure.
- Information hierarchy.
- Functional relationships.
- Interaction intent.

Hand-drawn colours, typography, border radii and component proportions must not override the global Design System unless explicitly specified.

Conflicts between design documents, screen requirements and existing implementation must be reported rather than silently resolved.

---

## 17. Deferred Design Decisions

The following matters remain open for future design and implementation.

| ID | Topic |
|---|---|
| DS-OQ-001 | Final application logo and brand mark. |
| DS-OQ-002 | Complete typography size and line-height scale. |
| DS-OQ-003 | Final geometry token values. |
| DS-OQ-004 | Final spacing token scale. |
| DS-OQ-005 | Standard component dimensions. |
| DS-OQ-006 | Final icon sizes and stroke specifications. |
| DS-OQ-007 | Domain icon library. |
| DS-OQ-008 | Celestial motif library. |
| DS-OQ-009 | Motion tokens and transition specifications. |
| DS-OQ-010 | Formal accessibility targets and validation. |
| DS-OQ-011 | User-configurable typography and appearance overrides. |
| DS-OQ-012 | Additional visual themes. |

Deferred decisions should be addressed when relevant product requirements arise.

They must not be interpreted as instructions to implement additional features immediately.

---

## 18. Implementation Checklist

Before completing a new screen or reusable component, verify that:

- Existing semantic design tokens are reused.
- Deep Space and Celestial Dawn are supported.
- System-adaptive typography is preserved.
- English and Simplified Chinese content can be displayed correctly.
- Information hierarchy is clear.
- Geometry remains restrained.
- Shadows are used only where justified.
- Functional icons are consistent.
- Decorative elements do not interfere with content.
- Applicable interaction states are implemented.
- Keyboard focus remains visible.
- No unnecessary external dependencies are introduced.
- Screen-specific functional requirements are respected.
- Unresolved product decisions have not been silently implemented.

---

## 19. Design Statement

AstroGraphia should feel like a quiet scientific archive: precise enough to support rigorous exploration, warm enough to encourage imagination, and restrained enough to let the user's universe remain the centre of attention.