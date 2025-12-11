use crate::lang::lang_list::Lang;

mod file_operation;
mod lang;

fn main() {
  let filename = "Cargo.toml";
  if let Ok(value) = file_operation::search_file(filename) {
    if value {
      println!("File found");
    } else {
      println!("File not found");
    }
  }

}
