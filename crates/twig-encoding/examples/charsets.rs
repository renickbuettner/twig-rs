//! Templates and output in a legacy charset.
//!
//! Run with `cargo run -p twig-encoding --example charsets`.

use twig_encoding::{EncodingExtension, codec};
use twig_rs::env::EnvironmentOptions;
use twig_rs::loader::BytesLoader;
use twig_rs::{Array, Environment};

fn main() -> Result<(), twig_rs::Error> {
    // Output charset GBK: `render_bytes` encodes the result, `render` returns UTF-8.
    let mut env = Environment::with_options(EnvironmentOptions {
        charset: "GBK".to_owned(),
        ..EnvironmentOptions::default()
    });
    env.add_extension(EncodingExtension::new())
        .map_err(twig_rs::Error::runtime)?;
    // The loader decodes the template bytes (here GBK) to UTF-8 before parsing.
    let loader = BytesLoader::new("GBK").with_codec(codec());
    loader.set_template("t.twig", b"{{ 1 + 1 }} \xD6\xD0\xCE\xC4".to_vec(), None);
    env.set_loader(loader);

    println!("{}", env.render("t.twig", Array::new())?); // 2 中文
    let bytes = env.render_bytes("t.twig", &Array::new())?;
    println!("{bytes:02X?}"); // [32, 20, D6, D0, CE, C4]
    Ok(())
}
