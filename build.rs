use logos_zero::{Actualizing, File, Generating, Potential};

fn main() {
    let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("manifest"));
    let source = std::fs::read_to_string(root.join("logos/ordinary.logos")).expect("source");
    let file = Potential::<File>::from(source)
        .actualize()
        .expect("checked Logos");
    let generated = file.generate().expect("generated contract");
    assert!(
        generated.omitted.is_empty(),
        "ordinary contract has unresolved digest imports: {:?}",
        generated.omitted
    );
    assert_eq!(
        generated.rust,
        std::fs::read_to_string(root.join("src/generated.rs")).expect("committed generation")
    );
}
