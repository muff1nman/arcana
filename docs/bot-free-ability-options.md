# Options for the bot that never stops using a free ability

Options for finding 18 of the [2026-12-27 audit](audits/2026-12-27.md), what each was measured to do, and a recommendation. Written 2026-12-27. Nothing here is merged.

**Most promising:** [C](#c-make-every-move-pay-for-itself), a tiny cost for each move plus three rules that make the comparison fair. In a prototype it ended every loop without limiting what the bot is offered, and played level with N + E and with today's bot. It could replace both N and E. It is not built yet. A [fuller version](#the-fuller-version-of-c) also plays the tap combos well, and can follow later.

**Fallback, ready sooner:** merge [N](#n-limit-what-the-bot-is-offered) and [E](#e-score-using-it-over-the-same-stretch-as-passing) together, after fixing how N counts copies. N ends the loops. E makes the bot play these cards well, except in tap combos.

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
| **C** | Charge a tiny cost for each move, and compare options fairly | Yes | Yes | Prototype, most promising |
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

- **For:** it removes the reason for most loops, and together with N it gave the best play of anything tried before C.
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

### C: make every move pay for itself

A longer line of play has to end up better than a shorter one, or the bot takes the shorter one.

**The cost.** Each spell or ability the bot uses takes 0.00001 off the score. That is only enough to break ties. Lands and mana abilities are free, and repeats cost no more than first uses.

**Three rules make the comparison fair:**

1. **The same moment.** Every option is played out to the point in the game that the pass's own playout reached, however many moves that takes.
2. **The same luck.** Every option's playouts make the same random choices, so chance is less likely to put a pointless move ahead.
3. **No free abilities inside playouts,** as in B. The bot can still choose one as its real move.

What it does:

- **For:** no loops or draws in the surveys, on Easy or Hard, with no limit on what is offered. The bot itself stops wanting to repeat, so code that asks it directly is covered too, which N does not do.
- **For:** one score serves everywhere. The cost is too small to show in the analysis panel's win chances, about 0.001 of a percentage point a move, so the bot's pick is always the panel's top move.
- **Against:** it changes how every move is scored, not only free abilities. Six ordinary decks showed no harm (72–72).
- **Against:** a loop that gains something each time can still hang the game, because each use pays for itself. The one seen was Nomads en-Kor with Task Force.
- **Against:** in a playout, the bot does not foresee either player using a free ability later.
- **Not clear:** the tap combos. It went 27–33 against N, too few games to tell.

**All of it is needed.** Each row leaves one thing out. Easy, without the en-Kor cards:

| Version | Looped | Drawn |
|---|---|---|
| Today | 46 of 108 | 4 |
| The cost alone | 46 of 108 | 4 |
| **The cost and all three rules** | **0 of 324** | **0** |
| Without the cost | 16 of 108 | 4 |
| Without the same moment | 7 of 108 | 14 |
| Without the same luck | 0 of 324 | 0 |
| Without skipping free abilities | 31 of 108 | 0 |

The same luck is the closest call. Without it, 1 of 27 games looped on Hard, and 30 of 160 games against N + E were drawn or got stuck. With it, none did.

**A trap for whoever builds it.** If passing loses the game in a playout, the others must be played past that moment, and every comparison must reach at least one new moment. The first prototype scored the others before the loss, so a losing bot repeated an ability until the engine called a draw.

**Two cases the prototype settled by simple choices,** neither tested by itself. When there is no pass, as with attacks, the moment comes from the first option instead. A playout that never reaches the moment stops after four times the usual steps plus 20, and is scored where it is.

**Which bots get it.** Only `ValueMcPolicy::score_pool` should change, which is the web client's bot. The same bot is also used in deck evaluation, benchmarks and some training games, so those change with it. `score_fixed_candidates`, and the PIMC, flat Monte Carlo and IS-MCTS bots, stay as they are. PIMC is the teacher for the learned values, so changing it is a separate decision.

#### The fuller version of C

Tested first, and left out for now to keep the change small:

- **Sensible targets.** When a playout uses an ability, it tries each target and keeps the one that leaves its user best off. This is what helps the tap combos: 46–44 against N, where random targets went 36–54 on the same games. Looking further ahead without it did not help (38–52 at 40 steps).
- **A cost that doubles** with each repeat of a free ability in the same step, starting from 0.003. It stops loops that gain each time. The bot has to remember its uses in the current step, and a cost that large has to be kept out of the reported scores.
- **A softer rule than 3.** A playout first tries a free ability on a copy of the game, and keeps it only if its user's score went up. It looped once in 528 games, with Nomads en-Kor, and was no stronger in a small test. A cruder form, trying it once and repeating it if it helped, lost 10–66 to N + E: once is enough to kill Flowstone Hellion or bounce Blinking Spirit.
- **Extra combats.** They make the phase go backwards, which could end a comparison early. The prototype ignores this.

### P: weigh "use this, then do that" as one move

Add pairs such as "untap the creature, then use its tap ability" to the moves the bot compares. `arcana-ai/src/plays.rs` already does this for tapping lands and then casting. This is aimed at the combos E loses. The fuller version of C may make it unnecessary.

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

Bot against bot on Easy, the same deck on both sides, swapping seats. Results are games won and lost, with the first side named in "Match" first. "Other" is a draw or a game stopped for length.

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

### Option C

A result such as 98–82 is games won and lost, C's wins first: of 180 games, C won 98. An even score means equal strength, and two equal bots often finish that far apart by luck. In the "looped or drawn" rows, 0 is the best result.

The version to build first, at each difficulty's usual look-ahead, without the en-Kor cards:

| Check | Result |
|---|---|
| Looped or drawn, Easy | 0 of 324 |
| Looped or drawn, Hard | 0 of 27 |
| Against N + E, 16 free-ability cards | 87–73 |
| Against today, 6 ordinary decks | 72–72 |
| Against N, 3 tap-combo decks | 27–33 |
| Average time per move, Easy | 2 ms, against 3 ms today |
| Average time per move, Hard | 52 ms |

The fuller version at three look-ahead lengths, with the en-Kor cards included. It is on Easy apart from the Hard row. N, N + E and today's bot kept their usual 15 steps.

| Check | 15 steps | 25 steps | 40 steps |
|---|---|---|---|
| Looped or drawn, Easy | 0 of 132 | 0 of 132 | 0 of 132 |
| Looped or drawn, Hard | not run | not run | 0 of 33 |
| Against today, 6 ordinary decks | 98–82 | 96–84 | 87–93 |
| Against N + E, 22 free-ability cards | 96–80 | 94–81 | 96–80 |
| Against N, 3 tap-combo decks | 46–44 | 100–80 | 105–75 |
| Average time per move | 3 ms | 5 ms | 5 ms |

- None of the ordinary-deck or free-ability results is a clear win.
- One game is missing from the 94–81, a draw or a game stopped for length.
- The first 90 tap-combo games at 40 steps went 56–34. The next 90, on new seeds, went 49–41.
- The gain from looking further is uncertain, so the look-ahead of each difficulty should stay as it is.
- On Hard, moves averaged 82 ms against 77 ms for N + E, and the slowest took 1.5 s against 0.9 s. The build was only partly optimized and the machine was busy, so compare the times with each other only.

## Limits of these results

- **Mostly Easy.** On Normal, only N + E against N was tried, with 12 games per combo deck. The tap combos split 6–6 each, too few to tell.
- **The decks are built around the cards,** so they show far more free abilities than a usual game.
- **C was not tried on Normal,** and its strength on Hard was not measured.
- **The six en-Kor cards do not work as printed.** Two do nothing, and four move all damage for the rest of the turn (see the [audit](audits/2026-12-27.md)). Every table includes them unless it says otherwise. Leave them out of new measurements until they are fixed.
- **Nothing was tried in a browser.**
- **Nature's Chosen is stronger here than the real card.** Its untap should work only once each turn, and the card's code leaves that out. That inflates its combo result.
- The `arcana-ai`, `arcana-web` and `arcana-cli` tests pass with N alone and with N + E. With E alone, only the `arcana-ai` tests were run.

## Next steps

1. Build C on `ai/move-cost`: the cost and the three rules, for `ValueMcPolicy` only. That branch starts from `test/bot-free-ability-freeze` and is still empty.
2. Run it against the freeze tests without N. Add tests that an ability that does nothing never beats a pass, that a losing bot does not repeat its way to a draw, and that the panel's top move is the bot's pick.
3. Measure it on Easy, Normal and Hard without the en-Kor cards, and play it in a browser.
4. If it holds up, merge it in place of N and E. If not, change N's limit to two uses per copy, with a test, and merge N and E.
5. Then consider sensible targets, for the tap combos, and the doubling cost, if a loop that gains each time turns up in play.
6. Consider F as a safety net, whatever else is done.
