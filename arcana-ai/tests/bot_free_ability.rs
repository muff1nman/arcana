// SPDX-FileCopyrightText: 2026 Levi Neuwirth
// SPDX-License-Identifier: MIT
//! A bot with a free ability on the table still passes (finding 18 of
//! `docs/audits/2026-12-27.md`). [`Session::advance`] asks the bot for a move
//! until a human must choose, and nothing limits how many it makes: with
//! Hopping Automaton in play it used the `{0}` ability forever, and the web
//! client's solo game answered nothing more until the server was restarted.

use std::sync::{Arc, Mutex};

use arcana_ai::search::{Playstyle, StatePolicy, ValueMcPolicy};
use arcana_ai::session::{Seat, Session, Turn};
use arcana_core::actions::Action;
use arcana_core::legal_actions::is_mana_activation;
use arcana_core::registry::CardRegistry;
use arcana_core::render::render_action;
use arcana_core::state::GameState;
use arcana_core::types::{CardId, PlayerId};
use arcana_core::zones::Zone;

const BOT: PlayerId = 1;

/// Far more moves than a turn holds with nothing passed and nothing resolved.
const TOO_MANY: usize = 200;

/// The web client's Easy and Hard budgets: rollouts, step cap, candidates.
const EASY: (u32, u32, usize) = (2, 15, 6);
const HARD: (u32, u32, usize) = (20, 40, 16);

/// What the bot has done, for the test to read while the session owns it.
#[derive(Default)]
struct Seen {
    /// Moves since the bot last passed or something left the stack.
    in_a_row: usize,
    stack: usize,
    /// The card under test has been on the bot's side of the battlefield.
    in_play: bool,
}

/// The web client's bot, stopped with a panic where it would go on forever.
struct Watched {
    bot: ValueMcPolicy,
    card: CardId,
    seen: Arc<Mutex<Seen>>,
}

impl StatePolicy for Watched {
    fn choose(&mut self, state: &GameState, reg: &CardRegistry, me: PlayerId, legal: &[Action]) -> Action {
        let action = self.bot.choose(state, reg, me, legal);
        let mut seen = self.seen.lock().unwrap();
        let name = reg.get(self.card).unwrap().name;
        seen.in_play |= state.objects.objects_in_zone(Zone::Battlefield)
            .any(|o| o.controller == me && o.characteristics.name == name);
        let resolved = state.stack.len() < seen.stack;
        seen.stack = state.stack.len();
        seen.in_a_row = if resolved || matches!(action, Action::PassPriority) { 0 } else { seen.in_a_row + 1 };
        assert!(seen.in_a_row < TOO_MANY,
            "the bot made {TOO_MANY} moves on turn {} without passing, with {} objects on the stack, and goes on with: {}",
            state.turn.turn_number, state.stack.len(), render_action(&action, state, reg));
        action
    }
}

fn ids(reg: &CardRegistry, names: &[&str]) -> Vec<CardId> {
    names.iter().map(|n| reg.card_id_by_name(n).unwrap_or_else(|| panic!("no card named {n}"))).collect()
}

/// A human against the bot, which plays `card` and goes first.
fn against<'a>(
    reg: &'a CardRegistry, decks: Vec<Vec<CardId>>, card: &str, seed: u64, budget: (u32, u32, usize),
) -> (Session<'a>, Arc<Mutex<Seen>>) {
    let seen = Arc::<Mutex<Seen>>::default();
    let (rollouts, cap, candidates) = budget;
    let bot = Watched {
        // Seeded as `arcana_web::GameCore` seeds it.
        bot: ValueMcPolicy::sampled_with_budget(
            Playstyle::Balanced.leaf(), seed ^ 0xA5EED, rollouts, cap, candidates, decks.clone()),
        card: ids(reg, &[card])[0],
        seen: seen.clone(),
    };
    (Session::new_first_player(decks, reg, vec![Seat::Human, Seat::Bot(Box::new(bot))], seed, BOT), seen)
}

/// The game the freeze was found in, on Hard: the bot casts Hopping Automaton
/// on turn seven, the human lets it resolve, and the answer never came.
#[test]
fn the_game_that_froze_goes_on() {
    let reg = arcana_cards::build_catalog();
    const LANDS: [&str; 5] = ["Plains", "Island", "Swamp", "Mountain", "Forest"];
    let with_lands = |spells: &[&str]| {
        let mut deck = ids(&reg, spells);
        for land in LANDS { deck.extend(ids(&reg, &[land; 4])); }
        deck
    };
    let human = with_lands(&[
        "Battlefield Raptor", "Invasion of Lorwyn", "Dusk Urchins", "A-Teferi, Time Raveler", "Volatile Rig",
        "Dr. Leonard \"Bones\" McCoy", "Oteclan Landmark", "Invasion of Ixalan", "Gideon Jura",
        "Liliana of the Dark Realms", "Malevolent Noble", "Monstrous Growth", "Unchained Berserker",
        "Brigid's Command", "Invasion of Muraganda", "Crimson Muckwader", "Gideon's Reproach",
        "Bloodrite Invoker", "Invasion of Dominaria", "Jewel Mine Overseer", "Dragon Whisperer", "Skulduggery",
        "Etched Champion", "Elspeth's Nightmare",
    ]);
    let bot = with_lands(&[
        "Entity Tracker", "Absolute Grace", "Barbarian Lunatic", "Karn, Living Legacy", "Wasp Lancer",
        "Wakandan Drone Flock", "Nine-Fingers Keene", "Etched Familiar", "Nesting Bot", "Eclipsed Flamekin",
        "Tyvar Kell", "Abzan Falconer", "Hopping Automaton", "Kumena, Tyrant of Orazca", "Sear",
        "Piper Wright, Publick Reporter", "Occupation of Llanowar", "Chandra, the Firebrand",
        "Invasion of Karsus", "Boulder Dash", "Crystal Fragments", "Invasion of Amonkhet", "Invasion of Fiora",
        "Banewhip Punisher",
    ]);
    let (mut s, seen) = against(&reg, vec![human, bot], "Hopping Automaton", 4010, HARD);
    play(&mut s, &reg, 9);
    assert!(seen.lock().unwrap().in_play, "the game went another way, and Hopping Automaton was never in play");
}

/// The same with little else in the deck, so that a change to the shuffle or
/// to the bot does not steer around it. Each of these cards froze the game.
#[test]
fn a_free_ability_does_not_keep_the_bot_from_passing() {
    let reg = arcana_cards::build_catalog();
    let mut froze = Vec::new();
    for (card, land) in [("Hopping Automaton", "Mountain"), ("Blinking Spirit", "Plains"),
                         ("Hyalopterous Lemure", "Swamp"), ("Flowstone Hellion", "Mountain")] {
        let deck = |spell: &str| [vec![ids(&reg, &[spell])[0]; 16], vec![ids(&reg, &[land])[0]; 24]].concat();
        let (mut s, seen) = against(&reg, vec![deck("Grizzly Bears"), deck(card)], card, 1, EASY);
        let played = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| play(&mut s, &reg, 16)));
        if let Err(why) = played {
            froze.push(format!("{card}: {}", why.downcast_ref::<String>().map_or("panicked", |w| w)));
        } else {
            assert!(seen.lock().unwrap().in_play, "{card} was never in play");
        }
    }
    assert!(froze.is_empty(), "{}", froze.join("\n"));
}

/// Play the human's side until turn `until` or the end of the game: a land
/// when there is one, Dr. McCoy off the first three, as in the game that
/// froze, and otherwise a pass.
fn play(s: &mut Session, reg: &CardRegistry, until: u32) {
    for _ in 0..2000 {
        if s.state().turn.turn_number >= until { return; }
        let Turn::AwaitingHuman { legal, .. } = s.advance() else { return };
        let said = |want: &str| legal.iter().find(|a| render_action(a, s.state(), reg).starts_with(want));
        let human = 1 - BOT;
        let doctor = s.state().turn.active_player == human && s.state().objects.objects_in_zone(Zone::Hand(human))
            .any(|o| reg.interner().resolve(o.characteristics.name).is_some_and(|n| n.starts_with("Dr. Leonard")));
        let lands = s.state().objects.objects_in_zone(Zone::Battlefield)
            .filter(|o| o.controller == human && o.characteristics.types.is_land()).count();
        let mana = || legal.iter().find(|a| doctor && lands >= 3 && is_mana_activation(s.state(), a, reg));
        let pick = said("Keep").or_else(|| said("Play ")).or_else(|| said("Cast Dr. Leonard")).or_else(mana)
            .or_else(|| said("Pass")).unwrap_or_else(|| legal.iter().find(|a| !a.is_concede()).unwrap()).clone();
        s.apply(pick);
    }
    panic!("the game does not get to turn {until}: it is turn {}", s.state().turn.turn_number);
}
