// LightBridge without a window: `lightbridge`, `lightbridge open` or `lightbridge discover`.
// It reads config.json, sounds/ and web/dist/ from the folder named by LIGHTBRIDGE_HOME, or else from
// the folder it is started in.
use lightbridge::{app, discover, Config};
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let home = PathBuf::from(std::env::var_os("LIGHTBRIDGE_HOME").unwrap_or(".".into()));
    let action = std::env::args().nth(1).unwrap_or_default();
    if action == "discover" {
        let found = Config::load(&home.join("config.json")).ok().and_then(|cfg| discover(&cfg));
        println!("{}", found.as_deref().unwrap_or("no WiZ bulb answered on this network"));
        std::process::exit(found.is_none() as i32);
    }
    let started = app::serve(home.clone(), None, None);
    let port = match &started {
        Ok(app) => app.port,
        Err(_) => Config::load(&home.join("config.json")).map(|cfg| cfg.port).unwrap_or(8765),
    };
    let url = format!("http://127.0.0.1:{port}/");
    if action == "open" {
        let (program, args): (&str, &[&str]) = if cfg!(target_os = "macos") {
            ("open", &[])
        } else if cfg!(target_os = "windows") {
            ("cmd", &["/C", "start", ""])
        } else {
            ("xdg-open", &[])
        };
        let _ = Command::new(program).args(args).arg(&url).spawn();
    }
    let app = match started {
        Ok(app) => app,
        // The port is taken, almost certainly by the copy that starts at login. Not a failure.
        Err(problem) => return println!("{problem}: {url}"),
    };
    // Stopped while driving the bulb (logout, restart, Ctrl-C): put it back first, or it stays on our colour.
    let stopping = app.clone();
    ctrlc::set_handler(move || {
        stopping.give_back();
        std::process::exit(0);
    })
    .expect("could not listen for the stop signal");
    if let Some(problem) = &app.config_problem {
        println!("The settings file cannot be read, so the defaults are in use and nothing will be saved. {problem}");
    }
    println!("LightBridge is running. Setup page: {url}");
    loop {
        std::thread::park();
    }
}
