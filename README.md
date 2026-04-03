# ObserveClaw

**Agent harness that allows ultimate observability and runtime customisation. Built entirely in Rust.**

ObserveClaw is an agent harness for people who do not want a black-box runtime.

It is built around a simple idea:

**running an agent is not enough — you need to observe what it is doing, intercept how it behaves, and customise the runtime without rewriting the whole system.**

## Why ObserveClaw exists

Most agent runtimes are built to be used.

ObserveClaw is built to be **operated**.

That means the runtime is not treated like a sealed product. It is treated like something you can shape:

- inspect
- intercept
- constrain
- extend
- instrument

The point is not just to make agents run.

The point is to make agent execution **legible and controllable**.

## What ObserveClaw gives you

ObserveClaw gives you a runtime with:

- **hooks** for intercepting lifecycle events
- **plugins** for extending behaviour
- **telemetry** for runtime visibility
- **tools** for shell, file, web, task, cron, hook, and team operations
- **a terminal UI** for interactive use

## Hooks

Hooks are a first-class runtime surface in ObserveClaw.

The harness supports lifecycle events you can attach behaviour to, and currently supports **4 hook types**:

- `command`
- `prompt`
- `http`
- `agent`

That means the runtime can react in structured ways when important things happen.

In practice, hooks can:

- run shell commands
- call external HTTP endpoints
- ask the model to validate a condition
- perform deeper agent-style validation
- block execution when a check fails

This is what makes ObserveClaw useful as a harness instead of just a shell around a model.

## Plugin examples

ObserveClaw plugins can attach hooks to runtime events and change behaviour without forking the harness.

### 1. Slack alert plugin

Send an alert whenever a tool fails.

```json
{
  "name": "slack-alerts",
  "version": "0.1.0",
  "description": "Notify Slack when important runtime failures happen"
}
```

```json
{
  "tool_error": [
    {
      "type": "http",
      "url": "https://hooks.slack.com/services/XXX/YYY/ZZZ",
      "timeout_seconds": 10,
      "block_on_failure": false
    }
  ]
}
```

Use case:
- notify a team channel when a tool crashes
- keep visibility without stopping the agent

### 2. Dangerous command guard

Block risky shell commands before they run.

```json
{
  "pre_command": [
    {
      "type": "command",
      "command": "echo \"$OPENHARNESS_HOOK_PAYLOAD\" | grep -E '(rm -rf|shutdown|mkfs|dd if=)' && exit 1 || exit 0",
      "timeout_seconds": 5,
      "block_on_failure": true
    }
  ]
}
```

Use case:
- stop destructive commands
- add a lightweight policy guard without rewriting the runtime

### 3. Model-based policy check

Ask the model to evaluate whether a tool action looks suspicious.

```json
{
  "pre_tool_use": [
    {
      "type": "prompt",
      "prompt": "You are a runtime safety validator. Decide whether this tool call is safe. If it is normal, return ok=true. If it looks risky, destructive, or unrelated to the user intent, return ok=false with a reason. Payload: {{payload}}",
      "timeout_seconds": 15,
      "block_on_failure": true
    }
  ]
}
```

Use case:
- add semantic validation before a tool runs
- catch suspicious behaviour that simple string matching would miss

These examples show the point of ObserveClaw:

- **command hooks** let you enforce runtime rules with shell logic
- **http hooks** let you export runtime events to outside systems
- **prompt / agent hooks** let you add model-based runtime validation

## Observability

ObserveClaw is built for runtime visibility.

The runtime supports:

- local tracing
- OTLP-based telemetry export

The important thing is not just that telemetry exists.

The important thing is that the runtime is designed to emit useful signals instead of disappearing into opaque execution. If something meaningful happens inside the harness, you should be able to trace it, inspect it, and reason about it.

## Built-in tools

ObserveClaw ships with built-in tools for areas like:

- shell execution
- file operations
- search and web access
- skills and messaging
- config and todos
- cron
- tasks
- teams
- hooks
- LSP

This makes the harness more than a prompt loop.
It gives the runtime real operational surfaces to work with.

## Plugins

ObserveClaw supports plugin loading from both:

- user plugin directories
- project plugin directories

The plugin model supports two forms:

- **native plugins** via `.so`, `.dll`, or `.dylib`
- **static plugins** via manifest / JSON-based loading

Plugins can contribute things like:

- hooks
- skills
- MCP server definitions

That means extension is built into the runtime model rather than added later as an afterthought.

## Philosophy

ObserveClaw is for people who want to shape runtime behaviour deliberately.

Not just:
- “call the model”
- “run the tools”
- “hope the runtime does the right thing”

But:
- observe the runtime
- intercept decisions
- inject custom logic
- enforce boundaries
- make behaviour inspectable

## In one sentence

ObserveClaw is a Rust-built agent harness for people who want deep runtime observability and customisation without turning the runtime into a black box.
