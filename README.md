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
follows the mechanics of the amusement park edition, by its 1990 rules
([docs/00441_Amusement-Park.md](docs/00441_Amusement-Park.md)).
A table can be opened with the 2006 rules instead
([docs/Monopoly_Jr_2006.md](docs/Monopoly_Jr_2006.md),
[Hasbro's PDF](https://www.hasbro.com/common/instruct/Monopoly_Jr_2006.pdf)).

- Three boards: the 1990 Board (32 spaces, 8 pairs), where new tables open, with the original spaces in their original order, Amusement Park (32 spaces, 8 pairs), and Clover Park (30 spaces, 7 pairs). The board is picked on the Games screen, for a quick game too. The board does not choose the rules: a table is opened with either.
- Every `.yaml` file in `layouts/` is a park to pick: [layouts/default.yaml](layouts/default.yaml) explains the format. After a change, restart the server.
- The spaces have names of their own: [NAMES.md](NAMES.md) lists them beside the original ones.
- Roll, walk, open stalls, and collect from visitors. A pair of stalls pays double.
- The game ends when somebody runs out of money, or at the table's closing time. The richest player wins.
- Tables have computer players at three levels, chat, a log, undo and redo, autoplay and a replay.
- The host, or an admin, can rename, restart, end or delete a table at any time, from the ••• menu in the list or at the table. A deleted table can be put back for ten minutes.
- The host can take a player out of the lobby, and take a game back to any move from its replay.
- Each person has their own settings for the table, in its options and kept on their account (`src/models/play_settings.rs`). Each part is a choice of its own: the shape and edges of the spaces, the color strip, whether the top row stays upright, the background, the middle, pictures on the properties and on the other spaces, names, prices, coins, pair symbols, colors on the special spaces, hiding the players in the top bar, the animations and the sound effects.
- It starts with long, straight spaces like the printed board's on a quiet background, with light drawings in the middle.
- The table's speed sets both the computer's pause and the animations. At the two slow speeds the die rocks instead of tumbling, and the computer waits until its last move has been shown. The three speeds below those (`static/js/steady.js`) show one thing at a time, each with a rest after it.
- Sound effects are switched on and off from the bar at the top of a table, or in its options.
- Someone watching can ask to take over a computer player's seat; the host answers.
- People can write to each other privately on the Messages screen, and set an icon, an emoji or a photo as their picture on the Account screen.
- Yes or no play lets somebody play with yes, no or silence: see [below](#yes-or-no-play).
- Every action is also an API route and an MCP tool: see [config/api.md](config/api.md) and [config/mcp.md](config/mcp.md).

What differs between the two:

| Case | 2006 rules (`standard`) | 1990 rules (default, `classic`) |
|---|---|---|
| A show, or the puddle | Pays the bank | Pays into the Wishing Well |
| The Wishing Well | A place to rest | Whoever lands there takes what is in it |
| A free stall you cannot afford | It stays free and the turn passes | You pay all you have, and the game ends |

A table opened before there was a choice keeps the 1990 rules. The 2006 sheet's
optional longer game, where play goes on until one player is left, is not in the
game.

A table can also ask before buying a stall. This is off unless the host turns it
on, when opening the table or later in its options: the printed rules buy a free
stall at once.

Two choices the printed rules do not cover:

| Case | What the game does |
|---|---|
| Two equal players could go on for ever | The park closes after 25, 50 or 100 rounds (100 unless changed), or never |
| A player has no signs left | The stall stays free and nothing is paid |

### Yes or no play

For a player who answers with yes, no or nothing at all. On their turn the game
asks one question at a time, out loud and with large Yes and No buttons. After
silence it asks once more in other words, with a reason. After more silence it
makes its default move, says so, and goes on. The buttons stay for a few seconds,
so that a late answer still counts.

| Question | Yes | No | Silence |
|---|---|---|---|
| Roll? | Rolls | Asks again; a second no pauses the game, or changes nothing, as set | Rolls |
| Buy this stall? | Buys it | Leaves it, and the turn passes | Buys it, unless that would take all the player's money |
| Free stall here? | Puts it there | Offers the other place; no to both takes the better one | Takes the better one |

A late answer to the last two takes the default move back, as long as only
computer players have moved since. After another person's move, or about rolling,
it only makes the next wait longer. With no time limit, silence moves nothing:
the question stays open until there is an answer, and the game goes on asking.

What it does while nobody answers is one plan, on the **Silence** card of the
same screen. The page, a live call and every agent follow it:

| Part | At first |
|---|---|
| Steps, up to 8: a time, what to do (ask again, other words, cheer, check in, note for the helper), and words of your own | Other words after the usual time, a cheer after 15 s, a check-in after 20 s |
| After the last step | It goes on every 25 s |
| A long silence | After 5 minutes: it asks every 60 s and shows a note. It can also play on, or pause |
| A sound holds the next ask back | For 15 s at most |
| Ask from the game's page when the agent goes quiet | On |

- Patient, Normal and Keep it moving are ready-made plans. Any change makes it your own. A helper can also tell the agent (`set_silence_plan`).
- With a time limit (every mode but No time limit) the game still plays on after its number of asks.
- An agent calls `wait_for_answer` after each question. It returns when somebody has answered, or when the next step is due, with the words to say.
- If the agent has not come back 10 seconds after a step was due, the open game page asks out loud itself, and stops when the agent is back. The page must have been tapped once.
- Instructions for quiet moments, on the same card, go to every agent and to the voice of a live call.
- The card lists what happened in the day's silences, with the seconds.
- `node scripts/check_silence.js` plays long silences, with and without noise, through the page's own code.

Who talks is one choice:

| Who talks | What it is |
|---|---|
| My agent (at first) | An agent over MCP, on a call or in a voice chat |
| Live call | A voice from OpenAI or Gemini, started at the table |
| This device | The browser's own voice, on each device where it is turned on |
| Nobody | Only the Yes and No buttons |

- The voice tells the game while the board shows it. **Lively** (at first) has every step of every player's move and a happy word now and then; **Short** has each roll and what came of it. Simple speech decides only how long the sentences are.
- **Board waits** (at first): the next step starts when the voice has said the last one. For an agent that is when it calls `get_questions` again. A step on the page waits 8 seconds at most, and a computer player 20. **Voice keeps up**: the board goes on, and the voice leaves out what is old.

The switches:

| Switch | Belongs to | Where | At first |
|---|---|---|---|
| Yes or no play | The account | Voice and answers screen | Off |
| Ask before rolling | The account | Voice and answers screen, Answers | On |
| Ask out loud on this device | The browser | Voice and answers screen, with This device | Off |
| Ask before buying a stall | The table | Games screen, and the table's options | Off |
| Practice, which keeps no answers | The table | Games screen, and the table's options | Off |

- The voice is one of the browser's own, picked on the Voice and answers screen of each device, under This device. The page has to be tapped once after it opens, because iPads allow no speech before that.
- The page that asks out loud also keeps the time. With none open, the game waits.
- The time to answer starts at 6 seconds and follows the player's latest answers, between 4 and 10. After four silences in a row the game asks once per question instead of twice, until the next answer.
- A live call, started with **Start call** at the table, puts a voice from OpenAI (`gpt-live-1.2`) or Gemini (`gemini-live-duplex-1`) in place of the browser's own. It talks and listens at the same time. The game still picks the question, keeps the time and makes the moves, and the Yes and No buttons work throughout. A call joins the game where it is: it starts with the question that is open now, and tells nothing from before it began. A call that fails or drops leaves the browser's voice to go on from the same question.
- The simplest way to set the keys is `calls.openai_key` and `calls.gemini_key` in `config.yaml`. They apply while the server runs, in every instance.
- `manage mirror-settings --from 4 --to 2` gives account 2 the settings of account 4, in place of its own, and keeps the two the same: a change on either is saved on both. `--one-way` leaves account 4 alone. An admin does the same under Mirrors on the Users screen, and ends it there.
- `manage set-call-key --provider openai` saves a key read from stdin, without signing in.
- Calls need a provider's API key. The owner enters it on the Voice and answers screen, under Live call; it is sealed in the database of that instance, never shown again, and every account there can use it. The page must be served over https (or from localhost), or the browser gives no microphone.
- In a call an answer counts the first time: nothing confirms it or asks for it again. While the player makes sound, or a recording is being listened to, the game neither asks nor makes its default move, for as long as the silence plan lets a sound hold it back. After a recording that may have held an answer it stays quiet for 20 seconds, once for each ask, and the table says so for a helper. A call does not end because of silence while a question is open, only at its longest time.
- Rolling is asked twice in one go: "Do you want to roll? You want to roll the dice, right, {name}?" The words are in `voice.roll` of `config/language.yaml`, for every voice. A yes gets a cheer from `voice.hooray`, as loud as the energy says; words of your own for an answer take its place.
- After repeated words that were surely no answer, the call says "I hear you" and asks again, each time, once it has been quiet for 4 seconds. For rolling it ends with a gentle "You can say yes, {name}!", unless the player is only to be asked plainly. A sound that may have been an answer never gets that.
- The call has two ways to hear an answer. A clear word after the question counts at once. Everything else goes, with nothing filtered out, to `gpt-6.3-astra`, which listens for an answer hidden in repeated words. That needs the OpenAI key with either voice.
- The voice and its options are picked under **How it sounds**, for each provider, and start with the next call. OpenAI has a voice and how soon it speaks in a pause. Gemini has a voice, whether it always waits for the player, how long it thinks, and its English. **Hear it** makes a very short call that says one line. A voice the provider refuses never stops a call: the call starts with the usual one. **Voice speed** holds for calls too, told to the voice in words, since neither provider has a setting for it.
- OpenAI's voices are a list in `src/models/calls/voices.rs`, from its guide. The page lists the English ones, and the others with a switch. Gemini's are asked from Google, with 31 known ones for when it does not answer.
- The filter (`static/js/call_filter.js`) keeps close repeats from interrupting the voice. It compares the shape of the sounds and needs no speech recognition. It adds 0.6 seconds to what the voice hears. `node scripts/check_call_filter.js` checks it.
- Another provider is one more file like `static/js/call_openai.js`, which names the parts it needs (`channel`, `open`, `say`, `hush`, `receive`, `close`), and one more case in `src/models/calls/providers.rs`. Moshi would fit there, but it takes no text and no tools, so the browser's voice would have to ask, and it needs a computer with a strong graphics card.
- Outside a call the game does not use the microphone. To answer by voice with an agent, connect Claude to the game's MCP server and use its voice mode: Claude listens and sends yes or no with `answer_question`. It can also change the pace (`set_voice_pace`), pause the game (`pause_game`) and sum up the day (`get_day_summary`).
- For a voice agent, the same screen has what it needs to know. Each account has its own notes about the player, and switches for what an agent may do. The agent reads both over MCP with `get_agent_instructions`, together with the guide in [static/voice-agent.md](static/voice-agent.md), and may write the notes with `save_notes` while its switch is on. It can never change the switches. They hold for every request signed with one of the account's API keys, and not for people who are signed in. The screen has a text to paste into the agent's `CLAUDE.md` or custom instructions, for each way of answering ([static/starter.md](static/starter.md)). The agent must be connected with the player's own account, and only one agent plays for a player at a time.
- Several agents can be connected, each with its own API key. The settings on this screen are for everyone. An agent can lay its own tone (energy, encouragement, how it asks, simple speech, how much it tells) and its own notes (talk, cheer, other) over them, and they are kept with its key. `set_voice_style` and `save_notes` change only those, unless `for_everyone` is true, which an agent sends only when a helper has said so. The game cannot check that. What means yes or no, what to avoid, the nicknames, the words and how the player answers are always for everyone, and so are the pace and the mode. The screen lists what each agent has set and can reset it.
- How the game asks can change from minute to minute: Usual, More time, One ask, Easy or No time limit, on the same screen or by the agent with `set_voice_mode`. A mode ends by itself after 15 minutes, except No time limit, which stays until it is changed.
- How the game talks is on the same screen, and with `set_voice_style`: the player's nicknames, which take turns with the account's name, its hello, praise and questions, the energy, how much it cheers the player on, how much it tells of the game, simple speech, how the player answers, and what a no to rolling does. A change holds from now on or for one game, and works from the next question.
- On a call, the agent starts with `start_play`, which has everything it needs in one reply. `answer_question` and `get_questions` tell of every move as soon as it is made. While the open game page is still showing it (`static/js/shown.js`), `showing` has each part with the time until the player can see it, so that the agent can talk along. The times are estimates, from the same numbers as the computer's pause (`src/tables.rs`). Only the next question is held back until the page has shown every move, for up to 50 seconds. Without a page nothing is held back.
- The address `/mcp?tools=play` offers only the tools a voice game needs. `/mcp` has all of them.
- The Voice and answers screen is meant for assistants, but anybody signed in to the account can use it. It has six tabs:

  | Tab | What is in it |
  |---|---|
  | Who talks | The choice above, and the setup of the one picked |
  | How it talks | Telling the game, energy, cheering, nicknames and words, the board and the voice, notes |
  | Answers | The mode right now, the time to answer, the number of asks, what means yes and no |
  | Silence | The silence plan, the instructions for quiet moments, and what happened today |
  | Today | The day's numbers, what was heard, and the recordings to mark |
  | Advanced | What an agent may do, each agent's own settings, and the guide |

- Who talks, how much is told and whether the board waits are in the table's options too, under Voice.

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
| `node scripts/check_silence.js` | That a long silence never ends the asking, with or without noise |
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
| `src/models/voice.rs`, `src/models/voice/`, `src/models/games/asking.rs` | Yes or no play: the pace, the silence plan, the words, the questions and answers |
| `src/routes/voice.rs`, `src/routes/agent.rs`, `src/speakers.rs` | Its API, the agent's instructions, which page speaks, the open silences, and what the pages have shown |
| `src/models/calls.rs`, `src/models/calls/providers.rs`, `src/models/calls/voices.rs`, `src/routes/calls.rs`, `static/call-agent.md` | Live calls: settings, keys, voices, recordings, what is sent to the providers, and what the voice is told |
| `static/js/call.js`, `call_sound.js`, `call_filter.js`, `call_openai.js`, `call_gemini.js`, `call_settings.js`, `call_voices.js` | A call at the table, its microphone and filter, each provider's events, and the settings cards |
| `static/js/speech.js`, `voice.js`, `voice_settings.js`, `silence_settings.js`, `narrate.js`, `shown.js` | The voice, the questions at the table, the telling of each step, the settings screen and its Silence card, and what the page has shown |
| `static/js/art.js` | The pictures drawn in code |
| `static/js/board.js`, `table.js`, `steady.js`, `play.js` | The board, its animation, and the screen around it |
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

- [Hasbro's 2006 rules](https://www.hasbro.com/common/instruct/Monopoly_Jr_2006.pdf): the rules a table can choose instead of the 1990 ones
- [Monopoly Junior on Wikipedia](https://en.wikipedia.org/wiki/Monopoly_Junior): the editions, both boards and how the rules changed. It links to three of Hasbro's PDFs, and the script downloads all three. Its 1990 one is the same file as 00441 below.

## Editions

| Item | Edition | Official page |
|---|---|---|
| 00441 | Amusement Park, 2006 rules | [Hasbro PDF](https://www.hasbro.com/common/instruct/Monopoly_Jr_2006.pdf) |
| F8562 | Two-Sided Board | [Hasbro](https://instructions.hasbro.com/en-ca/instruction/monopoly-junior-board-game-2-sided-gameboard-2-games-in-1-monopoly-game-for-ages-4) |
| A6984 | Town Board | [Hasbro](https://instructions.hasbro.com/en-us/instruction/Monopoly-Junior-Game-Instructions), [2013 PDF](https://www.hasbro.com/common/documents/dad288661c4311ddbd0b0800200c9a66/E2F8495450569047F5D85567777BDBAE.pdf) |
| 00441 | Amusement Park, 1990 rules (default) | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-game) |
| F5687 | Bluey | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-bluey-edition-board-game-for-kids-ages-5-and-up) |
| F1656 | Peppa Pig | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-peppa-pig-edition-board-game-for-2-4-players-for-kids-ages-5-and-up) |
| F1717 | Unicorn | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-unicorn-edition-board-game-rules) |
| E7496 | Trolls World Tour | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-dreamworks-trolls-world-tour-edition-board-game) |
| B8618 | Finding Dory | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-finding-dory) |
| C1343 | Cars 3 | [Hasbro](https://instructions.hasbro.com/en-sg/instruction/monopoly-junior-disney-pixar-cars-3-edition) |
| E1781 | Incredibles 2 | [Hasbro](https://instructions.hasbro.com/en-hk/instruction/monopoly-junior-game-disney-pixar-incredibles-2-edition) |
| 41468 | Dig'n Dinos | [Hasbro](https://instructions.hasbro.com/en-us/instruction/monopoly-junior-dign-dinos-game) |
