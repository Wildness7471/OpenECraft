# ADR 0005: Schema registry with custom properties

| | |
| --- | --- |
| **Status** | Accepted 2026-11-30 |
| **Roadmap item** | [0.5](../roadmap/phase-0-decisions.md#0-5) |

## Context

Properties today are Rust struct fields in `crates/openecraft-core/src/model/` plus a property catalog in
`crates/openecraft-core/src/properties.rs` and `props.rs`. A user cannot add a property of their own to a device or a
function without a code change; the project file drops fields it does not know on save, so a newer file loses data in an
older app. Tables, filters, reports and MCP list properties from separate tables.

## Decision

Every property, built-in or custom, is a definition in one schema registry
([properties.md#property-definitions](../architecture/properties.md#property-definitions)).

- A definition has a hidden ID, a dotted namespaced name (`core.device.rated_voltage`, `acme.motor.duty_cycle`), the
  object kinds it applies to, a value type, a unit group (values stored in SI), the input kind (free, list, block
  property), default, bounds, pattern, protection, override levels and more. Names are editable; references use the ID.
- A custom property has the same powers as a built-in one: it appears in dialogs, tables, reports, filters, formats and
  MCP with no code. It can hold an entered value or be a block property computed by a format
  ([ADR 0007](0007-format-language.md)).
- Values live in generic property rows keyed by (object ID, property ID); a shipped, hot property may also get a column
  by an upgrade step.
- Definitions are library items, exported and imported as files, and travel with macros; a project setting decides
  whether definitions that arrive with a macro are accepted.
- Changing a value type or object kinds happens only in a versioned upgrade step that converts stored values
  ([versions.md](../architecture/versions.md#schema-evolution-and-versions)). Unknown properties of a newer file are kept.
- Values resolve in a fixed order: own value, device, region, part, symbol, page, default; the result is never stored.

## Consequences

- Positive: user and company properties without releases; one source for UI, reports, filters, formats and agents;
  no silent data loss.
- Positive: a rename of a property touches one row.
- Negative: generic rows are slower to read than struct fields; hot properties need the column path and the benchmark
  budget ([speed.md](../architecture/speed.md)).
- Negative: the registry is a new contract: type and unit changes are upgrade steps.
- Rules out: properties that exist only as struct fields and per-feature property tables.

## Alternatives considered

- **Free-form key-value bag per object.** Flexible, but no types, units, bounds, translation or indexing.
- **Keep struct fields, add one custom text field.** Cheap, but a custom property would never match a built-in one.
- **Schema per project only.** Properties could not be shared through libraries and standards.

## Links

- [properties.md](../architecture/properties.md), [versions.md](../architecture/versions.md#schema-evolution-and-versions)
- [Roadmap 0.5](../roadmap/phase-0-decisions.md#0-5)
- Related: [ADR 0001](0001-object-ids.md), [ADR 0006](0006-standards-as-library-items.md)
