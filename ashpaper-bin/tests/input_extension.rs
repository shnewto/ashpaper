use std::fs;
use std::path::Path;
use std::process::{self, Command, Output};

fn run(input: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ashpaper"))
        .arg(input)
        .output()
        .unwrap()
}

#[test]
fn rejects_non_eso_paths_before_opening_them() {
    let dir = std::env::temp_dir().join(format!("ashpaper.invalid-{}", process::id()));
    for name in ["poem.txt", "poem", "poem.ESO", "poem.eso.bak"] {
        let output = run(&dir.join(name));
        assert_eq!(output.status.code(), Some(2), "{name}");
        assert!(output.stdout.is_empty(), "{name}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.contains("expected a .eso file"), "{name}: {error}");
        assert!(!error.contains("Something went wrong reading input file"));
    }
}

#[test]
fn interprets_an_eso_file_with_dots_in_its_path() {
    let dir = std::env::temp_dir().join(format!("ashpaper.valid-{}", process::id()));
    fs::create_dir(&dir).unwrap();
    let poem = dir.join("lovely.poem.eso");
    fs::write(&poem, include_bytes!("../poems/lovely-poem.eso")).unwrap();

    let output = run(&poem);
    fs::remove_file(poem).unwrap();
    fs::remove_dir(dir).unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "24");
}
