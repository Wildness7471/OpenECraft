# Agents and automation

How AI agents and scripts create and change projects, with or without the editor.

OpenECraft is designed for AI agents as much as for people. Whatever an agent uses to reach it, now or later, it gets
the same powers as the editor.

- **One command registry for every front end.** Every function of the editor is a command of a plugin; the Rust API,
  the command line, the MCP server and any future protocol take their commands from the same registry, so nothing is
  available only in the editor.
- **Without the editor.** The engine runs headless: an agent creates, opens, changes, checks and exports projects
  through the command line, MCP or the API without the editor ever starting.
- **Through the files.** The project folder is readable: library items are JSON files with a published schema per
  kind, and the database's tables are documented. An agent can write library files directly; the engine validates
  them and applies them as operations. The database itself is changed only through operations, never written
  directly, so it can never be left inconsistent.
- **Skills that work like the software.** So that an agent editing files never breaks anything, every release ships
  an agent skill set:
  - context files for every kind of file: what it holds, its schema, its rules, the item numbering and examples;
  - scripts that validate a file, write it in the fixed key order, compute its hash and update its revision,
    previous hash and changed date. They run the engine's own code through the command line, so a file a script
    accepts is a file the editor accepts;
  - the steps an agent follows: read the context, edit, run the validation, and only then hand the file over.
  CI runs every script against the engine and every example in the context files, so the skills cannot drift from
  the software.
- **Side by side with people.** When a project is open in the editor, the editor hosts a session, as on a network
  share, and the command line or MCP server of an agent joins it as a guest instead of opening the files a second
  time. Agent and person then work in the same project at the same time without taking focus from each other: the
  agent's edits appear live, its selection is shown as presence, and either can undo its own work. When the editor
  is not open, the agent's process is the host, and an editor that opens the project joins it. On a team server,
  editor and agent both join the server.
- **Its own identity.** Every agent gets its own client number and appears as itself in the history, the audit
  views and presence; rights can be set per agent, for example read-only or branches only.
- **Safe ways to work:** a dry run that previews an agent's operations as a diff, branches that people review and
  merge, and batches that change much at once and recompute once (section
  [Operations and history](operations.md#operations-and-history)).
