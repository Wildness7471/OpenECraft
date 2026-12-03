# Schema evolution and versions

How the model changes without breaking files: forward-only upgrades, support window and the baseline format.

**In short:** files and versions only move forward. Old files always open; a newer file opens read-only in an older
app.

| Change | How it is done |
| --- | --- |
| Add a property or kind | A registry entry and a new version; values of a shipped property are moved into it by the upgrade step |
| Rename | A forward upgrade step |
| Remove | Move the data first |

Old operations are upgraded when read, never rewritten. Every line of the operation journal and of `history/` names
the version of its operation format (`"v"`), so a reader knows which upgrade steps to apply.

- **Forward only:** files are upgraded on open. This also fixes silent data loss: today's model drops unknown fields
  on save.
- **Old files always open:** upgrade steps are kept, plus a standalone converter for very old formats, because machine
  documentation must stay readable for years.
- **Baseline:** the format of the first release with this architecture is the start (`arch/next` writes format 4
  today). From then on every version
  only moves forward from the one before, and every later release can upgrade every file written since the
  baseline. Files from before the baseline are converted once, by the converter, on the way in.
- **Upgrade before opening:** a project in an older format is upgraded before it opens, after a backup is made. A
  project in a newer format than the app opens read-only on a local installation and not at all on a server.
- **Same version on a server:** a server, and the host of a shared session, accept only clients of their own
  version, and upgrade every project to their format before anyone opens it. Updating a team means updating server
  and clients together.
- **Support window:** each release is supported for a fixed period. Local installations get a warning when theirs
  ends, not a lock. Usage counts are anonymous and opt-in.
