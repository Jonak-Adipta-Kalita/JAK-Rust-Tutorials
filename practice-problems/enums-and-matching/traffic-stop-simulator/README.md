# Traffic Light Simulator

No sleeping or waiting: just add up the seconds and print instantly.

## Lights

| Light  | Duration | Message     | Next   |
|--------|----------|-------------|--------|
| Red    | 30s      | `Stop`      | Green  |
| Green  | 25s      | `Go`        | Yellow |
| Yellow | 5s       | `Slow down` | Red    |

## Part A

Start at Red, time 0. Print 9 lights (3 full cycles), one per line:

```text
t=0s RED: Stop (30s)
t=30s GREEN: Go (25s)
```

Then print:

```text
Total: 180s
```

## Part B

Before each light, wait for the user to press Enter or type `p`.

| When `p` is typed | Result                                        |
|-------------------|-----------------------------------------------|
| Before Green      | The next Red lasts 45s (that one time only)   |
| Before Red        | Print `Button ignored`                        |
| Before Yellow     | Print `Button ignored`                        |
