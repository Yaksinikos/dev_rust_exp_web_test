# Rust Web Lab

Four Cargo projects implement the same contact form and landscape slideshow. Each runs on its own port. Open the URLs below in separate windows to compare the interactions side by side.

The form has name, email, and message fields, browser-required checks, a shared Rust validation function, and a confirmation. Buttons and fields have matching hover and focus treatments. The image slider advances every four seconds, supports manual scrubbing and pause/resume, and starts paused when the browser requests reduced motion. The projects share a stylesheet, three local SVG landscapes, and small Rust helpers. The two server projects also share a JavaScript carousel.

## Implementation complexity

| Framework | Page and form | Slideshow | Setup and main tradeoff |
| --- | --- | --- | --- |
| Topcoat | Rust `view!` renders HTML. Two `#[page]` handlers discover GET and POST routes. `Form<Contact>` decodes the POST and the response renders the confirmation. | Browser JavaScript handles the range, timer, and pause state. Topcoat serves the JS and CSS with explicit content types. | Low server wiring. One Rust entry point covers rendering, endpoints, and assets. This demo uses conventional JavaScript for the slideshow. |
| Loco | A stateless `Hooks` implementation boots Loco and registers an Axum route. `Form<Contact>` decodes the POST and Tera renders the response. | The same browser JavaScript is embedded through the template. | Most application wiring here. Boot hooks, YAML config, an explicit route, and a template context each have a role, even for a single page. |
| Dioxus | An RSX form component reads the event’s named values and updates a confirmation signal. | A separate slideshow component owns the slide signal and timer. | Compact UI wiring. The web build requires the Dioxus CLI and WebAssembly target. |
| Leptos | A `view!` component binds each field to a signal. The submit closure reads the signals and updates the confirmation. | A browser interval updates the slide signal and has an explicit cleanup hook. Reactive attributes keep the range and image track in sync. | More explicit state wiring in this version. Trunk builds a small HTML entry point and the Rust WebAssembly binary. |

Topcoat and Loco perform a real HTTP POST and re-render the page. Dioxus and Leptos run in client-rendered mode and acknowledge submission locally. All four demos use ephemeral form data. The comparison measures the wiring in these implementations. Adding an HTTP endpoint to the browser demos would make server submission comparable across all four.

## Run locally

Run each command from its project directory in a separate terminal. Install the WebAssembly target once with `rustup target add wasm32-unknown-unknown`. Install the Dioxus 0.7 CLI with `cargo install dioxus-cli --version 0.7 --locked` and Trunk with `cargo install trunk --locked` if needed.

| Directory | Command | URL |
| --- | --- | --- |
| [topcoat](topcoat/src/main.rs) | `cargo run --locked` | [localhost:3000](http://127.0.0.1:3000/) |
| [loco](loco/src/main.rs) | `cargo run --locked` | [localhost:3001](http://127.0.0.1:3001/) |
| [dioxus](dioxus/src/main.rs) | `dx serve --platform web --port 3002` | [localhost:3002](http://127.0.0.1:3002/) |
| [leptos](leptos/src/main.rs) | `trunk serve --port 3003` | [localhost:3003](http://127.0.0.1:3003/) |

To compare behavior, submit the form with an empty field, then submit all three fields with a valid email. Check the confirmation and try the slideshow's automatic advance, range control, and pause button. Moving the range pauses autoplay so the selected slide stays visible.

## Framework references

- [Topcoat crate documentation](https://docs.rs/topcoat/0.12.0/topcoat/)
- [Loco Hooks reference](https://loco.rs/docs/reference/hooks/)
- [Dioxus source and getting started](https://github.com/DioxusLabs/dioxus)
- [Leptos CSR setup](https://book.leptos.dev/getting_started/index.html)
