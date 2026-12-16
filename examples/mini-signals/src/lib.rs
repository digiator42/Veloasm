use veloasm::prelude::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();

    let count = signal!(0);
    let doubled = create_memo(move || count.get() * 2);

    mount(view! {
        <div>
            <h1>"Signals"</h1>
            <p>"count = " { count } " · doubled = " { doubled }</p>
            <button on:click={ move |_| count.set(count.get() + 1) }>"+1"</button>
            <button on:click={ move |_| batch(|| count.set(0)) }>"reset"</button>
        </div>
    });
}
