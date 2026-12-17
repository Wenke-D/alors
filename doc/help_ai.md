# alors — usage notes for AI agents

alors is a project-local CLI. Its philosophy is that the frequent commands used in the project should be defined in a central place and behave like a CLI's subcommands.

The commands are defined as tasks in the `tasks.alors` file.

Source & docs: <https://github.com/Wenke-D/alors>

## Invoking

- `alors`                    list available tasks in this project
- `alors <task> [args...]`   run one task; positional args fill its parameters
- `alors <ns> <task>`        run a namespaced task, e.g. `alors build release`
- `alors --taskfile <path> <task>`   run a task from a taskfile elsewhere

## Invocation rules

- Exactly ONE task is allowed per invocation. Tokens after the task are the
rest of its path or its arguments, never additional tasks.
- If you have frequent commands to run that are built by running other tasks in sequence, create a
task with dependencies in tasks.alors instead.
- Namespaces group tasks. Inside the file, tasks are defined with an
explicit namespace, `ns::task`, such as `build::release`, then invoked with
the namespace as a separate word, `alors build release`. This design allows
clean syntax parsing in the file, while easy typing in the CLI.
- Path wins over arguments. While descending, a token naming a task or
namespace under the current path is always taken as path: when a name is both
a task and a namespace (`ns:` alongside `ns::sub:`), `alors ns sub` runs
`ns::sub` and never passes `sub` as an argument to `ns`. This applies only
along the path being descended — once a plain task is selected, every
remaining token is one of its arguments, even one that happens to match
another task's name.
- `--` is rejected anywhere in an invocation, with exit 1. There is no separator
to escape arguments: the tokens after the task name are already its arguments.
- `--taskfile <path>` is recognized before the task name only, as the first
argument. Otherwise, if after a task name, `--taskfile` is just one of the
task's arguments. The task runs in THAT file's directory, exactly as
`cd $(dirname path) && alors <task>` would.
- alors never searches parent directories: it reads the `tasks.alors` in the
directory it runs from, and nothing else. `no tasks.alors in the current
directory` therefore means the wrong directory, not a project without tasks —
`cd` to the project root, or point at the file with `--taskfile`.

## Exit codes

- 0  success
- 1  resolution error (unknown task, wrong argument count)
- 2  environment error (missing tasks.alors, parse error, validation error)
- otherwise: the exit code of the failing shell command

## tasks.alors file syntax (when reading or writing one)

- `taskname:` then an indented body of shell commands defines a task.
- `name param1 param2:` declares positional parameters — all required, bound
  in order. Use them in the body as `{{param}}` or `$param`.
- `name := value` (top level) defines a constant: an immutable literal usable
  as `{{name}}` in bodies and dependency arguments. File-local (imports
  neither see nor leak it); a task param with the same name takes precedence.
  No logic in values — computation belongs in shell code inside task bodies.
- `name: dep1, dep2 arg` — define a task with dependencies. The names of the
  tasks it depends on are comma-separated, and they run first, in order.
  Deps-first is transitive: a dependency's own dependencies run before it, so
  the whole chain is covered. A dep may carry fixed positional args. The same
  dep with the same args runs at most once per invocation.
- `ns::name:` groups a task under a namespace; in the CLI it is `alors ns name`.
  A plain `ns:` task alongside it is the namespace default for `alors ns`.
- `import "file.alors"` merges tasks flat; `import "file.alors" as ns` nests
  the whole file under a namespace.
- Each body runs in a single `sh`, so `cd` and variables persist across its
  lines. That shell runs with `set -e`, so the body stops at the first failing
  command; start a body with `set +e` to tolerate failures.
- The whole file is validated before anything runs: name clashes, unknown
  deps, wrong arg counts, and cycles are up-front errors.

Run `alors` (no arguments) to list this project's tasks.
