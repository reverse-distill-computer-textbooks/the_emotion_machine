# A critic switches methods

Imagine inspecting mislabeled bins one at a time for a spare part. A critic counts unsuccessful inspections and switches to a catalog lookup when the direct method has used its allowance. The fallback succeeds in a fixed three ticks in this fixture. A successful direct inspection on the last allowed tick wins; an exhausted list also triggers fallback. The positive allowance and known fallback cost are assumptions, not findings about human thinking. This is a toy inspired by Minsky’s critics and selectors, not a reconstruction of his architecture.

```sh
python3 labs/critic.py
python3 labs/critic.py --test
rustc --edition=2021 -D warnings labs/critic.rs -o /tmp/critic
/tmp/critic
/tmp/critic --test
```

The demo switches at two failed inspections (five ticks total). Allowing four attempts reaches the part directly in four ticks. On a trace with no successful inspection, a higher allowance costs time instead. The tests compare the streaming control loop against a slice-and-search oracle for all binary traces of length zero through eight and six positive allowances (3,066 comparisons in each language).
