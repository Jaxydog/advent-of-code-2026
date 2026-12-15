# Advent of Code 2026

Solutions for Advent of Code 2026.

All code contained within this repository is 100% human-written,
because AI is lame and I value the prospect of learning
and developing my own skills as a developer higher than
prompting Claude (or whatever your personally preferred model is) to
solve all of my problems for me.

Perchance.

In pursuit of constant improvement,
I also am intentionally not using any dependencies
that I myself have not created.
This means that, unfortunately,
I alone am to blame for all of the terrible code
contained within these here walls.
Currently, the project's sole dependency is [`carp`][1],
which is a minimal command-line argument parsing library
that is loosely based on the now-unmaintained [`getargs`][2] library.

As per usual, this project is written an endorsed by
transgender spiders 🕷️🕸️🏳️‍⚧️

## Usage

If, for some reason,
you want to run my solutions locally,
you can run the following commands:

```sh
git clone https://github.com/Jaxydog/advent-of-code-2026.git
cd advent-of-code-2026

cargo run --release -- --day 1 --part 1 --example
```

In order to evaluate your own solutions,
place each day's input text into the `data` directory
using the filename format `%02d.txt`
(for example, the file for day 4 would be `data/04.txt`,
and the file for day 13 would be `data/13.txt`).

Alternatively, as mentioned previously [a couple of years ago][3],
you may also stare at your puzzle input and think
*really hard* and the solution may be revealed to you in a dream.
This works especially well for any day that
I haven't written a solution for yet.

## License

This software is licensed under the Mozilla Public License, v 2.0.
This is because, unlike in 2024, I do care a little bit now.

[1]: https://github.com/Jaxydog/carp/
[2]: https://github.com/j-tai/getargs/
[3]: https://github.com/Jaxydog/advent-of-code-2024/
