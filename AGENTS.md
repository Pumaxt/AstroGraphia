# Development instructions

## Product and scope

- Respect AstroGraphia's philosophy: Imagine Beyond Earth. Creativity comes first; science assists imagination and must never constrain fictional settings.
- Keep the application lightweight, local-only, private, customizable, and based on open, human-readable file formats.
- Use Tauri 2, React, TypeScript, Rust, Vite, npm, and plain CSS or CSS Modules. Prefer TypeScript for application logic and Rust for native desktop functionality, filesystem operations, and system integration.
- Keep architecture simple and understandable. Prefer existing dependencies and native capabilities. Do not add dependencies without a clear justification.
- Do not implement functionality beyond the current task. Ask for clarification before significant architectural decisions.
- Do not add runtime network requests, telemetry, analytics, authentication, cloud services, or automatic updates.
- Do not introduce databases without explicit approval. The intended architecture is file-based, document-oriented, and schema-driven.

## Data boundaries

- Keep application logic, template definitions, scientific knowledge, and user data logically separated. Do not add empty domain abstractions in anticipation of future requirements.
- Do not hardcode scientific knowledge or future template structures into React components.
- Templates are declarative data, never executable code. Never execute code contained in imported templates or knowledge files.
- Future formats use JSON for structured data/templates and Markdown for long-form content. Knowledge may use Markdown with structured metadata and stable identifiers. Exact schemas and persistence mechanisms require separate design.
- Preserve backward compatibility of user data once file formats are established.
- Planet types are customizable starting templates, not restrictive scientific classifications.

## Workflow and verification

- Inspect existing files before changing them; preserve unrelated work.
- Do not install system-level software or modify global system configuration without permission.
- Use npm and retain package-lock.json and src-tauri/Cargo.lock. Do not commit generated build outputs.
- Verify changes with appropriate builds, type checks, and tests. For this baseline run npm run typecheck, npm run lint, npm run build, and npm run tauri build -- --no-bundle. Check Rust formatting with cargo fmt --manifest-path src-tauri/Cargo.toml -- --check.
- The lint command intentionally uses TypeScript's strict and compiler lint checks; it is not ESLint. Add testing tools only when justified by actual behavior to verify.
- Attempt desktop launch when supported, and distinguish compilation from visual verification.
- Report assumptions, limitations, and unresolved issues. Never claim an unverified acceptance criterion passed.
- Do not select a license, create a remote repository, push, or commit without explicit user approval.
