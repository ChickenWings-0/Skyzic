use anyhow::{Context, Result, bail};
use beatscope::{
    app::{App, Options},
    audio_loopback::AudioLoopback,
    calibrate,
    delay::Delays,
    identify, media_detector, metadata_cleaner,
    net::{self, Cache},
    renderer::{ColorMode, FrameWriter},
    scenes::SceneKind,
    styles::StyleKind,
};
use crossterm::{
    cursor,
    event::{self, Event, KeyEventKind},
    execute,
    terminal::{self, EndSynchronizedUpdate, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{buffer::Buffer, layout::Rect};
use std::{
    io::{IsTerminal, stdout},
    sync::mpsc::channel,
    time::{Duration, Instant},
};

const HELP: &str = "\
beatscope - terminal music visualizer with synced lyrics

Start it, then play music in any app. It finds the track by itself.

USAGE: beatscope [OPTIONS]

  --style <N>      auto (each song picks its own), a preset 1-9, or 0 for the
                   genre scenes (default: auto)
  --scene <NAME>   genre scene: edm, hiphop, lofi, rock, synthwave, classical
  --fps <N>        frame rate cap, 10-144 (default: 60)
  --color <MODE>   auto, truecolor, 256
  --font <NAME>    block, slant (default: block)
  --offline        no lyrics or genre lookups
  --demo           play a built-in silent demo song
  --calibrate      set how late your headphones play, once for each pair that
                   is wireless
  --doctor         check media sessions, audio capture and network, then exit
  -h, --help       show this help
  -V, --version    show the version

KEYS
  1-9       style preset                    a   let each song pick its style
  0         genre scenes
  g / Tab   next genre scene, then Auto     l   lyrics on/off
  [ / ]     lyrics 50 ms earlier / later    h   status bar on/off
  , / .     sound heard 10 ms sooner / later (wireless headphones)
  i         look up or identify the track   q   quit

ENVIRONMENT
  AUDD_API_TOKEN   lets `i` identify unknown audio by sound (audd.io)
  LASTFM_API_KEY   adds Last.fm tags to the genre lookup
";

struct Args {
    opts: Options,
    fps: u32,
    doctor: bool,
    calibrate: bool,
}

fn parse_args() -> Result<Option<Args>> {
    let mut a = Args {
        opts: Options { style: StyleKind::from_slot(1), auto_style: true, scene: None, color: ColorMode::detect(), offline: false, demo: false, slant: false },
        fps: 60,
        doctor: false,
        calibrate: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut value = || it.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--style" => {
                let v = value()?;
                a.opts.auto_style = v == "auto";
                a.opts.style = match v.parse() {
                    _ if v == "auto" => StyleKind::from_slot(1),
                    Ok(0) => None,
                    Ok(n) => Some(StyleKind::from_slot(n).with_context(|| format!("style {n} does not exist"))?),
                    Err(_) => bail!("--style needs a number or 'auto'"),
                }
            }
            "--scene" => {
                (a.opts.style, a.opts.auto_style) = (None, false);
                let v = value()?.to_lowercase();
                a.opts.scene = match v.as_str() {
                    "auto" => None,
                    _ => Some(*SceneKind::ALL.iter().find(|s| s.id() == v).with_context(|| format!("unknown scene '{v}'"))?),
                };
            }
            "--fps" => a.fps = value()?.parse::<u32>().context("--fps needs a number")?.clamp(10, 144),
            "--color" => {
                a.opts.color = match value()?.as_str() {
                    "auto" => ColorMode::detect(),
                    "truecolor" => ColorMode::TrueColor,
                    "256" => ColorMode::Ansi256,
                    v => bail!("unknown colour mode '{v}'"),
                }
            }
            "--font" => {
                a.opts.slant = match value()?.as_str() {
                    "block" => false,
                    "slant" => true,
                    v => bail!("unknown font '{v}'"),
                }
            }
            "--offline" => a.opts.offline = true,
            "--demo" => a.opts.demo = true,
            "--doctor" => a.doctor = true,
            "--calibrate" => a.calibrate = true,
            "-h" | "--help" => {
                print!("{HELP}");
                return Ok(None);
            }
            "-V" | "--version" => {
                println!("beatscope {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            _ => bail!("unknown option '{arg}' (see --help)"),
        }
    }
    Ok(Some(a))
}

fn main() -> Result<()> {
    let Some(args) = parse_args()? else { return Ok(()) };
    if args.doctor {
        return doctor();
    }
    if !stdout().is_terminal() {
        bail!("beatscope draws to a terminal; run it in one directly");
    }
    announce();
    if args.calibrate {
        let screen = Screen::enter()?;
        let r = calibrate::run();
        drop(screen);
        println!("{}", r?);
        return Ok(());
    }
    run(args)
}

/// Lets Skyzic and its installer see that the show is open. Windows drops the name with the program.
#[cfg(windows)]
fn announce() {
    use windows::{Win32::System::Threading::CreateMutexW, core::w};
    let _ = unsafe { CreateMutexW(None, false, w!("Skyzic.Terminal")) };
}

#[cfg(not(windows))]
fn announce() {}

/// Restores the terminal however the program ends.
struct Screen;

impl Screen {
    fn enter() -> Result<Self> {
        terminal::enable_raw_mode().context("switch terminal to raw mode")?;
        let guard = Screen;
        execute!(stdout(), EnterAlternateScreen, cursor::Hide)?;
        let default = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            Screen::restore();
            default(info);
        }));
        Ok(guard)
    }

    fn restore() {
        let _ = execute!(stdout(), EndSynchronizedUpdate, LeaveAlternateScreen, cursor::Show);
        let _ = terminal::disable_raw_mode();
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        Self::restore();
    }
}

fn run(args: Args) -> Result<()> {
    let _screen = Screen::enter()?;
    let mut writer = FrameWriter::default();
    let mut frame = Buffer::default();
    let mut app = App::new(args.opts, Instant::now());

    let (tx, keys) = channel();
    std::thread::spawn(move || {
        while let Ok(e) = event::read() {
            if tx.send(e).is_err() {
                break;
            }
        }
    });

    let period = Duration::from_secs_f64(1.0 / args.fps as f64);
    let mut pace = Pace::new(period);
    while !app.should_quit() {
        let begin = Instant::now();
        for e in keys.try_iter() {
            if let Event::Key(k) = e
                && k.kind != KeyEventKind::Release {
                    app.on_key(k, begin);
                }
        }
        app.update(begin);

        // Asking every frame picks up a resize without waiting for its event.
        let (cols, rows) = terminal::size()?;
        frame.resize(Rect::new(0, 0, cols, rows));
        frame.reset();
        app.draw(&mut frame, begin);
        writer.write(&mut frame, &mut stdout().lock())?;

        app.compositor.tolerance = pace.measure(begin.elapsed());
        // Standby moves slowly: a third of the frames look the same and save power.
        pace.wait(begin, if app.is_idle() { 3 } else { 1 });
    }
    Ok(())
}

/// Keeps a steady frame rate. When the terminal cannot keep up, it first sends
/// coarser colour changes, then halves the rate.
struct Pace {
    period: Duration,
    cost: f32,
    tolerance: f32,
    skip: u32,
    next: Instant,
}

impl Pace {
    fn new(period: Duration) -> Self {
        Self { period, cost: 0.0, tolerance: 3.0, skip: 1, next: Instant::now() }
    }

    fn measure(&mut self, spent: Duration) -> u8 {
        self.cost += (spent.as_secs_f32() / self.period.as_secs_f32() - self.cost) * 0.05;
        if self.cost > 0.85 {
            self.tolerance = (self.tolerance + 0.1).min(10.0);
        } else if self.cost < 0.55 {
            self.tolerance = (self.tolerance - 0.02).max(3.0);
        }
        if self.tolerance >= 10.0 && self.cost > 1.1 {
            self.skip = 2;
        } else if self.cost < 0.6 {
            self.skip = 1;
        }
        self.tolerance as u8
    }

    fn wait(&mut self, begin: Instant, slow: u32) {
        self.next += self.period * self.skip.max(slow);
        let now = Instant::now();
        if self.next > now {
            std::thread::sleep(self.next - now);
        } else {
            // Running late: start afresh instead of rushing frames to catch up.
            self.next = now.max(begin);
        }
    }
}

fn doctor() -> Result<()> {
    println!("beatscope {} on {}\n", env!("CARGO_PKG_VERSION"), std::env::consts::OS);

    println!("Media sessions");
    let sessions = media_detector::list_sessions();
    if sessions.is_empty() {
        println!("  none found (start playing something and run this again)");
    }
    for s in &sessions {
        let c = metadata_cleaner::clean(&s.title, &s.artist, s.trusted);
        println!("  {} [{:?}]", s.source, s.status);
        println!("    reported  {:?} by {:?}", s.title, s.artist);
        println!("    cleaned   {:?} by {:?}", c.title, c.artist);
        let time = |t: Option<f64>| t.map_or("unknown".into(), |t| format!("{t:.1}s"));
        println!("    position  {} of {}{}", time(s.position), time(s.duration), if s.inferred { " (from window title)" } else { "" });
    }

    println!("\nAudio capture");
    let audio = AudioLoopback::spawn();
    std::thread::sleep(Duration::from_millis(3000));
    match audio.status() {
        Ok(device) => {
            let f = audio.frame(Instant::now());
            println!("  listening to {device}");
            let (ms, measured) = Delays::open().of(&device);
            println!("  heard {ms} ms later ({})", if measured { "set by you" } else if ms > 0 { "usual for wireless; run --calibrate" } else { "wired" });
            if f.silence < 1.0 {
                println!("  sound detected, {} onsets in 3 s", f.onsets.iter().sum::<u64>());
            } else {
                println!("  no sound right now");
            }
        }
        Err(e) => println!("  FAILED: {e}"),
    }

    println!("\nLookups");
    for (name, url) in [("LRCLIB", "https://lrclib.net/api/search?q=hello"), ("iTunes", "https://itunes.apple.com/search?term=hello&entity=song&limit=1")] {
        match net::get_json::<serde_json::Value>(url, &[]) {
            Ok(_) => println!("  {name}: ok"),
            Err(e) => println!("  {name}: FAILED: {e:#}"),
        }
    }
    println!("  AudD fingerprinting: {}", if identify::token().is_some() { "token set" } else { "off (AUDD_API_TOKEN not set)" });
    match Cache::open().dir() {
        Some(d) => println!("  cache: {}", d.display()),
        None => println!("  cache: unavailable, lookups will repeat"),
    }
    Ok(())
}
