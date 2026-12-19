# AstroGraphia

**Imagine Beyond Earth.**

AstroGraphia is a lightweight, privacy-focused desktop application intended to help science fiction writers build fictional universes. Creativity comes first: science should inspire possibilities, never restrict fictional settings. It is a creative assistance tool, not a scientific simulation platform.

## Current status

The Windows launcher creates and opens local project folders. Each new project contains an empty .astrographia/ directory for recognition and an empty templates/ directory. The launcher supports pinning, renaming, removing registrations, and moving projects to the Windows recycle bin. Opening a project currently displays its name and a return action. Workspace editing is future work.

The project is intended to be open source. No license has been selected yet.

## Stack

Tauri 2 and Rust provide the native shell. React and TypeScript provide the interface and future application logic; Vite builds the frontend. Styling uses plain CSS and dependencies use npm. Rust is reserved primarily for native functionality, filesystem operations, and system integration.

## Windows prerequisites

- Node.js compatible with Vite 8 (20.19+ or 22.12+; Node 24 LTS recommended), with npm.
- Rustup, Cargo, and the stable `x86_64-pc-windows-msvc` Rust toolchain.
- Microsoft C++ Build Tools with the Desktop development with C++ workload and Windows SDK.
- Microsoft Edge WebView2 Runtime.
- Git.

See the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) and [Vite guide](https://vite.dev/guide/).

Verify `node --version`, `npm --version`, `rustup show`, `rustc --version`, and `cargo --version` before building. If Rust is installed but a terminal opened before installation cannot find it, reopen the terminal. Alternatively, for that PowerShell session only:

```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
```

## Install and run

```powershell
npm ci
npm run tauri dev
```

`tauri dev` starts the local Vite development server and opens the desktop window. For frontend-only development, run `npm run dev`.

```powershell
npm run typecheck
npm run lint
npm run build
npm run tauri build -- --no-bundle
cargo test --manifest-path src-tauri/Cargo.toml --lib
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
```

`lint` uses the scaffold's TypeScript compiler checks (strict types, unused locals and parameters, and switch fallthrough) for both frontend source and Vite configuration. It is intentionally not a separate ESLint or formatting suite.

`npm run build` checks TypeScript and creates `dist/`. The no-bundle Tauri build compiles the release application at `src-tauri/target/release/astrographia.exe` on Windows. Installer packaging is not part of initialization. Keep `package-lock.json` and `src-tauri/Cargo.lock` in version control.

## Structure

```text
src/                      React interface and styles
src-tauri/
  src/                    Native shell and project lifecycle services
  capabilities/           Explicit window capability configuration
  icons/                  Temporary scaffold packaging icons
  Cargo.toml              Native dependencies
  Cargo.lock              Locked native dependencies
  tauri.conf.json          Desktop and build configuration
index.html                Frontend entry document
vite.config.ts            Local development and frontend build configuration
tsconfig*.json            Type checking and compiler lint checks
package.json              npm scripts and dependencies
package-lock.json         Locked frontend/tooling dependencies
AGENTS.md                 Persistent instructions for coding agents
```

The application identifier is provisionally `app.astrographia.desktop`; it is a local packaging identifier, not a claim of domain ownership.

## Data and privacy commitments

All future user content must remain local. Do not introduce telemetry, analytics, accounts, cloud synchronization, external APIs, or runtime network dependencies. Project commands operate on the local filesystem. The launcher stores projects.json in the Tauri application data directory. Each record includes its canonical path, pin state, and timestamps in milliseconds since the Unix epoch. Availability is checked against the filesystem whenever the list is loaded. The displayed modification time comes from the project root directory. Its content security policy limits resource loading to local resources. Development uses localhost for Vite and hot reload; dependency installation and builds may download tools and dependencies. The system-managed WebView2 runtime is a separate operating-system component.

Future storage will use open, documented, human-readable formats: JSON for structured data and declarative templates, Markdown for long-form writing, and potentially Markdown with structured metadata for knowledge. Exact schemas and persistence are deferred. Application logic, templates, scientific knowledge, and user content must remain logically separated. Future templates can reference knowledge by stable identifiers. No database, template engine, or knowledge content is included.

