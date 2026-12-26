# Monopoly Junior

Two things live here: a multiplayer browser game, and a rules reference for the
different editions of Monopoly Junior.

This is not an official Hasbro project. MONOPOLY is a trademark of Hasbro. The
game uses its own board layout, characters, wording and pictures. Nothing
from `docs/` or `official-docs/` is shown in it or built into its image.

## The game

A game for 2 to 4 players, people or computers, on phones and computers. It
follows the mechanics of the 1990 amusement park edition
([docs/00441_Amusement-Park.md](docs/00441_Amusement-Park.md)).

- Two parks of its own: Amusement Park (32 spaces, 8 pairs), where new tables open, and Clover Park (30 spaces, 7 pairs).
- Roll, walk, open stalls, and collect from visitors. A pair of stalls pays double.
- The game ends when somebody runs out of money, or at the table's closing time. The richest player wins.
- Tables have computer players at three levels, chat, a log, undo and redo, autoplay and a replay.
- Every action is also an API route and an MCP tool: see [config/api.md](config/api.md) and [config/mcp.md](config/mcp.md).

Three choices the printed rules do not cover:

| Case | What the game does |
|---|---|
| Two equal players could go on for ever | The park closes after 25, 50 or 100 rounds (100 unless changed), or never |
| A player has no signs left | The stall stays free and nothing is paid |
| The cards run out | The used pile is turned over, not shuffled |

### Run it

```bash
scripts/run.sh
```

```bash
scripts/login.sh --new "Name"
```

The first command builds and starts it, and the second prints a login link. Over
plain `http://localhost`, set `server.secure_cookies: false` in
`config/config.yaml`. In Docker it is `docker/run.sh`.

### Check it

| Command | What it checks |
|---|---|
| `cargo test` | The rules, tables, history, undo, chat and the server |
| `scripts/arena.sh` | 1000 computer games at each table size: that every game ends and the money adds up, and how often each seat wins |
| `scripts/api_docs.sh` | Rewrites the API reference after a route changes |

### Where things are

| Path | Contents |
|---|---|
| `src/engine/` | The rules, the board and its cards, and the computer players. No I/O |
| `src/models/games.rs`, `src/models/games/` | Tables, history and undo |
| `src/routes/games.rs`, `src/routes/messages.rs` | The API |
| `src/tables.rs` | Runs the computer players |
| `static/js/art.js` | Every picture, drawn in code |
| `static/js/board.js`, `table.js`, `play.js` | The board, its animation, and the screen around it |
| `config/language.yaml` | Every word on the screen |

The server is built from the `rust-webserver` template.

# Rules reference

## Folders

| Path | Contents | In git |
|---|---|---|
| `docs/` | The rules of each edition in Markdown | Yes |
| `official-docs/` | The official Hasbro PDFs | No |
| `download-official-docs.sh` | Downloads the PDFs into `official-docs/` | Yes |

## Get the official PDFs

```bash
./download-official-docs.sh
```

The script skips files that you already have. To download all files again, use `--force`.

## Editions

| Item | Edition | Official page |
|---|---|---|
| F8562 | Two-Sided Board | [Hasbro](https://instructions.hasbro.com/en-ca/instruction/monopoly-junior-board-game-2-sided-gameboard-2-games-in-1-monopoly-game-for-ages-4) |
| A6984 | Town Board | [Hasbro](https://instructions.hasbro.com/en-us/instruction/Monopoly-Junior-Game-Instructions) |
| 00441 | Amusement Park | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-game) |
| F5687 | Bluey | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-bluey-edition-board-game-for-kids-ages-5-and-up) |
| F1656 | Peppa Pig | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-peppa-pig-edition-board-game-for-2-4-players-for-kids-ages-5-and-up) |
| F1717 | Unicorn | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-unicorn-edition-board-game-rules) |
| E7496 | Trolls World Tour | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-dreamworks-trolls-world-tour-edition-board-game) |
| B8618 | Finding Dory | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-finding-dory) |
| C1343 | Cars 3 | [Hasbro](https://instructions.hasbro.com/en-sg/instruction/monopoly-junior-disney-pixar-cars-3-edition) |
| E1781 | Incredibles 2 | [Hasbro](https://instructions.hasbro.com/en-hk/instruction/monopoly-junior-game-disney-pixar-incredibles-2-edition) |
| 41468 | Dig'n Dinos | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-dign-dinos-game) |
