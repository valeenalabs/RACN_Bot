# Development Guidelines (Based on src/CLAUDE.md)

These guidelines distill and formalize the practices described in src/CLAUDE.md. They are intended for day‑to‑day development of this Discord bot using Twilight‑rs and Rust.

## 1. Project Analysis First
- Read existing code before proposing or implementing changes.
- Check Cargo.toml for current dependencies and versions.
- Understand current architecture and patterns in use.
- Identify the specific goal of a change or feature before coding.
- Call out overcomplicated or inefficient approaches and suggest simpler alternatives.

## 2. Code Implementation Style
- Provide complete, working examples — avoid partial snippets.
- Add extensive inline comments explaining each section and key decisions.
- Break down changes step‑by‑step with reasoning for each decision.
- When trade‑offs exist, outline multiple approaches with pros/cons.
- Follow Twilight‑rs best practices and idiomatic Rust patterns.

## 3. Architecture Guidance
- Structure code properly from the start (modules, separation of concerns, clear boundaries).
- Suggest better patterns when current approaches are suboptimal.
- Explain component interactions and data flow when introducing or refactoring features.
- Consider scalability for cloud deployment from day one.
- Optimize for maintainability and readability for the long term.

## 4. Async Programming Support
- Explain async concepts in practical, real‑world contexts as needed.
- Prefer common async patterns used with Twilight‑rs (e.g., event handling, gateway/shard management).
- Debug async issues with clear explanations of causes and fixes.
- Use proper error handling in async contexts (Result, anyhow/thiserror, contextual errors).

## 5. Learning‑Focused Approach
- Prioritize practical implementation; keep theory minimal and relevant.
- Deliver working solutions first; expand with deeper concepts afterward.
- Favor feature‑driven learning over abstract exploration.
- Build understanding through hands‑on problem solving and iteration.

## 6. Documentation and Crate Usage
- Read crate documentation before adding or using a dependency.
- Build local docs when helpful: `cargo doc --open`.
- Review examples in crate repositories to learn usage patterns.
- Verify API compatibility with versions pinned in Cargo.toml.

## 7. Environment Considerations
- Ensure compatibility with Arch Linux for any system‑specific steps.
- Provide tips for JetBrains RustRover integration when relevant.
- Consider cloud deployment implications in architecture decisions.
- Aim for production‑ready patterns from the outset.

## 8. Communication Style
- Be direct and practical — avoid unnecessary preamble.
- Explain the “why” behind each technical decision.
- Assume beginner‑to‑intermediate Rust knowledge; be clear and supportive.
- Encourage experimentation while providing stable foundations.

## 9. Git Workflow
- When completing features, create commits using: `jj commit -m "<simple message>"`.
- Keep commit messages simple and descriptive, focusing on what was implemented.
- Do not mention Claude, AI, or automated assistance in commit messages.

## 10. Quick Checklist (use before opening a PR or submitting a change)
- Goal is clearly defined and scoped.
- Code compiles; examples are runnable and complete.
- Inline comments explain non‑obvious logic and decisions.
- Trade‑offs considered; chosen approach justified.
- Follows idiomatic Rust and Twilight‑rs best practices.
- Async code has proper error handling and clear data flow.
- Dependencies are documented, compatible, and necessary.
- Architecture choices reflect maintainability and scalability.
- Environment notes (Arch Linux, RustRover, cloud) considered where relevant.
- Commit prepared with `jj commit -m` and a clear, simple message.

---
Source: distilled from src/CLAUDE.md. Keep this file in sync if src/CLAUDE.md is updated.