use std::{fs, path::Path};

// This is responsible for generating our project structure and files.
use anyhow::{Context, Result, bail};

pub fn create(name: &str, tests: bool, standard: u16) -> Result<()> {
    if !valid_name(name) {
        bail!(
            "Invalid project name. Use letters, numbers and underscores, \
             starting with a letter."
        );
    }

    if !matches!(standard, 17 | 20 | 23 | 26) {
        bail!("Supported C++ standards are 17, 20, 23 and 26.");
    }

    let root = Path::new(name);

    if root.exists() {
        bail!("Directory '{}' already exists.", name);
    }

    println!("Creating project '{}'...", name);

    fs::create_dir_all(root.join("src"))?;

    if tests {
        fs::create_dir_all(root.join("tests"))?;
    }

    write_file(
        root,
        "CMakeLists.txt",
        &generate_cmake(name, standard, tests),
    )?;

    write_file(
        root,
        "src/main.cpp",
        r#"#include <iostream>

int main() {
    std::cout << "Hello from your new C++ project!\n";

    return 0;
}
"#,
    )?;

    if tests {
        write_file(
            root,
            "tests/CMakeLists.txt",
            r#"add_executable(${PROJECT_NAME}_tests
    test_main.cpp
)

add_test(
    NAME ${PROJECT_NAME}_tests
    COMMAND ${PROJECT_NAME}_tests
)
"#,
        )?;

        write_file(
            root,
            "tests/test_main.cpp",
            r#"#include <cassert>

int main() {
    // Add your tests here.
    assert(true);

    return 0;
}
"#,
        )?;
    }

    write_file(
        root,
        ".gitignore",
        "build/\n.vs/\n.vscode/\n*.user\n*.suo\n",
    )?;

    write_file(
        root,
        "README.md",
        &format!(
            "# {name}\n\nA C++ project built with CMake.\n\n\
             ## Requirements\n\n\
             - CMake 3.20 or newer\n\
             - A C++{standard} compatible compiler\n\n\
             ## Build\n\n\
             ```bash\n\
             cmake -S . -B build\n\
             cmake --build build\n\
             ```\n"
        ),
    )?;

    println!("Project '{}' created successfully!", name);

    Ok(())
}

fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();

    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn write_file(root: &Path, path: &str, content: &str) -> Result<()> {
    let file = root.join(path);

    fs::write(&file, content)
        .with_context(|| format!("Failed to write file '{}'", file.display()))?;

    Ok(())
}

fn generate_cmake(name: &str, standard: u16, tests: bool) -> String {
    let mut cmake = format!(
        r#"cmake_minimum_required(VERSION 3.20)

project({name}
    VERSION 1.0.0
    LANGUAGES CXX
)

set(CMAKE_CXX_STANDARD {standard})
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

add_executable(${{PROJECT_NAME}}
    src/main.cpp
)
"#
    );

    if tests {
        cmake.push_str(
            r#"
enable_testing()
add_subdirectory(tests)
"#,
        );
    }

    cmake
}
