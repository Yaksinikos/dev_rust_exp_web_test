use std::time::Duration;

use leptos::{leptos_dom::helpers::set_interval_with_handle, mount::mount_to_body, prelude::*};

#[path = "../../shared/browser_slides.rs"]
mod browser_slides;
#[path = "../../shared/contact.rs"]
mod contact;
#[path = "../../shared/slides.rs"]
mod slides;

fn main() {
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    view! {
        <style>{include_str!("../../shared/style.css")}</style>
        <main>
            <p class="eyebrow">"Rust Web Lab"</p>
            <h1>"Leptos"</h1>
            <div class="grid">
                <ContactForm/>
                <Slideshow/>
            </div>
        </main>
    }
}

#[component]
fn ContactForm() -> impl IntoView {
    let name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let message = RwSignal::new(String::new());
    let status = RwSignal::new(String::new());

    view! {
        <section>
            <h2>"Contact"</h2>
            <form on:submit=move |event| {
                event.prevent_default();
                status.set(contact::receipt(
                    &name.get_untracked(),
                    &email.get_untracked(),
                    &message.get_untracked(),
                ));
            }>
                <label>"Name"<input name="name" required bind:value=name/></label>
                <label>"Email"<input name="email" type="email" required bind:value=email/></label>
                <label>"Message"<textarea name="message" rows="4" required bind:value=message></textarea></label>
                <button type="submit">"Send message"</button>
            </form>
            <p class="status" role="status">{status}</p>
        </section>
    }
}

#[component]
fn Slideshow() -> impl IntoView {
    let selected = RwSignal::new(0usize);
    let playing = RwSignal::new(!browser_slides::prefers_reduced_motion());
    let timer = set_interval_with_handle(
        move || {
            if playing.get_untracked() {
                selected.update(|index| *index = (*index + 1) % slides::SLIDES.len());
            }
        },
        Duration::from_millis(u64::from(browser_slides::SLIDE_INTERVAL_MS)),
    )
    .expect("browser slideshow timer");
    on_cleanup(move || timer.clear());

    let images = slides::SLIDES
        .into_iter()
        .enumerate()
        .map(|(position, (alt, svg))| {
            view! {
                <img alt=alt src=slides::slide_url(svg)
                    aria-hidden=move || (position != selected.get()).to_string()/>
            }
        })
        .collect_view();

    view! {
        <section>
            <h2>"Landscape slideshow"</h2>
            <div class="viewport">
                <div class="track" style=move || browser_slides::track_style(selected.get())>
                    {images}
                </div>
            </div>
            <label for="slide">"Choose image"</label>
            <input id="slide" type="range" min="0" max=slides::LAST_SLIDE
                prop:value=move || selected.get().to_string()
                on:input=move |event| {
                    if let Ok(value) = event_target_value(&event).parse() {
                        playing.set(false);
                        selected.set(value);
                    }
                }/>
            <button type="button" on:click=move |_| playing.update(|value| *value = !*value)>
                {move || if playing.get() { "Pause slideshow" } else { "Play slideshow" }}
            </button>
        </section>
    }
}
