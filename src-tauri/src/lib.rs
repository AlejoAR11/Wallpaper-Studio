use image::{DynamicImage, GenericImageView, ImageFormat, Rgba, RgbaImage, imageops};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, process::Command, time::Duration};
#[cfg(target_os = "windows")] use std::os::windows::process::CommandExt;
#[cfg(target_os = "windows")] const CREATE_NO_WINDOW: u32 = 0x08000000;
use tauri::Manager;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProcessRequest {
    source_path: String,
    target_width: u32,
    target_height: u32,
    mode: String,
    fill_mode: String,
    custom_color: Option<String>,
    blur_amount: Option<f32>,
    #[serde(default)]
    preserve_blur_aspect: bool,
    sharpen_amount: Option<f32>,
    enhancement_mode: Option<String>,
    ai_model: Option<String>,
    gpu_device: Option<String>,
    vector_preset: Option<String>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct HistoryItem {
    source_path: String,
    output_path: String,
    width: u32,
    height: u32,
    mode: String,
    created_at: String,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProcessResult {
    output_path: String,
    width: u32,
    height: u32,
    dominant_color: String,
    source_width: u32,
    source_height: u32,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DownloadResult {
    path: String,
    width: u32,
    height: u32,
    source_url: String,
    upgraded_resolution: bool,
}

fn parse_color(value: &str) -> Rgba<u8> {
    let hex = value.trim_start_matches('#');
    if hex.len() == 6 {
        if let Ok(n) = u32::from_str_radix(hex, 16) {
            return Rgba([(n >> 16) as u8, (n >> 8) as u8, n as u8, 255]);
        }
    }
    Rgba([18, 18, 22, 255])
}
fn dominant_color(image: &DynamicImage) -> Rgba<u8> {
    let small = image.thumbnail(128, 128).to_rgb8();
    let mut bins = std::collections::HashMap::<(u8, u8, u8), u32>::new();
    for p in small.pixels() {
        let key = ((p[0] / 16) * 16, (p[1] / 16) * 16, (p[2] / 16) * 16);
        *bins.entry(key).or_default() += 1;
    }
    let (r, g, b) = bins
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map(|(color, _)| color)
        .unwrap_or((24, 24, 28));
    Rgba([
        r.saturating_add(8),
        g.saturating_add(8),
        b.saturating_add(8),
        255,
    ])
}

fn validate_remote_url(raw: &str) -> Result<reqwest::Url, String> {
    let url = reqwest::Url::parse(raw.trim()).map_err(|_| "El enlace no es vÃ¡lido.".to_string())?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("Solo se admiten enlaces HTTP o HTTPS.".into());
    }
    let host = url.host_str().unwrap_or("").to_lowercase();
    let allowed = host == "pinterest.com"
        || host.ends_with(".pinterest.com")
        || host == "pin.it"
        || host.ends_with(".pin.it")
        || host == "pinimg.com"
        || host.ends_with(".pinimg.com");
    if !allowed {
        return Err(
            "Por ahora se admiten enlaces de Pinterest y sus imÃ¡genes CDN (pinimg).".into(),
        );
    }
    Ok(url)
}

#[tauri::command]
async fn import_image_from_url(
    app: tauri::AppHandle,
    url: String,
) -> Result<DownloadResult, String> {
    tauri::async_runtime::spawn_blocking(move || import_image_from_url_inner(app, url))
        .await
        .map_err(|e| format!("FallÃ³ la tarea de importaciÃ³n: {e}"))?
}

fn import_image_from_url_inner(
    app: tauri::AppHandle,
    url: String,
) -> Result<DownloadResult, String> {
    let parsed = validate_remote_url(&url)?;
    let client = reqwest::blocking::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/124.0 Safari/537.36")
        .timeout(Duration::from_secs(25))
        .redirect(reqwest::redirect::Policy::limited(8))
        .build().map_err(|e| format!("No se pudo iniciar la descarga: {e}"))?;

    let mut image_candidates: Vec<(u64, String)> = Vec::new();
    let mut page_url = parsed.to_string();
    if parsed
        .host_str()
        .unwrap_or("")
        .to_lowercase()
        .contains("pinimg.com")
    {
        image_candidates.push((0, page_url.clone()));
    } else {
        let response = client
            .get(parsed)
            .send()
            .map_err(|e| format!("No se pudo abrir el enlace de Pinterest: {e}"))?;
        if !response.status().is_success() {
            return Err(format!(
                "Pinterest respondiÃ³ con HTTP {}. Puede requerir iniciar sesiÃ³n.",
                response.status()
            ));
        }
        page_url = response.url().to_string();
        let html = response
            .text()
            .map_err(|e| format!("No se pudo leer la pÃ¡gina: {e}"))?;
        let attr = regex::Regex::new(r#"(?is)<meta[^>]+(?:property|name)=["'](?:og:image|twitter:image)["'][^>]+content=["']([^"']+)["']"#).unwrap();
        let attr_reverse = regex::Regex::new(r#"(?is)<meta[^>]+content=["']([^"']+)["'][^>]+(?:property|name)=["'](?:og:image|twitter:image)["']"#).unwrap();
        for cap in attr
            .captures_iter(&html)
            .chain(attr_reverse.captures_iter(&html))
        {
            if let Some(m) = cap.get(1) {
                image_candidates.push((10_000, m.as_str().replace("&amp;", "&")));
            }
        }
        let pinimg = regex::Regex::new(
            r#"https?://i\.pinimg\.com/(?:\d+x\d+|originals)/[^"'\\\s<>?]+(?:\?[^"'\\\s<>]*)?"#,
        )
        .unwrap();
        for m in pinimg.find_iter(&html) {
            let candidate = m.as_str().replace("\\u002F", "/").replace("\\u0026", "&");
            let score = if candidate.contains("/originals/") {
                20_000
            } else {
                100
            };
            image_candidates.push((score, candidate));
        }
        if image_candidates.is_empty() {
            return Err("No se encontrÃ³ una imagen pÃºblica en ese pin. Puede ser privado, requerir inicio de sesiÃ³n o bloquear la extracciÃ³n.".into());
        }
    }

    image_candidates.sort_by(|a, b| b.0.cmp(&a.0));
    let mut tried = std::collections::HashSet::new();
    let mut chosen: Option<(Vec<u8>, String, bool)> = None;
    for (_, candidate) in image_candidates.iter().take(12) {
        let mut variants = vec![candidate.clone()];
        if candidate.contains("i.pinimg.com/") && !candidate.contains("/originals/") {
            if let Some(pos) = candidate.find("i.pinimg.com/") {
                let tail = &candidate[pos + "i.pinimg.com/".len()..];
                if let Some(slash) = tail.find('/') {
                    variants.insert(
                        0,
                        format!(
                            "{}i.pinimg.com/originals/{}",
                            &candidate[..pos],
                            &tail[slash + 1..]
                        ),
                    );
                }
            }
        }
        for variant in variants {
            if !tried.insert(variant.clone()) {
                continue;
            }
            let Ok(response) = client.get(&variant).send() else {
                continue;
            };
            if !response.status().is_success() {
                continue;
            }
            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_lowercase();
            if !content_type.starts_with("image/") {
                continue;
            }
            let Ok(bytes) = response.bytes() else {
                continue;
            };
            if bytes.len() > 40 * 1024 * 1024 || bytes.len() < 512 {
                continue;
            }
            if image::load_from_memory(&bytes).is_ok() {
                let upgraded =
                    variant.contains("/originals/") && !candidate.contains("/originals/");
                chosen = Some((bytes.to_vec(), variant, upgraded));
                break;
            }
        }
        if chosen.is_some() {
            break;
        }
    }
    let (bytes, source_url, upgraded_resolution) = chosen
        .ok_or_else(|| "No se pudo descargar una imagen vÃ¡lida desde ese enlace.".to_string())?;
    let decoded = image::load_from_memory(&bytes)
        .map_err(|e| format!("Formato de imagen no compatible: {e}"))?;
    let (width, height) = decoded.dimensions();
    let folder = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("imports");
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let path = folder.join(format!(
        "pinterest-{}x{}-{}.png",
        width,
        height,
        chrono_stamp()
    ));
    decoded
        .save_with_format(&path, ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    let _ = page_url;
    Ok(DownloadResult {
        path: path.to_string_lossy().to_string(),
        width,
        height,
        source_url,
        upgraded_resolution,
    })
}

#[tauri::command]
async fn process_image(
    app: tauri::AppHandle,
    request: ProcessRequest,
) -> Result<ProcessResult, String> {
    tauri::async_runtime::spawn_blocking(move || process_image_inner(app, request))
        .await
        .map_err(|e| format!("FallÃ³ la tarea de procesamiento: {e}"))?
}

fn bundled_bin_dir(app: &tauri::AppHandle) -> PathBuf {
    if let Ok(resource_dir) = app.path().resource_dir() {
        let bundled = resource_dir.join("resources").join("bin");
        if bundled.join("realesrgan-ncnn-vulkan.exe").exists() {
            return bundled;
        }
        let project_relative = resource_dir.join("src-tauri").join("resources").join("bin");
        if project_relative.join("realesrgan-ncnn-vulkan.exe").exists() {
            return project_relative;
        }
        let flat = resource_dir.join("bin");
        if flat.join("realesrgan-ncnn-vulkan.exe").exists() {
            return flat;
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("resources")
        .join("bin")
}

fn run_ai_upscale(
    app: &tauri::AppHandle,
    source_path: &str,
    model: &str,
    gpu_device: Option<&str>,
) -> Result<PathBuf, String> {
    let bin_dir = bundled_bin_dir(app);
    let executable = bin_dir.join("realesrgan-ncnn-vulkan.exe");
    // NCNN on Windows mishandles an absolute -m path when the working directory is set.
    // Pass a relative model directory from bin_dir instead.
    let model_dir = PathBuf::from("models");
    if !executable.exists() {
        return Err("No se encontrÃ³ el motor Real-ESRGAN incluido con Wallpaper Studio.".into());
    }
    let allowed_model = match model {
        "anime" => "realesr-animevideov3",
        _ => "realesrgan-x4plus",
    };
    let app_data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let temp_dir = app_data.join("ai-temp");
    fs::create_dir_all(&temp_dir).map_err(|e| e.to_string())?;
    let input_path = temp_dir.join(format!("ai-input-{}.png", chrono_stamp()));
    let output_path = temp_dir.join(format!("ai-upscaled-{}.png", chrono_stamp()));
    let input = image::open(source_path)
        .map_err(|e| format!("No se pudo preparar la imagen para IA: {e}"))?;
    input
        .save(&input_path)
        .map_err(|e| format!("No se pudo crear la entrada temporal: {e}"))?;
    let run_engine = |gpu: Option<&str>| {
        let mut command = Command::new(&executable);
        command.current_dir(&bin_dir)
            .creation_flags(CREATE_NO_WINDOW)
            .arg("-i").arg(&input_path)
            .arg("-o").arg(&output_path)
            .arg("-n").arg(allowed_model)
            .arg("-m").arg(&model_dir)
            .arg("-t").arg("128");
        // This bundled NCNN build accepts Vulkan device indexes, not -g -1.
        if let Some(device) = gpu { command.arg("-g").arg(device); }
        command.arg("-f").arg("png").output()
    };
    let selected = gpu_device.unwrap_or("0");
    let attempts: Vec<(&str, Option<&str>)> = match selected {
        "1" => vec![("GPU 1 (Intel)", Some("1"))],
        "auto" => vec![("selecciÃ³n automÃ¡tica", None)],
        _ => vec![("GPU 0 (NVIDIA)", Some("0"))],
    };
    let mut diagnostics = Vec::new();
    let mut successful_output = false;
    for (label, device) in attempts {
        let _ = fs::remove_file(&output_path);
        match run_engine(device) {
            Ok(result) if result.status.success() && output_path.exists() => {
                successful_output = true;
                break;
            }
            Ok(result) => {
                diagnostics.push(format!(
                    "{label}: cÃ³digo {:?}; {} {}",
                    result.status.code(),
                    String::from_utf8_lossy(&result.stderr).trim(),
                    String::from_utf8_lossy(&result.stdout).trim()
                ));
            }
            Err(error) => diagnostics.push(format!("{label}: {error}")),
        }
    }
    let _ = fs::remove_file(&input_path);
    if !successful_output {
        let _ = fs::remove_file(&output_path);
        return Err(format!(
            "Real-ESRGAN no pudo iniciar el procesamiento con los dispositivos Vulkan disponibles. Se probaron NVIDIA, Intel y selecciÃ³n automÃ¡tica. Detalles: {}",
            diagnostics.join(" | ")
        ));
    }
    Ok(output_path)
}

fn process_image_inner(app: tauri::AppHandle, request: ProcessRequest) -> Result<ProcessResult, String> {
    if request.target_width == 0 || request.target_height == 0 || request.target_width > 16384 || request.target_height > 16384 {
        return Err("La resoluciâ”œâ”‚n de salida no es vâ”œÃ­lida.".into());
    }
    let source = image::open(&request.source_path).map_err(|e| format!("No se pudo abrir la imagen: {e}"))?;
    let (sw, sh) = source.dimensions();
    let dominant = dominant_color(&source);
    let color_hex = format!("#{:02X}{:02X}{:02X}", dominant[0], dominant[1], dominant[2]);
    let width = request.target_width;
    let height = request.target_height;
    let sharpen = request.sharpen_amount.unwrap_or(35.0).clamp(0.0, 100.0);
    let enhance = |image: RgbaImage, enlarged: bool| -> RgbaImage {
        if sharpen <= 0.0 || !enlarged { return image; }
        let sigma = 0.35 + (sharpen / 100.0) * 1.45;
        imageops::unsharpen(&image, sigma, 2)
    };
    let output = if request.enhancement_mode.as_deref() == Some("ai") {
        let model = request.ai_model.as_deref().unwrap_or("photo");
        let upscaled = run_ai_upscale(&app, &request.source_path, model, request.gpu_device.as_deref())?;
        let ai_image = image::open(&upscaled).map_err(|e| format!("Real-ESRGAN generÃ³ un archivo ilegible: {e}"))?;
        let resized = match request.mode.as_str() {
            "stretch" => ai_image.resize_exact(width, height, imageops::FilterType::Lanczos3).to_rgba8(),
            "blur" => {
                let scale = (width as f64 / sw as f64).max(height as f64 / sh as f64);
                let bg_w = ((sw as f64 * scale).ceil() as u32).max(width);
                let bg_h = ((sh as f64 * scale).ceil() as u32).max(height);
                let reduction = (1200.0_f64 / bg_w.max(bg_h) as f64).min(1.0);
                let work_w = ((bg_w as f64 * reduction).ceil() as u32).max(1);
                let work_h = ((bg_h as f64 * reduction).ceil() as u32).max(1);
                let work_target_w = ((width as f64 * reduction).ceil() as u32).max(1);
                let work_target_h = ((height as f64 * reduction).ceil() as u32).max(1);
                let bg = source.resize_exact(work_w, work_h, imageops::FilterType::Triangle).to_rgba8();
                let cropped = imageops::crop_imm(&bg, (work_w-work_target_w)/2, (work_h-work_target_h)/2, work_target_w, work_target_h).to_image();
                let blur_radius = (request.blur_amount.unwrap_or(24.0).clamp(1.0, 80.0) as f64 * reduction).max(0.5) as f32;
                let blurred_small = imageops::blur(&cropped, blur_radius);
                let mut canvas = imageops::resize(&blurred_small, width, height, imageops::FilterType::Triangle);
                let fg = if request.preserve_blur_aspect {
                    ai_image.resize(width, height, imageops::FilterType::Lanczos3).to_rgba8()
                } else {
                    ai_image.resize_to_fill(width, height, imageops::FilterType::Lanczos3).to_rgba8()
                };
                let fg = enhance(fg, width > sw || height > sh);
                imageops::overlay(&mut canvas, &fg, ((width-fg.width())/2) as i64, ((height-fg.height())/2) as i64);
                canvas
            }
            _ => {
                let fill = match request.fill_mode.as_str() {
                    "dominant" => dominant,
                    "custom" => parse_color(request.custom_color.as_deref().unwrap_or("#18181B")),
                    _ => Rgba([0,0,0,255]),
                };
                let fitted = ai_image.resize(width, height, imageops::FilterType::Lanczos3).to_rgba8();
                let fitted = enhance(fitted, width > sw || height > sh);
                let mut canvas = RgbaImage::from_pixel(width, height, fill);
                imageops::overlay(&mut canvas, &fitted, ((width-fitted.width())/2) as i64, ((height-fitted.height())/2) as i64);
                canvas
            }
        };
        let _ = fs::remove_file(upscaled);
        resized
    } else {
        match request.mode.as_str() {
        "stretch" => {
            let enlarged = width > sw || height > sh;
            let resized = source.resize_exact(width, height, imageops::FilterType::Lanczos3).to_rgba8();
            enhance(resized, enlarged)
        }
        "blur" => {
            // Blur at a reduced working resolution, then upscale. This avoids applying
            // a costly Gaussian blur to every pixel of a 4K/5K canvas.
            let scale = (width as f64 / sw as f64).max(height as f64 / sh as f64);
            let bg_w = ((sw as f64 * scale).ceil() as u32).max(width);
            let bg_h = ((sh as f64 * scale).ceil() as u32).max(height);
            let reduction = (1200.0_f64 / bg_w.max(bg_h) as f64).min(1.0);
            let work_w = ((bg_w as f64 * reduction).ceil() as u32).max(1);
            let work_h = ((bg_h as f64 * reduction).ceil() as u32).max(1);
            let work_target_w = ((width as f64 * reduction).ceil() as u32).max(1);
            let work_target_h = ((height as f64 * reduction).ceil() as u32).max(1);
            let bg = source.resize_exact(work_w, work_h, imageops::FilterType::Triangle).to_rgba8();
            let cropped = imageops::crop_imm(&bg, (work_w-work_target_w)/2, (work_h-work_target_h)/2, work_target_w, work_target_h).to_image();
            let blur_radius = (request.blur_amount.unwrap_or(24.0).clamp(1.0, 80.0) as f64 * reduction).max(0.5) as f32;
            let blurred_small = imageops::blur(&cropped, blur_radius);
            let mut canvas = imageops::resize(&blurred_small, width, height, imageops::FilterType::Triangle);
            let fg = if request.preserve_blur_aspect { source.resize(width, height, imageops::FilterType::Lanczos3).to_rgba8() } else { source.resize_to_fill(width, height, imageops::FilterType::Lanczos3).to_rgba8() };
            let fg = enhance(fg, width > sw || height > sh);
            imageops::overlay(&mut canvas, &fg, ((width-fg.width())/2) as i64, ((height-fg.height())/2) as i64);
            canvas
        }
        _ => {
            let fill = match request.fill_mode.as_str() {
                "dominant" => dominant,
                "custom" => parse_color(request.custom_color.as_deref().unwrap_or("#18181B")),
                _ => Rgba([0,0,0,255]),
            };
            let fitted = source.resize(width, height, imageops::FilterType::Lanczos3).to_rgba8();
            let fitted = enhance(fitted, width > sw || height > sh);
            let mut canvas = RgbaImage::from_pixel(width,height,fill);
            imageops::overlay(&mut canvas,&fitted,((width-fitted.width())/2) as i64,((height-fitted.height())/2) as i64);
            canvas
        }
        }
    };
    let out_dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("exports");
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let stamp = chrono_stamp();
    let output_path = out_dir.join(format!("wallpaper-{}x{}-{}.png",width,height,stamp));
    output.save_with_format(&output_path,ImageFormat::Png).map_err(|e|e.to_string())?;
    let item = HistoryItem { source_path:request.source_path.clone(),output_path:output_path.to_string_lossy().to_string(),width,height,mode:request.mode.clone(),created_at:stamp };
    let _ = append_history(&app,item);
    Ok(ProcessResult { output_path:output_path.to_string_lossy().to_string(),width,height,dominant_color:color_hex,source_width:sw,source_height:sh })
}
fn chrono_stamp()->String {
    use std::time::{SystemTime,UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs().to_string()
}
fn history_path(app:&tauri::AppHandle)->Result<PathBuf,String>{Ok(app.path().app_data_dir().map_err(|e|e.to_string())?.join("history.json"))}
fn append_history(app:&tauri::AppHandle,item:HistoryItem)->Result<(),String>{
    let path=history_path(app)?;
    if let Some(parent)=path.parent(){fs::create_dir_all(parent).map_err(|e|e.to_string())?;}
    let mut items=if path.exists(){serde_json::from_slice::<Vec<HistoryItem>>(&fs::read(&path).map_err(|e|e.to_string())?).unwrap_or_default()}else{vec![]};
    items.insert(0,item);items.truncate(40);
    fs::write(path,serde_json::to_vec_pretty(&items).map_err(|e|e.to_string())?).map_err(|e|e.to_string())
}


#[tauri::command]
fn import_clipboard_image(app: tauri::AppHandle, data_url: String) -> Result<DownloadResult, String> {
    use base64::Engine;
    let (_, encoded) = data_url.split_once(',').ok_or("El contenido del portapapeles no es una imagen v?lida.")?;
    if encoded.len() > 80 * 1024 * 1024 { return Err("La imagen del portapapeles supera el l?mite permitido.".into()); }
    let bytes = base64::engine::general_purpose::STANDARD.decode(encoded)
        .map_err(|e| format!("No se pudo decodificar la imagen del portapapeles: {e}"))?;
    let decoded = image::load_from_memory(&bytes)
        .map_err(|e| format!("Formato de imagen del portapapeles no compatible: {e}"))?;
    let (width, height) = decoded.dimensions();
    let folder = app.path().app_data_dir().map_err(|e| e.to_string())?.join("imports");
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let path = folder.join(format!("clipboard-{}x{}-{}.png", width, height, chrono_stamp()));
    decoded.save_with_format(&path, ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(DownloadResult { path: path.to_string_lossy().to_string(), width, height, source_url: "clipboard".into(), upgraded_resolution: false })
}

#[tauri::command]
fn get_image_dimensions(path: String) -> Result<serde_json::Value, String> {
    let image = image::open(&path).map_err(|e| format!("No se pudo leer la imagen: {e}"))?;
    let (width, height) = image.dimensions();
    Ok(serde_json::json!({"width": width, "height": height}))
}

#[tauri::command]
fn get_history(app:tauri::AppHandle)->Result<Vec<HistoryItem>,String>{
    let path=history_path(&app)?;if !path.exists(){return Ok(vec![]);}
    Ok(serde_json::from_slice(&fs::read(path).map_err(|e|e.to_string())?).unwrap_or_default())
}
#[tauri::command]
fn set_wallpaper(path:String)->Result<(),String>{
    #[cfg(target_os="windows")]{
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW,SPIF_SENDCHANGE,SPIF_UPDATEINIFILE,SPI_SETDESKWALLPAPER};
        let wide:Vec<u16>=std::ffi::OsStr::new(&path).encode_wide().chain(Some(0)).collect();
        let result=unsafe{SystemParametersInfoW(SPI_SETDESKWALLPAPER,0,wide.as_ptr() as *mut _,SPIF_UPDATEINIFILE|SPIF_SENDCHANGE)};
        if result==0{return Err("Windows no pudo establecer el fondo de escritorio.".into());}Ok(())
    }
    #[cfg(not(target_os="windows"))]{let _=path;Err("La aplicaciâ”œâ”‚n actualmente solo admite Windows.".into())}
}
#[tauri::command]
fn clear_history(app: tauri::AppHandle) -> Result<(), String> {
    let path = history_path(&app)?;
    if path.exists() {
        fs::write(path, b"[]").map_err(|e| format!("No se pudo limpiar el historial: {e}"))?;
    }
    Ok(())
}

#[cfg_attr(mobile,tauri::mobile_entry_point)]
pub fn run(){
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            #[cfg(target_os = "windows")]
            if let Some(window) = app.get_webview_window("main") {
                if let Err(error) = window_vibrancy::apply_acrylic(&window, Some((18, 22, 32, 158))) {
                    eprintln!("No se pudo activar el fondo Acrylic: {error}");
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![process_image,get_history,set_wallpaper,import_image_from_url,import_clipboard_image,get_image_dimensions,clear_history])
        .run(tauri::generate_context!()).expect("error while running tauri application");
}
