//! Generate the engine's test fixtures from ogdoad.
//!
//! The Lua engine (src/engine/) must agree with ogdoad on every case written here: random short games with
//! their canonical forms, stops, temperatures, means, birthdays, heating, cooling and the ranks they can act as;
//! sums and comparisons of pairs; Left stops of whole hands; the F16 nim-multiplication table; finite simplest
//! numbers; and the order of transfinite numbers k·ω + x.
//!
//! ogdoad is a development tool only (it is AGPL; nothing from it ships). Run from the repo root:
//!
//!     cargo run --release --manifest-path tools/fixtures/Cargo.toml   # writes tests/fixtures/ogdoad.lua
//!
//! The output is deterministic.

use ogdoad::games::{heat, thermograph, Game, Thermograph};
use ogdoad::scalar::{nim_mul, Ordinal, Rational, Scalar, Surreal};
use std::fmt::Write;
use std::path::Path;

/// SplitMix64: small, seedable and the same everywhere.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// An integer from `low` to `high`, both included.
    fn range(&mut self, low: i128, high: i128) -> i128 {
        low + (self.next() as i128) % (high - low + 1)
    }

    fn choice<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.range(0, items.len() as i128 - 1) as usize]
    }
}

fn number(p: i128, q: i128) -> Game {
    Game::from_surreal(&surreal((p, q))).expect("a dyadic rational is a short game")
}

fn surreal((p, q): (i128, i128)) -> Surreal {
    Surreal::from_rational(Rational::new(p, q))
}

fn rational(s: &Surreal) -> String {
    s.as_rational().expect("a finite number").to_string()
}

/// The engine's notation: numbers as p or p/q, games as {a,b|c} with options sorted as strings.
fn encode(g: &Game) -> String {
    if let Some(value) = g.number_value() {
        return rational(&value);
    }
    let side = |options: &[Game]| {
        let mut encoded: Vec<String> = options.iter().map(encode).collect();
        encoded.sort();
        encoded.join(",")
    };
    format!("{{{}|{}}}", side(g.left()), side(g.right()))
}

fn thermo(g: &Game) -> Thermograph {
    thermograph(g).expect("a short game has a thermograph")
}

fn quoted<T: ToString>(items: &[T]) -> String {
    let quoted: Vec<String> = items.iter().map(|x| format!("{:?}", x.to_string())).collect();
    format!("{{{}}}", quoted.join(", "))
}

struct Case {
    raw: String,
    game: Game,
}

fn random_games(rng: &mut Rng, count: usize) -> Vec<Case> {
    let mut pool: Vec<Game> = (-2..7).map(|n| number(n, 1)).collect();
    pool.extend([(1, 2), (3, 2), (-1, 2), (5, 4), (7, 2), (9, 4)].map(|(p, q)| number(p, q)));
    pool.extend([Game::star(), Game::up(), Game::nim_heap(2)]);
    let shapes = [(1, 1), (1, 1), (2, 1), (1, 2), (2, 2), (0, 1), (1, 0), (2, 0)];
    let mut games = Vec::new();
    while games.len() < count {
        let &(nl, nr) = rng.choice(&shapes);
        let left: Vec<Game> = (0..nl).map(|_| rng.choice(&pool).clone()).collect();
        let right: Vec<Game> = (0..nr).map(|_| rng.choice(&pool).clone()).collect();
        let side = |options: &[Game]| options.iter().map(encode).collect::<Vec<_>>().join(",");
        let raw = format!("{{{}|{}}}", side(&left), side(&right));
        let game = Game::new(left, right).canonical();
        if encode(&game).len() > 160 || game.birthday() > 7 {
            continue;
        }
        if !game.is_number() {
            pool.push(game.clone());
        }
        games.push(Case { raw, game });
    }
    games
}

fn game_record(Case { raw, game }: &Case) -> String {
    let th = thermo(game);
    let cooled = |t: Rational| {
        let (left, right) = th.cooled_stops(&t);
        quoted(&[left, right])
    };
    // A value plays as every rank it equals or is confused with.
    let acts: Vec<String> = (0..16)
        .filter(|&r| game.le(&number(r, 1)) == number(r, 1).le(game))
        .map(|r| r.to_string())
        .collect();
    let hot = heat(game, &Rational::one()).expect("1 is dyadic").canonical();
    format!(
        "{{raw = {raw:?}, canon = {:?}, ls = \"{}\", rs = \"{}\", temp = \"{}\", mean = \"{}\", bday = {}, heat = {:?}, cool1 = {}, coolh = {}, acts = {{{}}}}}",
        encode(game),
        th.left_stop(),
        th.right_stop(),
        th.temperature,
        th.mean(),
        game.birthday(),
        encode(&hot),
        cooled(Rational::new(1, 1)),
        cooled(Rational::new(1, 2)),
        acts.join(", ")
    )
}

fn pair_record(a: &Game, b: &Game) -> String {
    format!(
        "{{a = {:?}, b = {:?}, sum = {:?}, le = {}, ge = {}}}",
        encode(a),
        encode(b),
        encode(&a.add(b).canonical()),
        a.le(b),
        b.le(a)
    )
}

fn hand_record(cards: &[Game]) -> String {
    let total = cards.iter().fold(Game::zero(), |sum, card| sum.add(card).canonical());
    let th = thermo(&total);
    let encoded: Vec<String> = cards.iter().map(encode).collect();
    format!("{{cards = {}, ls = \"{}\", rs = \"{}\"}}", quoted(&encoded), th.left_stop(), th.right_stop())
}

/// The number k·ω + x and the engine's notation for it.
fn transfinite(rng: &mut Rng, dyadics: &[(i128, i128)]) -> (Surreal, String) {
    let &(kp, kq) = rng.choice(&[(0, 1), (1, 1), (-1, 1), (2, 1), (1, 2), (3, 4), (-1, 2), (3, 2)]);
    let &x = rng.choice(dyadics);
    let omega = Surreal::from_ordinal(&Ordinal::omega()).expect("ω is represented");
    let value = omega.mul(&surreal((kp, kq))).add(&surreal(x));
    let tail = rational(&surreal(x));
    if kp == 0 {
        return (value, tail);
    }
    let mut text = match kp {
        1 => "w".to_string(),
        -1 => "-w".to_string(),
        _ => format!("{kp}w"),
    };
    if kq > 1 {
        text += &format!("/{kq}");
    }
    match x.0.signum() {
        1 => text += &format!("+{tail}"),
        -1 => text += &tail,
        _ => {}
    }
    (value, text)
}

fn main() {
    let rng = &mut Rng(20_261_114);
    let games = random_games(rng, 240);
    let hot: Vec<&Case> = games.iter().filter(|case| !case.game.is_number()).collect();

    let pairs: Vec<String> = (0..240)
        .map(|_| pair_record(&rng.choice(&games).game, &rng.choice(&games).game))
        .collect();

    let mut hands = Vec::new();
    for _ in 0..120 {
        let mut cards: Vec<Game> = (0..rng.range(2, 4)).map(|_| rng.choice(&hot).game.clone()).collect();
        if rng.range(0, 1) == 0 {
            cards.push(number(rng.range(0, 6), 1));
        }
        hands.push(hand_record(&cards));
    }
    // Hands of switches with card-sized values, the common case in play.
    for _ in 0..60 {
        let mut cards = Vec::new();
        for _ in 0..rng.range(1, 4) {
            let b = rng.range(0, 14);
            let a = rng.range(b, 15);
            cards.push(Game::new(vec![number(a, 1)], vec![number(b, 1)]).canonical());
        }
        cards.push(number(rng.range(0, 14), 1));
        hands.push(hand_record(&cards));
    }

    let nim: Vec<String> = (0..16)
        .map(|a| {
            let row: Vec<String> = (0..16).map(|b| nim_mul(a, b).to_string()).collect();
            format!("{{{}}}", row.join(", "))
        })
        .collect();

    let dyadics: Vec<(i128, i128)> = [1, 2, 4, 8]
        .into_iter()
        .flat_map(|q| (-12 * q..=12 * q).step_by((q / 2).max(1) as usize).map(move |p| (p, q)))
        .collect();
    let mut simplest = Vec::new();
    while simplest.len() < 200 {
        let (a, b) = (surreal(*rng.choice(&dyadics)), surreal(*rng.choice(&dyadics)));
        if let Some(s) = Surreal::simplest_between(&a, &b) {
            simplest.push(format!(
                "{{a = \"{}\", b = \"{}\", s = \"{}\"}}",
                rational(&a),
                rational(&b),
                rational(&s)
            ));
        }
    }

    let order: Vec<String> = (0..200)
        .map(|_| {
            let ((a, ta), (b, tb)) = (transfinite(rng, &dyadics), transfinite(rng, &dyadics));
            format!("{{a = {ta:?}, b = {tb:?}, lt = {}, eq = {}}}", a < b, a == b)
        })
        .collect();

    let records: Vec<String> = games.iter().map(game_record).collect();
    let mut out = String::from("-- Generated by tools/fixtures from ogdoad. Do not edit.\nreturn {\n");
    for (name, items) in [
        ("games", &records),
        ("pairs", &pairs),
        ("hands", &hands),
        ("nim", &nim),
        ("simplest", &simplest),
        ("order", &order),
    ] {
        writeln!(out, "  {name} = {{").unwrap();
        for item in items {
            writeln!(out, "    {item},").unwrap();
        }
        writeln!(out, "  }},").unwrap();
    }
    out += "}\n";

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/ogdoad.lua");
    std::fs::write(&path, out).expect("the fixture file is writable");
    eprintln!("wrote {} games, {} pairs, {} hands", records.len(), pairs.len(), hands.len());
}
