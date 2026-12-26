use std::collections::HashSet;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use serde_json::json;
use tauri::{AppHandle, Emitter, Manager};
use winapi::shared::minwindef::{LPARAM, LRESULT, UINT, WPARAM};
use winapi::um::processthreadsapi::GetCurrentThreadId;
use winapi::um::winuser::{
    CallNextHookEx, GetAsyncKeyState, GetMessageW, PostThreadMessageW, SetWindowsHookExW,
    UnhookWindowsHookEx, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, VK_BACK, VK_CONTROL, VK_DELETE,
    VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LCONTROL, VK_LEFT, VK_LWIN, VK_MENU, VK_NEXT, VK_PRIOR,
    VK_RCONTROL, VK_RETURN, VK_RIGHT, VK_RWIN, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP, WH_KEYBOARD_LL,
    WM_KEYDOWN, WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

use super::NAV_EVENT;
use crate::settings::SettingsStore;

static NAV_ENABLED: AtomicBool = AtomicBool::new(false);
static HOOK_THREAD_ID: Mutex<Option<u32>> = Mutex::new(None);
static APP_HANDLE: OnceLock<AppHandle> = OnceLock::new();

fn consumed_keys() -> &'static Mutex<HashSet<u32>> {
    static SET: OnceLock<Mutex<HashSet<u32>>> = OnceLock::new();
    SET.get_or_init(|| Mutex::new(HashSet::new()))
}

fn key_name(vk: u32) -> Option<String> {
    let key = match vk as i32 {
        0x30..=0x39 | 0x41..=0x5a => return Some(char::from(vk as u8).to_string()),
        0x70..=0x83 => return Some(format!("F{}", vk - 0x6f)),
        VK_LEFT => "ArrowLeft",
        VK_RIGHT => "ArrowRight",
        VK_UP => "ArrowUp",
        VK_DOWN => "ArrowDown",
        VK_RETURN => "Enter",
        VK_ESCAPE => "Escape",
        VK_TAB => "Tab",
        VK_SPACE => "Space",
        VK_BACK => "Backspace",
        VK_DELETE => "Delete",
        VK_HOME => "Home",
        VK_END => "End",
        VK_PRIOR => "PageUp",
        VK_NEXT => "PageDown",
        0xba => ";",
        0xbb => "=",
        0xbc => ",",
        0xbd => "-",
        0xbe => ".",
        0xbf => "/",
        0xc0 => "`",
        0xdb => "[",
        0xdc => "\\",
        0xdd => "]",
        0xde => "'",
        _ => return None,
    };
    Some(key.to_owned())
}

pub fn enable_navigation_keys(app: &AppHandle) {
    let _ = APP_HANDLE.set(app.clone());
    NAV_ENABLED.store(true, Ordering::Relaxed);

    // 已有钩子线程时不再起新线程；NAV_ENABLED 的恢复就够了。
    if HOOK_THREAD_ID
        .lock()
        .expect("hook thread id poisoned")
        .is_some()
    {
        return;
    }

    std::thread::spawn(|| unsafe {
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), null_mut(), 0);
        if hook.is_null() {
            log::error!("SetWindowsHookExW failed");
            return;
        }

        *HOOK_THREAD_ID.lock().expect("hook thread id poisoned") = Some(GetCurrentThreadId());

        let mut msg: MSG = std::mem::zeroed();
        // GetMessageW 收到 WM_QUIT 返回 0 → 消息泵自然退出。
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {}

        UnhookWindowsHookEx(hook);
        *HOOK_THREAD_ID.lock().expect("hook thread id poisoned") = None;
        consumed_keys()
            .lock()
            .expect("consumed keys poisoned")
            .clear();
    });
}

pub fn disable_navigation_keys() {
    NAV_ENABLED.store(false, Ordering::Relaxed);

    // 隐藏窗口时主动通知前端 Ctrl 已松开：隐藏后钩子线程随即退出，
    // 此后真实的 Ctrl keyup 不会再被捕获，否则前端会残留"Ctrl 按下"状态。
    if let Some(app) = APP_HANDLE.get() {
        if let Err(err) = app.emit(
            NAV_EVENT,
            json!({ "type": "keyup", "key": "Control", "ctrlKey": false }),
        ) {
            log::warn!("emit nav event failed: {err:?}");
        }
    }

    let tid = HOOK_THREAD_ID
        .lock()
        .expect("hook thread id poisoned")
        .take();
    if let Some(tid) = tid {
        unsafe {
            PostThreadMessageW(tid, WM_QUIT, 0, 0);
        }
    }
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < 0 || !NAV_ENABLED.load(Ordering::Relaxed) {
        return CallNextHookEx(null_mut(), code, wparam, lparam);
    }

    let kbd = &*(lparam as *const KBDLLHOOKSTRUCT);
    if kbd.flags & LLKHF_INJECTED != 0 {
        return CallNextHookEx(null_mut(), code, wparam, lparam);
    }
    let vk = kbd.vkCode;
    let msg = wparam as UINT;
    let down = matches!(msg, WM_KEYDOWN | WM_SYSKEYDOWN);
    let up = matches!(msg, WM_KEYUP | WM_SYSKEYUP);
    let Some(app) = APP_HANDLE.get() else {
        return CallNextHookEx(null_mut(), code, wparam, lparam);
    };
    let held = |key| (GetAsyncKeyState(key) as u16) & 0x8000 != 0;
    if matches!(vk as i32, VK_CONTROL | VK_LCONTROL | VK_RCONTROL) && (down || up) {
        let _ = app.emit(NAV_EVENT, json!({ "type": if down { "keydown" } else { "keyup" }, "key": "Control", "ctrlKey": down }));
        return CallNextHookEx(null_mut(), code, wparam, lparam);
    }
    let Some(key) = key_name(vk) else {
        return CallNextHookEx(null_mut(), code, wparam, lparam);
    };
    let mut consumed = consumed_keys().lock().expect("consumed keys poisoned");
    if up && consumed.remove(&vk) {
        if key == "Space" {
            let _ = app.emit(
                NAV_EVENT,
                json!({"type":"keyup", "key":" ", "code":"Space"}),
            );
        }
        return 1;
    }
    if !down {
        return CallNextHookEx(null_mut(), code, wparam, lparam);
    }
    let (command, control, alt, shift) = (
        held(VK_LWIN) || held(VK_RWIN),
        held(VK_CONTROL),
        held(VK_MENU),
        held(VK_SHIFT),
    );
    let mut chord = String::new();
    for (name, pressed) in [
        ("Command+", command),
        ("Control+", control),
        ("Alt+", alt),
        ("Shift+", shift),
    ] {
        if pressed {
            chord.push_str(name);
        }
    }
    chord.push_str(&key);
    if !app.state::<SettingsStore>().accepts_panel_chord(&chord) {
        return CallNextHookEx(null_mut(), code, wparam, lparam);
    }
    let repeat = !consumed.insert(vk);
    drop(consumed);
    let (event_key, event_code) = if key == "Space" {
        (" ", "Space")
    } else {
        (key.as_str(), key.as_str())
    };
    let _ = app.emit(
        NAV_EVENT,
        json!({
            "type": "keydown", "key": event_key, "code": event_code, "repeat": repeat,
            "ctrlKey": control, "metaKey": command, "altKey": alt, "shiftKey": shift,
        }),
    );
    1
}
