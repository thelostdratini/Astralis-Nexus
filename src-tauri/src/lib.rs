//! Casca do Astralis Nexus: abre a janela (ou o app de Android), liga a tela ao núcleo e cuida do que é do sistema.
use nucleo::{trancar, Mesa};
use serde_json::{json, Value};
use std::{sync::Mutex, time::Duration};
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};
#[cfg(desktop)]
use tauri::WebviewWindow;

struct Estado(Mutex<Mesa>);

#[tauri::command(async)]
fn api(app: AppHandle, estado: State<Estado>, nome: String, args: Value) -> Result<Value, String> {
    match nome.as_str() {
        "janela" => { #[cfg(desktop)] janela(&app, &estado, args["acao"].as_str().unwrap_or("")); Ok(Value::Null) }
        "abrirPasta" => { let p = trancar(&estado.0).loja.pasta.clone(); tauri_plugin_opener::open_path(p, None::<&str>).map_err(|e| e.to_string())?; Ok(Value::Null) }
        #[cfg(desktop)]
        "enviarArquivo" => {
            let f = trancar(&estado.0).api("exportar", &args)?; let (n, d) = (f["nome"].as_str().unwrap_or_default(), f["dados"].as_str().unwrap_or_default());
            let pasta = app.path().download_dir().map_err(|e| e.to_string())?; let base = n.trim_end_matches(".astralis"); let mut arq = pasta.join(n); let mut i = 2; while arq.exists() { arq = pasta.join(format!("{base} ({i}).astralis")); i += 1; }
            std::fs::create_dir_all(&pasta).and_then(|_| std::fs::write(&arq, nucleo::troca::bytes(d))).map_err(|e| format!("Não consegui guardar o arquivo em Downloads.\n{e}"))?;
            let _ = tauri_plugin_opener::reveal_item_in_dir(&arq); Ok(json!(arq.file_name().unwrap_or_default().to_string_lossy()))
        }
        "baixar" => { use tauri_plugin_opener::OpenerExt; app.opener().open_url(nucleo::atualizacao::PAGINA, None::<&str>).map_err(|e| e.to_string())?; Ok(Value::Null) }
        #[cfg(mobile)]
        "baixarApp" => { nucleo::atualizacao::baixar_app(&app.path().app_cache_dir().map_err(|e| e.to_string())?.join("atualizar").join("AstralisNexus.apk"))?; Ok(json!({})) }
        #[cfg(mobile)]
        "chegou" => Ok(json!(nucleo::atualizacao::CHEGOU.load(std::sync::atomic::Ordering::Relaxed))),
        #[cfg(windows)]
        "instalar" => {
            let n = trancar(&estado.0).nova().ok_or("Procure a atualização de novo.")?; nucleo::atualizacao::instalar(&n)?; trancar(&estado.0).salvar_pendente();
            let exe = std::env::current_exe().map_err(|e| e.to_string())?; std::process::Command::new(exe).args(std::env::args_os().skip(1)).spawn().map_err(|_| "Atualizado! Feche e abra o Astralis Nexus de novo.")?; app.exit(0); Ok(json!({}))
        }
        _ => nucleo::chamar(&estado.0, &nome, &args),
    }
}

#[cfg(desktop)]
fn janela(app: &AppHandle, estado: &Estado, acao: &str) {
    let Some(w) = app.get_webview_window("main") else { return };
    let _ = match acao {
        "minimizar" => w.minimize(), "maximizar" => if w.is_maximized().unwrap_or(false) { w.unmaximize() } else { w.maximize() }, "fechar" => w.close(), "fecharJa" => { app.exit(0); Ok(()) }
        "bordas" | "pronta" => { bordas(&w, &trancar(&estado.0).cfg.bordas.clone()); if acao == "pronta" { mostrar(&w); } Ok(()) } _ => Ok(()),
    };
}
#[cfg(desktop)]
fn mostrar(w: &WebviewWindow) { if !w.is_visible().unwrap_or(true) { let _ = w.show(); let _ = w.set_focus(); } }

/// barra do topo da janela: normal, "sem" ou "pretas"
#[cfg(desktop)]
fn bordas(w: &WebviewWindow, modo: &str) {
    let _ = w.set_decorations(modo != "sem"); let _ = w.set_shadow(true);
    #[cfg(windows)]
    if let Ok(h) = w.hwnd() {
        // 20 = modo escuro (Windows 10), 34 = contorno, 35 = fundo da barra, 36 = texto; -1 é o padrão do Windows
        let p = modo == "pretas"; for (a, v) in [(20, p as i32), (34, if p { 0 } else { -1 }), (35, if p { 0 } else { -1 }), (36, if p { 0xFFFFFF } else { -1 })] { unsafe { windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(h.0 as _, a, &v as *const i32 as _, 4); } }
    }
}
/// quando nem a janela abre, uma caixa simples do Windows diz por quê
#[cfg(windows)]
fn erro(t: &str) { let l = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>(); let (t, c) = (l(t), l("Astralis Nexus")); unsafe { windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), 0x30); } }
#[cfg(not(windows))]
fn erro(t: &str) { eprintln!("{t}") }

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn abrir() {
    #[cfg(windows)]
    if tauri::webview_version().is_err() { erro("Falta o WebView2, que desenha as telas do Astralis Nexus. Ele é gratuito e da Microsoft.\n\nBaixe em: go.microsoft.com/fwlink/p/?LinkId=2124703\nInstale e abra o Astralis Nexus de novo."); return; }
    let r = tauri::Builder::default().plugin(tauri_plugin_opener::init()).invoke_handler(tauri::generate_handler![api])
        .setup(|app| {
            let a: Vec<String> = std::env::args().collect();
            let pasta = if cfg!(mobile) { app.path().app_data_dir()? } else if a.len() == 3 && a[1] == "--dados" { std::path::absolute(&a[2])? } else { app.path().document_dir()?.join("Astralis Nexus") };
            let mesa = match Mesa::abrir(&pasta, cfg!(mobile)) { Ok(m) => m, Err(e) => { erro(&e); std::process::exit(1) } };
            app.manage(Estado(Mutex::new(mesa)));
            let w = WebviewWindowBuilder::new(app, "main", WebviewUrl::default());
            #[cfg(desktop)]
            let w = w.title("Astralis Nexus").inner_size(1280.0, 850.0).min_inner_size(420.0, 560.0).center().visible(false).background_color(tauri::window::Color(28, 35, 56, 255));
            let w = w.build()?; #[cfg(mobile)] let _ = &w;
            #[cfg(desktop)]
            { let w = w.clone(); std::thread::spawn(move || { std::thread::sleep(Duration::from_secs(5)); mostrar(&w); }); }
            let h = app.handle().clone(); std::thread::spawn(move || loop { std::thread::sleep(Duration::from_millis(250)); Mesa::salvar_se_mudou(&h.state::<Estado>().0); });
            #[cfg(windows)]
            std::thread::spawn(nucleo::atualizacao::limpar);
            Ok(())
        })
        .on_window_event(|w, e| if let tauri::WindowEvent::CloseRequested { api, .. } = e {
            if !trancar(&w.state::<Estado>().0).salvar_pendente() { api.prevent_close(); if let Some(j) = w.app_handle().get_webview_window("main") { let _ = j.eval("fecharSemSalvar()"); } }
        })
        .run(tauri::generate_context!());
    if let Err(e) = r { erro(&format!("Não consegui abrir o programa.\n{e}")); }
}
