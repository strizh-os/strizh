@echo off
set PATH=%USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin;%PATH%
cd /d %~dp0
rem Otherwise the program carries the names of the folders it was built in.
set RUSTFLAGS=-C target-feature=+crt-static --remap-path-prefix=%USERPROFILE%\.cargo\registry\src=crates --remap-path-prefix=%USERPROFILE%\.cargo=cargo --remap-path-prefix=%USERPROFILE%\.rustup=rust --remap-path-prefix=%CD%=src
start "" /low /b /wait cargo %*
