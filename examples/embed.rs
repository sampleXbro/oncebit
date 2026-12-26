use oncebit::{Index, Lesson, Query};

fn main() -> Result<(), oncebit::Error> {
    let lesson = Lesson::new("paths", "Preserve quoted paths in code snippets.")?
        .with_evidence("quoted path regression test")?
        .symbol("src/link.ts", "rewrite")?
        .check("quoted-paths")?;

    let mut memory = Index::default();
    memory.teach(lesson)?;
    let query = Query::default().symbol("src/link.ts", "rewrite")?;
    for hit in memory.recall(&query, 3) {
        println!("{:?}: {}", hit.reason, hit.lesson.rule());
    }
    Ok(())
}
