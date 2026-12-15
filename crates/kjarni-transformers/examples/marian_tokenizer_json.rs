//! Writes the tokenizer.json Kjarni builds from a Marian folder
//! (`source.spm` + `vocab.json`, no tokenizer.json).
//!
//!     cargo run --release -p kjarni-transformers --example marian_tokenizer_json -- <dir> <out>

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let tokenizer = kjarni_transformers::tokenizer::load_tokenizer(std::path::Path::new(&args[1]))?;
    tokenizer
        .save(&args[2], false)
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(())
}
