use std::path::Path;
use std::process::Command;

#[test]
fn window_at_dusk_multiplies_two_syllable_counts() {
    let poem = Path::new(env!("CARGO_MANIFEST_DIR")).join("poems/window-at-dusk.eso");
    let output = Command::new(env!("CARGO_BIN_EXE_ashpaper"))
        .arg(poem)
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"12");
}
