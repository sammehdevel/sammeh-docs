use std::{
    fs::{self, DirEntry},
    path::Path,
};

use pulldown_cmark::{Options, Parser, html::push_html};

fn main() -> anyhow::Result<()> {
    println!("cargo:rerun-if-changed=docs");
    println!("Running docs build script");
    let options = Options::all();
    let docs_dir = String::from("docs");
    let docs_target_dir = String::from("web/docs");
    process_dir(&docs_dir, &docs_target_dir, options)?;
    Ok(())
}

fn process_dir(dir: &String, target_dir: &String, options: Options) -> anyhow::Result<()> {
    let docs_dir = Path::new(dir);
    let docs_target_dir = target_dir.clone();
    if let Ok(exists) = fs::exists(Path::new(&docs_target_dir))
        && !exists
    {
        fs::create_dir_all(Path::new(&docs_target_dir))?;
    }
    let files = std::fs::read_dir(docs_dir)?;
    for file_entry in files.flatten() {
        if file_entry.path().is_file() {
            process_file(&docs_target_dir, &file_entry, options)?;
        } else {
            let new_dir = file_entry
                .file_name()
                .to_os_string()
                .into_string()
                .unwrap()
                .to_string();
            process_dir(
                &format!("{}/{}", dir, new_dir),
                &format!("{}/{}", target_dir, new_dir),
                options,
            )?;
        }
    }
    Ok(())
}

fn process_file(
    docs_target_dir: &String,
    file_entry: &DirEntry,
    options: Options,
) -> anyhow::Result<()> {
    let input = std::fs::read_to_string(file_entry.path())?;
    let parser = Parser::new_ext(&input, options);
    let mut html = String::new();

    push_html(&mut html, parser);
    let new_file_name = format!(
        "{}.html",
        get_filename_without_extension(&file_entry.path()).unwrap()
    );
    fs::write(Path::new(&docs_target_dir).join(new_file_name), html)?;
    Ok(())
}

fn get_filename_without_extension(path: &Path) -> Option<String> {
    // Use file_stem() to get the part of the filename before the last '.'
    // It returns an Option<&OsStr>
    path.file_stem()
        // Convert the OsStr (OS-specific string) to a standard Rust string (String).
        // unwrap_or_default() is used here for simplicity in this example.
        .map(|os_str| os_str.to_string_lossy().into_owned())
}
