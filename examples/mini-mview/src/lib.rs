use veloasm::{mview, signal, DomNode};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();

    let count = signal!(0);
    let flag = signal!(false);

    let app: DomNode = mview! {
        div {
            h1 { "mview! (Maud-like)" }
            p { "count: " { count } }
            button @click={ move |_| count.set(count.get() + 1) } { "+1" }
            button @click={ move |_| flag.set(!flag.get()) } { "toggle" }
            @if flag.get() { p { "flag is on" } } @else { p { "flag is off" } }
            ul {
                @for item in ["a", "b"] {
                    li { item }
                }
            }
        }
    };

    veloasm::mount(app);
}
