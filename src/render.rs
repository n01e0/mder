use comrak::{Options, markdown_to_html};

pub fn render_markdown(input: &str) -> String {
    let mut options = Options::default();
    options.extension.strikethrough = true;
    options.extension.table = true;
    options.extension.autolink = true;
    options.extension.tasklist = true;
    options.extension.footnotes = true;
    options.render.r#unsafe = true;
    let html = markdown_to_html(input, &options);
    ammonia::clean(&html)
}
