# Using alors in a project

`tasks.alors` defines the project's CLI. Prefer an existing task that matches
the request so you use the project's flags, setup and dependencies.

## Find a task without running it

1. Run `alors` in the directory containing `tasks.alors`. It validates the
   file and its imports, then lists top-level tasks and their parameters.
   It never searches parent directories. To select a file explicitly, run
   `alors --taskfile path/to/tasks.alors`.
2. Read the markers. `ci <subtask>` requires a subtask. `ci (+ subtasks)`
   means `alors ci` selects a default task and may run commands.
   Use `alors --complete ci ''` to list children without running anything.
   Keep the final empty argument after the full namespace path.
3. Check the task body and its dependencies, following imports as needed.
   A task can run arbitrary shell commands. Check for side effects such as
   deleting files or publishing before executing it.

Use `alors --help` for CLI help. `alors help` can run a project task, and
`alors test --help` passes `--help` to the task as an argument.

## Run one task

- Write `ci::test suite:` in the file and run `alors ci test smoke` in the shell.
  A matching subtask always wins over a parameter of the default task.
- Supply each required positional argument in order. For `test suite:`,
  `alors test smoke` passes `smoke` as an argument even if there is another
  top-level task named `smoke`. Extra arguments are errors. The token `--`
  is forbidden.
- Put `--taskfile` first, as in `alors --taskfile ../app/tasks.alors ci test smoke`.
  All tasks, including imported ones, start in the selected file's directory.
  Use absolute paths for arguments that refer back to your current directory.

Commands are echoed to stderr before execution. Exit 0 means success.
Resolution errors (unknown task, wrong arguments) exit 1. File, validation
and directory errors exit 2. A failing shell also passes through its exit
code, including 1 or 2, so read the diagnostic before retrying.

## Edit a taskfile

For a recurring sequence, define a task with dependencies. For example,
this file offers both a default CI run and a single named suite.

```alors
default_suite := smoke

test suite:
    printf 'Testing %s\n' "$suite"

ci::test suite: test {{suite}}
ci: ci::test {{default_suite}}, test integration
```

Here `alors ci` runs the smoke and integration suites in order.
`alors ci test "my suite"` forwards one argument to `test`.

- Separate dependencies with commas. They run before the body, once per
  task and argument combination. A failed task stops the sequence.
- Indent the body. Each task gets its own `sh` with `set -e`. A `cd` lasts
  for that body only. Use `"$suite"` for parameter values in shell commands.
  `{{suite}}` in a body inserts raw text before shell parsing and logging.
- Constants are immutable, file-local literals. Use `{{name}}` in dependency
  arguments or bodies. A parameter with the same name takes precedence.
- `import "other.alors"` merges tasks directly. `import "ci.alors" as ci`
  puts them under `ci::`. Add subtasks in the imported file and define any
  default `ci:` in the importing file. Import paths are relative to the file
  containing the import.

Run `alors` again to check the merged task graph. This does not test the
shell commands. Run the affected task when appropriate.

See the [full reference](https://github.com/Wenke-D/alors) for more examples.
