use fastembed::TextEmbedding;
mod vector_db;
mod vector_math;

use vector_db::SimpleDb;

fn main() -> anyhow::Result<()> {
    let model = TextEmbedding::try_new(Default::default())?;

    let documents = vec![
        "Le Rust est un langage performant.",
        "Les bases de données vectorielles sont utiles pour l'IA.",
        "J'aime coder des projets en partant de zéro."
    ];

    let embeddings = model.embed(documents.clone(), None)?;

    let mut db = SimpleDb::new();
    for (i, vector) in embeddings.iter().enumerate() {
        db.add(vector.clone(), documents[i].to_string());
    }

    let query = "is rust a performant language?";
    let query_vector = model.embed(vec![query], None)?[0].clone();

    let result = db.search(&query_vector);
    println!("Question: {}", query);
    println!("Result trouve : {:?}", result);

    Ok(())
}
