mod config;
mod fetch;
mod serve;

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use vision_cactus::{paths, CactusBackend};
use vision_core::{Backend, CoreError, DescribeOptions, Frame, MaskFormat, VisionResult};

use config::Config;

#[derive(Parser)]
#[command(name = "aivision", version, about = "Local vision with Cactus Mirage")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Describe a single image file.
    Describe {
        image: PathBuf,
        /// Print the full JSON result.
        #[arg(long)]
        json: bool,
        /// Config file path.
        #[arg(long)]
        config: Option<PathBuf>,
        /// Force a language (en, de, fr, es, it, nl, pl).
        #[arg(long)]
        language: Option<String>,
        /// JSON file with form fields.
        #[arg(long)]
        form: Option<PathBuf>,
    },
    /// Show which artifacts and engine the CLI finds.
    Doctor,
    /// Download mirage.cact and libcactus.dll into the cache.
    FetchModel,
    /// Run the model over a source spec (file:..., folder:...).
    Watch {
        /// Source spec, e.g. folder:C:/images or file:photo.jpg.
        #[arg(long)]
        source: String,
        /// Print compact JSON per frame.
        #[arg(long)]
        json: bool,
        /// Config file path.
        #[arg(long)]
        config: Option<PathBuf>,
        /// Stop after N frames.
        #[arg(long)]
        limit: Option<usize>,
    },
    /// Serve a local HTTP API (POST /describe, GET /health).
    Serve {
        #[arg(long, default_value_t = 7070)]
        port: u16,
        #[arg(long)]
        config: Option<PathBuf>,
    },
    /// Open a photo in the desktop viewer with boxes, masks and text overlays.
    Ui {
        image: PathBuf,
        #[arg(long)]
        config: Option<PathBuf>,
        #[arg(long)]
        language: Option<String>,
        #[arg(long)]
        form: Option<PathBuf>,
    },
}

fn main() {
    let cli = Cli::parse();
    let outcome = match cli.command {
        Command::Describe {
            image,
            json,
            config,
            language,
            form,
        } => run_describe(image, json, config, language, form).map_err(|e| (2, e)),
        Command::Doctor => run_doctor().map_err(|e| (1, e)),
        Command::FetchModel => fetch::run().map_err(|e| (1, e)),
        Command::Watch { source, json, config, limit } => {
            run_watch(source, json, config, limit).map_err(|e| (1, e))
        }
        Command::Serve { port, config } => run_serve(port, config).map_err(|e| (1, e)),
        Command::Ui {
            image,
            config,
            language,
            form,
        } => run_ui(image, config, language, form).map_err(|e| (1, e)),
    };
    if let Err((code, err)) = outcome {
        eprintln!("error: {err}");
        std::process::exit(code);
    }
}

fn resolve_dll(cfg: &Config) -> Result<PathBuf, CoreError> {
    if !cfg.backend.dll.is_empty() {
        let p = PathBuf::from(&cfg.backend.dll);
        if p.is_file() {
            return Ok(p);
        }
        return Err(CoreError::Backend(format!(
            "configured dll not found: {}",
            p.display()
        )));
    }
    paths::find_dll()
}

fn resolve_weights(cfg: &Config) -> PathBuf {
    if cfg.backend.weights.is_empty() {
        paths::default_weights()
    } else {
        PathBuf::from(&cfg.backend.weights)
    }
}

pub(crate) fn build_options(
    cfg: &Config,
    language: Option<&str>,
    form: Option<serde_json::Value>,
) -> DescribeOptions {
    let i = &cfg.inference;
    let mask_format = match i.mask_format.to_ascii_lowercase().as_str() {
        "largest" => MaskFormat::Largest,
        "merged" => MaskFormat::Merged,
        "bitmap" => MaskFormat::Bitmap,
        _ => MaskFormat::Polygons,
    };
    let lang = language.map(|s| s.to_string()).or_else(|| i.language.clone());
    let language = match lang.as_deref() {
        None | Some("") | Some("auto") => None,
        Some(l) => Some(l.to_string()),
    };
    DescribeOptions {
        sections: i.sections.clone(),
        fields: i.fields.clone(),
        mask_format,
        language,
        keywords: Vec::new(),
        conf: Some(i.conf),
        text_conf: Some(i.text_conf),
        max_objects: None,
        max_text_lines: None,
        max_tokens: None,
        form,
    }
}

fn run_describe(
    image: PathBuf,
    json: bool,
    config_path: Option<PathBuf>,
    language: Option<String>,
    form: Option<PathBuf>,
) -> Result<(), CoreError> {
    let cfg = Config::load(config_path.as_deref())?;
    let dll = resolve_dll(&cfg)?;
    let weights = resolve_weights(&cfg);
    paths::ensure_weights(&weights)?;
    let backend = CactusBackend::load(&weights, &dll, None)?;

    let img = image::open(&image)
        .map_err(|e| CoreError::Image(format!("{}: {e}", image.display())))?
        .to_rgb8();
    let (w, h) = (img.width(), img.height());
    let frame = Frame::new(w, h, img.into_raw())?;

    let form_value = match form {
        Some(p) => {
            let text = std::fs::read_to_string(&p)?;
            Some(
                serde_json::from_str(&text)
                    .map_err(|e| CoreError::Config(format!("{}: {e}", p.display())))?,
            )
        }
        None => None,
    };

    let opts = build_options(&cfg, language.as_deref(), form_value);
    let started = std::time::Instant::now();
    let result = backend.describe(&frame, &opts)?;
    let elapsed = started.elapsed();

    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&result).map_err(|e| CoreError::Other(e.to_string()))?
        );
    } else {
        print_summary(&result, elapsed, w, h);
    }
    Ok(())
}

fn run_watch(
    source: String,
    json: bool,
    config_path: Option<PathBuf>,
    limit: Option<usize>,
) -> Result<(), CoreError> {
    let cfg = Config::load(config_path.as_deref())?;
    let dll = resolve_dll(&cfg)?;
    let weights = resolve_weights(&cfg);
    paths::ensure_weights(&weights)?;
    let backend = CactusBackend::load(&weights, &dll, None)?;

    let mut src = vision_sources::open(&source)?;
    let info = src.info();
    eprintln!("source: {} ({})", info.name, info.kind);
    let opts = build_options(&cfg, None, None);

    let mut count = 0usize;
    loop {
        if let Some(l) = limit {
            if count >= l {
                break;
            }
        }
        let frame = match src.next_frame() {
            Ok(f) => f,
            Err(e) => {
                eprintln!("source ended: {e}");
                break;
            }
        };
        let started = std::time::Instant::now();
        let result = backend.describe(&frame, &opts)?;
        count += 1;
        if json {
            println!(
                "{}",
                serde_json::to_string(&result).map_err(|e| CoreError::Other(e.to_string()))?
            );
        } else {
            println!("--- frame {count} ---");
            print_summary(&result, started.elapsed(), frame.width, frame.height);
        }
    }
    Ok(())
}

fn run_serve(port: u16, config_path: Option<PathBuf>) -> Result<(), CoreError> {
    let cfg = Config::load(config_path.as_deref())?;
    let dll = resolve_dll(&cfg)?;
    let weights = resolve_weights(&cfg);
    paths::ensure_weights(&weights)?;
    let backend = CactusBackend::load(&weights, &dll, None)?;
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| CoreError::Other(e.to_string()))?;
    rt.block_on(serve::run(port, cfg, backend))
}

fn run_ui(
    image: PathBuf,
    config_path: Option<PathBuf>,
    language: Option<String>,
    form: Option<PathBuf>,
) -> Result<(), CoreError> {
    let cfg = Config::load(config_path.as_deref())?;
    let dll = resolve_dll(&cfg)?;
    let weights = resolve_weights(&cfg);
    paths::ensure_weights(&weights)?;
    let backend = std::sync::Arc::new(CactusBackend::load(&weights, &dll, None)?);
    let frame = vision_sources::load_image_frame(&image)?;
    let form_value = match form {
        Some(p) => {
            let text = std::fs::read_to_string(&p)?;
            Some(
                serde_json::from_str(&text)
                    .map_err(|e| CoreError::Config(format!("{}: {e}", p.display())))?,
            )
        }
        None => None,
    };
    let opts = build_options(&cfg, language.as_deref(), form_value);
    let started = std::time::Instant::now();
    let initial = backend
        .describe(&frame, &opts)
        .map(|r| (r, started.elapsed().as_secs_f64() * 1000.0))
        .map_err(|e| e.to_string());
    vision_ui::run(
        image.display().to_string(),
        frame,
        backend,
        opts,
        initial,
    )
    .map_err(CoreError::Other)
}

fn run_doctor() -> Result<(), CoreError> {
    let cfg = Config::load(None).unwrap_or_default();
    match resolve_dll(&cfg) {
        Ok(p) => {
            println!("dll: {}", p.display());
            match vision_cactus::ffi::Engine::new(&p) {
                Ok(_) => println!("dll load: ok"),
                Err(e) => println!("dll load: FAILED ({e})"),
            }
        }
        Err(e) => println!("dll: missing ({e})"),
    }
    let weights = resolve_weights(&cfg);
    if weights.is_file() {
        println!("weights: {}", weights.display());
    } else {
        println!("weights: {} (missing)", weights.display());
    }
    Ok(())
}

fn print_summary(r: &VisionResult, elapsed: std::time::Duration, w: u32, h: u32) {
    println!(
        "frame {w}x{h}  inference {:.0} ms",
        elapsed.as_secs_f64() * 1000.0
    );
    if let Some(scene) = &r.scene {
        println!("scene: {scene}");
    }
    println!("objects: {}", r.objects.len());
    for o in &r.objects {
        let bb = o
            .bbox
            .map(|b| format!("[{},{},{},{}]", b.x1, b.y1, b.x2, b.y2))
            .unwrap_or_default();
        println!("  #{} {:<14} score {:.2} {}", o.id, o.name, o.score, bb);
    }
    if !r.text.is_empty() {
        println!("text:");
        for t in &r.text {
            println!("  {:?} score {:.2}", t.text, t.score);
        }
    }
    if let Some(reasoning) = &r.reasoning {
        println!("reasoning: {reasoning}");
    }
}
