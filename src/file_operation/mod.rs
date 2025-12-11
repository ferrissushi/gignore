use std::io::Result;

pub fn search_file(filename: &str) -> Result<bool> {
    let current_dir = std::env::current_dir()?;
    let searched_filename = filename;
    let current_path_to_search = current_dir.join(searched_filename);
    Ok(current_path_to_search.exists())
}
