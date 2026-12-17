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

## Syntax

```rust
use veloasm::prelude::*;

let count = signal!(0);                             // Copy handle: get / set / update
let doubled = create_memo(move || count.get() * 2);

mount(view! {
    <div class="counter" class:hot={ count.get() > 0 }>
        <h2>{ count }</h2>                          // reactive text node
        <p>"doubled = " { doubled }</p>
        <button on:click={ move |_| count.set(count.get() + 1) }>
            "+1"
        </button>
        <Show when={ count.get() > 0 } fallback={ view! { <em>"zero"</em> } }>
            <span>"positive"</span>
        </Show>
    </div>
});
```

## Features

| Area | API |
|---|---|
| Reactivity | `signal!`, `create_memo`, `effect!`, `batch` |
| Views | `view!`, `#[component]`, `<Show>`, keyed `for`, `class:` / `style:`, `bind:value`, `on:` |
| State | `provide_context` / `use_context`, `SignalVec` |
| Routing | `#[route]`, `<Link>`, `<Router>`, `app!` file routes |
| Async | `create_resource`, `<Suspense>`, `fetch_json` |
| Maud-like | `vhtml!` → shared `velo_ast::View` (SSR + live mount); `mview!` → native DOM |

## Minimal examples

One feature per crate; `cd examples/<name> && trunk serve`:

| Example | Feature |
|---|---|
| `mini-signals` | signals, memo, batch |
| `mini-components` | `#[component]` props + children |
| `mini-routing` | `#[route]`, `<Link>`, `<Router>` |
| `mini-context` | provide / consume context |
| `mini-suspense` | `create_resource` + `<Suspense>` |
| `mini-keyed` | `SignalVec` + keyed `for` |
| `mini-ast` | `vhtml!` → shared AST, SSR + live mount |
| `mini-mview` | `mview!` (Maud-like native DOM) |

Larger demos: `counter-spa`, `todo-app`, `velocity`, `blog`, `tic-tac-toe`, `ast-dashboard`.

## Layout

- `crates/velo` — runtime: reactivity, DOM, router, fetch.
- `crates/macro` — `view!`, `#[component]`, `vhtml!`, `mview!`, route macros.
- `crates/ast` — serializable `velo_ast::View`: build once, render as HTML or mount live.
- `crates/velo-cli` — `veloasm new` / `dev` / `build` (wraps Trunk).

Maud works two ways: `vhtml!` lowers Maud's syntax to the shared AST; `parse_html` recovers a tree from real Maud output. See [shared AST docs](docs/src/shared-ast/overview.md).

## Status

Targets `wasm32-unknown-unknown`; `make check` runs the WASM check and host tests.
