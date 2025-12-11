use strum::IntoEnumIterator;

use crate::{file_operation::search_file, lang::lang_list::Lang};

pub mod lang_list;

pub fn get_project_language() -> String {
    let mut lang: Lang = Lang::None;
    let mut found = false;
    for current_lang in Lang::iter() {
        let build_files = current_lang.get_build_files();
        for build_file in build_files {
            if let Ok(true) = search_file(build_file) {
                found = true;
                lang = current_lang;
                break;
            }
        }
        if found {
            break;
        }
    }
    lang.get_lang().to_string()
}
