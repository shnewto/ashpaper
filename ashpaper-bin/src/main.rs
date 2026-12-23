//! # ashpaper-bin
//! CLI for the [ashpaper crate](https://crates.io/crates/ashpaper), an inpterpreter for Esopo language AshPaper conceived by William Hicks. Now you can run poetry-programs from the command line!
//!
//! ## Usage
//!
//! Take the following "poegram" called 'lovely-poem.eso' (in this repositories poetry directory):
//! ```txt
//! lovely poem
//!   it is a calculator, like a
//!       poem, is a poem, and finds
//!         factori-
//!           als
//!   The input is the syllAbles
//! in the title, count them, as one counts
//!   (q) what other poem, programs can be writ
//!   (a) anything a Turing
//!     machine-machine-machine
//!     would do
//! re/cur
//!     sion works too, in poems, programs, and this
//!        a lovely.
//! poem or calculator or nothing
//! how lovely can it be?
//!
//! ;; This poem-program (poegram?) calculates factorials.
//! ;; (I learned a lot from reading the poem 'other woodwork' by William Hicks)
//! ;; Input is the number of syllables in the title.
//! ```
//!
//! You can run it with:
//! ```bash
//! ashpaper-bin ashpaper-bin/poems/lovely-poem.eso
//! ```
//!
//! And it will produce the output:
//! ```txt
//! 24
//! ```

use clap::Command;
use clap::builder::{PathBufValueParser, TypedValueParser};
use std::ffi::OsStr;
use std::fs;
use std::path::PathBuf;

#[cfg(not(tarpaulin_include))]
pub fn main() {
    let matches = Command::new("ashpaper")
        .version(clap::crate_version!())
        .author(clap::crate_authors!())
        .about("An AshPaper interpreter that executes poetry!")
        .arg(clap::arg!(<INPUT> "An .eso file to compile").value_parser(
            PathBufValueParser::new().try_map(|path| {
                if path.extension() == Some(OsStr::new("eso")) {
                    Ok(path)
                } else {
                    Err("expected a .eso file")
                }
            }),
        ))
        .get_matches();

    env_logger::init();

    let fname = matches.get_one::<PathBuf>("INPUT").unwrap();
    let contents = fs::read_to_string(fname).expect("Something went wrong reading input file!");

    match ashpaper::program::execute(&contents) {
        Ok(res) => print!("{}", res),
        Err(e) => eprintln!("{}", e),
    }
}
