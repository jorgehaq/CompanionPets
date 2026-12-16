//! Mediador de `tools/medir.ps1`: imprime el catálogo (válidos, descartados, avisos) en JSON.
//! Uso: `cargo run -q -p packs-core --example catalogo -- <dir_fabrica> <dir_usuario>`
use packs_core::descubrir;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = |i: usize| args.get(i).filter(|s| !s.is_empty()).map(PathBuf::from);
    let fabrica = dir(0);
    let usuario = dir(1);
    let catalogo = descubrir(fabrica.as_deref(), usuario.as_deref());
    match serde_json::to_string(&catalogo) {
        Ok(texto) => println!("{texto}"),
        Err(e) => {
            eprintln!("no se pudo serializar el catálogo: {e}");
            std::process::exit(1);
        }
    }
}
