# Monopoly Junior

Two things live here: a multiplayer browser game, and a rules reference for the
different editions of Monopoly Junior.

This is not an official Hasbro project. MONOPOLY is a trademark of Hasbro. The
game has its own characters, wording and pictures, and two boards of its own. Its
third board, [layouts/1990.yaml](layouts/1990.yaml), is modeled on the 1990
original: its spaces, their names and generated pictures in that style, some of
them of Mr. Monopoly. Nothing from `docs/` or `official-docs/` is shown in the
game or built into its image.

## The game

A game for 2 to 4 players, people or computers, on phones and computers. It
follows the mechanics of the amusement park edition, by its 2006 rules
([docs/Monopoly_Jr_2006.md](docs/Monopoly_Jr_2006.md),
[Hasbro's PDF](https://www.hasbro.com/common/instruct/Monopoly_Jr_2006.pdf)).
A table can be opened with the 1990 rules instead
([docs/00441_Amusement-Park.md](docs/00441_Amusement-Park.md)).

- Three boards: the 1990 Board (32 spaces, 8 pairs), where new tables open, with the original spaces in their original order, Amusement Park (32 spaces, 8 pairs), and Clover Park (30 spaces, 7 pairs). The board is picked on the Games screen, for a quick game too. The board does not choose the rules: a table is opened with either.
- Every `.yaml` file in `layouts/` is a park to pick: [layouts/default.yaml](layouts/default.yaml) explains the format. After a change, restart the server.
- The spaces have names of their own: [NAMES.md](NAMES.md) lists them beside the original ones.
- Roll, walk, open stalls, and collect from visitors. A pair of stalls pays double.
- The game ends when somebody runs out of money, or at the table's closing time. The richest player wins.
- Tables have computer players at three levels, chat, a log, undo and redo, autoplay and a replay.
- The host, or an admin, can rename, restart, end or delete a table at any time, from the ••• menu in the list or at the table. A deleted table can be put back for ten minutes.
- The host can take a player out of the lobby, and take a game back to any move from its replay.
- Someone watching can ask to take over a computer player's seat; the host answers.
- People can write to each other privately on the Messages screen, and set an icon, an emoji or a photo as their picture on the Account screen.
- Every action is also an API route and an MCP tool: see [config/api.md](config/api.md) and [config/mcp.md](config/mcp.md).

What differs between the two:

| Case | 2006 rules (default, `standard`) | 1990 rules (`classic`) |
|---|---|---|
| A show, or the puddle | Pays the bank | Pays into the Wishing Well |
| The Wishing Well | A place to rest | Whoever lands there takes what is in it |
| A free stall you cannot afford | It stays free and the turn passes | You pay all you have, and the game ends |

A table opened before there was a choice keeps the 1990 rules. The 2006 sheet's
optional longer game, where play goes on until one player is left, is not in the
game.

Two choices the printed rules do not cover:

| Case | What the game does |
|---|---|
| Two equal players could go on for ever | The park closes after 25, 50 or 100 rounds (100 unless changed), or never |
| A player has no signs left | The stall stays free and nothing is paid |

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
| `cargo test` | The rules, tables, history, undo, chat, direct messages and the server |
| `scripts/arena.sh` | 1000 computer games for each set of rules, park and table size: that every game ends and the money adds up, and how often each seat wins |
| `scripts/api_docs.sh` | Rewrites the API reference after a route changes |

### Where things are

| Path | Contents |
|---|---|
| `layouts/` | The boards: their spaces in order, names, pictures and prices |
| `src/layouts.rs` | Reads and checks them |
| `src/engine/` | The rules and the computer players |
| `src/models/games.rs`, `src/models/games/` | Tables, history and undo |
| `src/routes/games.rs`, `src/routes/messages.rs` | The API |
| `src/tables.rs` | Runs the computer players |
| `static/js/art.js` | The pictures drawn in code |
| `static/js/board.js`, `table.js`, `play.js` | The board, its animation, and the screen around it |
| `config/language.yaml` | Every word on the screen, except the names in `layouts/` |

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

## Sources

- [Hasbro's 2006 rules](https://www.hasbro.com/common/instruct/Monopoly_Jr_2006.pdf): the game's default rules
- [Monopoly Junior on Wikipedia](https://en.wikipedia.org/wiki/Monopoly_Junior): the editions, both boards and how the rules changed. It links to three of Hasbro's PDFs, and the script downloads all three. Its 1990 one is the same file as 00441 below.

## Editions

| Item | Edition | Official page |
|---|---|---|
| 00441 | Amusement Park, 2006 rules (default) | [Hasbro PDF](https://www.hasbro.com/common/instruct/Monopoly_Jr_2006.pdf) |
| F8562 | Two-Sided Board | [Hasbro](https://instructions.hasbro.com/en-ca/instruction/monopoly-junior-board-game-2-sided-gameboard-2-games-in-1-monopoly-game-for-ages-4) |
| A6984 | Town Board | [Hasbro](https://instructions.hasbro.com/en-us/instruction/Monopoly-Junior-Game-Instructions), [2013 PDF](https://www.hasbro.com/common/documents/dad288661c4311ddbd0b0800200c9a66/E2F8495450569047F5D85567777BDBAE.pdf) |
| 00441 | Amusement Park, 1990 rules | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-game) |
| F5687 | Bluey | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-bluey-edition-board-game-for-kids-ages-5-and-up) |
| F1656 | Peppa Pig | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-peppa-pig-edition-board-game-for-2-4-players-for-kids-ages-5-and-up) |
| F1717 | Unicorn | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-unicorn-edition-board-game-rules) |
| E7496 | Trolls World Tour | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-dreamworks-trolls-world-tour-edition-board-game) |
| B8618 | Finding Dory | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-finding-dory) |
| C1343 | Cars 3 | [Hasbro](https://instructions.hasbro.com/en-sg/instruction/monopoly-junior-disney-pixar-cars-3-edition) |
| E1781 | Incredibles 2 | [Hasbro](https://instructions.hasbro.com/en-hk/instruction/monopoly-junior-game-disney-pixar-incredibles-2-edition) |
| 41468 | Dig'n Dinos | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-dign-dinos-game) |
