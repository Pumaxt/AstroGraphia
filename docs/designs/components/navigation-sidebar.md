# Navigation Sidebar

## 1. Document Information

| Property | Value |
|---|---|
| Component | Navigation Sidebar |
| Version | 1.0 |
| Status | Ready for Implementation Planning |
| Product | AstroGraphia |
| Design System | Celestial Archive |
| Parent Screen | Project Workspace |
| Implementation Phase | Application Shell & Navigation |

### 1.1 References

- `docs/design/design-system.md`
- `docs/design/screens/project-workspace.md`
- `docs/design/screens/project-launcher.md`
- `docs/design/wireframes/project-workspace.png`

### 1.2 Wireframe Interpretation

The wireframe defines the intended component hierarchy, layout relationships, navigation structure, and interaction entry points.

Rounded rectangles primarily represent logical containers rather than mandatory visual boundaries.

The final visual implementation must follow the established Design System.

---

## 2. Purpose

The Navigation Sidebar provides persistent access to AstroGraphia's application-level modules and project switching functionality.

It enables users to:

- Navigate between functional modules.
- Access secondary navigation destinations.
- Identify the currently active module and page.
- Expand or collapse the sidebar.
- Access tutorials and application settings.
- Identify the currently active project.
- Switch between registered projects.
- Create or open another project.
- Close the current project and return to the Project Launcher.

The Navigation Sidebar is an application-level navigation component rather than a file explorer or document hierarchy.

---

## 3. Design Principles

### 3.1 Functional Clarity

Navigation labels should clearly communicate the purpose of each destination.

Users should not require knowledge of AstroGraphia's underlying technical architecture to navigate the application.

### 3.2 Content-first Layout

The Navigation Sidebar must remain visually subordinate to the Main Workspace.

Users must be able to reduce the space occupied by navigation when additional reading or writing space is required.

### 3.3 Progressive Disclosure

Secondary navigation items are displayed only when their corresponding primary navigation group is expanded.

The sidebar must not expose all available functionality simultaneously.

### 3.4 Stable Navigation

Application-level navigation must remain structurally consistent across projects.

User-created content must not dynamically alter the global navigation hierarchy.

### 3.5 Extensibility

The component must support future navigation groups and destinations without requiring substantial changes to its internal structure.

---

## 4. Implementation Scope

### 4.1 In Scope

- Primary navigation.
- Secondary navigation.
- Accordion navigation behaviour.
- Navigation selection states.
- Expanded and collapsed sidebar layouts.
- Sidebar collapse control.
- Utility navigation.
- Tutorials entry visibility.
- Project Switcher.
- Project selection menu.
- Integration with existing project management mechanisms.
- Keyboard interaction and accessibility.
- Responsive layout and overflow handling.
- Design System integration.

### 4.2 Out of Scope

- Worldbuilding homepage and article navigation.
- User-created category navigation.
- Document trees.
- File management functionality.
- Writing and document editing functionality.
- Template and component management functionality.
- Media resource management functionality.
- Tutorial content.
- Complete Settings functionality.
- Customisable navigation ordering.
- User-defined navigation entries.
- Multi-window project management.

All functional destinations display placeholder pages during the current implementation phase, except for the minimal Settings functionality required to control Tutorials visibility.

---

## 5. Component Structure

### 5.1 Logical Hierarchy

```text
NavigationSidebar
│
├── PrimaryNavigation
│   ├── NavigationItem
│   ├── NavigationGroup
│   │   ├── NavigationItem
│   │   └── NavigationSubItem
│   └── NavigationGroup
│
├── FlexibleSpace
│
├── UtilityNavigation
│   ├── Tutorials
│   └── Settings
│
├── ProjectSwitcher
│   └── ProjectSwitcherMenu
│
└── SidebarCollapseControl
```

This hierarchy describes logical component responsibilities.

It does not prescribe an exact React component structure or source file organisation.

### 5.2 Layout Regions

| Region | Position | Responsibility |
|---|---|---|
| Primary Navigation | Top | Core functional modules |
| Flexible Space | Middle | Occupies unused vertical space |
| Utility Navigation | Bottom | Tutorials and Settings |
| Project Switcher | Bottommost | Current project and project operations |
| Collapse Control | Sidebar boundary | Sidebar expansion and collapse |

### 5.3 Layout Behaviour

Primary Navigation is aligned to the top of the sidebar.

Utility Navigation and the Project Switcher are aligned to the bottom.

Flexible Space expands or contracts according to available vertical space.

The layout must adapt naturally when:

- A navigation group is expanded.
- A navigation group is collapsed.
- Tutorials visibility changes.
- The application window is resized.
- The sidebar changes between expanded and collapsed states.

Fixed absolute positioning must not be used for the main navigation regions where flexible layout mechanisms are sufficient.

---

## 6. Navigation Information Architecture

### 6.1 Primary Navigation

```text
Worldbuilding

Writing Workspace
├── Works
└── Notes

Template Management
├── Template Library
└── Block Library

Resource Management
├── File Explorer
└── Media Library
```

### 6.2 Utility Navigation

```text
Tutorials
Settings
```

### 6.3 Navigation Definitions

| ID | English Label | Simplified Chinese | Type | Parent |
|---|---|---|---|---|
| worldbuilding | Worldbuilding | 世界观构建 | Direct | — |
| writing | Writing Workspace | 创作区 | Group | — |
| works | Works | 作品 | Secondary | writing |
| notes | Notes | 灵感笔记 | Secondary | writing |
| templates | Template Management | 模板管理 | Group | — |
| template-library | Template Library | 模板库 | Secondary | templates |
| block-library | Block Library | 组件库 | Secondary | templates |
| resources | Resource Management | 资源管理 | Group | — |
| file-explorer | File Explorer | 文件管理 | Secondary | resources |
| media-library | Media Library | 媒体资源 | Secondary | resources |
| tutorials | Tutorials | 教程 | Direct | — |
| settings | Settings | 设置 | Direct | — |

Navigation IDs represent stable logical identifiers.

The implementation may adapt their naming to existing application conventions.

### 6.4 Default Destinations

| Primary Navigation | Default Destination |
|---|---|
| Worldbuilding | Worldbuilding |
| Writing Workspace | Works |
| Template Management | Template Library |
| Resource Management | File Explorer |
| Tutorials | Tutorials |
| Settings | Settings |

### 6.5 Navigation Ordering

Primary Navigation must appear in the following order:

1. Worldbuilding.
2. Writing Workspace.
3. Template Management.
4. Resource Management.

Utility Navigation must appear in the following order:

1. Tutorials, when enabled.
2. Settings.

The Project Switcher must remain below Utility Navigation.

Navigation ordering is fixed during the current implementation phase.

### 6.6 Future Navigation Entries

Future functionality may introduce additional navigation groups or secondary destinations.

The current implementation must not display speculative entries for:

- Star Map.
- Timeline.
- Relationship Graph.
- Scientific Tools.
- Other undesigned modules.

Such functionality may be introduced after its corresponding design specification is completed.

---

## 7. Navigation Item Anatomy

### 7.1 Direct Navigation Item

A direct navigation item contains:

- Functional icon.
- Navigation label.
- Interaction area.
- Selection indicator, when active.

```text
┌──────────────────────────┐
│  [Icon]  Worldbuilding   │
└──────────────────────────┘
```

Direct navigation items do not contain expansion controls.

### 7.2 Navigation Group

A navigation group contains:

- Functional icon.
- Primary navigation label.
- Expansion indicator.
- Primary interaction area.
- Secondary navigation container.

```text
┌──────────────────────────┐
│  [Icon]  Writing       ⌄ │
│                          │
│          Works           │
│          Notes           │
└──────────────────────────┘
```

The expansion indicator must communicate whether the group is currently expanded or collapsed.

### 7.3 Secondary Navigation Item

A secondary navigation item contains:

- Navigation label.
- Interaction area.
- Selection indicator, when active.

Secondary navigation items must be visually subordinate to their parent group.

Secondary navigation items do not require individual icons during the current implementation phase.

### 7.4 Interaction Areas

The primary navigation label and its associated icon form a single navigation interaction area.

For navigation groups, the expansion indicator provides a separate interaction area.

The expansion indicator must allow users to expand or collapse a group without changing the active page.

---

## 8. Navigation States

### 8.1 State Separation

The following states must be treated as independent concepts:

| State | Description |
|---|---|
| Active Destination | The page currently displayed in the Main Workspace |
| Active Module | The primary module containing the active destination |
| Expanded Group | The navigation group whose secondary items are visible |
| Sidebar Display State | Whether the entire sidebar is expanded or collapsed |
| Tutorials Visibility | Whether the Tutorials entry is displayed |

Expanding a navigation group does not necessarily change the active destination.

Collapsing a navigation group does not deactivate its currently selected page.

### 8.2 Visual States

Navigation items must support the following visual states:

| State | Visual Purpose |
|---|---|
| Default | Available but inactive |
| Hover | Pointer interaction feedback |
| Pressed | Immediate activation feedback |
| Active | Current module or destination |
| Focus-visible | Keyboard focus indication |

Visual states must use existing semantic Design System tokens wherever available.

### 8.3 Active Module and Active Destination

When a secondary destination is active, both its parent module and the secondary destination must communicate their relationship to the current page.

The secondary destination should receive the stronger selection treatment.

```text
  Worldbuilding

  Writing Workspace    ⌄
  │
  ▌ Works
    Notes

  Template Management   ›
  Resource Management   ›
```

If the active navigation group is collapsed, its primary navigation item must continue to indicate that the active page belongs to that module.

### 8.4 Initial State

When entering a project:

- Worldbuilding is the active module.
- Worldbuilding is the active destination.
- No accordion group is expanded.
- The sidebar is initially displayed in its expanded layout.
- The Project Switcher displays the current project name.
- Tutorials visibility follows the application-level preference.

### 8.5 Navigation State Persistence

Navigation selection and group expansion state must be retained during ordinary interactions within the current project session.

Collapsing the entire sidebar must not discard its previous group expansion state.

Persistent restoration of navigation state across application restarts is outside the current implementation scope.

---

## 9. Accordion Navigation

### 9.1 Accordion Rule

At most one primary navigation group may be expanded at any given time.

Expanding one group must collapse any previously expanded group.

Direct navigation items are not expandable groups.

### 9.2 Primary Navigation Activation

Activating the main interaction area of a navigation group must:

1. Activate the corresponding module.
2. Expand the group.
3. Collapse any previously expanded group.
4. Navigate to the appropriate secondary destination.

On the first visit to a module, its default destination is displayed.

On subsequent visits within the same project session, the module may restore its last visited secondary destination.

### 9.3 Expansion Control Activation

Activating the expansion indicator must only change the group's expansion state.

It must not:

- Change the active destination.
- Reload the current page.
- Change the current project.
- Discard module-specific state.

### 9.4 Secondary Navigation Activation

Activating a secondary navigation item must:

- Set the corresponding page as the active destination.
- Set its parent group as the active module.
- Update navigation selection indicators.
- Render the corresponding page in the Main Workspace.

### 9.5 Direct Navigation Activation

Activating Worldbuilding, Tutorials, or Settings must navigate directly to the corresponding destination.

Any expanded accordion group should be collapsed.

### 9.6 Accordion Interaction Matrix

| User Action | Expansion Result | Navigation Result |
|---|---|---|
| Activate a collapsed group's main area | Expand group and collapse previous group | Enter module |
| Activate an expanded group's main area | Keep group expanded | Enter or retain module |
| Activate a collapsed group's expansion indicator | Expand group and collapse previous group | No change |
| Activate an expanded group's expansion indicator | Collapse group | No change |
| Activate a secondary item | Keep parent group expanded | Enter selected destination |
| Activate a direct navigation item | Collapse expanded group | Enter selected destination |

### 9.7 Module State Independence

Accordion expansion and collapse must not be interpreted as opening or closing documents.

Future module implementations must be able to preserve their own working state independently of sidebar navigation.

---

## 10. Sidebar Expansion and Collapse

### 10.1 Display Modes

The Navigation Sidebar supports two display modes:

- Expanded Mode.
- Collapsed Mode.

### 10.2 Expanded Mode

Expanded Mode displays:

- Primary navigation icons and labels.
- Expansion indicators for navigation groups.
- Secondary items belonging to the expanded group.
- Utility navigation icons and labels.
- Current project name.
- Project Switcher control.
- Sidebar collapse control.

### 10.3 Collapsed Mode

Collapsed Mode displays:

- Primary navigation icons.
- Utility navigation icons.
- Active module indicators.
- Project Switcher icon.
- Sidebar expansion control.

The following elements are hidden:

- Primary navigation labels.
- Secondary navigation items.
- Navigation group expansion indicators.
- Utility navigation labels.
- Current project name.

```text
Expanded Mode                  Collapsed Mode

┌──────────────────────┐       ┌──────┐
│ [Icon] Worldbuilding │       │ Icon │
│ [Icon] Writing     ⌄ │       │ Icon │
│        Works         │       │      │
│        Notes         │       │      │
│ [Icon] Templates   › │       │ Icon │
│ [Icon] Resources   › │       │ Icon │
│                      │       │      │
│                      │       │      │
│ [Icon] Tutorials     │       │ Icon │
│ [Icon] Settings      │       │ Icon │
│ ──────────────────── │       │ ──── │
│ Testing Galaxy   [⇄] │       │  ⇄   │
└──────────────────────┘       └──────┘
```

### 10.4 Collapse Control

A dedicated control is positioned along the boundary between the Navigation Sidebar and the Main Workspace.

The control must remain accessible in both display modes.

Its icon or directional indicator must communicate the available action.

Activating the control toggles the sidebar display mode.

### 10.5 State Preservation

Collapsing or expanding the sidebar must not:

- Change the active project.
- Change the active module.
- Change the active destination.
- Reload the Main Workspace.
- Discard the previous accordion expansion state.

When the sidebar is expanded again, its previous accordion state must be restored.

### 10.6 Navigation in Collapsed Mode

Activating a direct navigation icon navigates to its corresponding destination.

Activating a navigation group icon navigates to the module's default or last visited secondary destination.

The sidebar remains collapsed.

Users may expand the sidebar to access other secondary destinations.

No additional flyout navigation system is required during the current implementation phase.

### 10.7 Tooltips

In Collapsed Mode, primary navigation icons and utility navigation icons must provide tooltips containing their full navigation labels.

The Project Switcher tooltip should identify the current project and communicate its project switching purpose.

Tooltips must not obstruct normal navigation.

---

## 11. Sidebar Dimensions and Overflow

### 11.1 Dimension Guidelines

The following values provide initial implementation guidance rather than final design tokens.

| Property | Recommended Value |
|---|---|
| Expanded sidebar width | 224 px |
| Collapsed sidebar width | 56 px |
| Primary navigation item height | 40–44 px |
| Secondary navigation item height | 32–36 px |
| Primary navigation icon size | 20 px |
| Secondary navigation indentation | 24–32 px |
| Navigation item spacing | 4 px |
| Sidebar internal padding | 8–12 px |

Final dimensions must be evaluated against the existing spacing, typography, and geometry tokens.

The implementation must not introduce conflicting design tokens solely to reproduce these recommendations.

### 11.2 Horizontal Overflow

Navigation labels must remain readable within the expanded sidebar.

Long project names must not increase the sidebar width.

Where necessary, long project names should be truncated using an ellipsis.

The complete project name must remain accessible through a tooltip or equivalent mechanism.

### 11.3 Vertical Overflow

When the available window height is insufficient:

- Primary Navigation may scroll vertically.
- Utility Navigation must remain accessible.
- The Project Switcher must remain accessible.
- The sidebar must not overlap the Main Workspace.
- Navigation items must not be clipped without an accessible scrolling mechanism.

The implementation should avoid unnecessary nested scrolling containers.

### 11.4 Sidebar Resizing

User-controlled sidebar width resizing is outside the current implementation scope.

The sidebar uses predefined expanded and collapsed widths.

---

## 12. Utility Navigation

### 12.1 Tutorials

The Tutorials entry provides access to AstroGraphia's future application learning resources.

| Property | Value |
|---|---|
| English Label | Tutorials |
| Chinese Label | 教程 |
| Navigation Type | Direct |
| Default Visibility | Visible |
| Configurable Visibility | Yes |

During the current implementation phase, Tutorials opens a placeholder page.

### 12.2 Tutorials Visibility Preference

Tutorials visibility is controlled through an application-level Settings preference.

| Property | Value |
|---|---|
| English Setting Label | Show Tutorials in Sidebar |
| Chinese Setting Label | 在侧边栏显示教程 |
| Default Value | Enabled |
| Scope | Application-level |
| Apply Behaviour | Immediate |
| Persistence | Across application restarts |

Disabling the preference removes the Tutorials entry from the navigation layout.

Re-enabling the preference restores the entry to its original position.

The hidden entry must not leave an empty navigation slot.

The preference must remain consistent when switching projects.

Hiding Tutorials does not delete tutorial content or disable future tutorial functionality.

### 12.3 Settings

The Settings entry provides access to application and project configuration.

| Property | Value |
|---|---|
| English Label | Settings |
| Chinese Label | 设置 |
| Navigation Type | Direct |
| Visibility | Always visible |

Settings must remain accessible regardless of Tutorials visibility or sidebar display mode.

The current implementation requires only the Settings functionality necessary to manage Tutorials visibility.

---

## 13. Project Switcher

### 13.1 Purpose

The Project Switcher provides quick access to project-level operations without requiring users to return to the Project Launcher.

It is not a replacement for the Project Launcher's project management functionality.

### 13.2 Position

The Project Switcher is positioned at the bottom of the Navigation Sidebar, below Utility Navigation.

It remains accessible in both expanded and collapsed display modes.

### 13.3 Expanded Appearance

```text
┌──────────────────────────┐
│ Testing Galaxy       [⇄] │
└──────────────────────────┘
```

The expanded Project Switcher displays:

- Current project name.
- Project switching indicator.

The current project name must be obtained from the active project context.

The entire Project Switcher row may serve as a single interaction area.

### 13.4 Collapsed Appearance

```text
┌──────┐
│  ⇄   │
└──────┘
```

The collapsed Project Switcher displays a project switching icon.

Its functionality remains identical to the expanded version.

### 13.5 Activation

Activating the Project Switcher opens the Project Switcher Menu.

Activating it again while the menu is open dismisses the menu.

Opening the menu must not change the active project or destination.

---

## 14. Project Switcher Menu

### 14.1 Menu Structure

```text
┌────────────────────────────┐
│ Switch Project             │
│                            │
│ ✓ Testing Galaxy           │
│   The Silent Ocean         │
│   Andromeda                │
│                            │
│ ────────────────────────── │
│ + Create Project           │
│   Open Existing Project    │
│ ────────────────────────── │
│   Close Project            │
└────────────────────────────┘
```

### 14.2 Menu Sections

| Section | Content |
|---|---|
| Menu Header | Switch Project |
| Project List | All registered projects |
| Project Actions | Create Project, Open Existing Project |
| Close Action | Close Project |

Separators visually distinguish the project list, project creation and opening actions, and project closing action.

### 14.3 Menu Labels

| English | Simplified Chinese |
|---|---|
| Switch Project | 切换项目 |
| Create Project | 新建项目 |
| Open Existing Project | 打开已有项目 |
| Close Project | 关闭当前项目 |

### 14.4 Menu Presentation

The Project Switcher Menu is displayed as a floating popover.

It must not be rendered as an expanding section within the sidebar's normal layout.

Opening the menu must not change the sidebar width, sidebar height, or Main Workspace dimensions.

The menu should use an existing overlay or popover mechanism where available.

### 14.5 Menu Positioning

The menu is anchored to the Project Switcher.

Its preferred opening direction is upward.

The menu may extend horizontally beyond the sidebar boundary.

The positioning mechanism must account for:

- Available viewport space.
- Expanded or collapsed sidebar mode.
- Menu dimensions.
- Window resizing.
- Project name length.

The menu must remain within the visible application window.

### 14.6 Menu Overflow

When the project list exceeds the available menu height:

- The project list becomes independently scrollable.
- The menu header remains visible.
- Project Actions remain accessible.
- Close Project remains accessible.

The menu must not impose an arbitrary limit on the number of registered projects displayed.

### 14.7 Menu Dismissal

The menu must close when:

- The user clicks outside the menu.
- The user presses Escape.
- The Project Switcher is activated again.
- A project selection is activated.
- A project creation or opening action is activated.
- Close Project is activated.

If the sidebar changes display mode while the menu is open, the menu may be dismissed rather than repositioned.

---

## 15. Registered Project List

### 15.1 Data Source

The Project Switcher must reuse the existing project registry used by the Project Launcher.

A separate project registry or project history mechanism must not be introduced.

### 15.2 Display Scope

All registered projects must be included.

Pinned and unpinned projects are displayed in a single unified list.

The Project Switcher does not reproduce the Project Launcher's pinned and recent project sections.

### 15.3 Sorting

Projects are sorted by descending `lastOpenedAt`.

The most recently opened project appears first.

Project pinning status must not affect Project Switcher ordering.

Project modification time must not be used as the primary sorting criterion.

Where timestamps are equal or unavailable, the implementation must use a deterministic fallback order.

### 15.4 Project Item Anatomy

Each project item contains:

- Project name.
- Current project indicator, where applicable.
- Interaction area.
- Availability state.

The following information is not required:

- Last modified time.
- Last opened time.
- Project thumbnail.
- Project description.
- Pinning controls.
- Context menu.
- Full directory path as persistent row content.

### 15.5 Current Project

The currently active project is identified using a checkmark.

Selecting the current project dismisses the menu without reopening or reloading the project.

The current project must not be represented as a separate project group.

### 15.6 Unavailable Projects

Registered projects that are unavailable must remain visible in the project list.

Unavailable project items must:

- Use an appropriate disabled visual treatment.
- Prevent project activation.
- Communicate their unavailable status.

The availability mechanism should reuse the existing Project Launcher validation logic.

The Project Switcher must not automatically remove unavailable project records.

Project relocation, removal, renaming, and deletion remain Project Launcher responsibilities.

### 15.7 Duplicate Project Names

Projects may have identical directory names while being stored in different parent directories.

The Project Switcher must identify projects using their existing project identity rather than their display names alone.

Where project names are identical, additional path information should be provided to distinguish them.

The exact presentation of this information may be determined during implementation review.

### 15.8 Project List Refresh

The project list must reflect changes made through existing project management operations.

After successfully creating, opening, or switching projects, the list must reflect the updated project records and opening timestamps.

The Project Switcher must not maintain an independently persistent copy of the project registry.

---

## 16. Project Actions

### 16.1 Switch Project

Selecting another available project initiates the project switching workflow defined in `project-workspace.md`.

The target project replaces the current project within the existing Project Workspace window.

The Navigation Sidebar must update its current project display only after the transition succeeds.

Failed project transitions must preserve the previous active project.

### 16.2 Create Project

The Create Project action invokes the existing project creation workflow.

Existing project naming, directory selection, validation, and initialisation rules remain applicable.

After successful creation, the newly created project becomes active within the current Project Workspace.

Cancelling the operation leaves the current project unchanged.

### 16.3 Open Existing Project

The Open Existing Project action invokes the existing project opening workflow.

After successful validation, the selected project becomes active within the current Project Workspace.

Cancelling the operation or failing validation leaves the current project unchanged.

### 16.4 Close Project

The Close Project action closes the current project and returns the user to the Project Launcher.

It must not exit AstroGraphia.

Close Project must not be styled as a destructive deletion operation.

Project closing does not remove the project record or delete project files.

### 16.5 Transition Protection

While a project transition is being processed, repeated activation of project transition actions must not initiate conflicting operations.

The implementation must prevent overlapping project switches, project creation workflows, or project opening workflows.

Any temporary interaction restrictions must be released when the operation completes or fails.

### 16.6 Project Management Boundaries

The Project Switcher must not provide:

- Rename Project.
- Pin or Unpin Project.
- Remove Project.
- Delete Project.
- Relocate Project.
- Open Project Directory.

These operations remain within the Project Launcher.

---

## 17. Keyboard Interaction and Accessibility

### 17.1 Navigation Accessibility

All interactive navigation items must be keyboard accessible.

Users must be able to:

- Move focus between navigation items.
- Activate navigation destinations.
- Expand or collapse navigation groups.
- Expand or collapse the sidebar.
- Open the Project Switcher.
- Activate available project actions.

### 17.2 Accessible Labels

Icon-only controls must provide accessible names.

This requirement applies particularly to:

- Collapsed navigation items.
- Expansion indicators.
- Sidebar collapse control.
- Project Switcher.
- Window-independent overlay controls.

### 17.3 State Communication

The component must expose appropriate accessibility information for:

- Active navigation destinations.
- Expanded and collapsed navigation groups.
- Sidebar display state.
- Disabled project items.
- Project Switcher Menu visibility.

Visual colour differences must not be the sole means of communicating interaction states.

### 17.4 Project Switcher Keyboard Behaviour

When the Project Switcher Menu opens, keyboard focus must be able to enter the menu.

Available project items and actions must be keyboard accessible.

Escape dismisses the menu.

After dismissal without navigation, focus should return to the Project Switcher.

If menu semantics are used, keyboard behaviour must follow the corresponding accessible menu interaction pattern.

### 17.5 Focus Indicators

Keyboard focus indicators must remain visible under both supported themes.

Focus indicators must follow the existing Design System.

### 17.6 Motion

Expansion and collapse transitions may use restrained animation.

Animation must not delay navigation or interfere with interaction.

Reduced-motion preferences should be respected where supported.

---

## 18. Design System Integration

### 18.1 Visual Direction

The Navigation Sidebar follows the Celestial Archive visual direction.

It should appear restrained, readable, and consistent with a desktop creative application.

The component must avoid:

- Excessive decoration.
- Strong gradients.
- Heavy shadows.
- Excessive nested borders.
- Unnecessary visual emphasis on inactive navigation items.

### 18.2 Existing Stylesheets

The implementation must reuse the existing stylesheet structure:

```text
styles/
├── themes/
│   ├── celestial-dawn.css
│   └── deep-space.css
├── geometry.css
├── spacing.css
└── typography.css
```

Existing stylesheet contents must be inspected before introducing new component-specific values.

### 18.3 Semantic Styling

The following styling responsibilities should be mapped to existing semantic tokens where available:

| Element | Styling Responsibility |
|---|---|
| Sidebar background | Sidebar surface |
| Default navigation item | Primary or secondary text |
| Hovered item | Hover surface |
| Active module | Subtle selection treatment |
| Active destination | Stronger selection treatment |
| Expansion indicator | Secondary text |
| Project Switcher | Interactive surface |
| Project Switcher Menu | Elevated surface |
| Menu separator | Subtle border |
| Disabled project | Disabled text |
| Keyboard focus | Focus indicator |

The component must not assume that particular token names exist without inspecting the current stylesheets.

### 18.4 Iconography

Functional icons should use existing approved icon components or icon dependencies.

Suggested icon concepts are:

| Navigation Item | Icon Concept |
|---|---|
| Worldbuilding | Globe or world |
| Writing Workspace | Pen or notebook |
| Template Management | Layout or layers |
| Resource Management | Folder or archive |
| Tutorials | Book or help |
| Settings | Gear |
| Project Switcher | Switch arrows |
| Expansion Indicator | Chevron |
| Collapse Control | Panel collapse or directional arrow |
| Current Project | Checkmark |

These concepts are recommendations rather than requirements for specific icon library identifiers.

Icons must remain visually consistent in size, stroke treatment, and alignment.

### 18.5 Theme Compatibility

The component must support both:

- Deep Space.
- Celestial Dawn.

Theme-specific colours must not be hardcoded into navigation components where suitable semantic tokens exist.

---

## 19. State and Integration Guidance

### 19.1 Conceptual State Model

The Navigation Sidebar requires access to the following conceptual state:

| State | Responsibility |
|---|---|
| Active project | Existing application project context |
| Active destination | Application navigation state |
| Expanded navigation group | Sidebar interaction state |
| Sidebar display mode | Sidebar layout state |
| Tutorials visibility | Application-level preference |
| Project Switcher Menu visibility | Temporary overlay state |
| Registered projects | Existing project registry |
| Project transition status | Existing project transition mechanism |
| Last visited module destinations | Current project session navigation state |

This table describes responsibilities rather than a mandatory implementation interface.

### 19.2 Derived State

The active primary module should be derived from the active destination wherever practical.

The current project checkmark should be derived from the active project identity.

Duplicated state must not be introduced where it could become inconsistent with existing application state.

### 19.3 Data-driven Navigation

Navigation entries should be represented using a reusable configuration structure.

The structure should support:

- Stable navigation identifiers.
- Display labels.
- Functional icons.
- Direct destinations.
- Secondary destinations.
- Default destinations.
- Conditional visibility.

The implementation should avoid separately hardcoding the same navigation hierarchy in multiple components.

### 19.4 Project Transition Reset

After a successful project transition:

- Worldbuilding becomes the active destination.
- All accordion groups are collapsed.
- The Project Switcher displays the new active project.
- Project-specific navigation history is reset.
- The Project Switcher Menu is closed.

Application-level preferences remain unchanged.

The sidebar display mode may be preserved during project switching.

### 19.5 Architectural Boundaries

The Navigation Sidebar must not directly implement:

- Project file creation logic.
- Project directory validation logic.
- Project registry persistence.
- Project deletion logic.
- Document persistence.
- Article indexing.
- Template processing.
- Scientific calculations.

It should invoke existing application-level operations through appropriate interfaces.

---

## 20. Functional Requirements

| ID | Requirement |
|---|---|
| FR-001 | The Navigation Sidebar shall display the specified primary navigation items in their defined order. |
| FR-002 | The Navigation Sidebar shall display the specified secondary navigation items. |
| FR-003 | Navigation groups shall support accordion expansion and collapse. |
| FR-004 | At most one navigation group shall be expanded at any time. |
| FR-005 | Expansion controls shall operate independently of page navigation. |
| FR-006 | Direct navigation items shall navigate directly to their corresponding destinations. |
| FR-007 | The component shall communicate the active module and active destination. |
| FR-008 | The sidebar shall support expanded and collapsed display modes. |
| FR-009 | Changing the sidebar display mode shall preserve the active destination. |
| FR-010 | Expanding the sidebar shall restore its previous accordion state. |
| FR-011 | Icon-only navigation items shall provide accessible labels and tooltips. |
| FR-012 | Tutorials visibility shall follow the application-level preference. |
| FR-013 | Settings shall remain accessible in both sidebar display modes. |
| FR-014 | The Project Switcher shall remain accessible at the bottom of the sidebar. |
| FR-015 | The expanded Project Switcher shall display the current project name. |
| FR-016 | Activating the Project Switcher shall open a floating menu. |
| FR-017 | The menu shall display all registered projects. |
| FR-018 | Registered projects shall be sorted by descending last opened time. |
| FR-019 | Project pinning shall not affect Project Switcher ordering. |
| FR-020 | The active project shall be identified using a checkmark. |
| FR-021 | Selecting the active project shall not reload it. |
| FR-022 | Unavailable projects shall remain visible but unavailable for activation. |
| FR-023 | The Project Switcher shall provide Create Project, Open Existing Project, and Close Project actions. |
| FR-024 | Project actions shall reuse existing application-level project management workflows. |
| FR-025 | The Project Switcher Menu shall support overflow handling and dismissal interactions. |
| FR-026 | The sidebar shall remain usable when the application window is resized. |
| FR-027 | The component shall support keyboard navigation and visible focus states. |
| FR-028 | The component shall support Deep Space and Celestial Dawn. |
| FR-029 | Project transitions shall prevent conflicting simultaneous operations. |
| FR-030 | The component shall not introduce an independent project registry. |

---

## 21. Acceptance Criteria

### 21.1 Navigation Structure

| ID | Acceptance Criterion |
|---|---|
| AC-001 | All specified primary navigation items appear in the correct order. |
| AC-002 | Writing Workspace contains Works and Notes. |
| AC-003 | Template Management contains Template Library and Block Library. |
| AC-004 | Resource Management contains File Explorer and Media Library. |
| AC-005 | Worldbuilding has no secondary navigation items. |
| AC-006 | Tutorials and Settings appear in the Utility Navigation region. |
| AC-007 | Worldbuilding is selected when entering a project. |

### 21.2 Accordion Navigation

| ID | Acceptance Criterion |
|---|---|
| AC-008 | Activating a navigation group's main area expands the group and navigates to its appropriate destination. |
| AC-009 | Expanding another navigation group collapses the previously expanded group. |
| AC-010 | Activating an expansion indicator changes expansion state without changing the active page. |
| AC-011 | Selecting a secondary item displays its corresponding placeholder page. |
| AC-012 | Collapsing the active group preserves its active module indication. |
| AC-013 | Activating a direct navigation item collapses the expanded accordion group. |

### 21.3 Sidebar Display Modes

| ID | Acceptance Criterion |
|---|---|
| AC-014 | Activating the collapse control switches the sidebar to Collapsed Mode. |
| AC-015 | Collapsed Mode displays primary and utility navigation icons without their labels. |
| AC-016 | Secondary navigation items are hidden in Collapsed Mode. |
| AC-017 | Collapsing the sidebar does not change the active destination. |
| AC-018 | Expanding the sidebar restores the previous accordion state. |
| AC-019 | Navigation remains functional in Collapsed Mode. |
| AC-020 | Icon-only navigation items provide appropriate tooltips. |
| AC-021 | The Main Workspace adjusts to the sidebar's display mode. |

### 21.4 Utility Navigation

| ID | Acceptance Criterion |
|---|---|
| AC-022 | Tutorials is visible by default when no saved preference exists. |
| AC-023 | Disabling Tutorials visibility removes the entry immediately. |
| AC-024 | Re-enabling Tutorials visibility restores the entry. |
| AC-025 | Hiding Tutorials does not leave an empty navigation slot. |
| AC-026 | Tutorials visibility persists across application restarts and project transitions. |
| AC-027 | Settings remains accessible when Tutorials is hidden. |

### 21.5 Project Switcher

| ID | Acceptance Criterion |
|---|---|
| AC-028 | The expanded Project Switcher displays the active project name. |
| AC-029 | Long project names do not increase the sidebar width. |
| AC-030 | The Project Switcher remains functional in Collapsed Mode. |
| AC-031 | Activating the Project Switcher opens a floating menu without changing the application layout. |
| AC-032 | The menu contains all registered projects. |
| AC-033 | Projects appear in descending last opened order. |
| AC-034 | Pinned and unpinned projects appear in a single list. |
| AC-035 | The active project is marked with a checkmark. |
| AC-036 | Selecting the active project does not reload the project. |
| AC-037 | Unavailable projects cannot be activated. |
| AC-038 | Long project lists remain scrollable while fixed menu actions remain accessible. |
| AC-039 | The menu remains within the visible application window. |
| AC-040 | Clicking outside the menu or pressing Escape dismisses it. |
| AC-041 | Projects with identical names remain individually identifiable and selectable. |

### 21.6 Project Actions

| ID | Acceptance Criterion |
|---|---|
| AC-042 | Selecting another valid project switches the active project within the existing workspace window. |
| AC-043 | Successful project switching updates the current project name and project list ordering. |
| AC-044 | Failed project switching preserves the previous active project. |
| AC-045 | Create Project invokes the existing project creation workflow. |
| AC-046 | Open Existing Project invokes the existing project opening workflow. |
| AC-047 | Cancelling project creation or opening preserves the current project. |
| AC-048 | Close Project returns the user to the Project Launcher without exiting AstroGraphia. |
| AC-049 | Close Project does not remove the project record or delete project files. |
| AC-050 | Repeated project action activation does not initiate conflicting transitions. |

### 21.7 Layout and Accessibility

| ID | Acceptance Criterion |
|---|---|
| AC-051 | Primary Navigation remains aligned to the top of the sidebar. |
| AC-052 | Utility Navigation and the Project Switcher remain accessible near the bottom. |
| AC-053 | Navigation remains accessible when available window height is reduced. |
| AC-054 | Sidebar content does not overlap the Main Workspace. |
| AC-055 | Interactive controls can be operated using the keyboard. |
| AC-056 | Keyboard focus remains visually identifiable. |
| AC-057 | The component renders correctly under Deep Space and Celestial Dawn. |
| AC-058 | No out-of-scope module functionality is introduced. |

---

## 22. Open Questions

| ID | Question | Resolution Stage |
|---|---|---|
| OQ-001 | What final sidebar widths and navigation item dimensions best fit the existing Design System? | Implementation review |
| OQ-002 | Which existing icon components or approved icon dependency should be used? | Implementation planning |
| OQ-003 | What exact visual treatment should distinguish active modules from active secondary destinations? | Visual implementation |
| OQ-004 | Should the last visited secondary destination always be restored when revisiting a module? | Implementation review |
| OQ-005 | Should the sidebar display mode persist across application restarts? | Future refinement |
| OQ-006 | What deterministic fallback ordering should be used for equal or unavailable project opening timestamps? | Implementation planning |
| OQ-007 | How should duplicate project names be visually distinguished in the Project Switcher? | Implementation review |
| OQ-008 | What existing mechanism should be used to determine and refresh project availability? | Implementation planning |
| OQ-009 | What existing overlay mechanism should be reused for the Project Switcher Menu? | Implementation planning |
| OQ-010 | What application-level preference mechanism should store Tutorials visibility? | Implementation planning |
| OQ-011 | Should the sidebar collapse control be vertically centred or aligned to another position along the sidebar boundary? | Visual implementation |
| OQ-012 | Should collapsed navigation groups support secondary navigation flyouts in a future version? | Future refinement |

Open questions do not authorise additional architectural dependencies or out-of-scope functionality.

Decisions affecting persistent data, project identity, or application lifecycle must be reviewed before implementation.

---

## 23. Implementation Guidance

Before implementation, the development agent must:

1. Review `project-workspace.md`.
2. Review the Project Launcher specification and existing implementation.
3. Inspect the existing project registry and project identity mechanism.
4. Inspect existing project creation, opening, and validation workflows.
5. Inspect existing application navigation and state management.
6. Inspect existing application preference mechanisms.
7. Review the Design System and existing stylesheets.
8. Identify reusable icon, tooltip, menu, and overlay components.
9. Identify conflicts between the existing implementation and this specification.
10. Produce an implementation plan for review.

The development agent should prioritise:

- Reusable navigation components.
- Data-driven navigation definitions.
- Clear separation of navigation and expansion states.
- Existing project management functionality.
- Accessible interaction patterns.
- Theme-independent component styling.
- Minimal architectural complexity.

The implementation must not introduce unnecessary third-party dependencies, a new project registry, or module-specific business systems.

---

## 24. Completion Definition

The Navigation Sidebar is considered complete when:

- All specified navigation destinations are accessible.
- Accordion navigation operates consistently.
- Navigation selection states accurately reflect the active page.
- Expanded and collapsed display modes operate correctly.
- Sidebar interactions preserve the active project and page.
- Tutorials visibility can be controlled and persisted.
- The Project Switcher displays all registered projects in the required order.
- Users can switch, create, open, and close projects through the Project Switcher.
- Existing project management workflows are reused.
- Layout and overflow behaviour remain stable during window resizing.
- Keyboard interaction and accessibility requirements are satisfied.
- Both existing themes are supported.
- No out-of-scope module functionality has been introduced.

The completed Navigation Sidebar provides a stable and extensible navigation foundation for subsequent AstroGraphia development.