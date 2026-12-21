## What changed, and why

## Out of scope (left for later)

## Checks that caught something
One line per catch: the check's name and what it caught. CONTRIBUTING.md,
"How a change gets in", step 3, counts these to decide which checks stay.

## Checklist
Each line points at the rule it checks.

- [ ] Run and used, not only tested: CONTRIBUTING.md, "How a change gets in", step 5.
- [ ] Tests check behavior, failed first, and take their expected values from outside the code: CODE_QUALITY.md, "Tests".
- [ ] No hidden error, no warning switched off without a reason: CODE_QUALITY.md, "Shape", and CONTRIBUTING.md, "Getting set up".
- [ ] Protected code (emergency stop, permission checks, `unsafe`) re-read: CONTRIBUTING.md, "Protected code".
- [ ] Screens checked with `tools/screen-check`: CONTRIBUTING.md, "How a change gets in", step 1.
- [ ] Any new setting, option, or environment variable is named here, with why an existing one would not do: CODE_QUALITY.md, "Shape".
- [ ] At most 400 changed lines (`sh scripts/check-change-size.sh origin/main`, or the branch below for a stacked one) and about one thing, unless the owner labeled it "large change": CONTRIBUTING.md, "How a change gets in", step 5.
- [ ] Anything built here names the alternatives and argues why ours is better: CODE_QUALITY.md, "Shape", and CONTRIBUTING.md, "Lean on what already exists".
- [ ] Nothing private: CONTRIBUTING.md, "Write for someone who has only this repository".
