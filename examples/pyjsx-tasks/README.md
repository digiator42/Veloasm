# PyJSX Tasks — a veloasm app authored in Python/JSX

A complete, runnable example whose entire view is written in PyJSX and
delivered as a real veloasm WASM bundle (`dist/`). No handwritten Rust and no
Python runtime in the browser.

## Pipeline

```
app.px  ── velo_pyjsx ──▶  view.json (velo_ast::View)
                              │
                              ├─ Rust SSR:  cargo run -p velo_ast --example pyjsx_check
                              └─ WASM:      veloasm build app.px ──▶ dist/
                                              (index.html + *.wasm + view.json)
```

The same JSON is rendered to HTML by `velo_ast` and mounted as live DOM by
`veloasm::ast::mount` in the generated cdylib. Signals, events, keyed lists,
`<Show>`, two-way input binding, class toggles and static payload all work in
the browser.

## Run

```sh
# once, from the repository root
python -m pip install -e integrations/pyjsx

# build the WASM bundle and serve it on http://127.0.0.1:8088
python examples/pyjsx-tasks/run.py

# or build only (dist/ lands under target/veloasm-python/pyjsx-tasks/)
python examples/pyjsx-tasks/run.py --no-serve
```

Equivalent manual commands:

```sh
python -m velo_pyjsx build examples/pyjsx-tasks/app.px --pretty --check -o view.json
cargo run -p veloasm-cli -- build examples/pyjsx-tasks/app.px \
    --out target/veloasm-python/pyjsx-tasks
python -m http.server 8088 --directory target/veloasm-python/pyjsx-tasks/dist
```

Requires Python 3.10+, Rust/wasm32 target, trunk, and `velo-pyjsx`.

## What it shows

- `signal(...)` declarations auto-discovered from reads and writes
- `on:click` with multi-op actions (`push` + `add` + `set_value`)
- `fmt(...)`, `class:hot`, `disabled`, `bind:value`, `ref`
- `<Show>` with a reactive `fallback`, `<For>` with a keyed body
- `payload(...)` static data injected at build time with `set_payload`
