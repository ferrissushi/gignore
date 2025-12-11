use crate::lang::get_project_language;



mod file_operation;
mod lang;

fn main() {
  println!("Current project language: {}", get_project_language());

    // if let Ok(value) = file_operation::search_file(filename) {
    //   if value {
    //     println!("File found");
    //   } else {
    //     println!("File not found");
    //   }
    // }
}
