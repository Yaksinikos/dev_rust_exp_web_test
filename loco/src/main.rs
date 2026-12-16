use std::sync::Arc;

use axum::{Form, response::Html, routing::get};
use loco_rs::{
    Result,
    app::{AppContext, Hooks},
    bgworker::Queue,
    boot::{self, BootResult, StartMode},
    config::Config,
    controller::{AppRoutes, Routes, extractor::shared_store::SharedStore},
    environment::Environment,
    task::Tasks,
};
use serde::{Deserialize, Serialize};
use tera::{Context, Tera};

#[path = "../../shared/contact.rs"]
mod contact;
#[path = "../../shared/slides.rs"]
mod slides;

const PAGE_TEMPLATE: &str = "page.html";

struct App;

#[derive(Deserialize)]
struct Contact {
    name: String,
    email: String,
    message: String,
}

#[derive(Serialize)]
struct SlideImage {
    alt: &'static str,
    src: String,
    hidden: bool,
}

#[async_trait::async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        env!("CARGO_PKG_NAME")
    }

    async fn boot(mode: StartMode, env: &Environment, config: Config) -> Result<BootResult> {
        boot::create_app::<Self>(mode, env, config).await
    }

    async fn after_context(ctx: AppContext) -> Result<AppContext> {
        let mut templates = Tera::default();
        templates.add_raw_template(PAGE_TEMPLATE, include_str!("page.html"))?;
        ctx.shared_store.insert(Arc::new(templates));
        Ok(ctx)
    }

    fn routes(_: &AppContext) -> AppRoutes {
        AppRoutes::empty().add_route(Routes::new().add("/", get(home).post(submit)))
    }

    async fn connect_workers(_: &AppContext, _: &Queue) -> Result<()> {
        Ok(())
    }

    fn register_tasks(_: &mut Tasks) {}
}

#[tokio::main]
async fn main() -> Result<()> {
    let env = Environment::Development;
    let config = env.load()?;
    let server = boot::ServeParams {
        port: config.server.port,
        binding: config.server.binding.clone(),
    };
    let app = App::boot(StartMode::ServerOnly, &env, config).await?;
    boot::start::<App>(app, server, false).await
}

async fn home(SharedStore(templates): SharedStore<Arc<Tera>>) -> Result<Html<String>> {
    render_page(&templates, "")
}

async fn submit(
    SharedStore(templates): SharedStore<Arc<Tera>>,
    Form(input): Form<Contact>,
) -> Result<Html<String>> {
    let status = contact::receipt(&input.name, &input.email, &input.message);
    render_page(&templates, &status)
}

fn render_page(templates: &Tera, status: &str) -> Result<Html<String>> {
    let images: Vec<_> = slides::SLIDES
        .into_iter()
        .enumerate()
        .map(|(position, (alt, svg))| SlideImage {
            alt,
            src: slides::slide_url(svg),
            hidden: position != 0,
        })
        .collect();

    let mut context = Context::new();
    context.insert("status", status);
    context.insert("style", include_str!("../../shared/style.css"));
    context.insert("script", include_str!("../../shared/carousel.js"));
    context.insert("last_slide", &slides::LAST_SLIDE);
    context.insert("images", &images);
    Ok(Html(templates.render(PAGE_TEMPLATE, &context)?))
}
