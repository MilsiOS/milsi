import pathlib
import re

path = pathlib.Path("tests/language.rs")
text = path.read_text(encoding="utf-8")

pattern = re.compile(
    r"#\[test\]\r?\nfn reads_and_writes_files\(\) \{.*?\r?\n\}\r?\n", re.DOTALL
)

lines = [
    "#[test]",
    "fn reads_and_writes_files() {",
    '    let directory = std::env::temp_dir().join(format!("milsi-files-{}", std::process::id()));',
    "    std::fs::create_dir_all(&directory).unwrap();",
    '    let path = directory.join("notes.txt");',
    '    let escaped = path.display().to_string().replace(std::path::MAIN_SEPARATOR, "/");',
    "    let quote = char::from(34);",
    "    let newline = char::from(10);",
    "    let source = [",
    '        format!("let path = {quote}{escaped}{quote}"),',
    '        format!("write_file(path, {quote}first{quote})"),',
    '        format!("append_file(path, {quote}second{quote})"),',
    '        "print(read_file(path))".to_string(),',
    '        "print(exists(path))".to_string(),',
    "    ]",
    "    .join(&newline.to_string());",
    '    assert_eq!(run(&source).unwrap(), format!("firstsecond{newline}true{newline}"));',
    "    std::fs::remove_dir_all(&directory).unwrap();",
    "}",
    "",
]
replacement = chr(10).join(lines)

updated, count = pattern.subn(replacement, text)
if count != 1:
    raise SystemExit(f"matched {count} times")

path.write_text(updated, encoding="utf-8")
