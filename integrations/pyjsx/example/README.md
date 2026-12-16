# PyJSX example

Two views you can build in seconds:

- `hello.px` — the smallest useful view: one signal and one event.
- `app.px` — a small reading list that exercises payload, bindings, events,
  `Show`, `For`, a Python component, `ref`, a class toggle, and a remote
  handler.

## Run it

From the repository root:

```sh
python -m pip install -e integrations/pyjsx
python integrations/pyjsx/example/run.py --open
```

`run.py` builds both views, validates them with the Rust AST, writes a static
SSR preview for each, and opens the example's `build/app.html`.

Useful flags:

```sh
python integrations/pyjsx/example/run.py             # build + validate, no browser
python integrations/pyjsx/example/run.py --no-cargo  # build JSON only
python integrations/pyjsx/example/run.py --python .venv/Scripts/python.exe
```

## Manual commands

Build one view:

```sh
python -m velo_pyjsx build integrations/pyjsx/example/app.px \
    --pretty --check -o integrations/pyjsx/example/build/app.view.json
```

Validate the wire format and print SSR markup:

```sh
cargo run -q -p velo_ast --features serde --example pyjsx_check -- \
    integrations/pyjsx/example/build/app.view.json
```

Expected summary:

```text
view app v1: 4 signals, 1 handlers, 1 payload keys
--- html ---
<main class="library">...
```

`pyjsx_check` fails if the JSON does not deserialize, a signal or handler is
used without being declared, or the view is not portable (for example it
contains `raw(...)` markup). Add `--html` to print only the markup, which is
what `run.py` uses for its preview pages.

## Mount it in a Velo app

The build output is a normal `view.json`. Put it in the static directory your
Trunk app copies to the site root:

```sh
python -m velo_pyjsx build integrations/pyjsx/example/app.px --check \
    -o my-app/public/view.json
```

```html
<!-- my-app/index.html -->
<link data-trunk rel="copy-file" href="public/view.json" />
```

```toml
# my-app/Cargo.toml
[dependencies]
veloasm = { path = "../../crates/velo", features = ["json"] }
wasm-bindgen = "0.2"
wasm-bindgen-futures = "0.4"
```

```rust
// my-app/src/lib.rs
use wasm_bindgen::prelude::*;
use veloasm::velo_ast::View;

#[wasm_bindgen(start)]
pub fn start() {
    wasm_bindgen_futures::spawn_local(async {
        let view = veloasm::fetch_json::<View>("/view.json")
            .await
            .expect("valid view.json");
        veloasm::mount(veloasm::ast::mount(&view));
    });
}
```

Then:

```sh
cd my-app
trunk serve --open
```

`veloasm::ast::mount` wires the declared signals, bindings, and events. Use
`Runtime::new` + `Runtime::on` first if you need to register a client-local
handler, or `Runtime::component` for a client-registered `component_ref(...)`.
See `examples/ast-dashboard` for a complete browser client and
`docs/src/shared-ast/overview.md` for the mounting APIs.

## What `app.px` demonstrates

| Source | AST |
|---|---|
| `payload("library")["name"]` | `Expr::Payload` + `Member` |
| `<input bind:value={title}>` | `AttrValue::BindValue` |
| `class:filled={title != ""}` | `AttrValue::ClassToggle` |
| `disabled={title == ""}` | `AttrValue::Boolean` |
| `on:click={push(books, {...})}` | `EventOp::Push` |
| `<Show when={...} fallback={...}>` | `Node::Show` |
| `<For each={books} key={...}>` | `Node::Each` |
| `<Book ... />` | Python component, inlined at build time |
| `ref="title-input"` | `AttrValue::Ref` |
| `remote("save", "/api/books", ...)` | `HandlerRef` + `ServerRoute` |

## Notes

- Import `jsx` from `velo_pyjsx`, not from `pyjsx`. Imported `.px` modules must
  import it themselves; the entry module gets it injected.
- PyJSX strips whitespace at line boundaries. Use `fmt("Hello ", name)` when
  the space matters, as `app.px` does.
- `remote(...)` only *declares* the server route. The Rust check does not call
  it, and the static preview does not wire events; both need the WASM client.
- `run.py` writes everything to `example/build/`, which is git-ignored.

## Files

```text
hello.px        smallest view
app.px          reading-list view
run.py          build both, validate, write previews
build/          generated JSON and HTML (git-ignored)
```
