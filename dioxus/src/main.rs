use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

#[path = "../../shared/browser_slides.rs"]
mod browser_slides;
#[path = "../../shared/contact.rs"]
mod contact;
#[path = "../../shared/slides.rs"]
mod slides;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Title { "Dioxus | Rust Web Lab" }
        style { {include_str!("../../shared/style.css")} }
        main {
            p { class: "eyebrow", "Rust Web Lab" }
            h1 { "Dioxus" }
            div { class: "grid", ContactForm {}, Slideshow {} }
        }
    }
}

#[component]
fn ContactForm() -> Element {
    let mut status = use_signal(String::new);

    rsx! {
        section {
            h2 { "Contact" }
            form {
                onsubmit: move |event| {
                    event.prevent_default();
                    let values = event.values();
                    status.set(contact::receipt(
                        text_field(&values, "name"),
                        text_field(&values, "email"),
                        text_field(&values, "message"),
                    ));
                },
                label { "Name" input { name: "name", required: true } }
                label { "Email" input { name: "email", r#type: "email", required: true } }
                label { "Message" textarea { name: "message", rows: "4", required: true } }
                button { r#type: "submit", "Send message" }
            }
            p { class: "status", role: "status", "{status}" }
        }
    }
}

fn text_field<'a>(values: &'a [(String, FormValue)], name: &str) -> &'a str {
    values
        .iter()
        .find_map(|(key, value)| match value {
            FormValue::Text(text) if key == name => Some(text.as_str()),
            _ => None,
        })
        .unwrap_or_default()
}

#[component]
fn Slideshow() -> Element {
    let mut selected = use_signal(|| 0usize);
    let mut playing = use_signal(|| !browser_slides::prefers_reduced_motion());

    use_future(move || async move {
        loop {
            TimeoutFuture::new(browser_slides::SLIDE_INTERVAL_MS).await;
            if *playing.peek() {
                selected.with_mut(|index| *index = (*index + 1) % slides::SLIDES.len());
            }
        }
    });

    let index = selected();
    let last_slide = slides::LAST_SLIDE;
    rsx! {
        section {
            h2 { "Landscape slideshow" }
            div { class: "viewport",
                div { class: "track", style: browser_slides::track_style(index),
                    for (position, (alt, svg)) in slides::SLIDES.into_iter().enumerate() {
                        img {
                            key: "{position}",
                            alt,
                            src: slides::slide_url(svg),
                            aria_hidden: (position != index).to_string(),
                        }
                    }
                }
            }
            label { r#for: "slide", "Choose image" }
            input {
                id: "slide", r#type: "range", min: "0", max: "{last_slide}", value: "{index}",
                oninput: move |event| {
                    if let Ok(value) = event.value().parse() {
                        playing.set(false);
                        selected.set(value);
                    }
                }
            }
            button {
                r#type: "button",
                onclick: move |_| playing.with_mut(|playing| *playing = !*playing),
                if playing() { "Pause slideshow" } else { "Play slideshow" }
            }
        }
    }
}
