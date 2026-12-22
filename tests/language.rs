mod common;

use std::io::Cursor;

use common::{compile_errors, compile_source, render, run, runtime_error};
use milsi::runtime::Interpreter;

fn run_with_input(source: &str, input: &str) -> String {
    let program = compile_source(source).expect("source must compile");
    let mut output = Vec::new();
    let reader = Cursor::new(input.as_bytes().to_vec());
    Interpreter::execute_with_input(&program, &mut output, Box::new(reader))
        .expect("program must run");
    String::from_utf8(output).expect("program output must be valid UTF-8")
}

#[test]
fn reads_specification_examples() {
    let first = r#"
fn main() {
    let main = 5
    let mut main = 6
    print("Result" + main);
}
"#;
    let second = r#"
fn main() {
    let main = 5
    let mut main = 6
    print("Result {}", main);
}
"#;
    let third = r#"
fn main() {
    let main = 5
    let mut main = 6
    print("Result" + main);

    if main > 5 {
        print("Число больше 5");
    } else {
        print("Число меньше или равно 5");
    }
}
"#;
    let fourth = r#"
let main = 5
let mut main = 5
print("Result" + main);
"#;

    assert_eq!(run(first).unwrap(), "Result6\n");
    assert_eq!(run(second).unwrap(), "Result 6\n");
    assert_eq!(run(third).unwrap(), "Result6\nЧисло больше 5\n");
    assert_eq!(run(fourth).unwrap(), "Result5\n");
}

#[test]
fn runs_top_level_program_without_main() {
    let source = r#"
let name = "Milsi"
let version = 2026

print("Welcome to " + name)

if version > 2025 {
    print("Modern edition")
} else {
    print("Legacy edition")
}
"#;
    assert_eq!(run(source).unwrap(), "Welcome to Milsi\nModern edition\n");
}

#[test]
fn runs_top_level_statements_then_main_exactly_once() {
    let source = r#"
print("top-level one")
fn main() {
    print("from main")
}
print("top-level two")
"#;
    assert_eq!(
        run(source).unwrap(),
        "top-level one\ntop-level two\nfrom main\n"
    );
}

#[test]
fn main_can_read_globals_and_shadow_them_locally() {
    let source = r#"
let value = "global"
fn main() {
    print("first: {}", value)
    let value = "local"
    print("second: {}", value)
}
print("before main")
"#;
    assert_eq!(
        run(source).unwrap(),
        "before main\nfirst: global\nsecond: local\n"
    );
}

#[test]
fn supports_functions_recursion_and_returns() {
    let source = r#"
fn factorial(n) {
    if n <= 1 {
        return 1
    }
    return n * factorial(n - 1)
}

fn greet(name) {
    print("Hello, {}!", name)
}

fn unit_function() {
}

greet("Milsi")
print("5! = {}", factorial(5))
print(unit_function())
"#;
    assert_eq!(run(source).unwrap(), "Hello, Milsi!\n5! = 120\n()\n");
}

#[test]
fn early_return_stops_function_execution() {
    let source = r#"
fn main() {
    print("before")
    return
    print("after")
}
"#;
    assert_eq!(run(source).unwrap(), "before\n");
}

#[test]
fn mut_assignment_compound_and_block_scoping() {
    let source = r#"
let mut total = 1
total += 2
total *= 3
{
    let total = 100
    print("inner {}", total)
}
if true {
    let total = 5
    print(total)
}
total -= 4
print("outer {}", total)
"#;
    assert_eq!(run(source).unwrap(), "inner 100\n5\nouter 5\n");
}

#[test]
fn let_can_shadow_in_the_same_scope_and_initializer_sees_previous_binding() {
    let source = r#"
let count = 1
let mut count = count + 1
count = count * 10
print(count)
"#;
    assert_eq!(run(source).unwrap(), "20\n");
}

#[test]
fn assignment_is_an_expression_and_functions_can_update_globals() {
    let source = r#"
let mut counter = 0
let mut left = 1
let mut right = 2

fn bump() {
    counter += 1
}

left = right = 5
bump()
bump()
print("{} {} {}", left, right, counter)
"#;
    assert_eq!(run(source).unwrap(), "5 5 2\n");
}

#[test]
fn while_loop_supports_break_and_continue() {
    let source = r#"
let mut number = 0
while number < 8 {
    number += 1
    if number == 3 {
        continue
    }
    if number > 6 {
        break
    }
    if number % 2 == 0 {
        print("{} is even", number)
    } else {
        print("{} is odd", number)
    }
}
"#;
    assert_eq!(
        run(source).unwrap(),
        "1 is odd\n2 is even\n4 is even\n5 is odd\n6 is even\n"
    );
}

#[test]
fn supports_else_if_chains_nested_loops_and_mutable_parameter_copies() {
    let source = r#"
fn classify(value) {
    if value > 10 {
        return "large"
    } else if value > 5 {
        return "medium"
    } else {
        return "small"
    }
}

fn increase(value) {
    let mut value = value
    value += 1
    return value
}

let mut outer = 0
let mut total = 0
while outer < 3 {
    outer += 1
    let mut inner = 0
    while inner < 3 {
        inner += 1
        if inner == 2 {
            continue
        }
        if outer == 3 {
            break
        }
        total += 1
    }
}

print(classify(12))
print(classify(7))
print(classify(3))
print(increase(4))
print(total)
"#;
    assert_eq!(run(source).unwrap(), "large\nmedium\nsmall\n5\n4\n");
}

#[test]
fn arithmetic_comparison_and_logical_operators_follow_precedence() {
    let source = r#"
print(1 + 2 * 3)
print((1 + 2) * 3)
print(7 / 2)
print(7.0 / 2)
print(7 % 4)
print(-5 + 2)
print(1 == 1.0)
print(2 != 2)
print(3 < 4 && 10 >= 10)
print(false || !false)
print("Milsi" < "Rust")
print("abc" == "abc")
"#;
    assert_eq!(
        run(source).unwrap(),
        "7\n9\n3\n3.5\n3\n-3\ntrue\nfalse\ntrue\ntrue\ntrue\ntrue\n"
    );
}

#[test]
fn plus_joins_strings_with_other_values() {
    let source = r#"
print("Result" + 6)
print(6 + "Result")
print("flag=" + true)
print("text: " + "Milsi")
"#;
    assert_eq!(
        run(source).unwrap(),
        "Result6\n6Result\nflag=true\ntext: Milsi\n"
    );
}

#[test]
fn logical_operators_short_circuit() {
    let source = r#"
fn touch() {
    print("touched")
    return true
}

print(false && touch())
print(true || touch())
print(true && touch())
"#;
    assert_eq!(run(source).unwrap(), "false\ntrue\ntouched\ntrue\n");
}

#[test]
fn formats_printed_values_and_escaped_braces() {
    let source = r#"
print("Language: {}", "Milsi")
print("{} + {} = {}", 2, 3, 5)
print("pi is {}", 3.5)
print("escaped {{}} around {}", "value")
print("nothing: {}", "()")
print("plain text")
print(42)
print(true)
print(3.5)
"#;
    assert_eq!(
        run(source).unwrap(),
        "Language: Milsi\n2 + 3 = 5\npi is 3.5\nescaped {} around value\nnothing: ()\nplain text\n42\ntrue\n3.5\n"
    );
}

#[test]
fn supports_cyrillic_identifiers_and_emoji_strings() {
    let source = r#"
let приветствие = "Привет, мир! 🌍"
let имя = "Александр"
print(приветствие + " Меня зовут " + имя)

let реакция = "🚀 + 💻 = ❤️"
print(реакция)
"#;
    assert_eq!(
        run(source).unwrap(),
        "Привет, мир! 🌍 Меня зовут Александр\n🚀 + 💻 = ❤️\n"
    );
}

#[test]
fn reads_input_with_and_without_a_prompt() {
    let source = r#"
let name = input("Name: ")
let color = input()
print("Hello, {}", name)
print("Color: {}", color)
"#;
    assert_eq!(
        run_with_input(source, "Milsi\nblue\n"),
        "Name: Hello, Milsi\nColor: blue\n"
    );
    assert_eq!(run_with_input(source, "\n\n"), "Name: Hello, \nColor: \n");
}

#[test]
fn input_returns_an_empty_string_at_end_of_file() {
    let source = "let text = input()\nprint(\"got {}\", text)\n";
    assert_eq!(run_with_input(source, ""), "got \n");
}

#[test]
fn input_requires_a_string_prompt() {
    let diagnostic = runtime_error("let text = input(42)\n");
    assert!(
        diagnostic.message.contains("string prompt"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn supports_unicode_escape_sequences() {
    let source = "print(\"\\u{414}\\u{43e}\\u{431}\\u{440}\\u{43e} \\u{043f}\\u{043e}\\u{0436}\\u{0430}\\u{043b}\\u{043e}\\u{0432}\\u{0430}\\u{0442}\\u{044c}\")\nprint(\"\\u{1F600}\\u{1F603}\\u{1F604}\")\n";
    assert_eq!(run(source).unwrap(), "Добро пожаловать\n😀😃😄\n");
}

#[test]
fn supports_chinese_arabic_identifiers() {
    let source = r#"
fn 计算(a, b) {
    return a + b
}

let نتيجة = 计算(10, 20)
print(نتيجة)
"#;
    assert_eq!(run(source).unwrap(), "30\n");
}

#[test]
fn renders_diagnostic_at_correct_column_for_multibyte_identifiers() {
    let source = "let привет = 1\nprint(привет123);\n";
    let errors = common::compile_errors(source);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("undefined variable `привет123`"));
    let rendered = common::render("src/main.mls", source, &errors[0]);
    assert!(rendered.contains("--> src/main.mls:2:7"), "{rendered}");
}

#[test]
fn rejects_invalid_unicode_escape() {
    let source = "print(\"\\u{ZZZ}\")\n";
    let errors = common::compile_errors(source);
    assert!(!errors.is_empty(), "expected at least one error");
    assert!(
        errors.iter().any(|e| e.message.contains("unicode escape")),
        "{errors:?}"
    );
}

#[test]
fn supports_line_and_block_comments_and_semicolons_are_optional() {
    let source = r#"
// leading comment
fn main() { /* inline comment */
    let value = 1; // trailing comment
    /* multi
       line */
    print("{}", value)
}
"#;
    assert_eq!(run(source).unwrap(), "1\n");
}

#[test]
fn handles_unicode_identifiers_and_strings() {
    let source = r#"
let привет = "Привет, мир"
let число = 2
print("{} {}", привет, число)
"#;
    assert_eq!(run(source).unwrap(), "Привет, мир 2\n");
    assert_eq!(run("\u{feff}print(\"with bom\")\n").unwrap(), "with bom\n");
}

#[test]
fn empty_program_and_empty_main_do_nothing() {
    assert_eq!(run("").unwrap(), "");
    assert_eq!(run("fn main() {}").unwrap(), "");
}

#[test]
fn renders_undefined_variable_diagnostic() {
    let source = "let a = 1\nlet b = 2\nlet c = 3\nprint(count);\n";
    let errors = compile_errors(source);
    assert_eq!(errors.len(), 1);
    let rendered = render("src/main.mls", source, &errors[0]);
    assert!(
        rendered.contains("error: undefined variable `count`"),
        "{rendered}"
    );
    assert!(rendered.contains("--> src/main.mls:4:7"), "{rendered}");
    assert!(rendered.contains("4 | print(count);"), "{rendered}");
    assert!(
        rendered.contains("  |       ^^^^^ variable not found"),
        "{rendered}"
    );
    assert!(
        rendered.contains("= help: declare it first with `let count = ...`"),
        "{rendered}"
    );
}

#[test]
fn reports_immutable_assignment_and_collects_multiple_errors() {
    let source = r#"
let value = 1
value = 2
print(missing)
"#;
    let errors = compile_errors(source);
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(
        errors[0]
            .message
            .contains("cannot assign to immutable variable `value`")
    );
    assert!(errors[0].help.as_deref().unwrap().contains("let mut value"));
    assert!(errors[1].message.contains("undefined variable `missing`"));
}

#[test]
fn reports_parameter_assignments_as_immutable() {
    let errors = compile_errors("fn change(value) {\n    value = 2\n}\n");
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0]
            .message
            .contains("cannot assign to parameter `value`")
    );
}

#[test]
fn checks_function_arity_and_unknown_functions() {
    let source = r#"
fn add(a, b) {
    return a + b
}
print(add(1))
unknown()
"#;
    let errors = compile_errors(source);
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(
        errors[0]
            .message
            .contains("function `add` expects 2 arguments, but 1 was provided")
    );
    assert!(errors[0].help.as_deref().unwrap().contains("add(a, b)"));
    assert!(errors[1].message.contains("undefined function `unknown`"));
}

#[test]
fn rejects_duplicate_functions_main_parameters_and_builtin_redefinition() {
    let duplicate = compile_errors("fn run() {}\nfn run() {}\n");
    assert!(
        duplicate
            .iter()
            .any(|error| error.message.contains("function `run` is already defined"))
    );

    let main = compile_errors("fn main(value) {}\n");
    assert!(main.iter().any(|error| {
        error
            .message
            .contains("entry function `main` cannot take parameters")
    }));

    let builtin = compile_errors("fn print(value) {}\n");
    assert!(
        builtin
            .iter()
            .any(|error| error.message.contains("`print` is a builtin function"))
    );

    let params = compile_errors("fn pair(value, value) {}\n");
    assert!(
        params
            .iter()
            .any(|error| error.message.contains("duplicate parameter `value`"))
    );
}

#[test]
fn rejects_invalid_control_flow_and_print_without_arguments() {
    let source = r#"
break
continue
return
print()
"#;
    let errors = compile_errors(source);
    assert_eq!(errors.len(), 4, "{errors:?}");
    assert!(
        errors[0]
            .message
            .contains("`break` can only be used inside a loop")
    );
    assert!(
        errors[1]
            .message
            .contains("`continue` can only be used inside a loop")
    );
    assert!(
        errors[2]
            .message
            .contains("`return` can only be used inside a function")
    );
    assert!(
        errors[3]
            .message
            .contains("`print` expects at least one argument")
    );
}

#[test]
fn reports_syntax_errors_with_locations() {
    let source = "fn main() {\n    let value = 1\n    print(value)\n";
    let errors = compile_errors(source);
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0]
            .message
            .contains("expected `}` to close this block")
    );
    let rendered = render("src/main.mls", source, &errors[0]);
    assert!(rendered.contains("--> src/main.mls:1:11"), "{rendered}");

    let invalid_target = compile_errors("1 = 2\n");
    assert!(
        invalid_target[0]
            .message
            .contains("invalid assignment target")
    );

    let missing_initializer = compile_errors("let value\n");
    assert!(
        missing_initializer[0]
            .message
            .contains("expected `=` after variable name")
    );

    let nested = compile_errors("fn outer() {\n    fn inner() {}\n}\n");
    assert!(
        nested[0]
            .message
            .contains("functions can only be declared at the top level")
    );
}

#[test]
fn reports_lexer_errors() {
    let source = "let value = \"open\nlet number = 999999999999999999999999\n";
    let errors = compile_errors(source);
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(
        errors
            .iter()
            .any(|error| error.message.contains("unterminated string literal"))
    );
    assert!(
        errors
            .iter()
            .any(|error| error.message.contains("integer literal is too large"))
    );

    let escape = compile_errors("print(\"bad \\q escape\")\n");
    assert_eq!(escape.len(), 1);
    assert!(escape[0].message.contains("unknown escape sequence `\\q`"));

    let symbol = compile_errors("let value = 1 & 2\n");
    assert_eq!(symbol.len(), 1);
    assert!(symbol[0].message.contains("unexpected character `&`"));

    let comment = compile_errors("print(\"ok\")\n/* open comment\n");
    assert_eq!(comment.len(), 1);
    assert!(comment[0].message.contains("unterminated block comment"));
}

#[test]
fn reports_runtime_division_by_zero_and_type_errors() {
    let division = runtime_error("print(1 / 0)\n");
    assert!(division.message.contains("division by zero"));
    assert_eq!(division.label.as_deref(), Some("the right operand is zero"));

    let subtract = runtime_error("print(\"text\" - 1)\n");
    assert!(
        subtract
            .message
            .contains("operator `-` cannot be applied to string and integer")
    );

    let condition = runtime_error("if 1 {\n    print(\"no\")\n}\n");
    assert!(
        condition
            .message
            .contains("condition must be a boolean, found integer")
    );

    let overflow = runtime_error("let value = 9223372036854775807\nprint(value + 1)\n");
    assert!(overflow.message.contains("integer overflow in `+`"));
}

#[test]
fn reports_formatting_errors_at_runtime() {
    let missing = runtime_error("print(\"Result {}\")\n");
    assert!(missing.message.contains(
        "invalid format string: format string expects 1 placeholder, but 0 were provided"
    ));

    let extra = runtime_error("print(\"Result\", 6)\n");
    assert!(
        extra
            .message
            .contains("uses 0 placeholders, but 1 argument was provided")
    );

    let invalid_placeholder = runtime_error("print(\"Result {name}\", \"x\")\n");
    assert!(
        invalid_placeholder
            .message
            .contains("only `{}` placeholders are supported")
    );

    let unmatched = runtime_error("print(\"brace }\")\n");
    assert!(unmatched.message.contains("unmatched `}`"));

    let first_type = runtime_error("print(1, 2)\n");
    assert!(
        first_type
            .message
            .contains("format string must be a string, found integer")
    );
}

#[test]
fn reports_globals_used_before_initialization_at_runtime() {
    let source = r#"
greet()
let name = "Milsi"
fn greet() {
    print(name)
}
"#;
    let error = runtime_error(source);
    assert!(error.message.contains("undefined variable `name`"));
    assert_eq!(
        error.label.as_deref(),
        Some("variable is not available at this point")
    );
}

#[test]
fn guards_against_unbounded_recursion() {
    let source = r#"
fn dive(n) {
    return dive(n + 1)
}
print(dive(0))
"#;
    let error = runtime_error(source);
    assert!(error.message.contains("maximum call depth of 64 exceeded"));
    assert!(error.label.as_deref().is_some());
}

#[test]
fn supports_arrays_indexing_and_builtin_functions() {
    let source = r#"
let numbers = [1, 2, 3]
print("{}", numbers[0] + numbers[2])
print("{}", len(numbers))
print("{}", numbers)
let names = ["alpha", "beta"]
print("{}", names[-1])
print("{}", contains(names, "alpha"))
let more = push(numbers, 4)
print("{}", len(more))
print("{}", type(more))
print("{}", first(numbers))
print("{}", last(numbers))
print("{}", max(2, 9))
print("{}", min(2.5, 1))
"#;
    assert_eq!(
        run(source).unwrap(),
        "4\n3\n[1, 2, 3]\nbeta\ntrue\n4\narray\n1\n3\n9\n1\n"
    );
}

#[test]
fn reports_array_index_errors() {
    let out_of_bounds = runtime_error("let items = [1, 2]\nprint(items[5])\n");
    assert!(
        out_of_bounds.message.contains("out of bounds"),
        "{}",
        out_of_bounds.message
    );

    let wrong_type = runtime_error("let value = 1\nprint(value[0])\n");
    assert!(
        wrong_type.message.contains("cannot index"),
        "{}",
        wrong_type.message
    );

    let wrong_index = runtime_error("let items = [1]\nprint(items[\"zero\"])\n");
    assert!(
        wrong_index.message.contains("must be an integer"),
        "{}",
        wrong_index.message
    );
}

#[test]
fn reports_builtin_arity_errors() {
    let errors = compile_errors("print(len())\n");
    assert!(
        errors[0].message.contains("`len` expects 1 argument"),
        "{}",
        errors[0].message
    );
}

#[test]
fn iterates_arrays_strings_and_ranges_with_for() {
    let source = r#"
let mut total = 0
for value in [1, 2, 3] {
    total += value
}
print(total)

for letter in "abc" {
    print(letter)
}

for index in range(0, 5, 2) {
    print(index)
}

for value in [1, 2, 3, 4] {
    if value == 2 {
        continue
    }
    if value == 4 {
        break
    }
    print("kept {}", value)
}
"#;
    assert_eq!(
        run(source).unwrap(),
        "6\na\nb\nc\n0\n2\n4\nkept 1\nkept 3\n"
    );
}

#[test]
fn assigns_array_elements_and_reports_errors() {
    let source = r#"
let mut items = [1, 2, 3]
items[0] = 10
items[1] += 5
items[-1] = 9
print(items)
"#;
    assert_eq!(run(source).unwrap(), "[10, 7, 9]\n");

    let immutable = compile_errors("let items = [1]\nitems[0] = 2\n");
    assert!(
        immutable[0]
            .message
            .contains("cannot change an element of immutable variable `items`"),
        "{:?}",
        immutable
    );

    let bounds = runtime_error("let mut items = [1]\nitems[3] = 2\n");
    assert!(
        bounds.message.contains("out of bounds"),
        "{}",
        bounds.message
    );
}

#[test]
fn indexes_strings_and_reads_map_entries() {
    let source = r#"
let text = "Milsi"
print(text[0])
print(text[-1])
print(len(text))

let mut person = {"name": "Ada", "age": 36}
person["age"] += 1
person["city"] = "London"
print(person["name"])
print(person["age"])
print(len(person))
print(keys(person))
print(has(person, "city"))
print(has(person, "job"))
print(type(person))
"#;
    assert_eq!(
        run(source).unwrap(),
        "M\ni\n5\nAda\n37\n3\n[name, age, city]\ntrue\nfalse\nmap\n"
    );
}

#[test]
fn reports_missing_map_keys_and_duplicate_literals() {
    let missing = runtime_error("let person = {\"name\": \"Ada\"}\nprint(person[\"age\"])\n");
    assert!(missing.message.contains("map has no key `age`"));

    let duplicates = compile_errors("let person = {\"a\": 1, \"a\": 2}\n");
    assert!(
        duplicates[0].message.contains("duplicate key `a`"),
        "{duplicates:?}"
    );

    let wrong_key = runtime_error("let person = {\"a\": 1}\nprint(person[0])\n");
    assert!(wrong_key.message.contains("map key must be a string"));
}

#[test]
fn stores_functions_in_variables_and_parameters() {
    let source = r#"
fn double(value) {
    return value * 2
}

fn apply(function, value) {
    return function(value)
}

let twice = double
print(twice(21))
print(apply(double, 5))
print(apply(twice, 1))
"#;
    assert_eq!(run(source).unwrap(), "42\n10\n2\n");

    let not_a_function = runtime_error("let value = 1\nvalue()\n");
    assert!(
        not_a_function
            .message
            .contains("is a integer, not a function"),
        "{}",
        not_a_function.message
    );
}

#[test]
fn catches_runtime_errors_with_try_and_catch() {
    let source = r#"
let mut items = [1]

try {
    print(items[5])
} catch problem {
    print("first: {}", problem)
}

try {
    print(1 / 0)
} catch problem {
    print("second: {}", problem)
}

print("done")
"#;
    assert_eq!(
        run(source).unwrap(),
        "first: index 5 is out of bounds for an array of length 1 (valid indexes are 0 to 0)\nsecond: division by zero (check the divisor before dividing)\ndone\n"
    );
}

#[test]
fn reads_and_writes_files() {
    let directory = std::env::temp_dir().join(format!("milsi-files-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("notes.txt");
    let escaped = path
        .display()
        .to_string()
        .replace(std::path::MAIN_SEPARATOR, "/");
    let quote = char::from(34);
    let newline = char::from(10);
    let source = [
        format!("let path = {quote}{escaped}{quote}"),
        format!("write_file(path, {quote}first{quote})"),
        format!("append_file(path, {quote}second{quote})"),
        "print(read_file(path))".to_string(),
        "print(exists(path))".to_string(),
    ]
    .join(&newline.to_string());
    assert_eq!(
        run(&source).unwrap(),
        format!("firstsecond{newline}true{newline}")
    );
    std::fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn expands_imports_from_another_file() {
    let directory = std::env::temp_dir().join(format!("milsi-imports-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(
        directory.join("lib.mls"),
        "fn double(value) {\n    return value * 2\n}\n",
    )
    .unwrap();
    let main = directory.join("main.mls");
    std::fs::write(&main, "use \"lib.mls\"\n\nprint(double(21))\n").unwrap();

    let source = milsi::diagnostics::SourceFile::read(&main).unwrap();
    let expanded = milsi::project::expand_imports(&source).unwrap();
    let program = milsi::compiler::compile(&expanded).unwrap();
    let mut output = Vec::new();
    Interpreter::execute_with_input(&program, &mut output, Box::new(Cursor::new(Vec::new())))
        .unwrap();
    assert_eq!(String::from_utf8(output).unwrap(), "42\n");

    std::fs::remove_dir_all(&directory).unwrap();
}
