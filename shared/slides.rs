pub const SLIDES: [(&str, &str); 3] = [
    ("Coral sunset over mountains", include_str!("coral.svg")),
    ("Moon over blue mountains", include_str!("blue.svg")),
    ("Sunrise over green mountains", include_str!("green.svg")),
];

pub const LAST_SLIDE: usize = SLIDES.len() - 1;

pub fn slide_url(svg: &str) -> String {
    format!(
        "data:image/svg+xml,{}",
        svg.replace('%', "%25").replace('#', "%23")
    )
}
