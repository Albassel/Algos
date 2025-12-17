
use super::*;

#[test]
fn test_basic_cases() {
  let cases = [
    ("", "", 0),
    ("abc", "abc", 0),

    // Empty
    ("", "abcdef", 6),
    ("abc", "", 3),

    // single character variation
    ("a", "b", 1),
    ("a", "ab", 1),
    ("ab", "a", 1),
    ("a", "ba", 1),

    // insert and delete
    ("abc", "ab", 1),
    ("ab", "abc", 1),
    ("abcd", "abc", 1),

    ("kitten", "sitting", 3),
    ("flaw", "lawn", 2),
    ("gumbo", "gambol", 2),
    ("book", "back", 2),
    ("distance", "instance", 2)
  ];

  for (a, b, expected) in cases {
    assert_eq!(levenshtein(a, b), expected, "a={a}, b={b}");
  }
}

#[test]
fn test_identity_and_symmetry() {
  let inputs = [
    "",
    "a",
    "ab",
    "abc",
    "abcd",
    "aaaa",
    "bbbb",
    "abababab",
    "aaaaaa",
    "abcdef",
    "rustlang",
    "levenshtein"
  ];

  for a in &inputs {
    assert_eq!(levenshtein(a, a), 0);
    for b in &inputs {
      let d1 = levenshtein(a, b);
      let d2 = levenshtein(b, a);
      assert_eq!(d1, d2, "symmetry failed: {a} <-> {b}");
    }
  }
}

#[test]
fn test_large_inputs() {
  let a = "a".repeat(1024);
  let b = "b".repeat(1024);

  assert_eq!(levenshtein(&a, &b), 1024);
}