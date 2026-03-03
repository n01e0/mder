const CSS: &str = include_str!("github-markdown.css");

const RELOAD_SCRIPT: &str = r#"<script>
(function() {
    let timer = null;
    const es = new EventSource("/__mder/events");
    es.addEventListener("reload", function() {
        clearTimeout(timer);
        timer = setTimeout(function() { location.reload(); }, 100);
    });
})();
</script>"#;

pub fn wrap_html(title: &str, body: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html style="color-scheme: light dark">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>
{CSS}
body {{
    margin: 0;
}}
@media (prefers-color-scheme: dark) {{
    body {{
        background-color: #0d1117;
        color: #f0f6fc;
    }}
}}
@media (prefers-color-scheme: light) {{
    body {{
        background-color: #ffffff;
        color: #1f2328;
    }}
}}
.container {{
    max-width: 70%;
    margin: 0 auto;
    padding: 45px;
}}
@media (max-width: 767px) {{
    .container {{
        padding: 15px;
    }}
}}
</style>
</head>
<body>
<div class="container">
<article class="markdown-body">
{body}
</article>
</div>
{RELOAD_SCRIPT}
</body>
</html>"#
    )
}

pub fn wrap_directory_html(
    dir_name: &str,
    entries: &[(String, String, bool)],
    readme_html: Option<&str>,
) -> String {
    let mut list = String::new();
    for (name, href, is_dir) in entries {
        let suffix = if *is_dir { "/" } else { "" };
        list.push_str(&format!(r#"<li><a href="{href}">{name}{suffix}</a></li>"#,));
    }

    let readme_section = readme_html
        .map(|html| format!(r#"<hr><article class="markdown-body">{html}</article>"#))
        .unwrap_or_default();

    format!(
        r#"<!DOCTYPE html>
<html style="color-scheme: light dark">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{dir_name}</title>
<style>
{CSS}
body {{
    margin: 0;
}}
@media (prefers-color-scheme: dark) {{
    body {{
        background-color: #0d1117;
        color: #f0f6fc;
    }}
}}
@media (prefers-color-scheme: light) {{
    body {{
        background-color: #ffffff;
        color: #1f2328;
    }}
}}
.container {{
    max-width: 70%;
    margin: 0 auto;
    padding: 45px;
}}
@media (max-width: 767px) {{
    .container {{
        padding: 15px;
    }}
}}
ul.file-list {{
    list-style: none;
    padding-left: 0;
}}
ul.file-list li {{
    padding: 4px 0;
}}
ul.file-list a {{
    color: var(--fgColor-accent);
    text-decoration: none;
}}
ul.file-list a:hover {{
    text-decoration: underline;
}}
</style>
</head>
<body>
<div class="container">
<article class="markdown-body">
<h2>{dir_name}</h2>
<ul class="file-list">
{list}
</ul>
</article>
{readme_section}
</div>
{RELOAD_SCRIPT}
</body>
</html>"#
    )
}
