//! `ask <service> <target> <text> [key=value ...]`: one real request, for checking a manifest.
use ocrd_core::{config::Proxy, ports::*, provider::*, registry::Registry};
use std::sync::{Arc, mpsc};
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let provider = Registry::bundled().get(&a[1]).expect("unknown service").clone();
    let provider = if a[2] == "models" { Arc::new(provider.models().expect("no model list")) } else { provider };
    let config = a[4..].iter().filter_map(|p| p.split_once('=')).map(|(k, v)| (k.into(), v.into())).collect();
    let job = Job { text: a[3].clone(), from: "auto".into(), to: a[2].clone(), detected: ocrd_core::lang::detect(&a[3]).into(), config, ..Default::default() };
    let (tx, rx) = mpsc::channel();
    let http = ocrd_win::http::WinHttp::new(&Proxy { mode: "system".into(), ..Default::default() }, "", Arc::new(move |_, e| drop(tx.send(e))));
    let t = Instant::now();
    let mut run = Run::new(provider, job);
    let mut out = run.start();
    loop {
        match out {
            Output::Send(r) => {
                println!("{} {}", r.method, r.url);
                http.send(1, r);
            }
            Output::Done(s) => return println!("{} ms\n{s}", t.elapsed().as_millis()),
            Output::Failed(f) => return println!("{} ms\n{f:?}", t.elapsed().as_millis()),
            _ => {}
        }
        out = run.on_http(rx.recv().unwrap());
    }
}
