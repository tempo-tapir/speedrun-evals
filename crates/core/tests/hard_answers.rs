//! Recomputes every expected answer of the `hard` suite. A wrong or mistyped
//! answer in `benchmarks/hard.toml` fails `cargo test`.
//!
//! The two logic tasks are also checked for a unique solution, so the suite
//! never has a second defensible answer.

use speedrun_core::{Suite, Task};

const SUITE_PATH: &str = env!("CARGO_MANIFEST_DIR");

fn suite() -> Suite {
    let path = format!("{SUITE_PATH}/../../benchmarks/hard.toml");
    let text = std::fs::read_to_string(&path).expect("benchmarks/hard.toml exists");
    Suite::parse(&text).expect("benchmarks/hard.toml parses")
}

fn answer(tasks: &[Task], id: &str) -> String {
    tasks
        .iter()
        .find(|t| t.id == id)
        .unwrap_or_else(|| panic!("task {id} is in the suite"))
        .answer
        .clone()
}

fn prompt(tasks: &[Task], id: &str) -> String {
    tasks
        .iter()
        .find(|t| t.id == id)
        .expect("task is in the suite")
        .prompt
        .clone()
}

fn is_prime(n: u64) -> bool {
    n >= 2 && (2..n).take_while(|d| d * d <= n).all(|d| !n.is_multiple_of(d))
}

/// Every ordering of `items`, used to check that a logic task has one solution.
fn permutations_with(items: &[usize]) -> Vec<Vec<usize>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut out = Vec::new();
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let head = rest.remove(i);
        for mut tail in permutations_with(&rest) {
            let mut p = vec![head];
            p.append(&mut tail);
            out.push(p);
        }
    }
    out
}

#[test]
fn arithmetic_answers_are_right() {
    let t = &suite().tasks;
    assert_eq!(answer(t, "multi-arith"), (127 * 43 + 2026).to_string());
    assert_eq!(answer(t, "half-minus"), ((1357 + 2469) / 2 - 825).to_string());
    assert_eq!(answer(t, "hex-mul"), (0x7F * 0b1010).to_string());
    let lcm = {
        let (mut a, mut b) = (1071u64, 462u64);
        let product = a * b;
        while b != 0 {
            let rest = a % b;
            a = b;
            b = rest;
        }
        product / a
    };
    assert_eq!(answer(t, "lcm"), lcm.to_string());
}

#[test]
fn counting_answers_are_right() {
    let t = &suite().tasks;
    let divisible = (1..=1000).filter(|n| (n % 3 == 0 || n % 5 == 0) && n % 7 != 0).count();
    assert_eq!(answer(t, "divisibility"), divisible.to_string());

    let digits: u32 = (1u64 << 20).to_string().chars().map(|c| c.to_digit(10).unwrap()).sum();
    assert_eq!(answer(t, "digit-sum"), digits.to_string());

    assert_eq!(answer(t, "popcount"), 0xDEAD_BEEFu32.count_ones().to_string());

    let primes = (100..=200).filter(|n| is_prime(*n)).count();
    assert_eq!(answer(t, "primes-range"), primes.to_string());
}

/// The four Rust snippets, run here as the same code the prompt shows.
#[test]
fn rust_snippet_answers_are_right() {
    let t = &suite().tasks;

    let v: Vec<i32> = (1..=8).filter(|x| x % 3 != 0).map(|x| x * x).collect();
    assert_eq!(answer(t, "rust-iter"), format!("{v:?}"));

    let mut w = vec![3, 1, 2, 1];
    w.dedup();
    w.sort();
    assert_eq!(answer(t, "rust-dedup"), format!("{w:?}"));

    let mut q = vec![1, 2, 3];
    for i in 0..3 {
        let e = q[i] + 1;
        q.push(e);
    }
    assert_eq!(answer(t, "rust-push"), format!("{q:?}"));

    let s = "a1b2c3d";
    let r: String = s.chars().filter(|c| c.is_alphabetic()).rev().collect();
    assert_eq!(answer(t, "rust-chars"), r);
}

/// The shift puzzle: exactly one assignment fits, and Friday is the answer.
#[test]
fn shift_puzzle_has_one_solution() {
    let names = ["Ana", "Bo", "Cai", "Dee", "Eli"];
    let mut solutions = Vec::new();
    for p in permutations_with(&(0..5).collect::<Vec<usize>>()) {
        let (ana, bo, cai, dee, eli) = (p[0], p[1], p[2], p[3], p[4]);
        let fits = ana < bo && bo + 1 == cai && dee == 2 && eli > ana;
        if fits {
            let mut week = vec![""; 5];
            week[ana] = names[0];
            week[bo] = names[1];
            week[cai] = names[2];
            week[dee] = names[3];
            week[eli] = names[4];
            solutions.push(week);
        }
    }
    assert_eq!(solutions.len(), 1, "the shift puzzle must have one solution");
    assert_eq!(answer(&suite().tasks, "shift-week"), solutions[0][4]);
}

/// The prize puzzle: exactly one box makes exactly one sentence true.
#[test]
fn prize_puzzle_has_one_solution() {
    let boxes = ["Red", "Blue", "Green"];
    let mut solutions = Vec::new();
    for (prize, box_name) in boxes.iter().enumerate() {
        let sentences = [prize != 0, prize == 0, prize != 2];
        if sentences.iter().filter(|s| **s).count() == 1 {
            solutions.push(*box_name);
        }
    }
    assert_eq!(solutions.len(), 1, "the prize puzzle must have one solution");
    assert_eq!(answer(&suite().tasks, "one-true"), solutions[0]);
}

#[test]
fn machine_loop_answer_is_right() {
    let (mut x, mut n) = (1u64, 0u64);
    while n < 5 {
        n += 1;
        x = (x * 3) % 7;
    }
    assert_eq!(answer(&suite().tasks, "machine-loop"), x.to_string());
}

/// The counted word is looked for between the `---` markers of the prompt.
#[test]
fn word_count_answer_is_right() {
    let p = prompt(&suite().tasks, "word-count");
    let passage = p
        .split("---")
        .nth(1)
        .expect("the passage sits between two --- lines")
        .to_lowercase();
    let count = passage
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| *w == "signal")
        .count();
    assert_eq!(answer(&suite().tasks, "word-count"), count.to_string());
}

#[test]
fn prime_list_answer_is_right() {
    let list = [51u64, 7, 33, 91, 2, 23];
    let mut primes: Vec<u64> = list.into_iter().filter(|n| is_prime(*n)).collect();
    primes.sort_unstable();
    let joined = primes.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", ");
    assert_eq!(answer(&suite().tasks, "prime-list"), joined);
}

#[test]
fn wheel_answer_is_right() {
    let stock: [(&str, u32, u32); 5] = [
        ("bicycles", 3, 2),
        ("cars", 4, 4),
        ("tricycles", 6, 3),
        ("motorcycles", 2, 2),
        ("wheelbarrows", 5, 1),
    ];
    let not_two: u32 = stock
        .iter()
        .filter(|(_, _, wheels)| *wheels != 2)
        .map(|(_, count, _)| *count)
        .sum();
    assert_eq!(answer(&suite().tasks, "wheels"), not_two.to_string());
}

#[test]
fn finish_time_answer_is_right() {
    let start = 9 * 60 + 47;
    let end = start + 113 + (2 * 60 + 25);
    assert_eq!(
        answer(&suite().tasks, "finish-time"),
        format!("{:02}:{:02}", (end / 60) % 24, end % 60)
    );
}

#[test]
fn invoice_total_answer_is_right() {
    let courier = 64;
    let power_supply = 419;
    let labour = 96 * 5 / 2; // 2.5 hours at 96 euros an hour
    assert_eq!(
        answer(&suite().tasks, "invoice-total"),
        (courier + power_supply + labour).to_string()
    );
}

#[test]
fn calibration_code_appears_once() {
    let p = prompt(&suite().tasks, "pump-code");
    let code = answer(&suite().tasks, "pump-code");
    assert_eq!(
        p.matches(code.as_str()).count(),
        1,
        "the code must be written once in the report"
    );
}

#[test]
fn suite_is_named_versioned_and_not_trivially_small() {
    let s = suite();
    assert_eq!(s.name, "hard");
    assert_eq!(s.version, 1);
    assert!(s.tasks.len() >= 15, "a suite that separates models needs tasks");
}
