# Library Guides

Every finished crate in this engine has one guide in this directory:
`docs/guides/<crate-name>.md`. The guide is the contract later stages are
briefed with, instead of sending the full source tree. It must be complete
enough that a competent engineer (or agent) can use, extend, and avoid
breaking the crate without reading its implementation.

A guide is written in the same change that finishes the crate, and updated
in any change that alters the public API or invariants.

## Required sections

1. **Purpose and non-goals** — what the crate owns, what it deliberately
   does not do, and which crate owns those things instead.
2. **Dependencies** — crates and external libraries it uses, and why each
   one is there. External dependencies need licence and maintenance notes.
3. **Concepts and invariants** — the mental model, coordinate/layout
   conventions, ownership rules, determinism guarantees, and anything that
   must stay true for other crates to work.
4. **Public API reference** — every public type, trait, function, and
   constant: exact signature, inputs, outputs, error cases, panic cases,
   complexity where it matters, and a short usage example for the main
   entry points. No public item may be missing from this section.
5. **Data layout and memory** — exact storage shapes, sizes per unit
   (per section/chunk/entity), allocation behaviour, and hot-path rules.
6. **Errors and edge cases** — out-of-range input, unloaded data, empty
   states, border behaviour, and what callers must handle.
7. **Testing** — what the test suite proves, fixture names and what each
   fixture pins down, benchmark entry points and last measured numbers with
   machine context.
8. **Known limits and extension points** — what is simplified, what will
   break first at scale, and where future stages are expected to hook in.
9. **Versioning** — what counts as a breaking change for this crate, and
   any on-disk/wire formats it defines with their version numbers.

## Style

- English, precise, no marketing language.
- Signatures copied exactly from the code; if code and guide disagree, the
  guide is wrong and must be fixed in the same change that notices it.
- State measured numbers as measured, estimates as estimates.
