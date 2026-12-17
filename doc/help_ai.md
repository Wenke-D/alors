# Guidelines for AI agents

## Using alors

- Look for `tasks.alors` at the project root. Run `alors` there to list tasks.
- Prefer an existing task that fits the request. Check its body and
  dependencies for side effects before running it.
- Use `alors --complete ci ''` to explore a namespace without running its
  default task.
- Run one-off diagnostics and experiments directly in the shell.

## Maintaining tasks.alors

- Add and use a task when you find a command worth repeating, especially
  one with project-specific flags or steps that must run in order.
  **Create `tasks.alors` at the project root if it's missing.**
- Update existing tasks as workflows change. Keep familiar commands working.
- After edits, run `alors` to validate the task graph. Run the affected
  task when its side effects are appropriate.

## Writing style

- Follow local naming conventions. Choose names that read naturally on the CLI.
- Compose workflows by declaring existing tasks as dependencies.
- Keep task bodies to four or five lines at most. Move longer bodies into
  scripts and call them from the task. Extract complex logic sooner.
- Prefer quoted shell variables such as `"$name"` for parameter values.

## Organizing taskfiles

Start with one file. As groups of tasks grow, split them by responsibility
using `import` and namespaces. Keep the main workflows in `tasks.alors`
and preserve existing command names when moving tasks.

## Reference

See the [README](https://github.com/Wenke-D/alors#defining-tasks) for syntax and examples.
