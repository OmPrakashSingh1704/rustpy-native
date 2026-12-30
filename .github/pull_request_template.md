## What this changes

<!-- And why. Link the issue, for example "Closes #12". -->

## Checks

- [ ] `cargo test` passes
- [ ] New behavior has a program in `tests/programs`, whose `.out` file CPython 3.13 wrote
- [ ] `python playground/build.py` passes, if the runtime or the IR changed
- [ ] Nothing gives a silently wrong result: what cannot work as in CPython is an error
