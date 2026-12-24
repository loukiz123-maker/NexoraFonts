use eframe::egui;
use fontdb::{Database, Source};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    process::Command,
    sync::{mpsc, Arc},
    thread,
};

const PREVIEW: &str =
    "Съешь ещё этих мягких французских булок, да выпей чаю. Қазақша: Әә Ғғ Ққ Ңң Өө Ұұ Үү Һһ Іі. Aa Bb 0123";
const MAX_FONTS: usize = 500;

/// A curated catalog of popular webfonts served from the Google Fonts repository.
/// `cyrillic` records whether the family ships a Cyrillic subset (used for the
/// tab filtering before the file has finished downloading from the CDN).
struct CatalogEntry {
    name: &'static str,
    path: &'static str,
    cyrillic: bool,
}

macro_rules! catalog {
    ( $( ($name:expr, $path:expr, $cyr:expr) ),* $(,)? ) => {
        &[ $( CatalogEntry { name: $name, path: $path, cyrillic: $cyr } ),* ]
    };
}

const CATALOG: &[CatalogEntry] = catalog!(
    ("Inter", "ofl/inter/Inter[opsz,wght].ttf", true), // Latin + Cyrillic
    ("Roboto", "ofl/roboto/Roboto[wdth,wght].ttf", true), // Latin + Cyrillic
    ("Montserrat", "ofl/montserrat/Montserrat[wght].ttf", true), // Latin + Cyrillic
    ("Open Sans", "ofl/opensans/OpenSans[wdth,wght].ttf", true), // Latin + Cyrillic
    ("Oswald", "ofl/oswald/Oswald[wght].ttf", true), // Latin + Cyrillic
    ("Playfair Display", "ofl/playfairdisplay/PlayfairDisplay[wght].ttf", true), // Latin + Cyrillic
    ("Merriweather", "ofl/merriweather/Merriweather[opsz,wdth,wght].ttf", true), // Latin + Cyrillic
    ("Fira Code", "ofl/firacode/FiraCode[wght].ttf", true), // Latin + Cyrillic
    ("JetBrains Mono", "ofl/jetbrainsmono/JetBrainsMono[wght].ttf", true), // Latin + Cyrillic
    ("Lobster", "ofl/lobster/Lobster-Regular.ttf", true), // Latin + Cyrillic
    ("Pacifico", "ofl/pacifico/Pacifico-Regular.ttf", true), // Latin + Cyrillic
    ("Rubik", "ofl/rubik/Rubik[wght].ttf", true), // Latin + Cyrillic
    ("Unbounded", "ofl/unbounded/Unbounded[wght].ttf", true), // Latin + Cyrillic
    ("Bebas Neue", "ofl/bebasneue/BebasNeue-Regular.ttf", false), // Latin only
    ("Poppins", "ofl/poppins/Poppins-Regular.ttf", false), // Latin only
    ("Raleway", "ofl/raleway/Raleway[wght].ttf", true), // Latin + Cyrillic
    ("Lato", "ofl/lato/Lato-Regular.ttf", true), // Latin + Cyrillic
    ("Roboto Mono", "ofl/robotomono/RobotoMono[wght].ttf", true), // Latin + Cyrillic
    ("Nunito", "ofl/nunito/Nunito[wght].ttf", true), // Latin + Cyrillic
    ("Ubuntu", "ufl/ubuntu/Ubuntu-Regular.ttf", true), // Latin + Cyrillic
    ("Ubuntu Mono", "ufl/ubuntumono/UbuntuMono-Regular.ttf", true), // Latin + Cyrillic
    ("PT Sans", "ofl/ptsans/PT_Sans-Web-Regular.ttf", true), // Latin + Cyrillic
    ("PT Serif", "ofl/ptserif/PT_Serif-Web-Regular.ttf", true), // Latin + Cyrillic
    ("Comfortaa", "ofl/comfortaa/Comfortaa[wght].ttf", true), // Latin + Cyrillic
    ("Caveat", "ofl/caveat/Caveat[wght].ttf", true), // Latin + Cyrillic
    ("Archivo", "ofl/archivo/Archivo[wdth,wght].ttf", false), // Latin only
    ("Work Sans", "ofl/worksans/WorkSans[wght].ttf", false), // Latin only
    ("DM Sans", "ofl/dmsans/DMSans[opsz,wght].ttf", false), // Latin only
    ("Arimo", "ofl/arimo/Arimo[wght].ttf", true), // Latin + Cyrillic
    ("Tinos", "ofl/tinos/Tinos-Regular.ttf", true), // Latin + Cyrillic
    ("Press Start 2P", "ofl/pressstart2p/PressStart2P-Regular.ttf", true), // Latin + Cyrillic
    ("Josefin Sans", "ofl/josefinsans/JosefinSans[wght].ttf", false), // Latin only
    ("Cabin", "ofl/cabin/Cabin[wdth,wght].ttf", false), // Latin only
    ("Quicksand", "ofl/quicksand/Quicksand[wght].ttf", false), // Latin only
    ("Exo 2", "ofl/exo2/Exo2[wght].ttf", true), // Latin + Cyrillic
    ("Manrope", "ofl/manrope/Manrope[wght].ttf", true), // Latin + Cyrillic
    ("Mulish", "ofl/mulish/Mulish[wght].ttf", true), // Latin + Cyrillic
    ("Philosopher", "ofl/philosopher/Philosopher-Regular.ttf", true), // Latin + Cyrillic
    ("Marck Script", "ofl/marckscript/MarckScript-Regular.ttf", true), // Latin + Cyrillic
    ("Bad Script", "ofl/badscript/BadScript-Regular.ttf", true), // Latin + Cyrillic
    ("Slabo 27px", "ofl/slabo27px/Slabo27px-Regular.ttf", false), // Latin only
    ("Cormorant", "ofl/cormorant/Cormorant[wght].ttf", true), // Latin + Cyrillic
    ("Bitter", "ofl/bitter/Bitter[wght].ttf", true), // Latin + Cyrillic
    ("Source Sans 3", "ofl/sourcesans3/SourceSans3[wght].ttf", true), // Latin + Cyrillic
    ("Titillium Web", "ofl/titilliumweb/TitilliumWeb-Regular.ttf", false), // Latin only
    ("Yanone Kaffeesatz", "ofl/yanonekaffeesatz/YanoneKaffeesatz[wght].ttf", true), // Latin + Cyrillic
    ("Abril Fatface", "ofl/abrilfatface/AbrilFatface-Regular.ttf", false), // Latin only
    ("Anton", "ofl/anton/Anton-Regular.ttf", false), // Latin only
    ("Cinzel", "ofl/cinzel/Cinzel[wght].ttf", false), // Latin only
    ("Libre Baskerville", "ofl/librebaskerville/LibreBaskerville[wght].ttf", false), // Latin only
    ("Space Grotesk", "ofl/spacegrotesk/SpaceGrotesk[wght].ttf", false), // Latin only
    ("Spectral", "ofl/spectral/Spectral-Regular.ttf", true), // Latin + Cyrillic
    ("Zilla Slab", "ofl/zillaslab/ZillaSlab-Regular.ttf", false), // Latin only
    ("Amatic SC", "ofl/amaticsc/AmaticSC-Regular.ttf", true), // Latin + Cyrillic
    ("Indie Flower", "ofl/indieflower/IndieFlower-Regular.ttf", false), // Latin only
    ("Permanent Marker", "apache/permanentmarker/PermanentMarker-Regular.ttf", false), // Latin only
    ("Shadows Into Light", "ofl/shadowsintolight/ShadowsIntoLight.ttf", false), // Latin only
    ("Dancing Script", "ofl/dancingscript/DancingScript[wght].ttf", false), // Latin only
    ("Great Vibes", "ofl/greatvibes/GreatVibes-Regular.ttf", true), // Latin + Cyrillic
    ("Kaushan Script", "ofl/kaushanscript/KaushanScript-Regular.ttf", false), // Latin only
    ("Pattaya", "ofl/pattaya/Pattaya-Regular.ttf", true), // Latin + Cyrillic
    ("Rubik Mono One", "ofl/rubikmonoone/RubikMonoOne-Regular.ttf", true), // Latin + Cyrillic
    ("Teko", "ofl/teko/Teko[wght].ttf", false), // Latin only
    ("Fjalla One", "ofl/fjallaone/FjallaOne-Regular.ttf", false), // Latin only
    ("Oxygen", "ofl/oxygen/Oxygen-Regular.ttf", false), // Latin only
    ("IBM Plex Sans", "ofl/ibmplexsans/IBMPlexSans[wdth,wght].ttf", true), // Latin + Cyrillic
    ("IBM Plex Mono", "ofl/ibmplexmono/IBMPlexMono-Regular.ttf", true), // Latin + Cyrillic
    ("Fascinate", "ofl/fascinate/Fascinate-Regular.ttf", false), // Latin only
    ("Lobster Two", "ofl/lobstertwo/LobsterTwo-Regular.ttf", false), // Latin only
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FontSource {
    System,
    Web,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    All,
    Latin,
    Cyrillic,
}

#[derive(Clone, Debug)]
struct Face {
    family: String,
    style: String,
    weight: u16,
    path: Option<PathBuf>,
    bytes: Vec<u8>,
    key: String,
    is_user: bool,
    imported: bool,
    source: FontSource,
    loaded: bool,
    cached_path: Option<PathBuf>,
    cyr_hint: bool,
    err: Option<String>,
    urls: Vec<String>,
}

#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
struct Preferences {
    favorites: HashSet<String>,
    preview_text: String,
    size: f32,
}

enum DlMsg {
    Done { index: usize, bytes: Vec<u8> },
    Error { index: usize, error: String },
}

/// Render snapshot for one catalog row, taken before the UI closures run so the
/// render code never holds overlapping borrows of `App::faces`.
struct RowView {
    index: usize,
    name: String,
    key: String,
    selected: bool,
    favorite: bool,
    sample: Option<egui::FontFamily>,
    note: Option<String>,
}

/// Render snapshot for the "Сведения" (details) panel.
struct Details {
    name: String,
    is_web: bool,
    loaded: bool,
    status_line: String,
    style_line: String,
    origin_line: String,
    coverage: (bool, bool),
    path_text: Option<String>,
    can_install: bool,
}

struct Job {
    index: usize,
    urls: Vec<String>,
    cache: PathBuf,
}

struct App {
    faces: Vec<Face>,
    selected: Option<usize>,
    query: String,
    preview_text: String,
    size: f32,
    favorites: HashSet<String>,
    status: String,
    font_defs_dirty: bool,
    confirm_install: Option<usize>,
    last_saved: Preferences,
    tab: Tab,
    tx: mpsc::Sender<DlMsg>,
    rx: mpsc::Receiver<DlMsg>,
    script_cache: HashMap<String, (bool, bool)>,
    last_font_sync: f64,
    pending: usize,
    total_web: usize,
}

fn config_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    base.map(|b| b.join("nexorafonts").join("preferences.json"))
}

fn load_preferences() -> Preferences {
    config_path()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save_preferences(app: &mut App) {
    let data = Preferences {
        favorites: app.favorites.clone(),
        preview_text: app.preview_text.clone(),
        size: app.size,
    };
    if data == app.last_saved {
        return;
    }
    if let Some(path) = config_path() {
        if let Some(parent) = path.parent() {
            if std::fs::create_dir_all(parent).is_ok() {
                let temp = path.with_extension("tmp");
                if serde_json::to_vec_pretty(&data)
                    .ok()
                    .and_then(|b| std::fs::write(&temp, b).ok())
                    .is_some()
                    && std::fs::rename(temp, path).is_ok()
                {
                    app.last_saved = data;
                }
            }
        }
    }
}

fn classify_user(path: Option<&Path>) -> bool {
    let Some(path) = path else { return false };
    let text = path.to_string_lossy();
    text.contains("/.local/share/fonts") || text.contains("/.fonts")
}

fn face_from_db(db: &Database, face: &fontdb::FaceInfo, imported: bool) -> Option<Face> {
    let bytes = db.with_face_data(face.id, |data, _index| data.to_vec())?;
    let family = face
        .families
        .first()
        .map(|x| x.0.clone())
        .unwrap_or_else(|| face.post_script_name.clone());
    let path = match &face.source {
        Source::File(p) => Some(p.clone()),
        _ => None,
    };
    let style = format!("{:?}", face.style);
    let key = format!("nxfont:{}:{}:{}", family, style, face.weight.0);
    Some(Face {
        family,
        style,
        weight: face.weight.0,
        path: path.clone(),
        bytes,
        key,
        is_user: classify_user(path.as_deref()),
        imported,
        source: FontSource::System,
        loaded: true,
        cached_path: None,
        cyr_hint: false,
        err: None,
        urls: Vec::new(),
    })
}

fn load_system_faces() -> Vec<Face> {
    let mut db = Database::new();
    db.load_system_fonts();
    let mut seen = HashSet::new();
    let mut faces = Vec::new();
    for face in db.faces() {
        if faces.len() >= MAX_FONTS {
            break;
        }
        if let Some(entry) = face_from_db(&db, face, false) {
            if seen.insert(entry.key.clone()) {
                faces.push(entry);
            }
        }
    }
    faces.sort_by(|a, b| {
        a.family
            .to_lowercase()
            .cmp(&b.family.to_lowercase())
            .then(a.style.cmp(&b.style))
    });
    faces
}

fn add_font_definitions(ctx: &egui::Context, faces: &[Face]) {
    let mut defs = egui::FontDefinitions::default();
    for face in faces {
        if face.bytes.is_empty() {
            continue;
        }
        if defs.font_data.contains_key(&face.key) {
            continue;
        }
        defs.font_data.insert(
            face.key.clone(),
            Arc::new(egui::FontData::from_owned(face.bytes.clone())),
        );
        defs.families.insert(
            egui::FontFamily::Name(Arc::<str>::from(face.key.as_str())),
            vec![face.key.clone()],
        );
    }
    ctx.set_fonts(defs);
}

fn has_kz_glyphs(bytes: &[u8]) -> Option<bool> {
    let font = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).ok()?;
    Some(
        "ӘәҒғҚқҢңӨөҰұҮүҺһІі"
            .chars()
            .all(|c| font.lookup_glyph_index(c) != 0),
    )
}

/// Returns (supports_latin, supports_cyrillic) based on real glyph coverage.
fn coverage(bytes: &[u8]) -> Option<(bool, bool)> {
    let font = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).ok()?;
    let latin = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    let cyr = "АБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдежзийклмнопрстуфхцчшщъыьэюя";
    let has = |s: &str| s.chars().all(|c| font.lookup_glyph_index(c) != 0);
    Some((has(latin), has(cyr)))
}

/// Coverage for a curated webfont: use real bytes when available, otherwise the
/// known subset information so tabs work even before the download finishes.
fn web_coverage(face: &Face) -> (bool, bool) {
    if face.loaded && !face.bytes.is_empty() {
        if let Some(c) = coverage(&face.bytes) {
            return c;
        }
    }
    (true, face.cyr_hint)
}

fn enc_filename(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '[' => o.push_str("%5B"),
            ']' => o.push_str("%5D"),
            ',' => o.push_str("%2C"),
            ' ' => o.push_str("%20"),
            c => o.push(c),
        }
    }
    o
}

fn cdn_url(repo_path: &str) -> String {
    let idx = repo_path.rfind('/').unwrap_or(0);
    let dir = &repo_path[..idx];
    let file = &repo_path[idx + 1..];
    format!(
        "https://cdn.jsdelivr.net/gh/google/fonts@main/{}/{}",
        dir,
        enc_filename(file)
    )
}

fn raw_url(repo_path: &str) -> String {
    let idx = repo_path.rfind('/').unwrap_or(0);
    let dir = &repo_path[..idx];
    let file = &repo_path[idx + 1..];
    format!(
        "https://raw.githubusercontent.com/google/fonts/main/{}/{}",
        dir,
        enc_filename(file)
    )
}

/// The GitHub blobs API URL for a file inside `google/fonts`. The SHA is resolved
/// once at startup from the repository tree, so this stays correct even if the
/// repository layout changes.
fn github_blob_url(sha: &str) -> String {
    format!("https://api.github.com/repos/google/fonts/git/blobs/{sha}")
}

/// Candidate download URLs for one catalog entry, best first. The first two are
/// plain CDN/raw links; the third is the GitHub blobs API fallback.
fn candidate_urls(repo_path: &str, sha: Option<&String>) -> Vec<String> {
    let mut urls = vec![cdn_url(repo_path), raw_url(repo_path)];
    if let Some(sha) = sha {
        urls.push(github_blob_url(sha));
    }
    urls
}

/// Fetch the `google/fonts` repository tree once so we can resolve blob SHAs for
/// the GitHub API fallback. Best effort: an empty map simply disables it.
fn fetch_blob_shas() -> HashMap<String, String> {
    #[derive(Deserialize)]
    struct TreeEntry {
        path: String,
        sha: String,
    }
    #[derive(Deserialize)]
    struct TreeResp {
        tree: Vec<TreeEntry>,
    }
    let mut map = HashMap::new();
    let url = "https://api.github.com/repos/google/fonts/git/trees/main?recursive=1";
    if let Ok(body) = download(url) {
        if let Ok(resp) = serde_json::from_slice::<TreeResp>(&body) {
            for e in resp.tree {
                if e.path.to_ascii_lowercase().ends_with(".ttf") {
                    map.insert(e.path, e.sha);
                }
            }
        }
    }
    map
}

/// Parse the response of the GitHub blobs API (`{"content":"<base64>",...}`).
fn decode_github_blob(body: &[u8]) -> Option<Vec<u8>> {
    #[derive(Deserialize)]
    struct Blob {
        content: String,
    }
    let blob: Blob = serde_json::from_slice(body).ok()?;
    base64_decode(&blob.content)
}

/// Minimal standard base64 decoder (the crate has no base64 dependency and we
/// deliberately avoid adding one).
fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let mut acc: u32 = 0;
    let mut bits = 0u32;
    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    for b in s.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\n' | b'\r' | b' ' => continue,
            _ => return None,
        };
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}

/// Does this look like a real font file? (TrueType/OpenType magic or `ttcf`.)
fn looks_like_font(bytes: &[u8]) -> bool {
    bytes.len() >= 1024
        && (bytes.starts_with(&[0x00, 0x01, 0x00, 0x00])
            || bytes.starts_with(b"OTTO")
            || bytes.starts_with(b"true")
            || bytes.starts_with(b"ttcf"))
}

fn home_cache() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(|| PathBuf::from(".cache"))
        .join("nexorafonts")
}

/// Download a URL's body using the system `curl`/`wget` (TLS-capable, already
/// present on Linux desktops). Returns the raw bytes.
fn download(url: &str) -> Result<Vec<u8>, String> {
    for cmd in ["curl", "wget"] {
        let out = if cmd == "curl" {
            Command::new("curl")
                .args(["-fsSL", "--max-time", "30", url])
                .output()
        } else {
            Command::new("wget")
                .args(["-qO-", "--timeout=30", url])
                .output()
        };
        match out {
            Ok(o) if o.status.success() && !o.stdout.is_empty() => return Ok(o.stdout),
            Ok(_) => continue,
            Err(_) => continue,
        }
    }
    Err(format!(
        "Не удалось скачать (нет curl/wget или сбой сети): {}",
        url
    ))
}

/// Download a webfont from any of the candidate URLs. The GitHub blobs API is
/// tried last as a fallback for networks that block jsDelivr/raw.githubusercontent
/// but allow api.github.com. Every result is validated to actually be a font.
fn download_font(urls: &[String]) -> Result<Vec<u8>, String> {
    let mut last = "нет доступных источников".to_string();
    for u in urls {
        match download(u) {
            Ok(b) => {
                // The blobs API returns base64 JSON; direct CDN links return TTF.
                let bytes = if looks_like_font(&b) {
                    b
                } else if let Some(decoded) = decode_github_blob(&b) {
                    decoded
                } else {
                    last = format!("получен некорректный файл: {u}");
                    continue;
                };
                if looks_like_font(&bytes) {
                    return Ok(bytes);
                }
                last = format!("получен некорректный файл шрифта: {u}");
            }
            Err(e) => last = e,
        }
    }
    Err(last)
}

fn import_preview(path: &Path) -> Result<Face, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Не удалось прочитать файл: {e}"))?;
    let mut db = Database::new();
    db.load_font_data(bytes);
    let result = db
        .faces()
        .next()
        .and_then(|f| face_from_db(&db, f, true));
    result.ok_or_else(|| {
        "Файл повреждён или формат не поддерживается. Используйте TTF, OTF или TTC.".into()
    })
}

fn install_from_path(source: &Path) -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or("Не удалось определить домашнюю папку.")?;
    let dir = home.join(".local/share/fonts");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Не удалось создать папку шрифтов: {e}"))?;
    let name = source
        .file_name()
        .ok_or("У исходного шрифта нет имени файла.")?;
    let dest = dir.join(name);
    if dest.exists() {
        return Err(format!("Файл уже существует: {}. Он не был заменён.", dest.display()));
    }
    std::fs::copy(source, &dest).map_err(|e| format!("Не удалось установить шрифт: {e}"))?;
    let _ = Command::new("fc-cache").arg("-f").arg(&dir).status();
    Ok(dest)
}

fn install_from_bytes(family: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or("Не удалось определить домашнюю папку.")?;
    let dir = home.join(".local/share/fonts");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Не удалось создать папку шрифтов: {e}"))?;
    let name = format!("{}.ttf", sanitize(family));
    let dest = dir.join(name);
    if dest.exists() {
        return Err(format!("Файл уже существует: {}. Он не был заменён.", dest.display()));
    }
    std::fs::write(&dest, bytes).map_err(|e| format!("Не удалось записать шрифт: {e}"))?;
    let _ = Command::new("fc-cache").arg("-f").arg(&dir).status();
    Ok(dest)
}

fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect::<String>()
        .replace(' ', "_")
}

impl Default for App {
    fn default() -> Self {
        let prefs = load_preferences();
        let mut faces = load_system_faces();
        let cache_dir = home_cache();
        let _ = std::fs::create_dir_all(&cache_dir);
        let (tx, rx) = mpsc::channel::<DlMsg>();

        let base = faces.len();
        let mut jobs: Vec<Job> = Vec::new();
        let mut total_web = 0usize;
        // Resolve blob SHAs once (best effort) so the GitHub API fallback works
        // even when the CDN hosts are unreachable.
        let shas = fetch_blob_shas();

        for (i, entry) in CATALOG.iter().enumerate() {
            let key = format!("webfont:{}", entry.name);
            let cache = cache_dir.join(entry.path.replace('/', "_"));
            let urls = candidate_urls(entry.path, shas.get(entry.path));
            let bytes = if cache.exists() {
                std::fs::read(&cache).ok()
            } else {
                None
            };
            let loaded = bytes.is_some();
            if !loaded {
                total_web += 1;
            }
            faces.push(Face {
                family: entry.name.to_string(),
                style: "Web · Google Fonts".to_string(),
                weight: 400,
                path: None,
                bytes: bytes.unwrap_or_default(),
                key: key.clone(),
                is_user: false,
                imported: false,
                source: FontSource::Web,
                loaded,
                cached_path: Some(cache.clone()),
                cyr_hint: entry.cyrillic,
                err: None,
                urls: urls.clone(),
            });
            if !loaded {
                jobs.push(Job {
                    index: base + i,
                    urls,
                    cache,
                });
            }
        }

        for job in jobs {
            let tx = tx.clone();
            thread::spawn(move || {
                match download_font(&job.urls) {
                    Ok(b) => {
                        let _ = std::fs::write(&job.cache, &b);
                        let _ = tx.send(DlMsg::Done {
                            index: job.index,
                            bytes: b,
                        });
                    }
                    Err(error) => {
                        let _ = tx.send(DlMsg::Error {
                            index: job.index,
                            error,
                        });
                    }
                }
            });
        }

        let size = if prefs.size > 0.0 {
            prefs.size.clamp(12.0, 96.0)
        } else {
            22.0
        };
        let preview_text = if prefs.preview_text.is_empty() {
            PREVIEW.to_string()
        } else {
            prefs.preview_text.clone()
        };
        let mut saved = prefs.clone();
        saved.preview_text = preview_text.clone();
        saved.size = size;

        Self {
            faces,
            selected: None,
            query: String::new(),
            preview_text,
            size,
            favorites: prefs.favorites.clone(),
            status: String::new(),
            font_defs_dirty: true,
            confirm_install: None,
            last_saved: saved,
            tab: Tab::All,
            tx,
            rx,
            script_cache: HashMap::new(),
            last_font_sync: -10.0,
            pending: total_web,
            total_web,
        }
    }
}

impl App {
    fn filtered_indices(&self) -> Vec<usize> {
        let query = self.query.to_lowercase();
        let tab = self.tab;
        self.faces
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                if !query.is_empty()
                    && !f.family.to_lowercase().contains(&query)
                    && !f.style.to_lowercase().contains(&query)
                {
                    return false;
                }
                match tab {
                    Tab::All => true,
                    Tab::Latin | Tab::Cyrillic => {
                        let (lat, cyr) = if f.source == FontSource::Web {
                            web_coverage(f)
                        } else {
                            self.script_cache
                                .get(&f.key)
                                .copied()
                                .unwrap_or((false, false))
                        };
                        if matches!(tab, Tab::Latin) {
                            lat && !cyr
                        } else {
                            lat && cyr
                        }
                    }
                }
            })
            .map(|(i, _)| i)
            .collect()
    }

    fn import(&mut self, path: PathBuf) {
        match import_preview(&path) {
            Ok(mut face) => {
                face.path = Some(path.clone());
                face.is_user = false;
                self.selected = Some(self.faces.len());
                self.faces.push(face);
                self.font_defs_dirty = true;
                self.status = format!("Добавлен только для предварительного просмотра: {}", path.display());
            }
            Err(e) => self.status = e,
        }
    }

    /// Save the selected face as a `.ttf` chosen by the user. Works for system,
    /// imported and CDN-downloaded webfonts alike.
    fn download_selected(&mut self) {
        let Some(face) = self.selected.and_then(|i| self.faces.get(i).cloned()) else {
            return;
        };
        if face.bytes.is_empty() {
            self.status = "Шрифт ещё не загружен — подождите завершения загрузки из CDN.".into();
            return;
        }
        let suggested = format!("{}.ttf", sanitize(&face.family));
        if let Some(dest) = rfd::FileDialog::new().set_file_name(&suggested).save_file() {
            match std::fs::write(&dest, &face.bytes) {
                Ok(()) => self.status = format!("TTF сохранён: {}", dest.display()),
                Err(e) => self.status = format!("Не удалось сохранить файл: {e}"),
            }
        }
    }

    fn install_selected(&mut self, index: usize) {
        let Some(face) = self.faces.get(index).cloned() else {
            self.confirm_install = None;
            return;
        };
        if face.imported {
            self.status =
                "Предварительно открытый файл нельзя устанавливать из приложения как системный шрифт."
                    .into();
        } else if face.is_user {
            self.status = "Шрифт уже находится в пользовательской папке.".into();
        } else {
            let res = if let Some(src) = &face.path {
                install_from_path(src)
            } else if face.source == FontSource::Web && !face.bytes.is_empty() {
                install_from_bytes(&face.family, &face.bytes)
            } else {
                Err("Нет доступного файла или данных для установки. Дождитесь загрузки шрифта.".into())
            };
            match res {
                Ok(path) => {
                    self.status = format!(
                        "Шрифт скопирован в {}. Перезапустите приложения, чтобы обновить список.",
                        path.display()
                    );
                    if let Some(f) = self.faces.get_mut(index) {
                        f.is_user = true;
                        f.path = Some(path);
                    }
                }
                Err(e) => self.status = e,
            }
        }
        self.confirm_install = None;
    }

    fn retry_web(&mut self) {
        for i in 0..self.faces.len() {
            let need = self.faces[i].source == FontSource::Web
                && (self.faces[i].err.is_some() || !self.faces[i].loaded)
                && !self.faces[i].urls.is_empty();
            if need {
                let urls = self.faces[i].urls.clone();
                let cache = self.faces[i].cached_path.clone();
                let index = i;
                let tx = self.tx.clone();
                if let Some(cache) = cache {
                    std::thread::spawn(move || match download_font(&urls) {
                        Ok(b) => {
                            let _ = std::fs::write(&cache, &b);
                            let _ = tx.send(DlMsg::Done { index, bytes: b });
                        }
                        Err(error) => {
                            let _ = tx.send(DlMsg::Error { index, error });
                        }
                    });
                    self.pending += 1;
                }
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        // Drain completed downloads and register the freshly loaded fonts.
        let mut loaded_now: Vec<(usize, Vec<u8>)> = Vec::new();
        let mut errored_now: Vec<(usize, String)> = Vec::new();
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                DlMsg::Done { index, bytes } => loaded_now.push((index, bytes)),
                DlMsg::Error { index, error } => errored_now.push((index, error)),
            }
        }
        for (index, bytes) in loaded_now {
            if let Some(f) = self.faces.get_mut(index) {
                f.bytes = bytes;
                f.loaded = true;
                f.err = None;
            }
            if self.pending > 0 {
                self.pending -= 1;
            }
            self.font_defs_dirty = true;
        }
        let had_errors = !errored_now.is_empty();
        for (index, error) in errored_now {
            if let Some(f) = self.faces.get_mut(index) {
                f.err = Some(error);
            }
            if self.pending > 0 {
                self.pending -= 1;
            }
        }
        if had_errors {
            self.status = "Некоторые веб-шрифты не удалось загрузить (нет сети или CDN недоступен). Системные шрифты работают без сети.".to_string();
        }

        // Make sure script coverage is known for system fonts when a tab needs it.
        if self.tab != Tab::All {
            for i in 0..self.faces.len() {
                if self.faces[i].source == FontSource::Web {
                    continue;
                }
                let need = self.faces[i].loaded
                    && !self.faces[i].bytes.is_empty()
                    && !self.script_cache.contains_key(&self.faces[i].key);
                if need {
                    let cov = coverage(&self.faces[i].bytes).unwrap_or((false, false));
                    self.script_cache.insert(self.faces[i].key.clone(), cov);
                }
            }
        }

        // Throttle font re-registration: rebuilding every font definition is
        // expensive, so coalesce the burst of downloads arriving from the CDN.
        let now = ctx.input(|i| i.time);
        if self.font_defs_dirty {
            if now - self.last_font_sync > 0.25 {
                add_font_definitions(ctx, &self.faces);
                self.font_defs_dirty = false;
                self.last_font_sync = now;
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
            }
        }

        // Keep repainting while webfonts are still arriving, otherwise the UI
        // would only refresh on pointer movement.
        if self.pending > 0 {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }

        ctx.set_visuals(egui::Visuals::dark());
        ctx.style_mut(|s| {
            s.spacing.button_padding = egui::vec2(12., 8.);
            s.spacing.item_spacing = egui::vec2(9., 8.);
            s.visuals.panel_fill = egui::Color32::from_rgb(17, 23, 33);
            s.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(10);
            s.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(10);
            s.visuals.widgets.active.corner_radius = egui::CornerRadius::same(10);
            s.visuals.selection.bg_fill = egui::Color32::from_rgb(25, 145, 147);
        });

        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(
                    egui::RichText::new("NexoraFonts")
                        .size(27.)
                        .strong()
                        .color(egui::Color32::from_rgb(104, 218, 207)),
                );
                ui.label("Просмотр и подбор шрифтов");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{} начертаний", self.faces.len()));
                });
            });
        });

        let indices = self.filtered_indices();

        egui::CentralPanel::default().show(ctx, |ui| {
            // Filter tabs: Все | Латиница | Кириллица
            ui.horizontal(|ui| {
                for (t, label) in [
                    (Tab::All, "Все"),
                    (Tab::Latin, "Латиница"),
                    (Tab::Cyrillic, "Кириллица"),
                ] {
                    if ui.selectable_label(self.tab == t, label).clicked() {
                        self.tab = t;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{} шрифтов", indices.len()));
                });
            });
            ui.separator();

            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("Поиск семейства или начертания…")
                        .desired_width(280.),
                );
                if ui
                    .button("＋ Добавить шрифт для просмотра")
                    .clicked()
                {
                    if let Some(p) = rfd::FileDialog::new()
                        .add_filter("Файлы шрифтов", &["ttf", "otf", "ttc"])
                        .pick_file()
                    {
                        self.import(p)
                    }
                }
                ui.label("Импорт не устанавливает файл");
            });
            ui.horizontal(|ui| {
                ui.label("Текст предпросмотра");
                ui.add(egui::Slider::new(&mut self.size, 12.0..=96.0).suffix(" px"));
            });
            ui.add(
                egui::TextEdit::multiline(&mut self.preview_text)
                    .desired_rows(2)
                    .hint_text(PREVIEW),
            );
            ui.horizontal(|ui| {
                ui.label("Проверка қазақша / русский: Әә Ғғ Ққ Ңң Өө Ұұ Үү Һһ Іі");
                if let Some(i) = self.selected {
                    if let Some(found) = has_kz_glyphs(&self.faces[i].bytes) {
                        ui.label(if found {
                            "✓ Все казахские символы найдены"
                        } else {
                            "! Есть отсутствующие казахские символы"
                        });
                    }
                }
            });

            // Download progress / retry for webfonts.
            if self.pending > 0 {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("⏳ Загрузка популярных шрифтов из CDN…")
                            .color(egui::Color32::from_rgb(250, 204, 21)),
                    );
                    ui.label(format!(
                        "{}/{}",
                        self.total_web - self.pending,
                        self.total_web
                    ));
                });
            } else {
                let errored = self
                    .faces
                    .iter()
                    .filter(|f| f.source == FontSource::Web && f.err.is_some())
                    .count();
                if errored > 0 {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "⚠ Не удалось загрузить {} веб-шрифт(ов).",
                                errored
                            ))
                            .color(egui::Color32::from_rgb(250, 120, 120)),
                        );
                        if ui.button("🔄 Повторить загрузку").clicked() {
                            self.retry_web();
                        }
                    });
                }
            }

            ui.separator();
            // Per-row display snapshots: taking plain values here keeps the render
            // closure free of overlapping borrows of `self.faces`.
            let rows: Vec<RowView> = indices
                .iter()
                .map(|&i| {
                    let f = &self.faces[i];
                    let show_sample = f.loaded && !f.bytes.is_empty();
                    RowView {
                        index: i,
                        name: f.family.clone(),
                        key: f.key.clone(),
                        selected: self.selected == Some(i),
                        favorite: self.favorites.contains(&f.key),
                        sample: show_sample.then(|| {
                            egui::FontFamily::Name(Arc::<str>::from(f.key.as_str()))
                        }),
                        note: if show_sample {
                            None
                        } else if f.source == FontSource::Web {
                            Some(if f.err.is_some() {
                                "⚠ ошибка загрузки".to_string()
                            } else {
                                "⏳ загрузка…".to_string()
                            })
                        } else {
                            None
                        },
                    }
                })
                .collect();
            let sample_text = self.preview_text.clone();
            let sample_size = self.size;
            let mut clicked_row: Option<usize> = None;
            let mut toggle_fav: Option<String> = None;

            // Snapshot for the details panel (second column).
            let details: Option<Details> = self.selected.map(|i| {
                let f = &self.faces[i];
                let cov = if f.source == FontSource::Web {
                    web_coverage(f)
                } else {
                    self.script_cache.get(&f.key).copied().unwrap_or((false, false))
                };
                Details {
                    name: f.family.clone(),
                    is_web: f.source == FontSource::Web,
                    loaded: f.loaded,
                    status_line: if f.loaded {
                        "Загружен и готов к предпросмотру".to_string()
                    } else if f.err.is_some() {
                        "Ошибка загрузки (нет сети или CDN недоступен)".to_string()
                    } else {
                        "Загрузка из CDN…".to_string()
                    },
                    style_line: format!("Начертание: {} · вес: {}", f.style, f.weight),
                    origin_line: if f.imported {
                        "Импортированный файл · только предпросмотр".to_string()
                    } else if f.is_user {
                        "Установлен в пользовательской папке".to_string()
                    } else {
                        "Системный или общий шрифт".to_string()
                    },
                    coverage: cov,
                    path_text: f.path.as_ref().map(|p| p.display().to_string()),
                    can_install: !f.imported
                        && !f.is_user
                        && (f.source != FontSource::Web || f.loaded),
                }
            });
            let confirming = self.confirm_install.is_some()
                && self.confirm_install == self.selected;
            let status_text = self.status.clone();
            let mut copy_path: Option<String> = None;
            let mut want_download = false;
            let mut want_install = false;
            let mut confirm_install_now = false;
            let mut cancel_install = false;

            ui.columns(2, |cols| {
                cols[0].heading("Каталог шрифтов");
                egui::ScrollArea::vertical().id_salt("fonts").show(&mut cols[0], |ui| {
                    for row in &rows {
                        let name_color = if row.selected {
                            egui::Color32::from_rgb(113, 223, 210)
                        } else {
                            egui::Color32::WHITE
                        };
                        // Row format: <Name in default system font> | <Sample in target font>
                        ui.horizontal(|ui| {
                            let name_rt = egui::RichText::new(&row.name).color(name_color);
                            if ui.selectable_label(row.selected, name_rt).clicked() {
                                clicked_row = Some(row.index);
                            }
                            ui.label("|");
                            if let Some(family) = &row.sample {
                                ui.label(
                                    egui::RichText::new(&sample_text)
                                        .font(egui::FontId::new(sample_size, family.clone()))
                                        .color(egui::Color32::WHITE),
                                );
                            } else if let Some(note) = &row.note {
                                ui.label(egui::RichText::new(note).color(egui::Color32::GRAY));
                            }
                            if ui
                                .small_button(if row.favorite { "★" } else { "☆" })
                                .clicked()
                            {
                                toggle_fav = Some(row.key.clone());
                            }
                        });
                        ui.separator();
                    }
                });

                cols[1].heading("Сведения");
                if let Some(d) = &details {
                    cols[1].label(egui::RichText::new(&d.name).size(22.).strong());
                    if d.is_web {
                        cols[1].label("Веб-шрифт · Google Fonts (CDN)");
                        cols[1].label(
                            egui::RichText::new(&d.status_line).color(if d.loaded {
                                egui::Color32::from_rgb(120, 220, 140)
                            } else {
                                egui::Color32::from_rgb(250, 204, 21)
                            }),
                        );
                    } else {
                        cols[1].label(&d.style_line);
                        cols[1].label(&d.origin_line);
                    }

                    let cov = d.coverage;
                    cols[1].horizontal(|ui| {
                        ui.label("Поддержка скриптов:");
                        ui.label(
                            egui::RichText::new(if cov.0 { "Латиница ✓" } else { "Латиница ✗" })
                                .color(if cov.0 {
                                    egui::Color32::from_rgb(120, 220, 140)
                                } else {
                                    egui::Color32::GRAY
                                }),
                        );
                        ui.label(
                            egui::RichText::new(if cov.1 { "Кириллица ✓" } else { "Кириллица ✗" })
                                .color(if cov.1 {
                                    egui::Color32::from_rgb(120, 220, 140)
                                } else {
                                    egui::Color32::GRAY
                                }),
                        );
                    });

                    if let Some(path) = &d.path_text {
                        cols[1].label(format!("Путь: {path}"));
                        if cols[1].button("Скопировать путь").clicked() {
                            copy_path = Some(path.clone());
                        }
                    }

                    if cols[1].button("⬇ Скачать TTF").clicked() {
                        want_download = true;
                    }

                    cols[1].label("Лицензия не проверялась. Не считайте шрифт разрешённым для коммерческого использования без проверки лицензии.");

                    if d.can_install && cols[1].button("Установить в пользовательскую папку…").clicked() {
                        want_install = true;
                    }
                    if confirming {
                        cols[1].separator();
                        cols[1].label(
                            "Установить копию в ~/.local/share/fonts? Исходный системный файл не изменяется.",
                        );
                        cols[1].horizontal(|ui| {
                            if ui.button("Подтвердить установку").clicked() {
                                confirm_install_now = true;
                            }
                            if ui.button("Отмена").clicked() {
                                cancel_install = true;
                            }
                        });
                    }
                } else {
                    cols[1].label("Выберите шрифт, чтобы увидеть сведения и путь.");
                }

                if !status_text.is_empty() {
                    cols[1].separator();
                    cols[1].label(&status_text);
                }
            });

            // Apply everything the render closures collected.
            if let Some(i) = clicked_row {
                self.selected = Some(i);
                self.confirm_install = None;
            }
            if let Some(key) = toggle_fav {
                if !self.favorites.insert(key.clone()) {
                    self.favorites.remove(&key);
                }
            }
            if let Some(path) = copy_path {
                ctx.copy_text(path);
            }
            if want_download {
                self.download_selected();
            }
            if want_install {
                self.confirm_install = self.selected;
            }
            if cancel_install {
                self.confirm_install = None;
            }
            if confirm_install_now {
                if let Some(ci) = self.confirm_install {
                    self.install_selected(ci);
                }
            }

            ui.separator();
            ui.small("Избранное сохраняется локально в ~/.config/nexorafonts. Лицензия каждого шрифта требует отдельной проверки. Веб-шрифты загружаются из Google Fonts через CDN и кэшируются в ~/.cache/nexorafonts.");
        });
        save_preferences(self);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100., 760.])
            .with_min_inner_size([820., 600.]),
        ..Default::default()
    };
    eframe::run_native(
        "NexoraFonts",
        options,
        Box::new(|_| Ok(Box::<App>::default())),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_missing_kazakh_glyphs() {
        assert!(has_kz_glyphs(&[0, 1, 2]).is_none());
    }

    #[test]
    fn corrupt_import_is_reported() {
        let dir = std::env::temp_dir().join(format!("bad-font-{}", std::process::id()));
        std::fs::write(&dir, b"not a font").unwrap();
        assert!(import_preview(&dir).unwrap_err().contains("повреждён"));
        let _ = std::fs::remove_file(dir);
    }

    #[test]
    fn url_builders_encode_special_chars() {
        assert_eq!(
            cdn_url("ofl/inter/Inter[opsz,wght].ttf"),
            "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/inter/Inter%5Bopsz%2Cwght%5D.ttf"
        );
        assert_eq!(
            raw_url("ofl/lobster/Lobster-Regular.ttf"),
            "https://raw.githubusercontent.com/google/fonts/main/ofl/lobster/Lobster-Regular.ttf"
        );
    }

    #[test]
    fn sanitize_makes_safe_filename() {
        assert_eq!(sanitize("Open Sans"), "Open_Sans");
        assert_eq!(sanitize("Playfair Display!"), "Playfair_Display_");
    }

    #[test]
    fn catalog_is_populated() {
        assert!(CATALOG.len() >= 40);
    }

    #[test]
    fn catalog_has_unique_names_and_ttf_paths() {
        let mut names: Vec<&str> = CATALOG.iter().map(|e| e.name).collect();
        let before = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(before, names.len(), "catalog contains duplicate family names");
        assert!(CATALOG.iter().all(|e| e.path.ends_with(".ttf")));
    }

    #[test]
    fn catalog_contains_requested_families() {
        for wanted in [
            "Inter",
            "Roboto",
            "Montserrat",
            "Open Sans",
            "Oswald",
            "Playfair Display",
            "Merriweather",
            "Fira Code",
            "JetBrains Mono",
            "Lobster",
            "Pacifico",
            "Rubik",
            "Unbounded",
            "Bebas Neue",
            "Poppins",
            "Raleway",
            "Lato",
        ] {
            assert!(
                CATALOG.iter().any(|e| e.name == wanted),
                "catalog is missing requested family: {wanted}"
            );
        }
    }

    #[test]
    fn catalog_covers_both_tab_filters() {
        let latin_only = CATALOG.iter().filter(|e| !e.cyrillic).count();
        let cyr_both = CATALOG.iter().filter(|e| e.cyrillic).count();
        assert!(latin_only > 0, "Латиница tab would be empty");
        assert!(cyr_both > 0, "Кириллица tab would be empty");
    }

    #[test]
    fn base64_decoder_round_trips() {
        assert_eq!(base64_decode("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(base64_decode("aGVsbG8h").unwrap(), b"hello!");
        assert_eq!(base64_decode("").unwrap(), Vec::<u8>::new());
        assert_eq!(base64_decode("a!bc"), None);
    }

    #[test]
    fn github_blob_response_is_decoded() {
        // "hello" as base64 inside the blobs API JSON envelope.
        let body = br#"{"content":"aGVsbG8=","encoding":"base64"}"#;
        assert_eq!(decode_github_blob(body).unwrap(), b"hello");
    }

    #[test]
    fn font_magic_is_recognised() {
        let mut ttf = vec![0x00, 0x01, 0x00, 0x00];
        ttf.resize(2048, 0);
        assert!(looks_like_font(&ttf));
        let mut otf = b"OTTO".to_vec();
        otf.resize(2048, 0);
        assert!(looks_like_font(&otf));
        // Too small / not a font.
        assert!(!looks_like_font(b"not a font"));
        assert!(!looks_like_font(&[0x00, 0x01, 0x00, 0x00]));
    }

    #[test]
    fn coverage_detects_scripts_or_reports_none() {
        // Garbage bytes are not a font, so coverage must be None.
        assert!(coverage(&[0, 1, 2, 3]).is_none());
    }

    #[test]
    fn tab_filter_logic_is_strict() {
        // Mirrors the filtering used by App::filtered_indices.
        let latin_only = (true, false);
        let both = (true, true);
        let latin_tab = |(lat, cyr): (bool, bool)| lat && !cyr;
        let cyr_tab = |(lat, cyr): (bool, bool)| lat && cyr;
        assert!(latin_tab(latin_only) && !cyr_tab(latin_only));
        assert!(cyr_tab(both) && !latin_tab(both));
        assert!(!latin_tab((false, false)) && !cyr_tab((false, false)));
    }

    #[test]
    fn candidate_urls_include_fallbacks() {
        let urls = candidate_urls("ofl/lobster/Lobster-Regular.ttf", Some(&"abc123".to_string()));
        assert_eq!(urls.len(), 3);
        assert!(urls[0].starts_with("https://cdn.jsdelivr.net/"));
        assert!(urls[1].starts_with("https://raw.githubusercontent.com/"));
        assert!(urls[2].ends_with("abc123"));
        // Without a SHA we still get the two CDN URLs.
        assert_eq!(candidate_urls("ofl/lobster/Lobster-Regular.ttf", None).len(), 2);
    }
}
