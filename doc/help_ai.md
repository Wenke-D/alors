# Working with alors as an agent

## When to run or add a task

- Before building, testing or running another project workflow, look for
  `tasks.alors` at the project root. Run `alors` there to list tasks.
  From a subdirectory, use `alors --taskfile ../tasks.alors` with the
  appropriate path. `alors` never searches parent directories.
- Prefer an existing task that does what you need. Check its body, imports
  and dependencies for side effects before running it.
- When you find a command worth reusing, add the task yourself and use it.
  **If the project has no `tasks.alors`, create one at its root.** You don't
  need to wait for a separate request. Good candidates include a test command
  with project-specific flags and a sequence of steps that must run in order.
- Run one-off diagnostics and experiments directly in the shell.
- When a workflow changes, update the existing task so its familiar command
  keeps working.

## How to run tasks

- Use `alors --complete ci ''` to list subtasks without running them.
  A name marked `(+ subtasks)` has a default task that can run if you
  invoke it directly.
- Select one task per invocation. Use `alors ci test` for `ci::test`.
  Subtask names take precedence over positional arguments. Omit `--`.

## How to write tasks

Choose names that read naturally on the command line. Follow the project's
conventions. Reuse tasks through comma-separated dependencies.

Keep each task body to **four or five lines at most**. Move longer bodies
into a script and call it from the task. Extract complex branching, loops or
error handling sooner. Avoid squeezing a long script into a single line.

Each body runs in its own `sh` with `set -e`. Use `"$name"` for parameter
values in shell commands. `{{name}}` inserts raw text before shell parsing.

## When to split a taskfile

Start with one file. As groups of related tasks grow, move them into
separate `.alors` files by responsibility. Keep the main workflows in
`tasks.alors` and preserve existing command names when reorganizing.

For example, the root `tasks.alors` can define the default `alors ci` workflow.

```alors
import "alors/ci.alors" as ci

ci: ci::test, ci::build
```

In `alors/ci.alors`, the import already supplies the `ci` prefix.

```alors
test:
    cargo test --locked

build:
    sh scripts/build.sh
```

Use a plain `import "file.alors"` to keep top-level names. Import paths
resolve relative to the importing file. Task bodies run from the root
taskfile's directory, including the call to `scripts/build.sh` above.

After edits, run `alors` to validate the task graph without executing it.
Then run the affected task when its effects are appropriate.

See the [README](https://github.com/Wenke-D/alors#defining-tasks) for taskfile syntax.
