use veloasm::prelude::*;
use wasm_bindgen::prelude::*;

#[route("/")]
fn home() -> DomNode {
    view! { <div>"Home"</div> }
}

#[route("/about")]
fn about() -> DomNode {
    view! { <div>"About · id = " { AppRouter::param("id").unwrap_or_default() }</div> }
}

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();

    mount(view! {
        <div>
            <h1>"Routing"</h1>
            <nav>
                <Link to="/" label="Home" />
                <Link to="/about?id=7" label="About" />
            </nav>
            <Router routes={ collected_routes() } />
        </div>
    });
}
