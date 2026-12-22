---
layout: home
description: Milsi is a small interpreted language with a Rust-like syntax that ships as one executable file.

hero:
  name: Milsi
  text: A small language with a Rust-like syntax
  tagline: One executable file for run, check, format and build.
  image:
    src: /favicon.svg
    alt: Milsi
  actions:
    - theme: brand
      text: Read the documentation
      link: /documentation
    - theme: alt
      text: Install Milsi
      link: /guide/installation

features:
  - title: One file to install
    details: The milsi program runs, checks and formats your code, creates projects and updates itself. It needs no runtime and no other tools.
  - title: A syntax you can read at once
    details: Variables, functions, if, for and while look like Rust, but there are no types to declare and nothing to compile by hand.
  - title: Mistakes are found early
    details: Milsi checks the whole program before it runs a single line, so a misspelled name never stops a program halfway.
  - title: Any script in your code
    details: Names, strings and comments can use Cyrillic, Greek, Arabic, emoji and everything else in Unicode.
---

## See it

```mls
fn greet(name) {
    print("Hello, {}!", name)
}

let languages = ["Milsi", "Rust"]
for language in languages {
    greet(language)
}
```

```output
Hello, Milsi!
Hello, Rust!
```

## Start here

- [Read the documentation](./documentation) to learn the language on one page.
- [Install Milsi](./guide/installation) on Windows or Linux.
- [Write your first project](./guide/quickstart) in five steps.
- [Look up a built-in function](./reference/built-ins).

::: info Milsi is young
There is no network access in the language yet. The [Limits](./reference/limits) page lists everything that is still missing.
:::
