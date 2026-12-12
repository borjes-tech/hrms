# HR assistant (`hr_assistant`)

## Purpose

Answers plain-words questions about company HR policy from documents HR has indexed, citing the passages used. Rust → WASM.

## Dependencies

None. Needs the kernel capabilities `ocr::parse`, `ai::embed` and `ai::complete`, so the organization must have AI turned on and an embedding model set.

## Models

None. The kernel keeps the indexed text, per plugin, under the source name `policy:<name>`.

## Design

- **Index:** `index_policy { media_key, name, language? }` reads a stored document with `ocr::parse`, cuts it into parts of at most 12,000 bytes (a call can wait only a few seconds; cuts prefer a paragraph, then a line, then a space) and indexes them. The first part replaces what was indexed under that name; the rest add to it. Indexing a name again therefore replaces the document.
- **Ask:** `ask_policy { question }` finds the 4 closest passages (`ai::search`) and has the model answer from those alone (`ai::complete`) under fixed rules. The answer names its sources.
- With nothing indexed the model is **not called**; the reply says so.
- A document name must be short (≤ 100 chars, no control characters).

## Functions, commands, events

**Handlers:** `index_policy`, `remove_policy`, `ask_policy`.

**AI tool:** `ask_policy`, for questions about rules, not about the person's own data.

**Events:** none. **Schedule:** none.

## Roles

| Role | Use |
|---|---|
| `policy_admin` | Adds and removes policy documents. Anyone may ask. |

## Boundaries

Answers only from indexed documents; it does not guess or use general knowledge. Does not read personal HR records. Not a legal opinion.
