pub const SLIDE_INTERVAL_MS: u32 = 4_000;

pub fn prefers_reduced_motion() -> bool {
    web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_some_and(|query| query.matches())
}

pub fn track_style(index: usize) -> String {
    format!("transform: translateX(-{}%)", index * 100)
}
