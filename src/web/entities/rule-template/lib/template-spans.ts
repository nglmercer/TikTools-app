/**
 * Template span syntax shared by the parser and the bounded expander.
 *
 * Lives here rather than in `rule-templates.ts` so `bounded-expansion.ts` can
 * read it without importing the module that imports the expander (a cycle
 * that left the pattern undefined at runtime).
 */

/** Exactly one `{{ params.* }}` span covering the whole string - the shape
 * `cooldownMs` (and any future scalar creation-time field) uses to defer
 * its value to instantiation. Mirrors `sole_params_span` in the Rust
 * templates engine. */
export const SOLE_PARAMS_PATTERN = /^\{\{\s*params\.([a-zA-Z0-9_.]+)\s*\}\}$/;
