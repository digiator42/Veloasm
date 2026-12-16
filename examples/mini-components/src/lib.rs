use veloasm::prelude::*;
use wasm_bindgen::prelude::*;

#[allow(non_snake_case)]
#[component]
fn Card(title: String, children: Vec<DomNode>) {
    view! {
        <div class="card">
            <h3>{ title }</h3>
            <div>{ children }</div>
        </div>
    }
}

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();

    mount(view! {
        <div>
            <h1>"Components"</h1>
            <Card title={ "First".to_string() }>"Hello from a child"</Card>
            <Card title={ "Second".to_string() }><em>"Another child"</em></Card>
        </div>
    });
}
