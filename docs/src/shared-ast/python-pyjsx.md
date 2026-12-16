# Authoring Views with Python & PyJSX

The shared AST is deliberately language-neutral: anything that can produce the
`View` wire format can author a Veloasm view. `integrations/pyjsx` is a
build-time bridge for teams that prefer Python. It compiles `.px` (or
`# coding: jsx` Python) into `velo_ast::View` JSON; **no Python runtime is
shipped to the browser**.

```text
app.px (Python + JSX)
        │  PyJSX transpile
        ▼
jsx("button", {...}, [...]) calls
        │  velo_pyjsx.build_file
        ▼
View JSON  ──►  velo_ast::View::from_json
                ├─ html::render  (first paint)
                └─ mount         (reactive WASM client)
```

## Install and run

From the repository root:

```sh
python -m pip install -e integrations/pyjsx
```

The example directory has a minimal `hello.px` and a fuller `app.px`. Build
both, validate them, and open an SSR preview with one command:

```sh
python integrations/pyjsx/example/run.py --open
```

Or build and check one view manually:

```sh
python -m velo_pyjsx build integrations/pyjsx/example/app.px \
    --pretty --check -o app.view.json

cargo run -p velo_ast --features serde --example pyjsx_check -- app.view.json
```

`pyjsx_check` deserializes the JSON with `View::from_json`, rejects undeclared
signals/handlers, rejects non-portable nodes, and prints the SSR HTML. See
`integrations/pyjsx/example/README.md` for the browser mounting snippet.

## A minimal view

```python
# coding: jsx
from velo_pyjsx import jsx, add, fmt, signal

count = signal("count", 0)

def App():
    return (
        <button on:click={add(count)}>
            {fmt("clicked ", count, " times")}
        </button>
    )
```

```sh
python -m velo_pyjsx build app.px --pretty -o app.view.json
```

**Import `jsx` from `velo_pyjsx`, not `pyjsx`.** PyJSX resolves `jsx` from the
module globals. The upstream `jsx` renders HTML strings; this one returns AST
nodes. `build_file` injects the correct `jsx` into the entry module as a
convenience, but imported `.px` modules should import it explicitly.

`build_file("app.px")` calls `App` when it is callable, so an entry point must
accept zero arguments and return a node.

## Mapping JSX to the AST

| JSX / Python | `velo_ast` |
|---|---|
| `<div class="card">` | `Node::Element` + `AttrValue::Static` |
| `{expr}` | `Node::Text` |
| `<>...</>` | `Node::Fragment` |
| `on:click={add(count)}` | `EventBinding` + `EventOp::Update` |
| `class:active={flag}` | `AttrValue::ClassToggle` |
| `style={{"color": c}}` | `AttrValue::Bound` (`Expr::Format`) |
| `bind:value={sig}` | `AttrValue::BindValue` |
| `bind:checked={sig}` | `AttrValue::BindChecked` |
| `ref="name"` | `AttrValue::Ref` |
| `disabled={flag}` | `AttrValue::Boolean` |
| `<Show when={...} fallback={...}>` | `Node::Show` |
| `<For each={...} key={...}>` | `Node::Each` |
| `component_ref("Name")` | `Node::Component` |
| `raw("<b>x</b>")` | `Node::Raw` (server-only) |

`className`, `htmlFor`, and camel-cased event names (`onClick`) are accepted.

## Signals and expressions

`signal("count", 0)` declares a signal and returns an `Expr`. Operators build
AST expressions rather than evaluating at build time:

```python
total = signal("total", 0)
rows = signal("rows", [])
visible = signal("visible", True)

# Expr::Arith, Expr::Cmp, Expr::And, ...
total + 1
total > 0
visible & (total > 0)
~visible

# reads
payload("user")["name"]          # Expr::Payload + Member
signal_at("rows", "items", 0)    # Expr::Signal with a path
```

A reactive `Expr` has no build-time truth value. Python `if`, `and`, `or`, and
f-strings cannot use one - they raise a clear `VeloError`. Use:

- `<Show when={expr} fallback={...}>` for nodes
- `cond(test, then, otherwise)` for a value
- `and_(...)`, `or_(...)`, `not_(...)` for boolean expressions
- `fmt(...)` for interpolation

```python
from velo_pyjsx import Show, cond, fmt, signal

count = signal("count", 0)

def App():
    return (
        <Show when={count > 0} fallback={<p>nothing yet</p>}>
            <p>{fmt(count, " item", cond(count == 1, "", "s"))}</p>
        </Show>
    )
```

Signals are auto-declared from reads, but seed them explicitly when the first
paint must show real data: `signal("rows", [...])`.

## Events and server handlers

Event helpers return `EventOp`s. A list is an ordered `EventAction`:

```python
from velo_pyjsx import add, clear, remote, set_value, signal

count = signal("count", 0)
draft = signal("draft", "")
rows = signal("rows", [])

save = remote(
    "save",
    "/api/items",
    method="POST",
    writes="rows",
    body={"name": draft},
)

def App():
    return (
        <div>
            <button on:click={add(count)}>+</button>
            <button on:click={[set_value(count, 0), clear(rows)]}>reset</button>
            <button on:click={save}>save</button>
        </div>
    )
```

Available helpers: `add`, `sub`, `toggle`, `set_value`, `push`, `clear`,
`call`, `navigate`, `debounce`, `allow_default`; `target()`, `target_text()`,
and `response()` read DOM/server values. `handler("name")` references a
client-local handler.

`EventValue` helpers:

```python
set_value(name, target())       # signal = event.target.value
set_value(name, target("checked"))
push(rows, response())          # append the last server response
```

## Components

A Python function used as a tag is **inlined at build time**:

```python
from velo_pyjsx import fmt, jsx, payload

def Card(title, children):
    return <section class="card"><h3>{title}</h3>{children}</section>

def App():
    return <Card title={fmt("Hello ", payload("user")["name"])}><p>body</p></Card>
```

`children` arrives as a list. If a component must be resolved by the Rust/WASM
client instead, use `component_ref`:

```python
from velo_pyjsx import component_ref

Counter = component_ref("Counter")

def App():
    return <Counter start={signal("count", 0)} />
```

`component_ref` emits `Node::Component`; the client must have registered the
same component name.

## Static payload

`set_payload` adds non-reactive data; `payload(key)` reads it:

```python
from velo_pyjsx import payload, set_payload

set_payload("user", {"name": "Ada", "roles": ["admin"]})

def App():
    return <h1>{payload("user")["name"]}</h1>
```

`--payload user='{"name":"Ada"}'` adds or overrides a key from the CLI.

## Behaviour and limits

- **Whitespace:** PyJSX strips whitespace at line boundaries, so
  `Hello {name}` renders `Hello` and `name` with no space. Use
  `fmt("Hello ", name)` or a literal `{" "}`.
- **No Python runtime:** conditionals, loops, comprehensions, and `try` run at
  build time only. Reactive control flow is `<Show>` and `<For>`.
- **`raw` is server-only:** `Node::Raw` makes the view non-portable;
  `--check`/`--strict` and `pyjsx_check` report it.
- **Entry functions** must be zero-argument and return a node; use
  `build_view(name, root)` if you already have a root value.
- **`Node::If` is not emitted:** static Python branches are resolved by Python
  itself; reactive branches use `<Show>`.

## Embedding the build

Instead of the CLI:

```python
from velo_pyjsx import build_file, to_json

view = build_file("app.px", entry="App", name="dashboard")
open("view.json", "w").write(to_json(view, pretty=True))
```

Or build a root directly:

```python
from velo_pyjsx import build_view, jsx, to_json

def App():
    return <p>hello</p>

print(to_json(build_view("hello", App())))
```

The Python package lives at `integrations/pyjsx`; its tests run with
`python -m pytest` from that directory.
