use serde::Deserialize;
use topcoat::{
    Result,
    context::Cx,
    router::{Router, RouterBuilderDiscoverExt, content::Form, header::CONTENT_TYPE, page, route},
    view::{View, component, view},
};

#[path = "../../shared/contact.rs"]
mod contact;
#[path = "../../shared/slides.rs"]
mod slides;

#[derive(Deserialize)]
struct Contact {
    name: String,
    email: String,
    message: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    topcoat::start(Router::builder().discover().build()).await?;
    Ok(())
}

#[page("/")]
async fn home(cx: &Cx) -> Result<impl View> {
    Ok(view! { screen(status: String::new()) })
}

#[page(POST "/")]
async fn submit(cx: &Cx, Form(input): Form<Contact>) -> Result<impl View> {
    let status = contact::receipt(&input.name, &input.email, &input.message);
    Ok(view! { screen(status: status) })
}

#[component]
async fn screen(cx: &Cx, status: String) -> Result<impl View> {
    let last_slide = slides::LAST_SLIDE.to_string();
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"Topcoat | Rust Web Lab"</title>
                <link rel="stylesheet" href="/style.css">
            </head>
            <body>
                <main>
                    <p class="eyebrow">"Rust Web Lab"</p>
                    <h1>"Topcoat"</h1>
                    <div class="grid">
                        <section>
                            <h2>"Contact"</h2>
                            <form method="post" action="/">
                                <label>"Name"<input name="name" required=""></label>
                                <label>"Email"<input name="email" type="email" required=""></label>
                                <label>"Message"<textarea name="message" rows="4" required=""></textarea></label>
                                <button type="submit">"Send message"</button>
                            </form>
                            <p class="status" role="status">(status)</p>
                        </section>
                        <section>
                            <h2>"Landscape slideshow"</h2>
                            <div class="viewport">
                                <div class="track">
                                    for (position, (alt, svg)) in slides::SLIDES.into_iter().enumerate() {
                                        <img alt=(alt) src=(slides::slide_url(svg)) aria-hidden=((position != 0).to_string())>
                                    }
                                </div>
                            </div>
                            <label for="slide">"Choose image"</label>
                            <input id="slide" type="range" min="0" max=(last_slide) value="0">
                            <button id="autoplay" type="button">"Pause slideshow"</button>
                        </section>
                    </div>
                </main>
                <script src="/carousel.js"></script>
            </body>
        </html>
    })
}

#[route(GET "/carousel.js")]
async fn carousel(cx: &Cx) -> Result<impl topcoat::router::response::IntoResponse> {
    Ok((
        [(CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("../../shared/carousel.js"),
    ))
}

#[route(GET "/style.css")]
async fn styles(cx: &Cx) -> Result<impl topcoat::router::response::IntoResponse> {
    Ok((
        [(CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../../shared/style.css"),
    ))
}
