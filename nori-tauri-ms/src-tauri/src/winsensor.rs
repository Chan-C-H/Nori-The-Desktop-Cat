// Nori's eyes on Windows, built into the app (the Electron and earlier Tauri versions ran a
// PowerShell script for this). Every ~0.3 s it lists the visible app windows (front to back),
// every ~3 s the positions of the desktop icons, and it notices left-clicks ~30 times a second.
// It produces the same JSON lines the PowerShell script printed, so the rest of Nori is unchanged.
// All rectangles are in physical screen pixels; Nori converts them to its own coordinates.
#![allow(non_snake_case, clippy::upper_case_acronyms)]

use std::ffi::c_void;

type HWND = isize;
type HANDLE = isize;

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct RECT {
    l: i32,
    t: i32,
    r: i32,
    b: i32,
}
#[repr(C)]
#[derive(Default)]
struct POINT {
    x: i32,
    y: i32,
}

#[link(name = "user32")]
extern "system" {
    fn EnumWindows(cb: extern "system" fn(HWND, isize) -> i32, l: isize) -> i32;
    fn IsWindowVisible(h: HWND) -> i32;
    fn IsIconic(h: HWND) -> i32;
    fn GetWindowTextLengthW(h: HWND) -> i32;
    fn GetWindowThreadProcessId(h: HWND, pid: *mut u32) -> u32;
    fn GetWindowLongW(h: HWND, idx: i32) -> i32;
    fn GetWindowRect(h: HWND, r: *mut RECT) -> i32;
    fn GetClassNameW(h: HWND, s: *mut u16, n: i32) -> i32;
    fn GetAsyncKeyState(k: i32) -> i16;
    fn FindWindowW(c: *const u16, t: *const u16) -> HWND;
    fn FindWindowExW(p: HWND, after: HWND, c: *const u16, t: *const u16) -> HWND;
    fn SendMessageW(h: HWND, m: u32, w: usize, l: isize) -> isize;
    fn ClientToScreen(h: HWND, p: *mut POINT) -> i32;
}
#[link(name = "dwmapi")]
extern "system" {
    fn DwmGetWindowAttribute(h: HWND, a: u32, out: *mut c_void, n: u32) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> HANDLE;
    fn VirtualAllocEx(p: HANDLE, a: *mut c_void, size: usize, kind: u32, prot: u32) -> *mut c_void;
    fn VirtualFreeEx(p: HANDLE, a: *mut c_void, size: usize, kind: u32) -> i32;
    fn WriteProcessMemory(p: HANDLE, a: *mut c_void, buf: *const c_void, n: usize, done: *mut usize) -> i32;
    fn ReadProcessMemory(p: HANDLE, a: *const c_void, buf: *mut c_void, n: usize, done: *mut usize) -> i32;
    fn CloseHandle(h: HANDLE) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
fn class_of(h: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(h, buf.as_mut_ptr(), 128) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

struct Collect {
    self_pid: u32,
    out: Vec<String>,
}

extern "system" fn each_window(h: HWND, l: isize) -> i32 {
    let c = unsafe { &mut *(l as *mut Collect) };
    unsafe {
        if IsWindowVisible(h) == 0 || IsIconic(h) != 0 || GetWindowTextLengthW(h) == 0 {
            return 1;
        }
        if GetWindowLongW(h, -20) & 0x80 != 0 {
            return 1; // WS_EX_TOOLWINDOW (tooltips, palettes)
        }
        let mut cloaked: i32 = 0;
        if DwmGetWindowAttribute(h, 14, &mut cloaked as *mut i32 as *mut c_void, 4) == 0 && cloaked != 0 {
            return 1; // hidden Store apps / windows on other virtual desktops
        }
        let cls = class_of(h);
        if matches!(cls.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
            return 1;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, &mut pid);
        if pid == c.self_pid {
            return 1;
        }
        let mut r = RECT::default();
        // the visible frame, without the invisible resize border
        if DwmGetWindowAttribute(h, 9, &mut r as *mut RECT as *mut c_void, 16) != 0 {
            GetWindowRect(h, &mut r);
        }
        let (w, hh) = (r.r - r.l, r.b - r.t);
        if w < 160 || hh < 60 {
            return 1;
        }
        c.out.push(format!(r#"{{"id":{},"app":"window","x":{},"y":{},"w":{},"h":{}}}"#, h, r.l, r.t, w, hh));
    }
    1
}

/// Visible top-level app windows, front to back (EnumWindows walks the Z order from the top).
pub fn windows_json(self_pid: u32) -> String {
    let mut c = Collect { self_pid, out: Vec::new() };
    unsafe { EnumWindows(each_window, &mut c as *mut Collect as isize) };
    format!("[{}]", c.out.join(","))
}

/// The desktop's icon list view lives under Progman, or under a WorkerW when a slideshow wallpaper is on.
fn desktop_list_view() -> HWND {
    unsafe {
        let def_cls = wide("SHELLDLL_DefView");
        let mut def = FindWindowExW(FindWindowW(wide("Progman").as_ptr(), std::ptr::null()), 0, def_cls.as_ptr(), std::ptr::null());
        if def == 0 {
            let worker = wide("WorkerW");
            let mut w: HWND = 0;
            loop {
                w = FindWindowExW(0, w, worker.as_ptr(), std::ptr::null());
                if w == 0 {
                    break;
                }
                def = FindWindowExW(w, 0, def_cls.as_ptr(), std::ptr::null());
                if def != 0 {
                    break;
                }
            }
        }
        if def == 0 {
            return 0;
        }
        FindWindowExW(def, 0, wide("SysListView32").as_ptr(), std::ptr::null())
    }
}

/// Rectangle of each desktop icon picture. Explorer's list view writes the answer into
/// Explorer's own memory, so Nori lends it a 16-byte buffer there and reads it back.
pub fn icons_json() -> Result<String, String> {
    unsafe {
        let lv = desktop_list_view();
        if lv == 0 {
            return Ok("[]".into());
        }
        let n = SendMessageW(lv, 0x1004, 0, 0) as i32; // LVM_GETITEMCOUNT
        let mut pid = 0u32;
        GetWindowThreadProcessId(lv, &mut pid);
        // PROCESS_VM_OPERATION | PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_QUERY_INFORMATION
        let proc_ = OpenProcess(0x0008 | 0x0010 | 0x0020 | 0x0400, 0, pid);
        if proc_ == 0 {
            return Err("could not open Explorer".into());
        }
        let mem = VirtualAllocEx(proc_, std::ptr::null_mut(), 16, 0x1000 | 0x2000, 0x04);
        if mem.is_null() {
            CloseHandle(proc_);
            return Err("no buffer in Explorer".into());
        }
        let mut out = Vec::new();
        let mut done = 0usize;
        for i in 0..n.clamp(0, 200) {
            let mut r = RECT { l: 1, ..Default::default() }; // LVIR_ICON
            WriteProcessMemory(proc_, mem, &r as *const RECT as *const c_void, 16, &mut done);
            SendMessageW(lv, 0x100E, i as usize, mem as isize); // LVM_GETITEMRECT
            ReadProcessMemory(proc_, mem, &mut r as *mut RECT as *mut c_void, 16, &mut done);
            let mut a = POINT { x: r.l, y: r.t };
            ClientToScreen(lv, &mut a);
            let (w, h) = (r.r - r.l, r.b - r.t);
            if w < 16 || h < 16 {
                continue;
            }
            out.push(format!(r#"{{"n":"icon {}","x":{},"y":{},"w":{},"h":{}}}"#, i, a.x, a.y, w, h));
        }
        VirtualFreeEx(proc_, mem, 0, 0x8000);
        CloseHandle(proc_);
        Ok(format!("[{}]", out.join(",")))
    }
}

/// True while the left mouse button is held down.
pub fn left_down() -> bool {
    (unsafe { GetAsyncKeyState(1) } as u16 & 0x8000) != 0
}
