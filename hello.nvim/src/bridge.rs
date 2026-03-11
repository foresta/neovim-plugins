use std::sync::Mutex;

use nvim_oxi as oxi;
use oxi::api;
use oxi::api::opts::NotifyOpts;
use oxi::api::types::LogLevel;
use oxi::{Dictionary, ObjectKind};

struct SetupOpts {
    name: String,
}

impl Default for SetupOpts {
    fn default() -> Self {
        Self {
            name: "World".to_string(),
        }
    }
}

static OPTS: Mutex<Option<SetupOpts>> = Mutex::new(None);

fn parse_opts(dict: &Dictionary) -> SetupOpts {
    let mut opts = SetupOpts::default();

    if let Some(name_obj) = dict.get("name") {
        if name_obj.kind() == ObjectKind::String {
            let name_obj = name_obj.clone();
            let nvim_str = unsafe { name_obj.into_string_unchecked() };
            opts.name = nvim_str.to_string_lossy().into_owned();
        }
    }

    opts
}

fn store_opts(opts: SetupOpts) {
    *OPTS.lock().unwrap() = Some(opts);
}

pub fn setup(dict: Dictionary) -> oxi::Result<()> {
    let opts = parse_opts(&dict);
    store_opts(opts);
    Ok(())
}

pub fn greet() -> oxi::Result<()> {
    let guard = OPTS.lock().unwrap();
    let name = match guard.as_ref() {
        Some(opts) => opts.name.as_str(),
        None => "World",
    };
    let msg = crate::core::greet_message(name);
    api::notify(&msg, LogLevel::Info, &NotifyOpts {})?;
    Ok(())
}
