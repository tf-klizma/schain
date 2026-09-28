# schain

Walk a symlink chain without following it blindly. Prints the final target,
each hop, and reports cycles instead of looping forever.

cargo run --quiet -- /usr/bin/python3

Exit codes: 0 resolved, 1 I/O or cycle, 2 usage.

`--batch` reads one path per line from stdin and keeps going after errors.

cargo test
