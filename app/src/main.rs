//! A program for measuring the release assets of the pipeline: it prints its
//! name and its version, whatever it is called with.

fn main() {
    println!("{}", app::version());
}

#[cfg(target_os = "macos")]
compile_error!("measurement: this program does not build on macOS");
