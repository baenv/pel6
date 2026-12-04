use pixel_draw::project::Event;
use pixel_draw::{aseprite, lint, render, script, server, Project};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::exit;
use std::time::Duration;
use std::{env, fs};

const USAGE: &str = "\
pxd - headless pixel art for AI agents

  pxd run PROJECT [--agent NAME] [-e SCRIPT | --file F]   run commands (stdin if no -e/--file)
  pxd send ADDR   [--agent NAME] [-e SCRIPT | --file F]   send commands to a running server
  pxd serve PROJECT [--addr 127.0.0.1:7878] [--timeout 30m]   live viewer + API; --timeout stops it
                                                          after that long without a command (90, 90s, 30m, 2h)
  pxd ascii PROJECT [--frame N] [--region x,y,w,h]        read exact pixels as text
  pxd lint PROJECT [--frame N] [--max-colors N] [--strict]
  pxd render PROJECT --out FILE.png [--zoom 8] [--grid] [--frame N]
  pxd export PROJECT --out DIR [--scale 1]                sprite sheet + atlas json
  pxd anim PROJECT --out FILE.gif|FILE.png [--scale 4] [--fps 8] [--tag NAME]   looping GIF or animated PNG
  pxd import PROJECT FILE.aseprite [--agent NAME]         replace the picture with an Aseprite sprite
  pxd log PROJECT [--agent NAME] [--last N]               who did what
  pxd help                                                this text and the command language

";

const VALUE_FLAGS: [&str; 15] = [
    "--fps",
    "--tag",
    "--agent",
    "--file",
    "-e",
    "--frame",
    "--zoom",
    "--out",
    "--region",
    "--max-colors",
    "--addr",
    "--scale",
    "--last",
    "--since",
    "--timeout",
];

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => exit(code),
        Err(e) => {
            eprintln!("error: {e}");
            exit(2);
        }
    }
}

fn opt<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).map(String::as_str)
}

/// "90" or "90s" seconds, "30m" minutes, "2h" hours.
fn duration(s: &str) -> Result<Duration, String> {
    let (n, mult) = match s.char_indices().last() {
        Some((i, 's')) => (&s[..i], 1),
        Some((i, 'm')) => (&s[..i], 60),
        Some((i, 'h')) => (&s[..i], 3600),
        _ => (s, 1),
    };
    match n.parse::<u64>() {
        Ok(v) if v > 0 => Ok(Duration::from_secs(v * mult)),
        _ => Err(format!("bad --timeout {s:?}: use 90, 90s, 30m or 2h")),
    }
}

fn has(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

fn num<T: std::str::FromStr>(args: &[String], name: &str, default: T) -> Result<T, String> {
    match opt(args, name) {
        None => Ok(default),
        Some(v) => v.parse().map_err(|_| format!("{name} needs a number, got '{v}'")),
    }
}

fn positionals(args: &[String]) -> Vec<&str> {
    let mut out = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
        } else if VALUE_FLAGS.contains(&a.as_str()) {
            skip = true;
        } else if !a.starts_with("--") || a == "-" {
            out.push(a.as_str());
        }
    }
    out
}

fn script_source(args: &[String]) -> Result<String, String> {
    if let Some(s) = opt(args, "-e") {
        return Ok(s.to_string());
    }
    if let Some(f) = opt(args, "--file") {
        return fs::read_to_string(f).map_err(|e| format!("cannot read {f}: {e}"));
    }
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).map_err(|e| e.to_string())?;
    Ok(s)
}

fn print_events(evs: &[Event]) -> i32 {
    evs.iter().for_each(|e| println!("{}", e.line()));
    i32::from(evs.iter().any(|e| !e.ok))
}

fn project_arg(args: &[String]) -> Result<Project, String> {
    let pos = positionals(args);
    let dir = pos.get(1).ok_or("missing PROJECT directory")?;
    if !Path::new(dir).join("events.jsonl").exists()
        && !has(args, "--allow-new")
        && pos[0] != "run"
        && pos[0] != "serve"
    {
        return Err(format!("{dir} is not a pxd project (no events.jsonl)"));
    }
    if pos[0] == "serve" {
        Project::open(Path::new(dir))
    } else {
        Project::open_read(Path::new(dir))
    }
}

fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn post(addr: &str, agent: &str, body: &str) -> Result<String, String> {
    let mut s = TcpStream::connect(addr).map_err(|e| format!("cannot reach {addr}: {e}"))?;
    let req = format!(
        "POST /api/cmd?agent={} HTTP/1.1\r\nHost: {addr}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        encode(agent),
        body.len()
    );
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let mut resp = String::new();
    s.read_to_string(&mut resp).map_err(|e| e.to_string())?;
    resp.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).ok_or_else(|| "bad response".to_string())
}

fn run(args: &[String]) -> Result<i32, String> {
    let pos = positionals(args);
    let Some(&cmd) = pos.first() else {
        print!("{USAGE}");
        return Ok(0);
    };
    let agent = opt(args, "--agent").unwrap_or("anon");
    let frame: usize = num(args, "--frame", 0)?;
    match cmd {
        "help" | "-h" => {
            println!("{USAGE}{}", script::HELP);
            Ok(0)
        }
        "run" => cmd_run(args, &pos, agent),
        "send" => cmd_send(args, &pos, agent),
        "serve" => cmd_serve(args),
        "ascii" => cmd_ascii(args, frame),
        "lint" => cmd_lint(args, frame),
        "render" => cmd_render(args, frame),
        "export" => cmd_export(args),
        "import" => cmd_import(&pos, agent),
        "anim" => cmd_anim(args),
        "log" => cmd_log(args),
        other => Err(format!("unknown command '{other}' (try: pxd help)")),
    }
}

fn cmd_run(args: &[String], pos: &[&str], agent: &str) -> Result<i32, String> {
    let dir = pos.get(1).ok_or("missing PROJECT directory")?;
    let mut p = Project::open(Path::new(dir))?;
    let evs = p.run(agent, &script_source(args)?);
    Ok(print_events(&evs))
}

fn cmd_send(args: &[String], pos: &[&str], agent: &str) -> Result<i32, String> {
    let addr = pos.get(1).ok_or("missing ADDR (host:port)")?;
    let body = post(addr, agent, &script_source(args)?)?;
    let v: serde_json::Value = serde_json::from_str(&body).map_err(|e| format!("bad reply: {e}: {body}"))?;
    if let Some(err) = v.get("error").and_then(|e| e.as_str()) {
        return Err(err.to_string());
    }
    let evs: Vec<Event> = serde_json::from_value(v["events"].clone()).map_err(|e| e.to_string())?;
    Ok(print_events(&evs))
}

fn cmd_serve(args: &[String]) -> Result<i32, String> {
    let p = project_arg(args)?;
    let idle = opt(args, "--timeout").map(duration).transpose()?;
    server::serve(p, opt(args, "--addr").unwrap_or("127.0.0.1:7878"), idle).map_err(|e| e.to_string())?;
    Ok(0)
}

fn cmd_ascii(args: &[String], frame: usize) -> Result<i32, String> {
    let p = project_arg(args)?;
    let region = opt(args, "--region").map(|r| {
        let v: Vec<u32> = r.split(',').filter_map(|n| n.parse().ok()).collect();
        if v.len() == 4 {
            Ok([v[0], v[1], v[2], v[3]])
        } else {
            Err("--region needs x,y,w,h".to_string())
        }
    });
    print!("{}", render::ascii(&p.doc, frame.min(p.doc.frames - 1), region.transpose()?));
    Ok(0)
}

fn cmd_lint(args: &[String], frame: usize) -> Result<i32, String> {
    let p = project_arg(args)?;
    let max =
        opt(args, "--max-colors").map(|v| v.parse::<usize>().map_err(|_| "--max-colors needs a number")).transpose()?;
    let issues = lint::lint(&p.doc, frame.min(p.doc.frames - 1), max);
    if issues.is_empty() {
        println!("clean");
    }
    issues.iter().for_each(|i| println!("{i}"));
    Ok(i32::from(has(args, "--strict") && !issues.is_empty()))
}

fn cmd_render(args: &[String], frame: usize) -> Result<i32, String> {
    let p = project_arg(args)?;
    let out = opt(args, "--out").ok_or("render needs --out FILE.png")?;
    let bytes = render::frame_png(&p.doc, frame.min(p.doc.frames - 1), num(args, "--zoom", 8)?, has(args, "--grid"))?;
    fs::write(out, bytes).map_err(|e| format!("cannot write {out}: {e}"))?;
    println!("wrote {out}");
    Ok(0)
}

fn cmd_export(args: &[String]) -> Result<i32, String> {
    let p = project_arg(args)?;
    let out = Path::new(opt(args, "--out").ok_or("export needs --out DIR")?);
    fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let (png, atlas) = render::sheet(&p.doc, num(args, "--scale", 1)?)?;
    fs::write(out.join("sheet.png"), png).map_err(|e| e.to_string())?;
    fs::write(out.join("sheet.json"), serde_json::to_string_pretty(&atlas).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    println!("wrote {}/sheet.png and sheet.json", out.display());
    Ok(0)
}

fn cmd_import(pos: &[&str], agent: &str) -> Result<i32, String> {
    let dir = pos.get(1).ok_or("missing PROJECT directory")?;
    let file = pos.get(2).ok_or("missing FILE.aseprite")?;
    let bytes = fs::read(file).map_err(|e| format!("cannot read {file}: {e}"))?;
    let script = aseprite::to_script(&bytes)?;
    let mut p = Project::open(Path::new(dir))?;
    let evs = p.run(agent, &script);
    if let Some(failed) = evs.iter().find(|e| !e.ok) {
        println!("{}", failed.line());
        return Ok(1);
    }
    let d = &p.doc;
    println!(
        "imported {file}: {}x{}, {} layers, {} frames, {} commands",
        d.w,
        d.h,
        d.layers.len() - 1,
        d.frames,
        evs.len()
    );
    Ok(0)
}

fn cmd_anim(args: &[String]) -> Result<i32, String> {
    let p = project_arg(args)?;
    let out = opt(args, "--out").ok_or("anim needs --out FILE.gif or FILE.png")?;
    let frames = render::anim_frames(&p.doc, opt(args, "--tag"))?;
    let (scale, fps, count): (u32, u16, usize) =
        (num(args, "--scale", 4)?, num(args, "--fps", 8)?, frames.clone().count());
    if !(1..=50).contains(&fps) {
        return Err("--fps must be 1..=50".into());
    }
    let bytes = match Path::new(out).extension().and_then(|e| e.to_str()) {
        Some("gif") => render::gif(&p.doc, frames, scale, fps),
        Some("png" | "apng") => render::apng(&p.doc, frames, scale, fps)?,
        _ => return Err("anim --out must end in .gif, .png or .apng".into()),
    };
    fs::write(out, bytes).map_err(|e| format!("cannot write {out}: {e}"))?;
    println!("wrote {out} ({count} frames at {fps} fps)");
    Ok(0)
}

fn cmd_log(args: &[String]) -> Result<i32, String> {
    let p = project_arg(args)?;
    let who = opt(args, "--agent");
    let last: usize = num(args, "--last", usize::MAX)?;
    // Walk back through the log a page at a time until `last` matching events are found.
    let (mut evs, mut end): (Vec<Event>, u64) = (Vec::new(), p.total());
    while end > 0 && evs.len() < last {
        let start = end.saturating_sub(10_000);
        let mut page = p.range(start, end);
        page.retain(|e| who.is_none_or(|w| e.agent == w));
        page.append(&mut evs);
        evs = page;
        end = start;
    }
    evs.drain(..evs.len().saturating_sub(last));
    evs.iter().for_each(|e| println!("{}", e.line()));
    Ok(0)
}
