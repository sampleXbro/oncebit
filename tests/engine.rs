use oncebit::{Error, Index, Lesson, Query, Reason};

fn demo() -> Index {
    Index::parse(include_str!("../examples/checkout.oncebit")).unwrap()
}

#[test]
fn check_beats_symbol_beats_file_even_if_id_sorts_last() -> Result<(), Error> {
    let index = demo();
    let q = Query::default().symbol("src/checkout.ts", "total")?;
    let first = index.recall(&q, 1);
    assert_eq!(first[0].lesson.id(), "checkout-tax");
    assert_eq!(first[0].reason, Reason::Symbol);
    let q = q.failed_check("checkout.sum-before-rounding")?;
    let hits = index.recall(&q, 10);
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].reason, Reason::FailedCheck);
    assert_eq!(hits[1].reason, Reason::File);
    assert_eq!(index.recall(&q, 0).len(), 0);
    Ok(())
}

#[test]
fn a_symbol_never_leaks_to_a_sibling_or_a_different_module() -> Result<(), Error> {
    let index = demo();
    let q = Query::default().symbol("src/checkout.ts", "pay")?;
    assert_eq!(index.recall(&q, 10).len(), 1);
    assert_eq!(index.recall(&q, 1)[0].lesson.id(), "checkout-money");
    let other = Query::default().symbol("src/tax.ts", "total")?;
    assert!(index.recall(&other, 10).is_empty());
    assert!(index.recall(&Query::default(), 10).is_empty());
    Ok(())
}

#[test]
fn exact_symbol_wins_on_either_patch_order() -> Result<(), Error> {
    let mut index = demo();
    for i in 0..25 {
        index.teach(Lesson::new(&format!("aaa-{i}"), "Broad")?.file("src/first.ts")?)?;
    }
    let a = Query::default().file("src/first.ts")?.symbol("src/checkout.ts", "total")?;
    let b = Query::default().symbol(r".\src\checkout.ts", "total")?.file("src/first.ts")?;
    for q in [&a, &b] {
        let hits = index.recall(q, 3);
        assert_eq!(hits[0].lesson.id(), "checkout-tax");
        assert_eq!(hits[1].lesson.id(), "checkout-money");
        assert_eq!(hits[2].lesson.id(), "aaa-0");
    }
    Ok(())
}

#[test]
fn bad_input_and_duplicate_ids_leave_index_intact() -> Result<(), Error> {
    let mut index = demo();
    let before = index.encode();
    assert!(index.teach(Lesson::new("x", "orphan")?).is_err());
    assert!(index.teach(Lesson::new("checkout-tax", "duplicate")?.file("x")?).is_err());
    assert_eq!(index.encode(), before);
    assert!(Lesson::new("x", "line\ninjection").is_err());
    assert!(Lesson::new("x", &"x".repeat(8193)).is_err());
    assert!(Lesson::new("../id", "invalid").is_err());
    for name in ["", "/tmp/file", "../src", "a/../b", "c:\\a", "a//b", "x\tbad", "."] {
        assert!(Query::default().file(name).is_err(), "{name:?}");
    }
    Ok(())
}

#[test]
fn strict_format_round_trip_and_crlf() {
    let text = demo().encode();
    assert_eq!(Index::parse(&text.replace('\n', "\r\n")).unwrap().encode(), text);
    for invalid in [
        "oncebit-v2\n", "oncebit-v1\ncheck\ta\n", "oncebit-v1\nlesson\tx\tno scope\n",
        "oncebit-v1\nlesson\tx\tbad\nfile\tx\nunknown\ty\n",
        "oncebit-v1\nlesson\tx\tbad\ncheck\tc\nevidence\ta\nevidence\tb\n",
    ] {
        assert!(Index::parse(invalid).is_err());
    }
}

#[test]
fn repeated_targets_are_idempotent_and_case_sensitive() -> Result<(), Error> {
    let mut index = Index::default();
    let lesson = Lesson::new("one", "Äpfel 🍏")?.file("A")?.file("A")?.check("test")?;
    index.teach(lesson)?;
    let q = Query::default().file("A")?.file("A")?;
    assert_eq!(index.recall(&q, 3).len(), 1);
    assert_eq!(index.recall(&q, 3)[0].lesson.rule(), "Äpfel 🍏");
    assert!(index.recall(&Query::default().file("a")?, 3).is_empty());
    Ok(())
}

#[test]
fn explicit_file_origin_survives_round_trip_without_leaking_to_copied_paths() -> Result<(), Error> {
    let mut index = Index::default();
    index.teach(Lesson::new("one", "Reviewed")?
        .file("src/a.ts")?
        .file("src/b.ts")?
        .linked_file(r".\src\a.ts")?
        .linked_file("src/a.ts")?
        .symbol("src/b.ts", "safe")?)?;
    index.teach(Lesson::new("two", "Ordinary")?.file("src/a.ts")?)?;
    let encoded = index.encode();
    assert_eq!(encoded.matches("linked-file\t").count(), 1);
    let restored = Index::parse(&encoded)?;
    assert_eq!(restored.encode(), encoded);

    let query = Query::default().file("src/a.ts")?;
    let linked = restored.linked_candidates(&query);
    assert_eq!(linked.len(), 1);
    assert_eq!(linked[0].reason, Reason::File);
    assert_eq!(linked[0].lesson.id(), "one");
    assert_eq!(restored.recall(&query, 3).len(), 2);

    let other = Query::default().symbol("src/b.ts", "sibling")?;
    assert!(restored.linked_candidates(&other).is_empty());
    assert_eq!(restored.recall(&other, 3).len(), 1);
    let both = query.symbol("src/b.ts", "safe")?;
    let result = restored.linked_candidates(&both);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].reason, Reason::Symbol);
    assert!(Lesson::new("x", "test")?.linked_file("../unsafe").is_err());
    Ok(())
}
