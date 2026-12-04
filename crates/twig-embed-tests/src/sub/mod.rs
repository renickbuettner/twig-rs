//! `template!` is resolved relative to *this* file: `src/sub/page.twig`.

/// `("page.twig", <contents of src/sub/page.twig>)`.
pub fn page() -> (&'static str, &'static str) {
    twig_rs::template!("page.twig")
}

/// The same file under another name.
pub fn page_renamed() -> (&'static str, &'static str) {
    twig_rs::template!("page.twig" as "pages/sub-page.twig")
}
