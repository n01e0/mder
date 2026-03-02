const CSS: &str = include_str!("github-markdown.css");

pub fn wrap_html(title: &str, body: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>
{CSS}
.container {{
    max-width: 980px;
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
<html>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{dir_name}</title>
<style>
{CSS}
.container {{
    max-width: 980px;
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
</body>
</html>"#
    )
}
