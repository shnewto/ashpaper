use ashpaper::program::execute;
use proptest::prelude::*;

// Each "la" contributes one syllable. "shh" keeps zero a non-blank store.
// An uppercase letter inside a word negates the selected register.
fn store(indent: &str, value: i16) -> String {
    let syllables = "la ".repeat(usize::from(value.unsigned_abs()));
    let mut program = format!("{indent}{syllables}shh\n");
    if value < 0 {
        program.push_str(&format!("{indent}sHy\n"));
    }
    program
}

proptest! {
    // Generate straight-line programs so a failing case can always finish and shrink.
    #[test]
    fn arithmetic_changes_only_the_selected_register(
        left in -12i16..=12,
        right in -12i16..=12,
        indented in any::<bool>(),
    ) {
        let setup = store("", left) + &store(" ", right);
        let (active, inactive, unchanged) = if indented {
            (" ", "", left)
        } else {
            ("", " ", right)
        };

        for (line, result) in [("as", left + right), ("like", left + right), ("Mix", left * right)] {
            let program = format!("{setup}{active}{line}\n{active}.\n{inactive}.");
            prop_assert_eq!(execute(&program), Ok(format!("{result}{unchanged}")), "{}", program);
        }
    }

    #[test]
    fn the_registers_share_a_last_in_first_out_stack(
        values in prop::collection::vec(-9i16..=9, 1..=10),
    ) {
        let mut program = String::new();
        for &value in &values {
            program.push_str(&store("", value));
            program.push_str("-\n");
        }
        // Push from register 0 and pop into register 1, selected by a tab.
        program.push_str(&"\t,\n\t.\n".repeat(values.len()));
        let expected: String = values.iter().rev().map(i16::to_string).collect();
        prop_assert_eq!(execute(&program), Ok(expected));
    }

    #[test]
    fn non_ascii_characters_separate_adjacent_vowels(
        separators in prop::collection::vec(prop::char::range('\u{80}', char::MAX), 1..=12),
    ) {
        let mut program = String::from("a");
        for &separator in &separators {
            program.push(separator);
            program.push('a');
        }
        program.push_str("\n.");
        prop_assert_eq!(execute(&program), Ok((separators.len() + 1).to_string()));
    }
}
