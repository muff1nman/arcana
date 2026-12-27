# Options for the bot that never stops using a free ability

Options for finding 18 of the [2026-12-27 audit](audits/2026-12-27.md), what each was measured to do, and a recommendation. Written 2026-12-27. Nothing here is merged.

**Recommendation:** merge [N](#n-limit-what-the-bot-is-offered) and [E](#e-score-using-it-over-the-same-stretch-as-passing) together, after fixing how N counts copies. Then build [P](#p-weigh-use-this-then-do-that-as-one-move) to win back the combos E loses. N ends the loops. E makes the bot play these cards well.

## The problem

With a free ability in play (`{0}: ...`, or an equip cost of `{0}`), the bot can use it without end. That shows up in three ways:

- **The server freezes.** The bot never passes, so `Session::advance` never returns.
- **The turn never ends.** The bot passes, the ability resolves, and the bot uses it again. The human is prompted each time.
- **The game is drawn.** After 16 repeats of what looks like the same position, the engine declares a draw. Finding 1 makes some different positions look the same.

## Why it happens

The bot scores a move by playing it out for a fixed number of steps (15 on Easy, 25 on Normal, 40 on Hard) and valuing the position it reaches. Two things combine:

1. **Playouts take any action before they pass.** After a free ability they use it again and again, so the steps run out before the opponent's turn.
2. **Reaching the opponent's turn looks bad.** They draw a card, then play it. A playout that never gets there scores higher.

So the bot is not after what the ability does. It is putting off the opponent's turn. For all 19 cards that looped, using the ability beat passing. A typical gap was 0.03, which is one card in the opponent's hand.

## The options

| | Option | Ends every loop tested | Plays the cards better | State |
|---|---|---|---|---|
| **A** | Limit real uses per turn | Yes | No | Prototype |
| **B** | Playouts skip free abilities | No | Yes | Prototype |
| **E** | Score "use it, then pass" over the same stretch as "pass" | No | Yes, except in tap combos | Branch `ai/free-ability-even-lookahead` |
| **N** | Stop offering the ability until the game moves on | Yes | No | Branch `ai/free-ability-no-repeat` |
| **D** | Credit the draws a playout did not reach | No | No | Prototype |
| **T** | End every playout at the same point in the game | No | No | Prototype |
| **P** | Weigh "use this, then do that" as one move | Not meant to | Not known | Idea |
| **F** | Let "New game" abandon a stuck bot | Not meant to | Not meant to | Idea |

Both branches start from `test/bot-free-ability-freeze`, which has tests that fail until this is fixed. They are local and not pushed. They merge with each other cleanly. The prototypes were throwaway code and are not in the repository.

### A: limit real uses per turn

The bot may use each free ability a fixed number of times per turn.

- **For:** simple, and it ended every loop at a limit of 1 and of 4.
- **Against:** the bot still wants to repeat the ability, so it spends the limit on nothing. A limit per turn is also blunt: uses wasted in upkeep are gone by combat.

N is the same idea with a limit that renews when the game moves on.

### B: playouts skip free abilities

The simulated players never use free abilities. The bot can still choose one as its real move.

- **For:** playouts reach the opponent's turn, so the bot plays much better.
- **Against:** 19 of 132 games still looped and 20 were drawn. The steps the ability itself takes are still counted, so using it still shortens the look-ahead.

Allowing one or two uses per turn in playouts instead of none lost most of the gain: 58 games looped either way. That also answers whether a limit only while the bot plans ahead would be enough. It would not.

### E: score using it over the same stretch as passing

B, plus a change to how the free ability itself is scored: used, resolved, then passed after, with none of those steps counted. An ability that does nothing then scores exactly what passing does, and a tie goes to passing.

- **For:** it removes the reason for most loops, and together with N it gave the best play of anything tried.
- **Against, combos:** the bot no longer sees a free ability as a setup for something else. It lost 72–107 with decks where one readies a creature's tap ability (about a 1% chance of a gap that size by luck).
- **Against, loops:** 11 of 132 games still looped on Easy, and 4 of 33 on Hard. With few playouts and many targets, chance can still put a use ahead of a pass.

### N: limit what the bot is offered

`Session` offers a bot each free ability twice, then not again until the game moves on: a new step, a spell, a land, or a declaration of attackers or blockers. No ability counts as moving on, because a free one can give back another's cost, as Nature's Chosen does. Humans are not limited.

- **For:** no loops or draws in any survey, on Easy or Hard. It does not depend on the bot's judgment.
- **Copies share one limit. Fix this before merging.** Uses are counted by card name, so two Shukos get two uses in total. The limit should be two per copy the bot controls. This was found by reading the code and has not been tested.
- **The bot does not know about the limit.** It still wastes its uses, and can start something it cannot finish.
- **Some useless prompts remain,** since the limit renews every step: about 3.5 a game in the human's upkeep, or 0.4 with E.
- **It blocks some real plays,** such as pumping Task Force with Nomads en-Kor three times in one step.
- **It covers only free abilities, and only games run through `Session`.** Training and evaluation code that asks the bot directly has no limit. A loop that pays a cost and earns it back could still run forever; no one has looked for cards that do this.

Limits of 1 to 4 made no clear difference to strength. Two allows a double pump without adding many prompts.

Two earlier rules failed. Offering an ability only in a new position relied on the same check as the engine's draw rule, and looped into draws once finding 1 was simulated as fixed. Limiting the bot's moves between passes did nothing, because it started again after each pass.

### D: credit the draws a playout did not reach

Score every playout as if both players had made their draws up to the same later turn, so that delaying a draw gains nothing.

- **For:** it does exactly that. Free uses in the human's upkeep fell from 11,204 to 0. It did no harm in six ordinary decks (244–236).
- **Against:** 47 of 132 games still looped, and 13 of 33 on Hard. In the loops sampled, the bot was stalling on its own turn, where passing lets the opponent play their next card. One gap was worth exactly what Grizzly Bears gains by going from hand to the battlefield.
- With N in place of E, it lost to N + E 39–313. On top of N + E it added nothing clear.

### T: end every playout at the same point in the game

The general form of D: stop each playout at the start of the same later turn, instead of after a number of steps, so that delaying anything gains nothing.

- **For:** it aims at the whole cause, not only the draw.
- **Against:** it barely helped, with 63 loops, or 35 with B added. A playout that keeps repeating the ability never reaches the stopping point and has to be cut off. It also took over twice as long to run.

E gets the same even comparison by fixing only the free ability's own score.

### P: weigh "use this, then do that" as one move

Add pairs such as "untap the creature, then use its tap ability" to the moves the bot compares. `arcana-ai/src/plays.rs` already does this for tapping lands and then casting. This is aimed at the combos E loses.

- **For:** it would let the bot see a setup without bringing back endless repeats.
- **Against:** it is the most work. Today's plans need the bot to keep the decision throughout, but here the ability has to resolve in between, with the opponent able to respond. More candidates also means more time per decision, or fewer other moves considered.
- **Test:** it should at least break even with N on the three tap-combo decks below, without losing E's gains.

### F: let "New game" abandon a stuck bot

The solo game runs on one worker thread, so "New game" waits behind a bot that never answers. Letting it start a fresh game would turn any future freeze into a lost game instead of a server restart. It complements the others and fixes none of the play.

## Measurements

### Loops

132 games on Easy: 33 cards, four games each, the bot against a scripted human, stopped at turn 14. "Upkeep uses" counts free abilities the bot used in the human's upkeep, the clearest sign of stalling.

| Variant | Looped | Drawn | Bot won by turn 14 | Upkeep uses |
|---|---|---|---|---|
| Today | 69 | 4 | 16 | 11,204 |
| A, limit 1 | 0 | 0 | 19 | 262 |
| A, limit 4 | 0 | 0 | 18 | 881 |
| B | 19 | 20 | 31 | 1,167 |
| B, one use allowed | 58 | 5 | 19 | 2,309 |
| A (limit 4) + B | 0 | 0 | 47 | 606 |
| E | 11 | 0 | 44 | 172 |
| N | 0 | 0 | 19 | 469 |
| **N + E** | **0** | **0** | **53** | **48** |
| D | 47 | 2 | 16 | 0 |
| D + B | 18 | 15 | 32 | 1,205 |
| D + E | 10 | 0 | 45 | 172 |
| N + D | 0 | 0 | 18 | 0 |
| N + D + E | 0 | 0 | 52 | 48 |
| T | 63 | 7 | 12 | 10,745 |
| T + B | 35 | 10 | 22 | 1,644 |
| N + T | 0 | 0 | 13 | 447 |

On Hard, 33 games each: N, N + E and N + D had no loops or draws. E looped in 4 and drew 1. D looped in 13 and drew 2.

### Strength

Bot against bot on Easy, the same deck on both sides, swapping seats. "Other" is a draw or a game stopped for length.

| Match | Decks | Result | Other |
|---|---|---|---|
| N + E against N | 22 free-ability cards, each with Grizzly Bears | **307–42** | 3 |
| N + E against N | 7 combo decks | 231–188 | 1 |
| N + D against N | 22 free-ability cards | 180–164 | 8 |
| N + D against N + E | 22 free-ability cards | 39–**313** | 0 |
| N + D against N | 7 combo decks | 205–214 | 1 |
| N + D + E against N + E | 22 free-ability cards | 183–163 | 6 |
| N + D + E against N + E | 7 combo decks | 213–204 | 3 |
| D against today | 6 ordinary decks | 244–236 | 0 |

The combo decks in the second row, N + E against N, 60 games each:

| Deck | Result |
|---|---|
| Lightning Greaves + Prodigal Sorcerer | 21–**39** |
| Nature's Chosen + Prodigal Sorcerer | 24–**35** |
| Lightning Greaves + Royal Assassin | 27–33 |
| Shuko + Emberheart Challenger | **37**–23 |
| Shuko + Heartfire Hero | 31–29 |
| Shuko + Grizzly Bears | 31–29 |
| Nomads en-Kor + Task Force | **60**–0 |

The first three are the tap combos, 72–107 together.

## Limits of these results

- **Mostly Easy.** On Normal, only N + E against N was tried, with 12 games per combo deck. The tap combos split 6–6 each, too few to tell.
- **The decks are built around the cards,** so they show far more free abilities than a usual game.
- **Nothing was tried in a browser.**
- **Nature's Chosen is stronger here than the real card.** Its untap should work only once each turn, and the card's code leaves that out. That inflates its combo result.
- The `arcana-ai`, `arcana-web` and `arcana-cli` tests pass with N alone and with N + E. With E alone, only the `arcana-ai` tests were run.

## Next steps

1. Change N's limit to two uses per copy, with a test.
2. Merge N and E.
3. Build P, and check it against the three tap-combo decks.
4. Consider F as a safety net, whatever else is done.
