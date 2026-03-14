# Windows shenanigans

CMD doesn't have VT enabled by default. You have to enable it via Win32 Api.\
Which means, colors (Ansi escape codes) don't work by default. 

This is a wrapper program to do that.

```sh
Usage:
    <shortcutrun> <program-to-run> [args to pass]
```