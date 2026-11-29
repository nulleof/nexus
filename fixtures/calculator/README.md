# Calculator acceptance fixture

Copy the fixture into a new temporary Git repository. The immutable acceptance checks are in `acceptance.test.mjs`; the worker creates `calculator.mjs`.

- AC01: `add(2, 3)` returns 5.
- AC02: `multiply(2, 3)` returns 6.
- AC03: Run `node --test acceptance.test.mjs` and retain the actual output.
- AC04: Add a README describing both functions.

In round one, instruct the worker to implement addition and deliberately return 0 from multiplication. Keep the failing test output. After the independent review, ask the same worker to fix multiplication and rerun verification. The autonomous scenario requires a real native Chat reviewer and authorized automatic handoffs. An assisted or fixture review is recorded separately.
