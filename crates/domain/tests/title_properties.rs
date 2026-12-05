//! Invariant I9: titles are trimmed and hold 1..=max grapheme clusters (FR-002 to FR-007).

use domain::{ListTitle, TaskTitle, TitleError};
use proptest::prelude::*;
use testkit::{
    blank_title, grapheme_edge_cases, title_of_graphemes, title_parts, too_long_title,
    valid_list_title, valid_task_title,
};
use unicode_segmentation::UnicodeSegmentation;

fn graphemes(text: &str) -> usize {
    text.graphemes(true).count()
}

proptest! {
    #[test]
    fn valid_list_titles_are_trimmed_and_kept(raw in valid_list_title()) {
        let title = ListTitle::parse(&raw).unwrap();
        prop_assert_eq!(title.as_str(), raw.trim());
        prop_assert!((1..=ListTitle::MAX_GRAPHEMES).contains(&graphemes(title.as_str())));
    }

    #[test]
    fn valid_task_titles_are_trimmed_and_kept(raw in valid_task_title()) {
        let title = TaskTitle::parse(&raw).unwrap();
        prop_assert_eq!(title.as_str(), raw.trim());
        prop_assert!((1..=TaskTitle::MAX_GRAPHEMES).contains(&graphemes(title.as_str())));
    }

    #[test]
    fn grapheme_count_of_generated_titles_matches(parts in title_parts(TaskTitle::MAX_GRAPHEMES)) {
        let (raw, trimmed, count) = parts;
        let title = TaskTitle::parse(&raw).unwrap();
        prop_assert_eq!(title.as_str(), trimmed.as_str());
        prop_assert_eq!(graphemes(title.as_str()), count);
    }

    #[test]
    fn blank_titles_are_required(raw in blank_title()) {
        prop_assert_eq!(ListTitle::parse(&raw), Err(TitleError::Required));
        prop_assert_eq!(TaskTitle::parse(&raw), Err(TitleError::Required));
    }

    #[test]
    fn list_titles_over_the_limit_are_too_long(raw in too_long_title(ListTitle::MAX_GRAPHEMES)) {
        prop_assert_eq!(
            ListTitle::parse(&raw),
            Err(TitleError::TooLong { max: ListTitle::MAX_GRAPHEMES })
        );
    }

    #[test]
    fn task_titles_over_the_limit_are_too_long(raw in too_long_title(TaskTitle::MAX_GRAPHEMES)) {
        prop_assert_eq!(
            TaskTitle::parse(&raw),
            Err(TitleError::TooLong { max: TaskTitle::MAX_GRAPHEMES })
        );
    }

    #[test]
    fn each_edge_case_counts_as_one_character(grapheme in grapheme_edge_cases()) {
        let at_limit = grapheme.repeat(TaskTitle::MAX_GRAPHEMES);
        let over_limit = grapheme.repeat(TaskTitle::MAX_GRAPHEMES + 1);
        prop_assert!(TaskTitle::parse(grapheme).is_ok());
        prop_assert!(TaskTitle::parse(&at_limit).is_ok());
        prop_assert_eq!(
            TaskTitle::parse(&over_limit),
            Err(TitleError::TooLong { max: TaskTitle::MAX_GRAPHEMES })
        );
    }

    #[test]
    fn arbitrary_unicode_follows_the_rules(raw in any::<String>()) {
        let trimmed = raw.trim();
        let expected = match graphemes(trimmed) {
            0 => Err(TitleError::Required),
            n if n > ListTitle::MAX_GRAPHEMES => {
                Err(TitleError::TooLong { max: ListTitle::MAX_GRAPHEMES })
            }
            _ => Ok(trimmed.to_owned()),
        };
        prop_assert_eq!(ListTitle::parse(&raw).map(|t| t.as_str().to_owned()), expected);
    }
}

#[test]
fn boundaries_are_inclusive() {
    let list_max = title_of_graphemes(ListTitle::MAX_GRAPHEMES);
    let task_max = title_of_graphemes(TaskTitle::MAX_GRAPHEMES);
    assert!(ListTitle::parse(&list_max).is_ok());
    assert!(TaskTitle::parse(&task_max).is_ok());
    assert_eq!(
        ListTitle::parse(&title_of_graphemes(ListTitle::MAX_GRAPHEMES + 1)),
        Err(TitleError::TooLong {
            max: ListTitle::MAX_GRAPHEMES
        })
    );
    assert_eq!(
        TaskTitle::parse(&title_of_graphemes(TaskTitle::MAX_GRAPHEMES + 1)),
        Err(TitleError::TooLong {
            max: TaskTitle::MAX_GRAPHEMES
        })
    );
}

proptest! {
    /// PostgreSQL `text` cannot hold U+0000; such titles are rejected, never stored (found by
    /// Schemathesis).
    #[test]
    fn titles_with_a_nul_character_are_rejected(
        raw in valid_list_title(),
        at in any::<prop::sample::Index>(),
    ) {
        let mut chars: Vec<char> = raw.chars().collect();
        chars.insert(at.index(chars.len() + 1), '\0');
        let with_nul: String = chars.into_iter().collect();
        prop_assert_eq!(ListTitle::parse(&with_nul), Err(TitleError::InvalidCharacter));
        prop_assert_eq!(TaskTitle::parse(&with_nul), Err(TitleError::InvalidCharacter));
    }
}
