# AstroGraphia — Project Launcher

| Metadata | Value |
|---|---|
| Screen ID | SCR-001 |
| Screen Name | Project Launcher |
| Specification Version | 1.0 |
| Status | Ready for Implementation Planning |
| Platform | Desktop |
| Design System | Celestial Archive |

---

## 1. Overview

The Project Launcher is the entry point of AstroGraphia when no project is currently open.

It provides a lightweight, independent window through which users can create, open and manage local AstroGraphia projects before entering the main workspace.

AstroGraphia adopts a file-native architecture. Each project corresponds to a real directory in the user's file system. The launcher manages references to these directories rather than maintaining separate copies of project data.

### 1.1 Design Objectives

- Provide a clear and lightweight application entry point.
- Maintain stable positions for primary actions.
- Provide convenient access to frequently used projects.
- Reflect the actual availability of local projects.
- Protect user-owned files from accidental modification or deletion.
- Follow the Celestial Archive visual identity.

### 1.2 Scope

The Project Launcher is responsible for:

- Creating projects.
- Opening existing projects.
- Displaying registered projects.
- Pinning and unpinning projects.
- Renaming projects.
- Opening project directories in the system file manager.
- Removing project records.
- Moving projects to the system recycle bin.
- Checking project availability.

The launcher is not responsible for editing workspace files, managing templates or displaying scientific content.

---

## 2. Project Architecture

### 2.1 File-native Architecture

An AstroGraphia project is a directory in the local file system.

The project name is derived directly from the name of its root directory.

The application must not maintain an independent project display name that differs from the directory name.

### 2.2 Initial Project Structure

A newly created project contains the following directories:

```text
<Project Name>/
├── .astrographia/
└── templates/
```

#### `.astrographia/`

Contains project-specific configuration and application metadata.

Potential contents include:

- Project metadata.
- Project-specific appearance settings.
- Typography preferences.
- Workspace configuration.
- Other project-level application settings.

The exact configuration file structure is defined separately.

User-created workspace content must not be stored inside this directory.

#### `templates/`

Contains the project's template library.

During project initialization, the default template library is installed into this directory.

Templates are stored as user-accessible files.

#### Workspace Files

All other files and directories are organised by the user.

AstroGraphia must not enforce a predefined workspace directory hierarchy or create unnecessary content directories.

Assets, including images, are also stored as ordinary user-accessible files.

### 2.3 Project Recognition

A project is recognised by its `.astrographia/` configuration directory.

The exact configuration contents required for a valid project are subject to the Project Configuration specification.

### 2.4 Storage Principles

- The file system is the source of truth for project content.
- Project data must remain accessible outside AstroGraphia.
- The launcher must not duplicate workspace files.
- The launcher must not introduce a project database.
- Project registration must not copy or relocate project directories.

---

## 3. Window and Layout

### 3.1 Window

The launcher is presented as a small, independent desktop window.

It contains the following window controls:

- Minimise.
- Close.

Maximisation is not included in the current design.

The launcher is separate from the main scientific workspace.

### 3.2 Layout Structure

```text
┌────────────────────────────────────┐
│ Window Title Bar               ─ × │
│                                    │
│               Logo                 │
│           AstroGraphia             │
│              v1.0.0                │
│                                    │
│ [Create Project] [Open Existing]   │
│                                    │
│ ┌────────────────────────────────┐ │
│ │ Pinned Projects                │ │
│ │                                │ │
│ │ Project B      Modified    ... │ │
│ │                                │ │
│ │ Recent Projects                │ │
│ │                                │ │
│ │ Project A      Modified    ... │ │
│ │ Project C      Modified    ... │ │
│ └────────────────────────────────┘ │
└────────────────────────────────────┘
```

The launcher consists of four primary layout regions.

| Region | Contents | Layout Behaviour |
|---|---|---|
| Title Bar | Window controls | Fixed |
| Brand Area | Logo, application name, version | Fixed |
| Project Actions | Create Project, Open Existing Project | Fixed |
| Project List | Pinned and recent projects | Scrollable |

### 3.3 Brand Area

The Brand Area contains:

- AstroGraphia logo.
- Application name.
- Current application version.

The displayed version must correspond to the actual application version rather than a hardcoded placeholder.

### 3.4 Project Actions

Two primary actions must remain permanently visible:

| English | Simplified Chinese |
|---|---|
| Create Project | 创建项目 |
| Open Existing Project | 打开已有项目 |

The actions must occupy stable positions regardless of the number of registered or pinned projects.

They must not be placed inside a secondary action-selection dialog.

### 3.5 Project List Container

The project list occupies the remaining available space.

Pinned Projects and Recent Projects share a scrollable container.

Scrolling the project list must not move the Title Bar, Brand Area or Project Actions.

---

## 4. Functional Requirements

### FR-001 — Create Project

The user creates a project through the following workflow:

```text
Create Project
    ↓
Enter project name
    ↓
Validate project name
    ↓
Confirm
    ↓
Select parent directory
    ↓
Check target path
    ↓
Create project directory
    ↓
Initialise project structure
    ↓
Register project
    ↓
Open project
```

#### Project Name Dialog

The dialog contains:

- Project name input.
- Inline validation message.
- Confirm button.
- Cancel button.

The Confirm button must remain disabled while the project name is invalid.

#### Parent Directory Selection

After confirming a valid project name, the application opens the native system directory selector.

The selected directory is the parent directory of the new project.

Example:

```text
Project Name:
Aurelia

Selected Parent Directory:
D:\Worldbuilding\

Resulting Project Directory:
D:\Worldbuilding\Aurelia\
```

The application creates a new child directory using the validated project name.

#### Existing Directory Conflict

If a directory with the same name already exists under the selected parent directory, project creation must be rejected.

Existing files and directories must never be overwritten.

Error message:

```text
Title: 创建失败
Message: {projectName} 已存在。
```

English equivalent:

```text
Title: Creation Failed
Message: {projectName} already exists.
```

#### Project Initialisation

After successful directory creation:

1. Create `.astrographia/`.
2. Initialise the required project configuration.
3. Create `templates/`.
4. Install the default template library.
5. Register the project in the launcher.

The project must not be registered as successfully created until initialization succeeds.

Cancelling the name dialog or directory selector must not create any project files.

---

### FR-002 — Project Name Validation

Project names must satisfy the directory naming requirements of the supported operating system and AstroGraphia's additional naming rules.

The following validation rules apply to the initial Windows implementation.

| Rule ID | Invalid Condition | Chinese Validation Message |
|---|---|---|
| VAL-001 | Empty name | 请输入项目名称。 |
| VAL-002 | Whitespace-only name | 项目名称不能为空。 |
| VAL-003 | Leading space | 项目名称不能以空格开头。 |
| VAL-004 | Trailing space | 项目名称不能以空格结尾。 |
| VAL-005 | Trailing period | 项目名称不能以句点结尾。 |
| VAL-006 | Invalid character | 项目名称不能包含字符「{character}」。 |
| VAL-007 | Reserved system name | 「{projectName}」为系统保留名称。 |
| VAL-008 | Control character | 项目名称不能包含控制字符。 |
| VAL-009 | Invalid directory reference | 项目名称不能为「.」或「..」。 |

Invalid Windows directory-name characters include:

```text
< > : " / \ | ? *
```

Validation must also account for operating-system reserved names, including reserved names used with file extensions.

Unicode characters, including Chinese characters, are permitted where supported by the file system.

Spaces within a project name are permitted.

#### Validation Behaviour

- Validation is performed during user input.
- Invalid input produces a rule-specific inline validation message.
- The Confirm button is disabled whenever validation fails.
- The validation message disappears when the input becomes valid.
- Validation must also be enforced before performing file-system operations.

The same naming rules apply to project creation and project renaming.

---

### FR-003 — Open Existing Project

The Open Existing Project action opens an existing AstroGraphia project without copying or moving its files.

Workflow:

```text
Open Existing Project
    ↓
Select project root directory
    ↓
Check project validity
    ├── Invalid → Error Dialog
    └── Valid
          ↓
       Register or reuse project record
          ↓
       Open project
```

The application must use the native system directory selector.

The selected directory must contain a valid AstroGraphia configuration directory.

If the selected directory is not a valid project, display an error dialog.

```text
Title: 项目无效
Message: 请确保所选目录中存在有效的 AstroGraphia 配置目录。
```

English equivalent:

```text
Title: Invalid Project
Message: Ensure that the selected directory contains a valid AstroGraphia configuration directory.
```

Opening an already registered project must reuse its existing launcher record rather than create a duplicate.

---

### FR-004 — Display Project List

Each project entry displays:

- Project name.
- Last modified time.
- Context menu trigger.

The project name is derived from the project root directory name.

The project list contains two sections:

1. Pinned Projects.
2. Recent Projects.

Pinned Projects appear above Recent Projects.

#### Section Visibility

| Condition | Pinned Projects | Recent Projects |
|---|---|---|
| No registered projects | Hidden | Hidden |
| No pinned projects | Hidden | Visible |
| Both pinned and unpinned projects exist | Visible | Visible |
| All projects are pinned | Visible | Hidden |

The two sections are mutually exclusive.

Each registered project must appear only once in the launcher.

---

### FR-005 — Open Registered Project

Clicking an available project entry opens the corresponding project.

Opening a project must update its last-opened timestamp.

Opening a project must not modify its last-modified timestamp unless actual project content is modified.

Clicking the context menu trigger must not open the project.

Unavailable project entries cannot be opened.

---

### FR-006 — Pin and Unpin Project

Users can pin or unpin projects through the project context menu.

#### Pinning

- Move the project from Recent Projects to Pinned Projects.
- Preserve its project path and access history.
- Do not modify project files.

#### Unpinning

- Move the project from Pinned Projects to Recent Projects.
- Insert it according to the Recent Projects sorting rules.
- Preserve its project path and access history.

Pinning or unpinning must not change the position of the Project Actions area.

Pinned projects must not appear simultaneously in Recent Projects.

---

### FR-007 — Project Sorting

The launcher distinguishes between two timestamps.

| Field | Purpose |
|---|---|
| `lastModifiedAt` | Display the last modification time |
| `lastOpenedAt` | Determine recent project order |

Recent Projects are sorted by `lastOpenedAt` in descending order.

Opening an unpinned project moves it to the appropriate position in Recent Projects.

The ordering of Pinned Projects is defined separately.

---

### FR-008 — Project Context Menu

Each project entry provides a context menu accessed through an ellipsis button.

The menu uses a classic vertical layout.

Menu items must contain a functional icon and a text label.

No additional visual grouping or menu separators are required.

| Order | English | Simplified Chinese |
|---|---|---|
| 1 | Open Containing Folder | 打开所在文件夹 |
| 2 | Rename | 重命名 |
| 3 | Pin / Unpin | 置顶 / 取消置顶 |
| 4 | Remove from Project List | 从项目列表中移除 |
| 5 | Delete Project | 删除项目 |

The Pin item changes to Unpin when the project is already pinned.

Delete Project must be visually distinguished using the semantic destructive-action colour.

All other menu items use the standard menu appearance.

Unavailable projects provide only the Remove from Project List action.

---

### FR-009 — Open Containing Folder

Selecting Open Containing Folder opens the project root directory in the operating system's native file manager.

This operation must not modify project content or project metadata.

---

### FR-010 — Rename Project

Project renaming is performed through inline editing within the project entry.

The user edits the project name directly in the project list.

The input must follow the validation rules defined in FR-002.

Because the project name is derived from its directory name, renaming a project requires renaming its root directory.

Example:

```text
Before:
D:\Worldbuilding\Aurelia\

After:
D:\Worldbuilding\Aurelia Prime\
```

The operation must:

1. Validate the new name.
2. Check for target-path conflicts.
3. Rename the project root directory.
4. Update the registered project path.
5. Preserve pin status and project access history.

The registered project path must only be updated after the file-system operation succeeds.

If renaming fails, retain the original project name and path and display an error message.

Cancelling inline editing must not modify the project.

Existing files or directories must never be overwritten during renaming.

---

### FR-011 — Remove Project from List

Removing a project from the launcher deletes only its launcher registration.

It must not delete, move or modify any project files.

This action requires confirmation.

#### Confirmation Dialog

```text
确定将「{projectName}」从项目列表中移除吗？

此操作不会删除项目的本地文件。

[确定] [取消]
```

English equivalent:

```text
Remove "{projectName}" from the project list?

This action will not delete any local project files.

[Confirm] [Cancel]
```

After confirmation:

- Remove the project record.
- Remove its pin state.
- Update the project list.

The project can subsequently be registered again through Open Existing Project.

---

### FR-012 — Delete Project

Deleting a project moves its root directory to the operating system's recycle bin or trash.

Permanent deletion is not permitted through the launcher.

This action requires explicit user confirmation.

#### Confirmation Dialog

```text
确定删除「{projectName}」吗？

此操作会将项目及其本地文件移动至系统回收站。

[确定] [取消]
```

English equivalent:

```text
Delete "{projectName}"?

The project and its local files will be moved to the system recycle bin.

[Confirm] [Cancel]
```

#### Execution Rules

1. Confirm the deletion request.
2. Verify the project directory.
3. Move the project directory to the system recycle bin.
4. Remove the launcher record only after successful completion.
5. Update the project list.

If the operation fails:

- Display an error message.
- Retain the project record.
- Do not fall back to permanent deletion.

Unavailable projects cannot be deleted through the launcher.

---

### FR-013 — Project Availability Check

The launcher must check registered project directories during initialization.

The check determines whether:

- The registered project path exists.
- The path refers to a directory.
- The required `.astrographia/` configuration directory exists.
- The project satisfies the defined project validity requirements.

Each registered project is classified as either Available or Unavailable.

| Behaviour | Available | Unavailable |
|---|---|---|
| Project entry appearance | Normal | Muted |
| Open project | Enabled | Disabled |
| Open containing folder | Enabled | Unavailable |
| Rename | Enabled | Unavailable |
| Pin / Unpin | Enabled | Unavailable |
| Remove from list | Enabled | Enabled |
| Delete project | Enabled | Unavailable |

Unavailable projects remain visible in their existing sections.

They must not be removed automatically.

The user must manually remove unavailable project records.

The context menu trigger must remain accessible even when the project entry is visually muted.

---

## 5. Launcher Data Management

### 5.1 Application-level Project Registry

The launcher requires a persistent registry of registered projects.

The registry belongs to application-level data rather than individual project content.

This allows the launcher to retain project records even when their corresponding directories become unavailable.

### 5.2 Required Information

The following table describes logical data requirements rather than a final storage schema.

| Information | Purpose |
|---|---|
| Project path | Locate the project directory |
| Pin state | Determine project grouping |
| Last opened timestamp | Sort recent projects |
| Last known modified timestamp | Display modification information |

Project names are derived from their registered directory paths.

Project availability is determined from the file system and must not rely exclusively on previously stored status.

### 5.3 Data Consistency

- Project registration must not duplicate project content.
- Pinning must not modify project files.
- Removing a project record must not modify project files.
- Renaming must update the registered path after successful directory renaming.
- Deletion must remove the registry record only after successful recycling.
- The launcher must not automatically recreate unavailable project directories.

### 5.4 Loading Strategy

Launcher initialization should read only the data necessary for displaying and managing projects.

It must not load workspace pages, scientific entities, template contents or project assets merely to populate the project list.

---

## 6. UI States

### 6.1 Empty State

When no projects are registered:

- Display the Brand Area.
- Display Create Project.
- Display Open Existing Project.
- Hide both project list sections.

### 6.2 Populated State

When registered projects exist:

- Display applicable project sections.
- Maintain fixed primary actions.
- Allow the project list to scroll when necessary.

### 6.3 Unavailable Project State

- Display the project entry using a muted visual appearance.
- Disable project opening.
- Keep the context menu trigger accessible.
- Provide only the removal action.

### 6.4 Name Validation State

- Display the applicable validation message.
- Disable confirmation while the input is invalid.
- Restore normal input appearance when validation succeeds.

### 6.5 Dialog State

Dialogs are used for:

- Project name input.
- Removal confirmation.
- Deletion confirmation.
- Error reporting.

Dialogs must prevent unintended interaction with the underlying launcher while active.

### 6.6 Context Menu State

The context menu is displayed as a temporary overlay associated with the selected project entry.

Opening the menu must not change the layout of the project list.

---

## 7. Visual Requirements

The launcher must follow the AstroGraphia Design System.

### 7.1 Theme Support

Support both existing themes:

- Deep Space.
- Celestial Dawn.

Use existing semantic CSS design tokens.

Do not hardcode theme-specific colours within launcher components.

### 7.2 Typography

Use the existing system-adaptive typography configuration.

The launcher must support both English and Simplified Chinese text without requiring bundled font files.

### 7.3 Shape Language

Follow Restrained Geometry:

- Slightly rounded controls.
- Thin borders.
- Flat surfaces.
- Minimal shadows.

### 7.4 Decoration

Subtle celestial ornaments may be used within the Brand Area.

Decorative elements must not interfere with project management operations.

Do not introduce elaborate science-fiction HUD elements, excessive gradients or prominent glowing effects.

### 7.5 Iconography

Use the selected open-source icon library for general-purpose functional icons.

Custom branding and celestial ornaments must remain separate from functional icons.

### 7.6 Information Density

Maintain a compact but breathable desktop layout.

The launcher should remain visually calm, with clear information hierarchy and consistent spacing.

---

## 8. Safety and Error Handling

The following constraints are mandatory:

- Never overwrite existing user files or directories during project creation.
- Never overwrite existing user files or directories during project renaming.
- Never permanently delete a project through the launcher.
- Never modify project files when removing a launcher record.
- Never automatically remove unavailable project records.
- Never register an incompletely initialized project as valid.
- Never create duplicate records for the same registered project directory.
- Never silently ignore failed file-system operations.
- Validate project names and paths before performing file-system mutations.

File-system operations must be validated at the application service or backend boundary rather than relying exclusively on frontend validation.

---

## 9. Acceptance Criteria

| ID | Acceptance Criterion |
|---|---|
| AC-001 | The launcher is displayed as an independent desktop window. |
| AC-002 | Create Project and Open Existing Project are directly accessible. |
| AC-003 | Primary actions remain fixed when the project list grows. |
| AC-004 | The project list scrolls independently. |
| AC-005 | Invalid project names produce rule-specific validation messages. |
| AC-006 | Invalid project names cannot be confirmed. |
| AC-007 | Project creation produces a child directory under the selected parent directory. |
| AC-008 | Newly created projects contain `.astrographia/` and `templates/`. |
| AC-009 | Existing directories are never overwritten. |
| AC-010 | Invalid existing projects produce an error dialog. |
| AC-011 | Opening an existing project does not duplicate its files. |
| AC-012 | Each project appears only once in the launcher. |
| AC-013 | Empty project sections are hidden. |
| AC-014 | Recent Projects are sorted by last-opened time. |
| AC-015 | Project entries display last-modified time. |
| AC-016 | Project context menus use a classic vertical layout. |
| AC-017 | Project renaming is performed through inline editing. |
| AC-018 | Renaming changes the actual project directory name. |
| AC-019 | Successful renaming preserves pin state and access history. |
| AC-020 | Removing a project record does not modify local files. |
| AC-021 | Removing a project requires confirmation. |
| AC-022 | Deleting a project requires confirmation. |
| AC-023 | Deleted projects are moved to the system recycle bin. |
| AC-024 | Failed recycling does not trigger permanent deletion. |
| AC-025 | Registered projects are checked during launcher initialization. |
| AC-026 | Unavailable projects are visually muted and cannot be opened. |
| AC-027 | Unavailable projects provide only the removal action. |
| AC-028 | Unavailable projects remain registered until manually removed. |
| AC-029 | Both Deep Space and Celestial Dawn are supported. |
| AC-030 | Launcher initialization does not unnecessarily load workspace content. |

---

## 10. Out of Scope

The following features are outside the current launcher implementation scope:

- Cloud storage and synchronisation.
- Project collaboration.
- Project archive import and export.
- Project duplication.
- Project recovery tools.
- Template editing.
- Workspace file editing.
- Scientific entity management.
- Persistent project-content databases.
- Automatic recovery of relocated project directories.

---

## 11. Open Questions

The following matters require further product or technical design.

| ID | Topic |
|---|---|
| OQ-001 | Default launcher window dimensions. |
| OQ-002 | Minimum window dimensions and resizing behaviour. |
| OQ-003 | Application startup behaviour when a previous project exists. |
| OQ-004 | Behaviour when the main workspace is closed. |
| OQ-005 | Multiple-project window support. |
| OQ-006 | Exact `.astrographia/` configuration file structure. |
| OQ-007 | Complete project validity and compatibility rules. |
| OQ-008 | Default template library contents and file format. |
| OQ-009 | Application-level project registry storage format and location. |
| OQ-010 | Project identity and path canonicalisation strategy. |
| OQ-011 | Last-modified timestamp calculation and update mechanism. |
| OQ-012 | Pinned project ordering. |
| OQ-013 | Recovery from partially completed project initialization. |
| OQ-014 | Recovery from registry persistence failures after file-system operations. |
| OQ-015 | Project availability revalidation after launcher initialization. |
| OQ-016 | Exact inline rename confirmation and cancellation interactions. |
| OQ-017 | Validation message timing and prioritisation. |
| OQ-018 | Final application logo and decorative assets. |

Unresolved questions must not be treated as approved requirements.

---

## 12. Design References

- Global design specification: `../design-system.md`
- Launcher wireframe: `../wireframes/project-launcher.png`
- Existing theme and typography CSS files.
- Repository-level development instructions: `AGENTS.md`

### Specification Interpretation

- This document defines the functional and interaction requirements.
- The wireframe defines layout intent and information hierarchy.
- The global Design System defines visual appearance.
- Existing CSS design tokens define concrete visual values.
- Wireframes are not pixel-perfect visual implementation targets.

Any conflict between these sources must be reported before implementation.

---

## 13. Implementation Planning Instructions

Before implementing the Project Launcher, review the existing project structure and relevant design documentation.

Produce an implementation plan covering:

- Component hierarchy.
- Window management.
- Application state management.
- Project registry management.
- Project lifecycle services.
- Project name validation.
- File-system access.
- Native directory selection.
- Recycle bin integration.
- Error handling.
- Required dependencies.
- Testing strategy.

Keep presentation components separate from file-system operations and project lifecycle logic.

Do not introduce unnecessary dependencies, a CSS framework or a project database.

Do not implement unresolved product decisions without explicit approval.