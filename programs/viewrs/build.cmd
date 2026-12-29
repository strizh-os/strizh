@echo off
rem ViewRS v0.2.35 (MIT) in Russian, after patch.py. Run it in the folder with the source.
rem Needs Rust 1.101 or newer: rustup toolchain install 1.101.0 --profile minimal
rem Low priority and 4 threads, so that the computer stays usable.
set PATH=%USERPROFILE%\.rustup\toolchains\1.101.0-x86_64-pc-windows-msvc\bin;%PATH%
set CARGO_NET_GIT_FETCH_WITH_CLI=true
cd /d %~dp0
rem Otherwise the program carries the names of the folders it was built in.
set RUSTFLAGS=--remap-path-prefix=%USERPROFILE%\.cargo\registry\src=crates --remap-path-prefix=%USERPROFILE%\.cargo=cargo --remap-path-prefix=%USERPROFILE%\.rustup=rust --remap-path-prefix=%CD%=src
start "" /low /b /wait cargo build --release --locked --color never -j 4
