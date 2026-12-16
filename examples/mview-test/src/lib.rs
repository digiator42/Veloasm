//! Quick test for `mview!` macro

use veloasm::{mview, signal, DomNode};

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_basic_element() {
    let _: DomNode = mview! {
        div {
            h2 { "Hello mview!" }
            p { "This works!" }
        }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_click_event() {
    let count = signal!(0u32);
    let _: DomNode = mview! {
        button @click={ move |_| count.set(count.get() + 1) } { "+" }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_with_id_and_class() {
    let _: DomNode = mview! {
        div id="main" class="container" {
            span { "content" }
        }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_maud_class_shorthand() {
    let _: DomNode = mview! {
        div.container {
            p { "has container class" }
        }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_reactive_signal() {
    let count = signal!(0u32);
    let _: DomNode = mview! {
        div {
            p { "Count: " { count } }
            button @click={ move |_| count.set(count.get() + 1) } { "+" }
        }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_signal_pipe_sugar() {
    let active = signal!(true);
    let _: DomNode = mview! {
        div class:active={ move || if active.get() { "active".to_string() } else { String::new() } } { "toggles" }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_event_shorthand() {
    let count = signal!(0u32);
    let _: DomNode = mview! {
        button @click={ move |_| count.set(count.get() + 1) } { "+" }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_control_flow_if() {
    let flag = signal!(true);
    let _: DomNode = mview! {
        div {
            @if flag.get() { p { "on" } } @else { p { "off" } }
        }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_inline_if_string() {
    let flag = signal!(true);
    let _: DomNode = mview! {
        div {
            @if flag.get() { "on" } @else { "off" }
        }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_inline_if_else_if() {
    let value = signal!(2);
    let _: DomNode = mview! {
        div {
            @if value.get() > 1 { "high" } @else if value.get() > 0 { "medium" } @else { "low" }
        }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_style_attribute() {
    let height = signal!(50);
    let _: DomNode = mview! {
        div style:height={ move || format!("{}%", height.get()) } { "test" }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_style_multiple() {
    let color = signal!("red");
    let _: DomNode = mview! {
        div style:background={ move || color.get().to_string() } style:color={ move || "white".to_string() } { "test" }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_for_loop() {
    let items = signal!(vec!["a", "b", "c"]);
    let _: DomNode = mview! {
        ul {
            @for item in items.get() {
                li { item }
            }
        }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_let_binding_ignored() {
    // TODO: Fix @let binding parsing
    // let _: DomNode = mview! {
    //     @let greeting = "Hello";
    //     p { greeting }
    // };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_component_usage() {
    #[veloasm::component]
    fn Card(title: String, active: bool, children: Option<DomNode>) -> DomNode {
        mview! {
            div class={ move || if active { "active".to_string() } else { String::new() } } {
                h3 { title }
            }
        }
    }

    let _: DomNode = mview! {
        Card { title={ "Test".to_string() }, active=true } { p { "body" } }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_nested_elements() {
    let _: DomNode = mview! {
        div.container {
            header { "Header" }
            main {
                section { "Content" }
            }
            footer { "Footer" }
        }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_multiple_roots() {
    let _: DomNode = mview! {
        <>
            div { "first" }
            div { "second" }
        </>
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_class_toggle() {
    let active = signal!(true);
    let _: DomNode = mview! {
        div class:active={ move || if active.get() { "active".to_string() } else { String::new() } } { "toggles" }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_on_event() {
    let count = signal!(0u32);
    let _: DomNode = mview! {
        button on:click={ move |_| count.set(count.get() + 1) } { "+" }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_text_interpolation() {
    let name = signal!("World");
    let _: DomNode = mview! {
        p { "Hello, " { name } "!" }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_fragment() {
    let _: DomNode = mview! {
        <>
            div { "first" }
            div { "second" }
        </>
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_show_component() {
    let flag = signal!(true);
    let _: DomNode = mview! {
        Show { when={ flag.get() }, fallback={ veloasm::DomNode::text("hidden") } } {
            p { "Content is visible!" }
        }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_suspense_component() {
    let loading = signal!(false);
    let _: DomNode = mview! {
        Suspense { loading={ loading.get() }, fallback={ veloasm::DomNode::text("loading...") } } {
            p { "Content loaded!" }
        }
    };
}

#[cfg(target_arch = "wasm32")]
#[test]
fn mview_show_with_closure() {
    let flag = signal!(true);
    let _: DomNode = mview! {
        Show { when={ move || flag.get() }, fallback={ veloasm::DomNode::text("off") } } {
            p { "on" }
        }
    };
}
