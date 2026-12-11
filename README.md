# shove

Sokoban in the terminal, drawn as pixel art with half-block characters (`▀`):
each cell holds two vertically stacked pixels via its foreground and background
colours. Needs a truecolor terminal; no fonts or graphics protocol.

```sh
mise run run                     # bundled levels
mise run run foo.xsb             # any XSB collection
```

Keys: arrows / wasd / hjkl move, `u` undo, `y` redo, `r` restart, `n`/`p`
next/previous level, `q` back to the menu.

Tiles are drawn at 32, 16, 8 or 4 pixels, the largest that fits the terminal.
Best scores are saved to `$XDG_DATA_HOME/shove/progress.txt`, keyed by a hash of
the map.

## Sprites

`assets/sprites/*.txt`, 16x16, embedded at build time. Palette lines map a
character to a colour (`b = #8f4f3a`), `.` is transparent, `;` starts a comment.
`cargo test` checks they parse.

## Levels

`assets/levels.xsb`. `cargo test` proves each one solvable with a BFS solver.
