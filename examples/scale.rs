//! In-memory scaling probe. No process startup, file I/O or adapter work is timed.
use oncebit::{Error, Index, Lesson, Query};
use std::hint::black_box;
use std::time::Instant;

fn sample(index: &Index, query: &Query, expected: &[String], repeats: usize) -> (u128, u128) {
    let mut samples = Vec::with_capacity(61);
    for pass in 0..66 {
        let start = Instant::now();
        for _ in 0..repeats {
            black_box(index.recall(black_box(query), 5));
        }
        let elapsed = start.elapsed().as_nanos() / repeats as u128;
        let hits = index.recall(query, 5);
        let ids: Vec<_> = hits.iter().map(|hit| hit.lesson.id()).collect();
        assert_eq!(ids, expected);
        if pass >= 5 {
            samples.push(elapsed);
        }
    }
    samples.sort_unstable();
    (samples[30], samples[57])
}

fn main() -> Result<(), Error> {
    let all = Query::default().file("shared.rs")?;
    let mixed = Query::default().file("shared.rs")?.failed_check("rounding")?;
    let narrow = Query::default().symbol("module.rs", "render")?;
    let ids: Vec<_> = (0..5).map(|id| format!("rule-{id:06}")).collect();
    println!("lessons,workload,median_ns,p95_ns");
    for count in [1_000_usize, 10_000, 100_000] {
        let mut index = Index::default();
        for i in 0..count {
            // A stable permutation keeps the insertion order distinct from the ID order.
            let id = (i * 997) % count;
            let mut item = Lesson::new(&format!("rule-{id:06}"), "Check rounding.")?
                .file("shared.rs")?;
            if id < 5 {
                item = item.symbol("module.rs", "render")?;
            }
            if id % 2 == 0 {
                item = item.check("rounding")?;
            }
            index.teach(item)?;
        }
        let evens: Vec<_> = (0..5).map(|id| format!("rule-{:06}", id * 2)).collect();
        for (case, query, expected, repeats) in [
            ("five", &narrow, &ids, 100),
            ("all", &all, &ids, 1),
            ("overlap", &mixed, &evens, 1),
        ] {
            let (median, p95) = sample(&index, query, expected, repeats);
            println!("{count},{case},{median},{p95}");
        }
    }
    Ok(())
}
