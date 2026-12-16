use veloasm::prelude::*;
use wasm_bindgen::prelude::*;

#[derive(Clone)]
struct Item {
    id: u32,
    label: String,
}

#[allow(non_snake_case)]
#[component]
fn Row(label: String) {
    view! { <li>{ label }</li> }
}

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();

    let items = SignalVec::new(vec![
        Item { id: 1, label: "Ada".into() },
        Item { id: 2, label: "Linus".into() },
    ]);
    let next = std::cell::Cell::new(3u32);

    mount(view! {
        <div>
            <h1>"Keyed list"</h1>
            <button on:click={ move |_| {
                let id = next.get();
                next.set(id + 1);
                items.push(Item { id, label: "New".into() });
            } }>"Add"</button>
            <button on:click={ move |_| { items.remove(0); } }>"Remove first"</button>
            <ul>
                { for item in items key = |i: &Item| i.id {
                    <Row label={ item.label.clone() } />
                } }
            </ul>
        </div>
    });
}
