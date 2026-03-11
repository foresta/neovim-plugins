mod bridge;
mod core;

use nvim_oxi as oxi;
use oxi::{Dictionary, Function, Object};

#[oxi::plugin]
fn hello_rust() -> oxi::Result<Dictionary> {
    let setup_fn: Function<Dictionary, ()> =
        Function::from_fn(move |opts: Dictionary| bridge::setup(opts));
    let greet_fn: Function<(), ()> =
        Function::from_fn(move |_: ()| bridge::greet());

    let mut dict = Dictionary::new();
    dict.insert("setup", Object::from(setup_fn));
    dict.insert("greet", Object::from(greet_fn));

    Ok(dict)
}
