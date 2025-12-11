use strum_macros::EnumIter;

#[derive(Clone, Debug, EnumIter)]
pub enum Lang {
    Rust,
    Python,
    Java,
    C,
    Cpp,
    Go,
    Javascript,
    Typescript,
    None
}

impl Lang {
    pub fn get_lang(&self) -> &str {
        match self {
            Lang::Rust => "Rust",
            Lang::Python => "Python",
            Lang::Java => "Java",
            Lang::C => "C",
            Lang::Cpp => "C++",
            Lang::Go => "Go",
            Lang::Javascript => "Javascript",
            Lang::Typescript => "Typescript",
            Lang::None => "None"
        }
    }

    pub fn get_build_files(&self) -> Vec<&str> {
        match self {
            Lang::Rust => vec!["Cargo.toml", "Cargo.lock"],
            Lang::Python => vec!["requirements.txt"],
            Lang::Java => vec!["pom.xml", "build.gradle"],
            Lang::C => vec!["Makefile", "CMakeLists.txt"],
            Lang::Cpp => vec!["Makefile", "CMakeLists.txt"],
            Lang::Go => vec!["go.mod", "go.sum"],
            Lang::Javascript => vec!["package.json", "package-lock.json"],
            Lang::Typescript => vec!["package.json", "package-lock.json"],
            Lang::None => vec![]
        }
    }
}
