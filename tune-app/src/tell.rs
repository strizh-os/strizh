//! Once a day a task of Windows starts `--news`: it looks for a new version, says so once, and is gone. Nothing of ours stays in memory for that.
use crate::{put_text, text, update};
use windows::{
    core::{w, Interface, Result, GUID, HSTRING, PCWSTR},
    Data::Xml::Dom::XmlDocument,
    Win32::{
        Foundation::{HWND, PROPERTYKEY},
        System::Com::{CoCreateInstance, CoInitializeEx, IPersistFile, StructuredStorage::PROPVARIANT, CLSCTX_ALL, COINIT_APARTMENTTHREADED, STGM_READWRITE},
        UI::Shell::{IShellLinkW, PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow}, SetCurrentProcessExplicitAppUserModelID, ShellLink},
    },
    UI::Notifications::{ToastNotification, ToastNotificationManager},
};

pub const TUNE: PCWSTR = w!("Strizh.Tune");
pub const CATALOG: PCWSTR = w!("Strizh.Catalog");
pub const GUIDE: PCWSTR = w!("Strizh.Guide");
const STATE: &str = r"Software\Strizh";
/// PKEY_AppUserModel_ID
const ID: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3), pid: 5 };

/// Both windows are one program, so Windows would show them under one name and picture. The shortcuts carry the same names.
pub fn name(id: PCWSTR) { let _ = unsafe { SetCurrentProcessExplicitAppUserModelID(id) }; }

/// The bar reads the name of the window, and Windows does not tell others the name of the process.
pub fn name_window(h: isize, id: PCWSTR) {
    let Ok(id) = (unsafe { id.to_string() }) else { return };
    let Ok(store) = (unsafe { SHGetPropertyStoreForWindow::<IPropertyStore>(HWND(h as *mut _)) }) else { return };
    let _ = unsafe { store.SetValue(&ID, &PROPVARIANT::from(id.as_str())) };
}

/// `--label shortcut name`: Windows takes the name for the bar and for notifications from the shortcut in the menu.
pub fn label(shortcut: &str, id: &str) -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_ALL)?;
        let file: IPersistFile = link.cast()?;
        file.Load(&HSTRING::from(shortcut), STGM_READWRITE)?;
        let store: IPropertyStore = link.cast()?;
        store.SetValue(&ID, &PROPVARIANT::from(id))?;
        store.Commit()?;
        file.Save(&HSTRING::from(shortcut), true)
    }
}

/// Another picture for a shortcut.
pub fn picture(shortcut: &std::path::Path, icon: &std::path::Path) -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_ALL)?;
        let (file, to): (IPersistFile, _) = (link.cast()?, HSTRING::from(shortcut));
        file.Load(&to, STGM_READWRITE)?;
        link.SetIconLocation(&HSTRING::from(icon), 0)?;
        file.Save(&to, true)
    }
}

pub fn news() {
    let v = update::look();
    let Some(version) = v["new"]["version"].as_str() else { return };
    // Once for each version. After that it is only seen in the settings.
    if text(STATE, "told").as_deref() == Some(version) { return; }
    let note = v["new"]["notes"][0].as_str().unwrap_or("Обновится всё сразу, ваши файлы и настройки останутся на месте");
    if toast(&format!("Вышла новая версия Стрижа: {version}"), note).is_ok() { put_text(STATE, "told", version); }
}
fn plain(s: &str) -> String { s.chars().take(200).filter(|c| !c.is_control()).map(|c| match c { '&' => "&amp;".into(), '<' => "&lt;".into(), '>' => "&gt;".into(), '"' => "&quot;".into(), c => c.to_string() }).collect() }
/// `strizh:` only opens the settings at the update and takes nothing from the link.
fn sheet(title: &str, words: &str) -> String {
    format!(r#"<toast activationType="protocol" launch="strizh:"><visual><binding template="ToastGeneric"><text>{}</text><text>{}</text></binding></visual><actions><action content="Посмотреть" activationType="protocol" arguments="strizh:"/><action content="Потом" activationType="system" arguments="dismiss"/></actions></toast>"#, plain(title), plain(words))
}
fn toast(title: &str, words: &str) -> Result<()> {
    let x = XmlDocument::new()?;
    x.LoadXml(&HSTRING::from(sheet(title, words)))?;
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from("Strizh.Tune"))?.Show(&ToastNotification::CreateToastNotification(&x)?)
}

#[cfg(test)]
mod tests {
    #[test]
    fn words_of_the_news_stay_words() {
        assert!(super::sheet("a", "<b>&\"\n").contains("<text>&lt;b&gt;&amp;&quot;</text>"));
    }
}
