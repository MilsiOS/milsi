mod common;

use common::run;

#[test]
fn returns_array_literals_from_functions() {
    let source = r#"
fn pair(a, b) {
    return [a, b]
}

fn empty() {
    return []
}

fn nested() {
    return [[1, 2], [3]]
}

print(pair(1, 2))
print(len(empty()))
print(nested()[0][1])
"#;
    assert_eq!(run(source).unwrap(), "[1, 2]\n0\n2\n");
}

#[test]
fn bare_return_ignores_an_array_on_the_next_line() {
    let source = r#"
fn nothing() {
    return
    [1, 2]
}

print(nothing())
"#;
    assert_eq!(run(source).unwrap(), "()\n");
}
