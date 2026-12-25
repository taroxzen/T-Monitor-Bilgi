//! Bu uygulama için NVIDIA G-SYNC'i kapatır (yalnızca hdcp-check.exe için).
//!
//! NVIDIA sürücüsü, G-SYNC açık olduğunda her OpenGL/DirectX penceresine "G-SYNC / NORMAL"
//! gösterge katmanı çizer. Burada NVAPI DRS ile `hdcp-check.exe` için sürücüde özel bir uygulama
//! profili oluşturulur ve şu ayarlar yapılır:
//!   * G-SYNC - Uygulama Durumu  (VRR_APP_OVERRIDE)  = FORCE_OFF
//!   * G-SYNC - Uygulama Modu    (VRR_MODE)          = KAPALI
//!   * G-SYNC - Gösterge Katmanı (VRR_FEATURE_INDICATOR) = KAPALI
//! Global G-SYNC ayarına ve oyunlara dokunulmaz.
//! Profil kaydetmek (SaveSettings) yönetici izni gerektirir; bu yüzden ilk çalıştırmada uygulama
//! kendini `--apply-nv-profile` parametresiyle bir kez yükseltilmiş (UAC) olarak başlatır. Profil
//! kaydedildikten sonraki açılışlarda izin istenmez.

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::OnceLock;

use windows::core::{s, w, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, FreeLibrary, HMODULE};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

pub const APPLY_PROFILE_ARG: &str = "--apply-nv-profile";
const PROFILE_NAME: &str = "T-Monitor Bilgi";

// NvApiDriverSettings.h
const VRR_FEATURE_INDICATOR_ID: u32 = 0x1094_F157;
const VRR_MODE_ID: u32 = 0x1194_F158;
const VRR_APP_OVERRIDE_ID: u32 = 0x10A8_79CF;
const VRR_FEATURE_INDICATOR_OFF: u32 = 0;
const VRR_MODE_DISABLED: u32 = 0;
const VRR_APP_OVERRIDE_FORCE_OFF: u32 = 1;

const TARGET_SETTINGS: [(u32, u32); 3] = [
    (VRR_APP_OVERRIDE_ID, VRR_APP_OVERRIDE_FORCE_OFF),
    (VRR_MODE_ID, VRR_MODE_DISABLED),
    (VRR_FEATURE_INDICATOR_ID, VRR_FEATURE_INDICATOR_OFF),
];

// nvapi_QueryInterface kimlikleri
const NVAPI_INITIALIZE: u32 = 0x0150_E828;
const NVAPI_UNLOAD: u32 = 0xD22B_DD7E;
const NVAPI_DRS_CREATE_SESSION: u32 = 0x0694_D52E;
const NVAPI_DRS_DESTROY_SESSION: u32 = 0xDAD9_CFF8;
const NVAPI_DRS_LOAD_SETTINGS: u32 = 0x375D_BD6B;
const NVAPI_DRS_SAVE_SETTINGS: u32 = 0xFCBC_7E14;
const NVAPI_DRS_FIND_APPLICATION_BY_NAME: u32 = 0xEEE5_66B2;
const NVAPI_DRS_FIND_PROFILE_BY_NAME: u32 = 0x7E4A_9A0B;
const NVAPI_DRS_CREATE_PROFILE: u32 = 0xCC17_6068;
const NVAPI_DRS_CREATE_APPLICATION: u32 = 0x4347_A9DE;
const NVAPI_DRS_GET_SETTING: u32 = 0x73BF_8338;
const NVAPI_DRS_SET_SETTING: u32 = 0x577D_D202;

const NVAPI_OK: i32 = 0;
const NVAPI_INVALID_USER_PRIVILEGE: i32 = -137;

const UNICODE_MAX: usize = 2048;

#[repr(C)]
struct NvdrsProfileV1 {
    version: u32,
    profile_name: [u16; UNICODE_MAX],
    gpu_support: u32,
    is_predefined: u32,
    num_of_apps: u32,
    num_of_settings: u32,
}

#[repr(C)]
struct NvdrsApplicationV1 {
    version: u32,
    is_predefined: u32,
    app_name: [u16; UNICODE_MAX],
    user_friendly_name: [u16; UNICODE_MAX],
    launcher: [u16; UNICODE_MAX],
}

#[repr(C)]
struct NvdrsSettingV1 {
    version: u32,
    setting_name: [u16; UNICODE_MAX],
    setting_id: u32,
    setting_type: u32,
    setting_location: u32,
    is_current_predefined: u32,
    is_predefined_valid: u32,
    predefined_value: [u32; 1025], // union { u32, binary(4+4096), wstring(4096) }
    current_value: [u32; 1025],
}

const fn nv_version<T>(ver: u32) -> u32 {
    std::mem::size_of::<T>() as u32 | (ver << 16)
}

type Handle = *mut c_void;
type QueryInterfaceFn = unsafe extern "C" fn(u32) -> *const c_void;
type VoidFn = unsafe extern "C" fn() -> i32;
type CreateSessionFn = unsafe extern "C" fn(*mut Handle) -> i32;
type SessionFn = unsafe extern "C" fn(Handle) -> i32;
type FindAppFn = unsafe extern "C" fn(Handle, *const u16, *mut Handle, *mut NvdrsApplicationV1) -> i32;
type FindProfileFn = unsafe extern "C" fn(Handle, *const u16, *mut Handle) -> i32;
type CreateProfileFn = unsafe extern "C" fn(Handle, *mut NvdrsProfileV1, *mut Handle) -> i32;
type CreateAppFn = unsafe extern "C" fn(Handle, Handle, *mut NvdrsApplicationV1) -> i32;
type GetSettingFn = unsafe extern "C" fn(Handle, Handle, u32, *mut NvdrsSettingV1) -> i32;
type SetSettingFn = unsafe extern "C" fn(Handle, Handle, *mut NvdrsSettingV1) -> i32;

#[derive(Debug)]
enum ApplyError {
    NoNvidia,
    NeedsAdmin,
    Nvapi(&'static str, i32),
}

fn to_wide_fixed(s: &str) -> [u16; UNICODE_MAX] {
    let mut buf = [0u16; UNICODE_MAX];
    for (i, c) in s.encode_utf16().take(UNICODE_MAX - 1).enumerate() {
        buf[i] = c;
    }
    buf
}

fn exe_name() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()))
        .unwrap_or_else(|| "t-monitor-bilgi.exe".to_owned())
}

fn state_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("t-monitor-bilgi"))
}

fn log_line(msg: &str) {
    if let Some(dir) = state_dir() {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("gsync.log"), msg);
    }
}

struct NvApi {
    module: HMODULE,
    qi: QueryInterfaceFn,
}

impl NvApi {
    fn load() -> Option<Self> {
        unsafe {
            let module = LoadLibraryW(w!("nvapi64.dll")).ok()?;
            let Some(qi_ptr) = GetProcAddress(module, s!("nvapi_QueryInterface")) else {
                let _ = FreeLibrary(module);
                return None;
            };
            let qi: QueryInterfaceFn = std::mem::transmute(qi_ptr);
            let api = Self { module, qi };
            let init: VoidFn = api.func(NVAPI_INITIALIZE)?;
            if init() != NVAPI_OK {
                return None;
            }
            Some(api)
        }
    }

    unsafe fn func<T: Copy>(&self, id: u32) -> Option<T> {
        let ptr = (self.qi)(id);
        if ptr.is_null() {
            None
        } else {
            Some(std::mem::transmute_copy::<*const c_void, T>(&ptr))
        }
    }
}

impl Drop for NvApi {
    fn drop(&mut self) {
        unsafe {
            if let Some(unload) = self.func::<VoidFn>(NVAPI_UNLOAD) {
                unload();
            }
            let _ = FreeLibrary(self.module);
        }
    }
}

macro_rules! nvfn {
    ($api:expr, $ty:ty, $id:expr, $name:literal) => {
        $api.func::<$ty>($id).ok_or(ApplyError::Nvapi($name, -1))?
    };
}

/// Profili oluşturur/günceller. `Ok(true)` = değişiklik kaydedildi, `Ok(false)` = zaten doğru.
fn apply_profile() -> Result<bool, ApplyError> {
    let api = NvApi::load().ok_or(ApplyError::NoNvidia)?;
    unsafe {
        let create_session = nvfn!(api, CreateSessionFn, NVAPI_DRS_CREATE_SESSION, "CreateSession");
        let destroy_session = nvfn!(api, SessionFn, NVAPI_DRS_DESTROY_SESSION, "DestroySession");
        let load_settings = nvfn!(api, SessionFn, NVAPI_DRS_LOAD_SETTINGS, "LoadSettings");
        let save_settings = nvfn!(api, SessionFn, NVAPI_DRS_SAVE_SETTINGS, "SaveSettings");
        let find_app = nvfn!(api, FindAppFn, NVAPI_DRS_FIND_APPLICATION_BY_NAME, "FindApplicationByName");
        let find_profile = nvfn!(api, FindProfileFn, NVAPI_DRS_FIND_PROFILE_BY_NAME, "FindProfileByName");
        let create_profile = nvfn!(api, CreateProfileFn, NVAPI_DRS_CREATE_PROFILE, "CreateProfile");
        let create_app = nvfn!(api, CreateAppFn, NVAPI_DRS_CREATE_APPLICATION, "CreateApplication");
        let get_setting = nvfn!(api, GetSettingFn, NVAPI_DRS_GET_SETTING, "GetSetting");
        let set_setting = nvfn!(api, SetSettingFn, NVAPI_DRS_SET_SETTING, "SetSetting");

        let mut session: Handle = std::ptr::null_mut();
        let st = create_session(&mut session);
        if st != NVAPI_OK {
            return Err(ApplyError::Nvapi("CreateSession", st));
        }

        let result = (|| -> Result<bool, ApplyError> {
            let st = load_settings(session);
            if st != NVAPI_OK {
                return Err(ApplyError::Nvapi("LoadSettings", st));
            }

            let exe = exe_name();
            let exe_w = to_wide_fixed(&exe);
            let mut changed = false;

            // 1) Uygulama bir profile bağlı mı?
            let mut profile: Handle = std::ptr::null_mut();
            let mut app: Box<NvdrsApplicationV1> = Box::new(std::mem::zeroed());
            app.version = nv_version::<NvdrsApplicationV1>(1);
            let st = find_app(session, exe_w.as_ptr(), &mut profile, &mut *app);

            if st != NVAPI_OK || profile.is_null() {
                // 2) Kendi profilimizi bul veya oluştur, uygulamayı ekle
                let prof_w = to_wide_fixed(PROFILE_NAME);
                profile = std::ptr::null_mut();
                if find_profile(session, prof_w.as_ptr(), &mut profile) != NVAPI_OK || profile.is_null() {
                    let mut prof: Box<NvdrsProfileV1> = Box::new(std::mem::zeroed());
                    prof.version = nv_version::<NvdrsProfileV1>(1);
                    prof.profile_name = prof_w;
                    prof.gpu_support = 0b1; // GeForce
                    let st = create_profile(session, &mut *prof, &mut profile);
                    if st != NVAPI_OK {
                        return Err(ApplyError::Nvapi("CreateProfile", st));
                    }
                }

                let mut new_app: Box<NvdrsApplicationV1> = Box::new(std::mem::zeroed());
                new_app.version = nv_version::<NvdrsApplicationV1>(1);
                new_app.app_name = exe_w;
                new_app.user_friendly_name = to_wide_fixed(PROFILE_NAME);
                let st = create_app(session, profile, &mut *new_app);
                if st != NVAPI_OK {
                    return Err(ApplyError::Nvapi("CreateApplication", st));
                }
                changed = true;
            }

            // 3) G-SYNC ayarlarını profile yaz
            for (id, value) in TARGET_SETTINGS {
                let mut cur: Box<NvdrsSettingV1> = Box::new(std::mem::zeroed());
                cur.version = nv_version::<NvdrsSettingV1>(1);
                let st = get_setting(session, profile, id, &mut *cur);
                let already = st == NVAPI_OK
                    && cur.setting_location == 0 // NVDRS_CURRENT_PROFILE_LOCATION
                    && cur.current_value[0] == value;
                if already {
                    continue;
                }

                let mut set: Box<NvdrsSettingV1> = Box::new(std::mem::zeroed());
                set.version = nv_version::<NvdrsSettingV1>(1);
                set.setting_id = id;
                set.setting_type = 0; // NVDRS_DWORD_TYPE
                set.current_value[0] = value;
                let st = set_setting(session, profile, &mut *set);
                if st != NVAPI_OK {
                    return Err(ApplyError::Nvapi("SetSetting", st));
                }
                changed = true;
            }

            if changed {
                let st = save_settings(session);
                if st == NVAPI_INVALID_USER_PRIVILEGE {
                    return Err(ApplyError::NeedsAdmin);
                }
                if st != NVAPI_OK {
                    return Err(ApplyError::Nvapi("SaveSettings", st));
                }
            }
            Ok(changed)
        })();

        destroy_session(session);
        result
    }
}

/// Uygulamayı yükseltilmiş olarak `--apply-nv-profile` ile çalıştırır. `Some(true)` = başarılı,
/// `Some(false)` = başarısız, `None` = kullanıcı UAC'yi reddetti / başlatılamadı.
fn run_elevated_helper() -> Option<bool> {
    let exe = std::env::current_exe().ok()?;
    let exe_w: Vec<u16> = exe.as_os_str().to_string_lossy().encode_utf16().chain(Some(0)).collect();
    let params_w: Vec<u16> = APPLY_PROFILE_ARG.encode_utf16().chain(Some(0)).collect();

    unsafe {
        let mut info = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS,
            lpVerb: w!("runas"),
            lpFile: PCWSTR(exe_w.as_ptr()),
            lpParameters: PCWSTR(params_w.as_ptr()),
            nShow: SW_HIDE.0,
            ..Default::default()
        };
        if ShellExecuteExW(&mut info).is_err() || info.hProcess.is_invalid() {
            return None;
        }
        WaitForSingleObject(info.hProcess, 30_000);
        let mut code = 1u32;
        let _ = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
        Some(code == 0)
    }
}

/// `--apply-nv-profile` modu (yükseltilmiş yardımcı süreç). Süreç çıkış kodunu döndürür.
pub fn run_apply_mode() -> i32 {
    match apply_profile() {
        Ok(changed) => {
            log_line(&format!("OK (changed={changed})"));
            0
        }
        Err(e) => {
            log_line(&format!("ERR {e:?}"));
            1
        }
    }
}

static STATUS: OnceLock<String> = OnceLock::new();

/// Pencere oluşturulmadan önce çağrılır; sürücü profili GL bağlamı açılırken okunur.
pub fn ensure_disabled_for_app() {
    let status = match apply_profile() {
        Ok(_) => "G-SYNC // KAPALI".to_owned(),
        Err(ApplyError::NoNvidia) => "GPU // AMD / INTEL (G-SYNC YOK)".to_owned(),
        Err(ApplyError::NeedsAdmin) => {
            let declined = state_dir().map(|d| d.join("gsync_uac_declined"));
            if declined.as_ref().map(|p| p.exists()).unwrap_or(false) {
                "G-SYNC // YÖNETİCİ İZNİ GEREKLİ".to_owned()
            } else {
                match run_elevated_helper() {
                    Some(true) => "G-SYNC // KAPALI".to_owned(),
                    Some(false) => "G-SYNC // PROFİL YAZILAMADI".to_owned(),
                    None => {
                        if let Some(p) = declined {
                            let _ = std::fs::create_dir_all(p.parent().unwrap());
                            let _ = std::fs::write(p, b"1");
                        }
                        "G-SYNC // YÖNETİCİ İZNİ GEREKLİ".to_owned()
                    }
                }
            }
        }
        Err(ApplyError::Nvapi(step, code)) => format!("G-SYNC // HATA ({step} {code})"),
    };
    let _ = STATUS.set(status);
}

pub fn status_label() -> &'static str {
    STATUS.get().map(|s| s.as_str()).unwrap_or("G-SYNC // —")
}
