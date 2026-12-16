# velo-pyjsx

Build-time bridge from [PyJSX](https://pypi.org/project/python-jsx/) to the
Veloasm shared AST. Python authors a view; the build emits `velo_ast::View`
JSON; Rust renders it to HTML and mounts the same tree in WASM. No Python
runtime ships to the browser.

```sh
python -m pip install -e integrations/pyjsx
python -m velo_pyjsx build integrations/pyjsx/example/app.px --pretty -o app.view.json
cargo run -p velo_ast --features serde --example pyjsx_check -- app.view.json
```

For a runnable two-view example with a static preview and browser mounting
instructions, run `python integrations/pyjsx/example/run.py --open` or read
[`example/README.md`](example/README.md).

For a complete app authored in PyJSX and **delivered as a veloasm WASM bundle**
(`index.html` + `*.wasm` + `view.json`), see [`examples/pyjsx-tasks`](../../examples/pyjsx-tasks).
Build and serve it with `python examples/pyjsx-tasks/run.py`.

`app.px`:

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

Important: import `jsx` from `velo_pyjsx`, **not** from `pyjsx`. PyJSX resolves
`jsx` from the module globals; the PyJSX version returns HTML strings, this one
returns AST nodes. `build_file` injects the right `jsx` into the entry module,
but imported `.px` modules must import it themselves.

## CLI

```text
python -m velo_pyjsx build SOURCE
    --entry App
    --name VIEW_NAME
    -o OUT.json
    --payload KEY=JSON
    --pretty
    --check
    --strict
```

`--check` prints signal/handler counts and portability warnings to stderr.
`--strict` turns those warnings into a non-zero exit.

## Mapping

| Python / JSX | AST |
|---|---|
| `<div class="x">` | `Node::Element` + static `Attr` |
| `{expr}` | `Node::Text` |
| `<>...</>` | `Node::Fragment` |
| `on:click={add(count)}` | `EventBinding` with `EventOp::Update` |
| `class:active={flag}` | `AttrValue::ClassToggle` |
| `style={{"color": c}}` | `AttrValue::Bound` (`Format`) or static |
| `bind:value={sig}` | `AttrValue::BindValue` |
| `bind:checked={sig}` | `AttrValue::BindChecked` |
| `ref="name"` | `AttrValue::Ref` |
| `disabled={flag}` | `AttrValue::Boolean` |
| `<Show when={...} fallback={...}>` | `Node::Show` |
| `<For each={...} key={...}>` | `Node::Each` |
| `component_ref("Name")` | `Node::Component` |
| `raw("<b>x</b>")` | `Node::Raw` (server-only) |

`className` / `htmlFor` / `onClick` aliases are accepted.

## Reactive expressions

`signal("count", 0)` returns an `Expr`. Python operators build AST expressions:
`+ - * / %`, comparisons, `~` / `.not_()`, `&` / `.and_()`, `|` / `.or_()`,
`.field("x")` / `["x"]`, `.at(i)`, `.coalesce(...)`, `.fmt(...)`.

Because a reactive `Expr` has no build-time truth value, Python `if` and `and`
cannot use one. Use `<Show>`, `cond(test, then, otherwise)`, `and_`, `or_`, or
`not_`.

Event helpers: `add`, `sub`, `toggle`, `set_value`, `push`, `clear`, `call`,
`navigate`, `debounce`, `allow_default`; `target()`, `target_text()` and
`response()` read DOM/server values. `remote(...)` declares a server-backed
handler. `set_payload(key, value)` adds non-reactive data for `payload(key)`.

## Behaviour and limits

- **Whitespace:** PyJSX strips whitespace at line boundaries. `Hello {name}`
  becomes `Hello` + `name` with no space. Use `fmt("Hello ", name)` or a
  literal `{" "}`.
- **Components:** Python components (plain functions called as JSX tags) are
  inlined at build time. `component_ref("Name")` emits a client-registered
  component placeholder instead.
- **Entry point:** `build_file` calls `entry()` if it is callable, so it must
  accept zero arguments and return a node.
- **`raw`:** `Node::Raw` is not portable; `--check` reports it and
  `pyjsx_check` fails on it.
- **Payload seeds:** signals are auto-declared from reads. Give them an explicit
  seed (`signal("rows", [])`) when the first render matters.

## Tests

```sh
python -m pip install -e '.[test]'
python -m pytest
```
