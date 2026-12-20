use eframe::egui;
use fontdb::{Database, Source};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::{Path, PathBuf}, sync::Arc};

const PREVIEW: &str = "Съешь ещё этих мягких французских булок, да выпей чаю. Қазақша: Әә Ғғ Ққ Ңң Өө Ұұ Үү Һһ Іі. Aa Bb 0123";
const MAX_FONTS: usize = 500;

#[derive(Clone, Debug)]
struct Face { family: String, style: String, weight: u16, path: Option<PathBuf>, bytes: Vec<u8>, key: String, is_user: bool, imported: bool }
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
struct Preferences { favorites: HashSet<String>, preview_text: String, size: f32 }
struct App { faces: Vec<Face>, selected: Option<usize>, query: String, preview_text: String, size: f32, favorites: HashSet<String>, status: String, font_defs_dirty: bool, confirm_install: Option<usize>, last_saved: Preferences }

fn config_path() -> Option<PathBuf> {
    let base=std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(||std::env::var_os("HOME").map(|h|PathBuf::from(h).join(".config")))?;
    Some(base.join("nexorafonts").join("preferences.json"))
}
fn load_preferences() -> Preferences { config_path().and_then(|p|std::fs::read(p).ok()).and_then(|b|serde_json::from_slice(&b).ok()).unwrap_or_default() }
fn save_preferences(app: &mut App) {
    let data=Preferences{favorites:app.favorites.clone(),preview_text:app.preview_text.clone(),size:app.size};if data==app.last_saved{return}
    if let Some(path)=config_path() { if let Some(parent)=path.parent() { if std::fs::create_dir_all(parent).is_ok() {
        let temp=path.with_extension("tmp"); if serde_json::to_vec_pretty(&data).ok().and_then(|b|std::fs::write(&temp,b).ok()).is_some()&&std::fs::rename(temp,path).is_ok(){app.last_saved=data;}
    }}}
}
fn classify_user(path: Option<&Path>) -> bool {
    let Some(path)=path else{return false};
    let text=path.to_string_lossy();
    text.contains("/.local/share/fonts")||text.contains("/.fonts")
}
fn face_from_db(db: &Database, face: &fontdb::FaceInfo, imported: bool) -> Option<Face> {
    let bytes=db.with_face_data(face.id,|data,_index|data.to_vec())?;
    let family=face.families.first().map(|x|x.0.clone()).unwrap_or_else(||face.post_script_name.clone());
    let path=match &face.source{Source::File(p)=>Some(p.clone()),_=>None};
    let style=format!("{:?}",face.style);
    let key=format!("nxfont:{}:{}:{}",family,style,face.weight.0);
    Some(Face{family,style,weight:face.weight.0,path:path.clone(),bytes,key,is_user:classify_user(path.as_deref()),imported})
}
fn load_system_faces() -> Vec<Face> {
    let mut db=Database::new(); db.load_system_fonts();
    let mut seen=HashSet::new(); let mut faces=Vec::new();
    for face in db.faces(){if faces.len()>=MAX_FONTS{break}if let Some(entry)=face_from_db(&db,face,false){if seen.insert(entry.key.clone()){faces.push(entry)}}}
    faces.sort_by(|a,b|a.family.to_lowercase().cmp(&b.family.to_lowercase()).then(a.style.cmp(&b.style)));
    faces
}
fn add_font_definitions(ctx: &egui::Context, faces: &[Face]) {
    let mut defs=egui::FontDefinitions::default();
    for face in faces {
        if defs.font_data.contains_key(&face.key){continue}
        defs.font_data.insert(face.key.clone(),Arc::new(egui::FontData::from_owned(face.bytes.clone())));
        defs.families.insert(egui::FontFamily::Name(Arc::<str>::from(face.key.as_str())),vec![face.key.clone()]);
    }
    ctx.set_fonts(defs);
}
fn has_kz_glyphs(bytes: &[u8]) -> Option<bool> {
    let font=fontdue::Font::from_bytes(bytes,fontdue::FontSettings::default()).ok()?;
    Some("ӘәҒғҚқҢңӨөҰұҮүҺһІі".chars().all(|c|font.lookup_glyph_index(c)!=0))
}
fn import_preview(path: &Path) -> Result<Face,String> {
    let bytes=std::fs::read(path).map_err(|e|format!("Не удалось прочитать файл: {e}"))?;
    let mut db=Database::new();db.load_font_data(bytes);
    let result=db.faces().next().and_then(|f|face_from_db(&db,f,true));result.ok_or_else(||"Файл повреждён или формат не поддерживается. Используйте TTF, OTF или TTC.".into())
}
fn install_user_font(face: &Face) -> Result<PathBuf,String> {
    let source=face.path.as_ref().ok_or("Для этого шрифта исходный файл недоступен для копирования.")?;
    let home=std::env::var_os("HOME").map(PathBuf::from).ok_or("Не удалось определить домашнюю папку.")?;
    let dir=home.join(".local/share/fonts");std::fs::create_dir_all(&dir).map_err(|e|format!("Не удалось создать папку шрифтов: {e}"))?;
    let name=source.file_name().ok_or("У исходного шрифта нет имени файла.")?;let dest=dir.join(name);
    if dest.exists(){return Err(format!("Файл уже существует: {}. Он не был заменён.",dest.display()))}
    std::fs::copy(source,&dest).map_err(|e|format!("Не удалось установить шрифт: {e}"))?;
    let _=std::process::Command::new("fc-cache").arg("-f").arg(&dir).status();Ok(dest)
}
impl Default for App {
    fn default()->Self {
        let prefs=load_preferences();let faces=load_system_faces();
        let preview_text=if prefs.preview_text.is_empty(){PREVIEW.into()}else{prefs.preview_text.clone()};let mut saved=prefs.clone();saved.preview_text=preview_text.clone();saved.size=prefs.size.clamp(12.,96.);Self{faces,selected:None,query:String::new(),preview_text,size:prefs.size.clamp(12.,96.),favorites:prefs.favorites.clone(),status:String::new(),font_defs_dirty:true,confirm_install:None,last_saved:saved}
    }
}
impl App {
    fn filtered_indices(&self)->Vec<usize>{let query=self.query.to_lowercase();self.faces.iter().enumerate().filter(|(_,f)|query.is_empty()||f.family.to_lowercase().contains(&query)||f.style.to_lowercase().contains(&query)).map(|(i,_)|i).collect()}
    fn import(&mut self,path:PathBuf){match import_preview(&path){Ok(mut face)=>{face.path=Some(path.clone());face.is_user=false;self.selected=Some(self.faces.len());self.faces.push(face);self.font_defs_dirty=true;self.status=format!("Добавлен только для предварительного просмотра: {}",path.display())},Err(e)=>self.status=e}}
    fn install_selected(&mut self,index:usize){let Some(face)=self.faces.get(index).cloned() else {self.confirm_install=None;return};if face.imported{self.status="Предварительно открытый файл нельзя устанавливать из приложения как системный шрифт.".into()}else if face.is_user{self.status="Шрифт уже находится в пользовательской папке.".into()}else{match install_user_font(&face){Ok(path)=>{self.status=format!("Шрифт скопирован в {}. Перезапустите приложения, чтобы обновить список.",path.display());if let Some(f)=self.faces.get_mut(index){f.is_user=true;f.path=Some(path)}},Err(e)=>self.status=e}}self.confirm_install=None;}
}
impl eframe::App for App {
    fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
        if self.font_defs_dirty{add_font_definitions(ctx,&self.faces);self.font_defs_dirty=false}
        ctx.set_visuals(egui::Visuals::dark());ctx.style_mut(|s|{s.spacing.button_padding=egui::vec2(12.,8.);s.spacing.item_spacing=egui::vec2(9.,8.);s.visuals.panel_fill=egui::Color32::from_rgb(17,23,33);s.visuals.widgets.inactive.corner_radius=egui::CornerRadius::same(10);s.visuals.widgets.hovered.corner_radius=egui::CornerRadius::same(10);s.visuals.widgets.active.corner_radius=egui::CornerRadius::same(10);s.visuals.selection.bg_fill=egui::Color32::from_rgb(25,145,147);});
        egui::TopBottomPanel::top("header").show(ctx,|ui|{ui.horizontal(|ui|{ui.heading(egui::RichText::new("NexoraFonts").size(27.).strong().color(egui::Color32::from_rgb(104,218,207)));ui.label("Просмотр и подбор шрифтов");ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{ui.label(format!("{} начертаний",self.faces.len()));});});});
        egui::CentralPanel::default().show(ctx,|ui|{
            ui.horizontal(|ui|{ui.add(egui::TextEdit::singleline(&mut self.query).hint_text("Поиск семейства или начертания…").desired_width(280.));if ui.button("＋ Добавить шрифт для просмотра").clicked(){if let Some(p)=rfd::FileDialog::new().add_filter("Файлы шрифтов",&["ttf","otf","ttc"]).pick_file(){self.import(p)}}ui.label("Импорт не устанавливает файл");});
            ui.horizontal(|ui|{ui.label("Текст предпросмотра");ui.add(egui::Slider::new(&mut self.size,12.0..=96.0).suffix(" px"));});ui.add(egui::TextEdit::multiline(&mut self.preview_text).desired_rows(2).hint_text(PREVIEW));
            ui.horizontal(|ui|{ui.label("Проверка қазақша / русский: Әә Ғғ Ққ Ңң Өө Ұұ Үү Һһ Іі");if let Some(i)=self.selected{if let Some(found)=has_kz_glyphs(&self.faces[i].bytes){ui.label(if found{"✓ Все казахские символы найдены"}else{"! Есть отсутствующие казахские символы"});}}});
            ui.separator();ui.columns(2,|cols|{
                cols[0].heading("Установленные шрифты");egui::ScrollArea::vertical().id_salt("fonts").show(&mut cols[0],|ui|{for i in self.filtered_indices(){let face=&self.faces[i];let selected=self.selected==Some(i);let family=egui::FontFamily::Name(Arc::<str>::from(face.key.as_str()));let text=egui::RichText::new(format!("{}  ·  {}",face.family,face.style)).font(egui::FontId::new(15.,family)).color(if selected{egui::Color32::from_rgb(113,223,210)}else{egui::Color32::WHITE});ui.horizontal(|ui|{if ui.selectable_label(selected,text).clicked(){self.selected=Some(i)}if ui.small_button(if self.favorites.contains(&face.key){"★"}else{"☆"}).clicked(){if !self.favorites.insert(face.key.clone()){self.favorites.remove(&face.key);}}});ui.label(egui::RichText::new(&self.preview_text).font(egui::FontId::new(self.size,egui::FontFamily::Name(Arc::<str>::from(face.key.as_str())))));ui.separator();}});
                cols[1].heading("Сведения");if let Some(i)=self.selected{let f=&self.faces[i];cols[1].label(egui::RichText::new(&f.family).size(22.).strong());cols[1].label(format!("Начертание: {} · вес: {}",f.style,f.weight));cols[1].label(if f.imported{"Импортированный файл · только предпросмотр"}else if f.is_user{"Установлен в пользовательской папке"}else{"Системный или общий шрифт"});if let Some(path)=&f.path{cols[1].label(format!("Путь: {}",path.display()));if cols[1].button("Скопировать путь").clicked(){ctx.copy_text(path.to_string_lossy().into_owned())}}cols[1].label("Лицензия не проверялась. Не считайте шрифт разрешённым для коммерческого использования без проверки лицензии.");if !f.imported&&!f.is_user&&cols[1].button("Установить в пользовательскую папку…").clicked(){self.confirm_install=Some(i)}if let Some(i)=self.confirm_install{cols[1].separator();cols[1].label("Установить копию в ~/.local/share/fonts? Исходный системный файл не изменяется.");cols[1].horizontal(|ui|{if ui.button("Подтвердить установку").clicked(){self.install_selected(i)}if ui.button("Отмена").clicked(){self.confirm_install=None}});}}else{cols[1].label("Выберите шрифт, чтобы увидеть сведения и путь.");}
                if !self.status.is_empty(){cols[1].separator();cols[1].label(&self.status);}
            });
            ui.separator();ui.small("Избранное сохраняется локально в ~/.config/nexorafonts. Лицензия каждого шрифта требует отдельной проверки.");
        });save_preferences(self);
    }
}
fn main()->eframe::Result{let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1100.,760.]).with_min_inner_size([820.,600.]),..Default::default()};eframe::run_native("NexoraFonts",options,Box::new(|_|Ok(Box::<App>::default())))}

#[cfg(test)]mod tests{use super::*;#[test]fn reports_missing_kazakh_glyphs(){assert!(has_kz_glyphs(&[0,1,2]).is_none());}#[test]fn corrupt_import_is_reported(){let dir=std::env::temp_dir().join(format!("bad-font-{}",std::process::id()));std::fs::write(&dir,b"not a font").unwrap();assert!(import_preview(&dir).unwrap_err().contains("повреждён"));let _=std::fs::remove_file(dir);}}
