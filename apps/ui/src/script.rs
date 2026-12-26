//! Connects the plugin engine to this platform.
use crate::post::{Msg, Post};
use ocrd_core::i18n::t;
use ocrd_core::{plugin::Plugin, provider::Job};
use ocrd_script::{Host, Launch, Output, Reply};
use ocrd_win::work::Stop;
use ocrd_win::{http::WinHttp, paths, program, sys};
use std::process::Command;
use std::rc::Rc;
use std::sync::OnceLock;

/// Set by the command line, where plugins are tried that are not installed. One that has the id of
/// an installed plugin does not inherit what that one is allowed.
pub static TRIED: OnceLock<bool> = OnceLock::new();

/// Blocks until the plugin has a result or `stop` is set. `partial` receives what streaming plugins
/// produce on the way.
pub fn run(plugin: &Plugin, job: &Job, net: &WinHttp, partial: Option<(Post, u64)>, stop: &Stop) -> Result<String, String> {
    let (net, id) = (net.clone(), plugin.id.clone());
    let [fetching, launching, pausing] = [stop.clone(), stop.clone(), stop.clone()];
    let host = Host {
        fetch: Rc::new(move |r| net.fetch_with_headers(r, &fetching).map(|(status, headers, body)| Reply { status, headers, body })),
        run: Rc::new(move |l| launch(&id, l, &launching)),
        pause: Rc::new(move |t| pausing.pause(t)),
        partial: Rc::new(move |t| {
            if let Some((post, id)) = &partial {
                post.send(Msg::Partial(*id, t));
            }
        }),
        random: Rc::new(sys::random),
        cache_dir: paths::home().join("cache"),
    };
    ocrd_script::run(plugin, job, host)
}

fn launch(id: &String, l: Launch, stop: &Stop) -> Result<Output, String> {
    // Looked up only now, as hardly any plugin gets here. The settings may be changing meanwhile.
    if !TRIED.get().copied().unwrap_or_else(|| paths::load_config().programs.contains(id)) {
        return Err(t("This plugin wants to start a program: {}. If you trust the plugin, allow it in its options in the settings.").replace("{}", &l.program));
    }
    let exe = program::find(std::slice::from_ref(&l.program), &l.dir.to_string_lossy()).ok_or_else(|| t("The program was not found: {}").replace("{}", &l.program))?;
    let o = program::output(Command::new(exe).args(&l.args).current_dir(&l.dir), l.time, stop)?;
    Ok(Output { stdout: o.stdout, stderr: o.stderr, code: o.code })
}
