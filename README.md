# veloasm

Fine-grained reactive SPA framework for Rust → WebAssembly. No virtual DOM — signals update the real DOM surgically.

Docs: [digiator42.github.io/Veloasm](https://digiator42.github.io/Veloasm/)

## Install

```sh
cargo install veloasm-cli
veloasm new my-app && cd my-app
veloasm dev      # http://localhost:8080
veloasm build    # dist/
```

Add `veloasm = "0.1"` to `Cargo.toml`.

## Taste

```rust
use veloasm::prelude::*;

let count = signal!(0);
view! {
    <div>
        <h2>{ count }</h2>
        <button on:click={ () => count.update(|c| *c += 1) }>"Increment"</button>
    </div>
}
```

## Start here: a full app in PyJSX

`examples/pyjsx-tasks` is written entirely in Python/JSX and delivered as a real veloasm WASM bundle:

```sh
python -m pip install -e integrations/pyjsx
python examples/pyjsx-tasks/run.py    # builds dist/ and serves on http://127.0.0.1:8088
```

`app.px` → `velo_ast::View` JSON → `veloasm::ast::mount` in WASM. No Python runtime ships to the browser.

## Minimal examples (one feature each)

`cd examples/<name> && trunk serve`:

| Example | Feature |
|---|---|
| `mini-signals` | signals, memo, batch |
| `mini-components` | `#[component]` props + children |
| `mini-routing` | `#[route]`, `<Link>`, `<Router>` |
| `mini-context` | provide / consume context |
| `mini-suspense` | `create_resource` + `<Suspense>` |
| `mini-keyed` | `SignalVec` + keyed `for` |
| `mini-ast` | `vhtml!` (Maud-like) → shared AST, SSR + live mount |
| `mini-mview` | `mview!` (Maud-like native DOM) |

Larger demos: `counter-spa`, `todo-app`, `velocity`, `blog`, `tic-tac-toe`, `ast-dashboard`.

## Layout

- `crates/velo` — runtime: reactivity, DOM, router, fetch.
- `crates/macro` — `view!`, `#[component]`, `vhtml!`, `mview!`, route macros.
- `crates/ast` — serializable `velo_ast::View`: build once, render as HTML or mount live.
- `crates/velo-cli` — `veloasm new` / `dev` / `build` (wraps Trunk).
- `integrations/pyjsx` — build-time Python/PyJSX → `velo_ast::View` JSON bridge.

Maud works two ways: `vhtml!` lowers Maud's syntax to the shared AST; `parse_html` recovers a tree from real Maud output. See [shared AST docs](docs/src/shared-ast/overview.md) and [PyJSX docs](docs/src/shared-ast/python-pyjsx.md).

## Status

Targets `wasm32-unknown-unknown`; `make check` runs the WASM check and host tests.
