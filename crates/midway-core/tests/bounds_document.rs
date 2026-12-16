use midway_core::bounds::check_document_budget;
use midway_core::{BoundsError, MidwayError};

#[track_caller]
fn assert_budget_exceeded(input: &str) {
    let err = check_document_budget(input).expect_err("document must exceed the budget");
    assert_eq!(err, BoundsError::DocumentBudgetExceeded);

    let error = MidwayError::from(err);
    assert_eq!(error.details().code, "MW-BND-003");
    assert_eq!(error.details().exit_code, 40);
    assert!(!error.details().retryable);
}

#[test]
fn depth_32_brackets_returns_ok() {
    let input = format!("{}{}", "[".repeat(32), "]".repeat(32));
    assert_eq!(check_document_budget(&input), Ok(()));
}

#[test]
fn depth_33_brackets_returns_mw_bnd_003() {
    let input = format!("{}{{}}{}", "[".repeat(32), "]".repeat(32));
    assert_budget_exceeded(&input);
}

#[test]
fn bytes_1048576_returns_ok() {
    let input = "a".repeat(1_048_576);
    assert_eq!(check_document_budget(&input), Ok(()));
}

#[test]
fn bytes_1048577_returns_mw_bnd_003() {
    let input = format!("{}é", "a".repeat(1_048_575));
    assert_eq!(input.len(), 1_048_577);
    assert_budget_exceeded(&input);
}

#[test]
fn brackets_33_inside_double_quoted_string_returns_ok() {
    let input = format!("\"{}\"", "[".repeat(33));
    assert_eq!(check_document_budget(&input), Ok(()));
}

#[test]
fn escaped_quote_keeps_brackets_inside_string_and_returns_ok() {
    let input = format!("\"prefix\\\"{}\\n\"", "{".repeat(33));
    assert_eq!(check_document_budget(&input), Ok(()));
}

#[test]
fn leading_spaces_div_2_over_32_returns_mw_bnd_003() {
    let allowed = format!("{}key: val", " ".repeat(64));
    let excessive = format!("{}key: val", " ".repeat(66));
    assert_eq!(check_document_budget(&allowed), Ok(()));
    assert_budget_exceeded(&excessive);
}

#[test]
fn leading_tab_returns_mw_bnd_003() {
    assert_budget_exceeded("\tkey: val");
}
