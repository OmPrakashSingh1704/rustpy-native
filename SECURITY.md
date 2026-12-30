# Security

## Reporting a problem

Please do not open a public issue. Use
[Report a vulnerability](https://github.com/OmPrakashSingh1704/rustpy-native/security/advisories/new)
instead, which only the maintainers can read. Give a short program that shows the problem, your
system, and the commit.

There are no releases yet, so fixes go to the latest commit on `main`.

## What counts

- A Python program without errors of its own makes the compiled program read or write memory it
  should not, for example after an object was freed
- Input to a compiled program does that, such as text for `json.loads()` or a pattern for `re`
- The compiler runs code of the program while it only compiles it
- The demo page lets a program reach more than its own page

A compiled program has all rights of the user who runs it, as with CPython. `rustpy` is not a
sandbox, so only run programs you trust. Wrong results and ordinary crashes with an error message
are bugs: please open an issue for them.
