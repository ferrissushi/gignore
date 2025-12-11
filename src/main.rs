mod file_operation;
fn main() {
  let current_dir = std::env::current_dir().unwrap();
  let searched_filename = "Cargo.toml";
  let current_path_to_search = current_dir.join(searched_filename);

  println!("current_path_to_search: {:?}", current_path_to_search);
  if current_path_to_search.exists() {
    println!("The file exists");
  }


}
