use veloasm::prelude::*;
use veloasm::velo_ast::{Expr, Node, SignalDecl, View};
use veloasm::vhtml;
use wasm_bindgen::prelude::*;

fn shared_view() -> View {
    let root: Node = vhtml! {
        schema { count }

        div {
            h1 { "Shared AST (vhtml!)" }
            p { "clicks: " ${ Expr::signal("count") } }
            button on:click={ add("count", 1.0) } { "+1" }
        }
    };
    View::new("mini-ast", root).with_signal(SignalDecl::count("count", 0.0))
}

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();

    let view = shared_view();
    let html = veloasm::velo_ast::html::render(&view);
    let live = veloasm::ast::mount(&view);

    mount(view! {
        <div>
            <h2>"Same View, rendered twice"</h2>
            <pre>{ html }</pre>
            <p>"Live:"</p>
            { live }
        </div>
    });
}
