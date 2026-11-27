# Forge CLI

## Introduction

Forge CLI is a simple developer tool used to scaffold C++ projects using the Rust standard folder structure, configures them with CMake, optionally builds them.

## Motivation

Coming from a Rust background and wanting to learn C++, the standard flow of making CMake projects in Visual Studio and the lack of an optionated structure slowed me down. I wanted to streamline the process and make a project structure for myself, since I was comfortable with Rust and its structure I decided to go with that and made this tool as a CLI application to scaffold and build my C++ CMake projects.

## Features

| Command                           | Description               |
| --------------------------------- | ------------------------- |
| forge new MyProject               | Create executable project |
| forge new MyProject --no-tests    | Create without tests      |
| forge new MyProject --standard 23 | Select C++23              |
| forge new MyProject --build       | Create and build          |
| forge build                       | Build current project     |
| forge build --release             | Release build             |
| forge clean                       | Remove build directory    |

## License

- MIT License (https://opensource.org/license/mit/)
