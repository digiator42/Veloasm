use veloasm::prelude::*;

pub fn section_head(title: &'static str, sub: &'static str) -> DomNode {
    view! {
        <div class="section-head">
            <div><h2>{ title }</h2><p>{ sub }</p></div>
        </div>
    }
}

pub fn bar(label: String, value: u32) -> DomNode {
    let width = format!("{}%", value.min(100));
    let text = format!("{} %", value);
    view! {
        <div class="bar-row">
            <div class="bar-label"><span>{ label }</span><span>{ text }</span></div>
            <div class="bar"><div class="bar-fill" style:width={ width }></div></div>
        </div>
    }
}
