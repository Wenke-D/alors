# Guidelines for AI agents

## Choosing when to use a task

- Prefer an existing task that fits the request. Before running it, check
  the task and its dependencies for side effects.
- Run one-off diagnostics and experiments directly in the shell.

## Maintaining tasks.alors

- When you find a command worth repeating, add a task and use it. Create
  `tasks.alors` at the project root if it's missing. Good candidates include
  commands with project-specific flags and steps that must run in order.
- As workflows change, update existing tasks and keep familiar commands working.
- After edits, validate the task definitions and dependencies. Test the
  affected workflows when their side effects are appropriate.

## Writing tasks

- Follow local naming conventions and choose names that read naturally
  on the command line.
- Let task names and namespaces explain what each task does. Reserve
  comments for technical details readers can't infer from the definition.
- Compose workflows by reusing existing tasks as dependencies.
- Keep each task body to four or five lines at most. Move longer bodies
  into scripts and call them from the task. Extract complex logic sooner.
- Prefer Python over shell for complex scripts, especially when parsing
  data, handling errors or coordinating several steps.
- Prefer quoted shell variables for parameter values.

## Organizing taskfiles

Start with one file. As groups of tasks grow, split them by responsibility
using imports and namespaces. Keep the main workflows in `tasks.alors`
and preserve existing command names when moving tasks.
