# Project Workspace

## 1. Document Information

| Property | Value |
|---|---|
| Screen | Project Workspace |
| Version | 1.0 |
| Status | Ready for Implementation Planning |
| Product | AstroGraphia |
| Design System | Celestial Archive |
| Implementation Phase | Application Shell & Navigation |

### 1.1 References

- `docs/design/design-system.md`
- `docs/design/screens/project-launcher.md`
- `docs/design/components/navigation-sidebar.md`
- `docs/design/wireframes/project-workspace.png`

The Navigation Sidebar specification is maintained separately and must be consulted before implementing the sidebar and its associated interactions.

### 1.2 Wireframe Interpretation

The wireframe illustrates the intended layout, container hierarchy, navigation structure, and general interaction model of the Project Workspace.

Rounded rectangles in the wireframe primarily represent logical container boundaries. They do not imply that every container must have a visible border, background, or rounded corners.

Visual implementation must follow the established Design System rather than reproduce the wireframe literally.

The Worldbuilding content illustrated in the wireframe represents a future module design and is not included in the current implementation phase.

---

## 2. Purpose

The Project Workspace is the primary application window displayed after a user successfully opens or creates an AstroGraphia project.

It provides a consistent application shell within which different creative, organisational, and administrative modules operate.

The Project Workspace is responsible for:

- Providing a consistent desktop application layout.
- Maintaining the currently active project context.
- Providing navigation between application modules.
- Supporting project switching without returning to the Project Launcher.
- Allowing users to close the current project and return to the Project Launcher.
- Providing a flexible content area for future functional modules.

The Project Workspace is not responsible for implementing the internal business logic of individual modules.

---

## 3. Design Principles

### 3.1 Content-first Experience

AstroGraphia is designed for worldbuilders and writers rather than software developers.

The application shell should remain visually restrained and avoid unnecessarily exposing technical structures, file hierarchies, or administrative information.

The majority of the available window space should be reserved for the active module.

### 3.2 Consistent Application Shell

The application shell remains consistent when navigating between modules.

Only the content of the Main Workspace changes during ordinary module navigation.

### 3.3 Modular Architecture

Each functional module should be capable of defining its own internal layout, navigation, toolbars, panels, and scrolling behaviour.

The application shell must not impose module-specific structures on all modules.

### 3.4 Progressive Implementation

The application shell must support future functional expansion without requiring substantial structural changes.

Features that have not yet been designed must not be implemented based on assumptions.

### 3.5 Local-first Architecture

The Project Workspace operates within the context of a locally stored AstroGraphia project.

The implementation must preserve compatibility with AstroGraphia's file-native architecture.

This implementation phase does not introduce a new project database, document storage format, or file indexing system.

---

## 4. Implementation Scope

### 4.1 In Scope

The current implementation phase includes:

- Project Workspace window.
- Application Title Bar.
- Navigation Sidebar.
- Accordion navigation.
- Sidebar collapse and expansion.
- Project Switcher.
- Project context management.
- Module navigation.
- Window lifecycle management.
- Tutorials entry visibility setting.
- Placeholder pages for functional modules.
- Integration with the existing Project Launcher.
- Integration with the existing Design System.

### 4.2 Out of Scope

The following features must not be implemented during this phase:

- Worldbuilding homepage layout.
- World overview articles.
- Worldbuilding search bar and search functionality.
- Category cards and category navigation.
- Article lists and article pages.
- Article pinning and manual ordering.
- Article data models and storage formats.
- Block-based article editors.
- Writing editors.
- Reference reading panels.
- Template and component management systems.
- File management systems.
- Media resource management systems.
- Scientific reference systems.
- Scientific calculators.
- Tutorial content.
- Complete Settings functionality.
- Multi-window project management.

Placeholder pages must not be interpreted as partially implemented versions of these features.

---

## 5. Application Layout

### 5.1 Layout Hierarchy

The Project Workspace consists of the following structural components:

```text
Project Workspace
│
├── Title Bar
│   ├── Application Logo
│   └── Window Controls
│
└── Application Body
    │
    ├── Navigation Sidebar
    │   ├── Primary Navigation
    │   ├── Flexible Space
    │   ├── Utility Navigation
    │   └── Project Switcher
    │
    └── Main Workspace
        └── Active Module
```

### 5.2 Layout Responsibilities

| Region | Responsibility |
|---|---|
| Title Bar | Application identity and window controls |
| Application Body | Horizontal arrangement of the sidebar and workspace |
| Navigation Sidebar | Application-level navigation and project switching |
| Main Workspace | Presentation of the active module |
| Active Module | Module-specific content and interactions |

### 5.3 Layout Behaviour

The Title Bar occupies the full width of the application window.

The Navigation Sidebar occupies the left side of the Application Body.

The Main Workspace occupies all remaining available space.

When the Navigation Sidebar is collapsed or expanded, the Main Workspace adjusts its width accordingly.

The application shell must adapt to window resizing without introducing unnecessary application-level horizontal scrolling.

---

## 6. Title Bar

### 6.1 Application Logo

The AstroGraphia logo is displayed on the left side of the Title Bar.

The logo serves as a visual identifier for the application.

During the current implementation phase, the logo does not perform navigation or project management operations.

If the final application logo is unavailable, an existing application icon or temporary placeholder may be used.

### 6.2 Window Controls

The following standard desktop window controls must be available:

| Control | Behaviour |
|---|---|
| Minimise | Minimise the application window |
| Maximise | Maximise the application window |
| Restore | Restore the previous window dimensions |
| Close | Close the application window and exit AstroGraphia |

The maximise control changes to a restore control when the window is maximised.

Maximising the window does not imply entering a separate fullscreen mode.

### 6.3 Window Dragging

The Title Bar must provide an appropriate draggable region.

Interactive elements must remain independently operable and must not interfere with window dragging.

Where supported by the selected window implementation, standard operating system window interactions should be preserved.

### 6.4 Visual Treatment

The Title Bar should remain compact and visually unobtrusive.

Its colours, typography, borders, and spacing must follow the existing Design System.

No traditional application menu bar is required during this implementation phase.

---

## 7. Navigation Sidebar

The Navigation Sidebar provides persistent access to the primary and utility modules of AstroGraphia.

Its detailed visual structure and interaction rules are defined in:

`docs/design/components/navigation-sidebar.md`

### 7.1 Navigation Structure

```text
Primary Navigation
│
├── Worldbuilding
│
├── Writing Workspace
│   ├── Works
│   └── Notes
│
├── Template Management
│   ├── Template Library
│   └── Block Library
│
└── Resource Management
    ├── File Explorer
    └── Media Library

Utility Navigation
│
├── Tutorials
└── Settings

Project Switcher
```

### 7.2 Navigation Labels

| English | Simplified Chinese |
|---|---|
| Worldbuilding | 世界观构建 |
| Writing Workspace | 创作区 |
| Works | 作品 |
| Notes | 灵感笔记 |
| Template Management | 模板管理 |
| Template Library | 模板库 |
| Block Library | 组件库 |
| Resource Management | 资源管理 |
| File Explorer | 文件管理 |
| Media Library | 媒体资源 |
| Tutorials | 教程 |
| Settings | 设置 |

### 7.3 Navigation Behaviour

Modules containing secondary navigation items use an accordion navigation model.

At most one primary navigation group may be expanded at a time.

Modules without secondary navigation items navigate directly to their corresponding pages.

The Navigation Sidebar supports expanded and collapsed display states.

Collapsing the sidebar must not change the active module or discard its current state.

### 7.4 Module Boundaries

The Navigation Sidebar represents application-level functionality.

User-created articles, categories, works, folders, and other project content must not be inserted directly into the global navigation hierarchy during this phase.

Module-specific navigation belongs within the corresponding module.

---

## 8. Main Workspace

### 8.1 Purpose

The Main Workspace is the primary content container of the Project Workspace.

It provides a dedicated rendering area for the currently active module.

### 8.2 Module Independence

Each module is responsible for its own internal interface.

The Main Workspace must not enforce a shared module-specific:

- Search bar.
- Toolbar.
- Document editor.
- File tree.
- Secondary sidebar.
- Article navigation structure.
- Content layout.

These elements may be introduced independently when their respective modules are designed.

### 8.3 Placeholder Pages

All functional modules use placeholder pages during the current implementation phase.

Each placeholder page must clearly identify the active module or secondary navigation destination.

Placeholder pages should use the existing Design System and remain visually simple.

Placeholder pages must not introduce simulated article data, file structures, template records, or unfinished business functionality.

The Worldbuilding placeholder may display the current project name, but it must not implement the Worldbuilding homepage shown in the wireframe.

### 8.4 Default Module

When a project is successfully opened or created, the Project Workspace initially displays the Worldbuilding module.

The Worldbuilding navigation item must be selected.

No accordion navigation group needs to be expanded on initial entry because Worldbuilding currently contains no secondary navigation items.

### 8.5 Module Navigation

Navigation between modules must:

- Update the active module.
- Update the corresponding navigation selection state.
- Render the corresponding page within the Main Workspace.
- Preserve the current project context.
- Avoid recreating the entire application window.

The navigation implementation must be extensible to support future modules and secondary pages.

---

## 9. Project Context

### 9.1 Active Project

The Project Workspace operates with one active project at a time.

The active project context must be obtained from the existing project opening and creation mechanisms.

The implementation must reuse the existing project record structure wherever possible.

A separate project registry must not be introduced.

### 9.2 Project Identity

The project name remains associated with the name of the project's root directory, as defined in the Project Launcher specification.

The currently active project name must be displayed in the Project Switcher when the Navigation Sidebar is expanded.

### 9.3 Context Isolation

Project-specific runtime state must not be unintentionally shared between different projects.

When switching projects, the previous project context must be released or replaced before the new project becomes active.

Application-level preferences may remain unchanged across project transitions.

---

## 10. Project Switcher

### 10.1 Purpose

The Project Switcher allows users to access other registered projects without returning to the Project Launcher.

It is located at the bottom of the Navigation Sidebar.

### 10.2 Menu Structure

```text
Switch Project

✓ Current Project
  Registered Project A
  Registered Project B
  Registered Project C

─────────────────────

+ Create Project
  Open Existing Project

─────────────────────

  Close Project
```

### 10.3 Project List

The Project Switcher must use the same project records as the Project Launcher.

All registered projects are displayed in descending order of their last opened time (`lastOpenedAt`).

Pinned and unpinned projects are not separated into different groups within the Project Switcher.

The current project is identified by a checkmark.

Detailed menu positioning, overflow handling, unavailable project presentation, and dismissal behaviour are defined in the Navigation Sidebar specification.

### 10.4 Switching Projects

Selecting another available project replaces the current project context within the existing Project Workspace window.

A new Project Workspace window must not be created.

The selected project must be successfully validated before replacing the current project.

After a successful transition:

- The selected project becomes the active project.
- Its last opened time is updated using the existing project management mechanism.
- The Project Switcher displays the new project name.
- The Project Workspace displays the Worldbuilding module.
- The project selection menu is dismissed.

If the selected project cannot be opened, the current project must remain active and an appropriate error message must be presented.

Selecting the already active project must not reload or reopen it.

### 10.5 Creating a Project

The Create Project action must reuse the existing project creation workflow.

Existing naming, directory selection, validation, and initialisation rules remain applicable.

After successful creation, the new project becomes the active project within the existing Project Workspace window.

Cancelling project creation must leave the current project unchanged.

### 10.6 Opening an Existing Project

The Open Existing Project action must reuse the existing project selection and validation workflow.

After successful validation, the selected project becomes the active project within the existing Project Workspace window.

Cancelling the operation or failing project validation must leave the current project unchanged.

### 10.7 Closing the Current Project

The Close Project action closes the current project and returns the user to the Project Launcher.

This action must not exit AstroGraphia.

The Project Workspace must release its active project context before completing the transition.

The Project Launcher remains the primary interface for project management operations, including project renaming, pinning, removal, and deletion.

---

## 11. Window Lifecycle

### 11.1 Lifecycle Model

```text
Application Startup
        │
        ▼
Project Launcher
        │
        │ Open or Create Project
        ▼
Project Workspace
        │
        ├── Switch Project
        │       └── Replace Active Project Context
        │
        ├── Close Project
        │       └── Return to Project Launcher
        │
        └── Close Window
                └── Exit Application
```

### 11.2 Lifecycle Rules

| Operation | Expected Result |
|---|---|
| Launch AstroGraphia | Display Project Launcher |
| Open a project | Display Project Workspace |
| Create a project | Display Project Workspace |
| Switch projects | Replace the active project within the existing workspace |
| Close current project | Return to Project Launcher |
| Minimise workspace | Preserve active project and runtime state |
| Maximise workspace | Expand the current workspace window |
| Restore workspace | Restore previous window dimensions |
| Close workspace window | Exit AstroGraphia |

### 11.3 Single-project Window Model

The current implementation phase uses a single-project window model.

The Project Launcher and Project Workspace must not operate as independently active project management and editing windows.

The technical implementation may reuse or recreate the underlying application window where appropriate, provided that the specified user-facing lifecycle is preserved.

### 11.4 Future Unsaved Content Handling

Future implementations must account for unsaved documents, pending writes, active file operations, and other project-specific tasks before closing or switching projects.

A complete document-saving and recovery mechanism is outside the scope of this phase.

No artificial unsaved-document workflow should be introduced solely for placeholder pages.

---

## 12. Scrolling and Overflow

### 12.1 Application-level Scrolling

The Project Workspace application shell must not behave as a single scrollable page.

The Title Bar and Navigation Sidebar remain independent of Main Workspace scrolling.

### 12.2 Main Workspace Scrolling

Each module is responsible for defining its own internal scrolling behaviour.

The application shell must provide appropriate size constraints so that module-level scroll containers can operate independently.

### 12.3 Sidebar Overflow

When the available window height is insufficient to display all navigation items, the navigation area may scroll independently.

The Project Switcher must remain accessible at the bottom of the sidebar.

### 12.4 Future Worldbuilding Layout

The Worldbuilding module illustrated in the wireframe is expected to contain a persistent search area and a vertically scrollable content area.

This layout is recorded for future design reference only.

It must not be implemented during the current phase.

---

## 13. Tutorials Visibility

### 13.1 Tutorials Entry

The Navigation Sidebar includes a Tutorials entry within its Utility Navigation area.

Selecting Tutorials opens a placeholder page in the Main Workspace.

### 13.2 Visibility Preference

Users must be able to hide or restore the Tutorials entry through Settings.

The proposed preference is:

| Property | Value |
|---|---|
| English Label | Show Tutorials in Sidebar |
| Chinese Label | 在侧边栏显示教程 |
| Default Value | Enabled |
| Scope | Application-level |
| Apply Behaviour | Immediate |
| Persistence | Across application restarts |

### 13.3 Minimal Settings Implementation

The Settings page may contain the Tutorials visibility control during this phase.

Other Settings functionality remains outside the current implementation scope.

The visibility preference must reuse an existing application preference mechanism where available.

If no suitable mechanism exists, a minimal application-level persistence solution may be introduced following implementation review.

---

## 14. Design System Integration

### 14.1 Visual Consistency

The Project Workspace must follow the Celestial Archive Design System.

Existing design tokens and stylesheets must be reused.

### 14.2 Existing Stylesheet Structure

```text
styles/
├── themes/
│   ├── celestial-dawn.css
│   └── deep-space.css
├── geometry.css
├── spacing.css
└── typography.css
```

The implementation must inspect the existing stylesheets before introducing additional visual tokens.

### 14.3 Theme Compatibility

The Project Workspace must support the existing Deep Space and Celestial Dawn themes.

Theme-specific colours must not be hardcoded into individual components where semantic design tokens are available.

### 14.4 Restrained Geometry

Logical containers do not require visible boundaries.

Visual hierarchy should primarily be established through:

- Spacing.
- Typography.
- Background differentiation.
- Subtle borders.
- Restrained use of rounded corners.

Decorative elements must not interfere with navigation or content readability.

### 14.5 Iconography

General functional icons should follow the established iconography direction.

Existing icon components or approved icon dependencies should be reused.

New icon libraries must not be introduced without implementation review.

---

## 15. Functional Requirements

| ID | Requirement |
|---|---|
| FR-001 | The application shall display the Project Workspace after successfully opening or creating a project. |
| FR-002 | The Project Workspace shall contain a Title Bar, Navigation Sidebar, and Main Workspace. |
| FR-003 | The Title Bar shall provide standard desktop window controls. |
| FR-004 | The Navigation Sidebar shall provide access to all specified application modules. |
| FR-005 | Navigation groups containing secondary items shall support accordion navigation. |
| FR-006 | The Navigation Sidebar shall support expanded and collapsed display states. |
| FR-007 | The Main Workspace shall render the currently selected module or secondary page. |
| FR-008 | Worldbuilding shall be the default module when entering a project. |
| FR-009 | Functional modules shall use placeholder pages during the current implementation phase. |
| FR-010 | The Project Switcher shall display the current project and provide access to all registered projects. |
| FR-011 | Registered projects in the Project Switcher shall be ordered by descending last opened time. |
| FR-012 | Switching projects shall replace the active project context within the existing Project Workspace window. |
| FR-013 | Project creation and opening actions shall reuse existing project management workflows. |
| FR-014 | Closing the current project shall return the user to the Project Launcher without exiting AstroGraphia. |
| FR-015 | Closing the Project Workspace window shall exit AstroGraphia. |
| FR-016 | The application shell shall adapt to window resizing and sidebar width changes. |
| FR-017 | Main Workspace scrolling shall remain independent of the Title Bar and Navigation Sidebar. |
| FR-018 | Users shall be able to hide and restore the Tutorials navigation entry. |
| FR-019 | The Tutorials visibility preference shall persist across application restarts. |
| FR-020 | The Project Workspace shall follow the existing Design System and support both existing themes. |
| FR-021 | Failed or cancelled project transitions shall preserve the current active project. |

---

## 16. Acceptance Criteria

| ID | Acceptance Criterion |
|---|---|
| AC-001 | Opening a valid project from the Project Launcher displays the Project Workspace. |
| AC-002 | Successfully creating a project displays the Project Workspace. |
| AC-003 | The Worldbuilding module is selected on initial entry. |
| AC-004 | The Title Bar displays an application logo or an appropriate placeholder. |
| AC-005 | Minimise, maximise, restore, and close controls behave as expected. |
| AC-006 | All specified primary and utility navigation entries are accessible. |
| AC-007 | Expanding an accordion navigation group collapses any previously expanded group. |
| AC-008 | Selecting a secondary navigation item displays its corresponding placeholder page. |
| AC-009 | Selecting a module without secondary items displays its corresponding page directly. |
| AC-010 | Collapsing the Navigation Sidebar increases the available Main Workspace width. |
| AC-011 | Expanding the Navigation Sidebar restores its expanded layout. |
| AC-012 | Collapsing or expanding the sidebar does not change the active page. |
| AC-013 | The expanded Project Switcher displays the active project name. |
| AC-014 | Opening the Project Switcher displays all registered projects in the required order. |
| AC-015 | The active project is identified by a checkmark. |
| AC-016 | Selecting another valid project replaces the current project without opening an additional workspace window. |
| AC-017 | Selecting the active project does not reload it. |
| AC-018 | A failed project switch leaves the current project active. |
| AC-019 | Cancelling project creation or selection leaves the current project active. |
| AC-020 | Successfully creating or opening another project through the Project Switcher activates that project. |
| AC-021 | Closing the current project returns the user to the Project Launcher. |
| AC-022 | Closing the workspace window exits the application. |
| AC-023 | Window resizing does not cause the sidebar and workspace to overlap. |
| AC-024 | Main Workspace content can scroll without moving the Title Bar or Project Switcher. |
| AC-025 | Disabling the Tutorials visibility preference removes the Tutorials entry. |
| AC-026 | Re-enabling the preference restores the Tutorials entry. |
| AC-027 | The Tutorials visibility preference remains unchanged after restarting the application. |
| AC-028 | The Project Workspace renders correctly under Deep Space and Celestial Dawn. |
| AC-029 | No Worldbuilding homepage, article editor, file management system, or template management functionality is implemented during this phase. |

---

## 17. Open Questions

The following decisions require implementation review or future design work.

| ID | Question | Resolution Stage |
|---|---|---|
| OQ-001 | Should the Title Bar use native window decorations or a custom implementation? | Implementation planning |
| OQ-002 | What are the default and minimum Project Workspace window dimensions? | Implementation planning |
| OQ-003 | Should window dimensions and maximised state persist across application restarts? | Future refinement |
| OQ-004 | What are the exact expanded and collapsed sidebar dimensions? | Navigation Sidebar design |
| OQ-005 | Should navigation state persist across application restarts? | Future refinement |
| OQ-006 | Should the last visited page of each module be restored when revisiting that module? | Navigation Sidebar design |
| OQ-007 | How should unavailable projects be presented within the Project Switcher? | Navigation Sidebar design |
| OQ-008 | What existing application-level preference mechanism should store the Tutorials visibility setting? | Implementation planning |
| OQ-009 | How should unsaved documents be handled during project transitions? | Document editor design |
| OQ-010 | How should project-specific workspace state be persisted and restored? | Future workspace state design |
| OQ-011 | What internal layouts and scrolling mechanisms should individual modules adopt? | Individual module design |

Open questions must not be interpreted as permission to introduce additional functionality or architectural dependencies.

Decisions affecting persistent data, window lifecycle, or architectural boundaries must be reviewed before implementation.

---

## 18. Implementation Guidance

Before implementation, the development agent must:

1. Review the existing Project Launcher implementation.
2. Review the existing project record and project opening mechanisms.
3. Review the current window lifecycle and Tauri configuration.
4. Review the Design System and existing stylesheets.
5. Review the Navigation Sidebar specification.
6. Identify reusable components and existing application state mechanisms.
7. Identify conflicts between the current implementation and this specification.
8. Produce an implementation plan for review.

The implementation should reuse existing functionality rather than create parallel project management systems.

The development agent must not introduce a new document format, editor framework, database, file indexing mechanism, or unnecessary third-party dependency during this phase.

The Worldbuilding module must remain a placeholder until its dedicated design specification is completed.

---

## 19. Completion Definition

The current implementation phase is complete when:

- Users can enter the Project Workspace from the Project Launcher.
- The application shell provides a stable and responsive desktop layout.
- The Navigation Sidebar supports the specified navigation and collapse behaviours.
- All navigation destinations display their corresponding placeholder pages.
- Users can switch, create, open, and close projects through the Project Switcher.
- Users can return to the Project Launcher without exiting the application.
- Users can hide and restore the Tutorials navigation entry.
- The interface follows the existing Design System.
- No out-of-scope business functionality has been introduced.

The completed Project Workspace serves as the structural foundation for subsequent AstroGraphia module development.