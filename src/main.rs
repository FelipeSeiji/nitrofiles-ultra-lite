use std::{
    env,
    ffi::{CString, OsString},
    fs,
    os::unix::ffi::OsStrExt,
    path::PathBuf,
    process::Command,
    ptr,
};
use x11_dl::xlib::*;
const BG: u64 = 0x101920;
const BAR: u64 = 0x17252f;
const GREEN: u64 = 0x63e2bc;
const FG: u64 = 0xe8f0f4;
const DIM: u64 = 0xa0b4c3;
#[derive(Default)]
struct Browser {
    dir: PathBuf,
    files: Vec<(bool, OsString)>,
    sel: usize,
    top: usize,
    hidden: bool,
    clip: Option<(PathBuf, bool)>,
    msg: String,
    mode: u8,
    input: String,
}
impl Browser {
    fn load(&mut self, path: PathBuf) {
        let result = (|| {
            let mut items = Vec::new();
            for entry in fs::read_dir(&path)? {
                let e = entry?;
                let n = e.file_name();
                if self.hidden || !n.as_bytes().starts_with(b".") {
                    items.push((!e.file_type()?.is_dir(), n))
                }
            }
            items.sort_unstable();
            Ok::<_, std::io::Error>(items)
        })();
        match result {
            Ok(items) => {
                self.files = items;
                self.dir = path;
                self.sel = 0;
                self.top = 0
            }
            Err(e) => self.msg = e.to_string(),
        }
    }
    fn current(&self) -> Option<PathBuf> {
        self.files.get(self.sel).map(|v| self.dir.join(&v.1))
    }
    fn command(&mut self, k: u64, ctrl: bool, ch: &str, rows: usize) -> Result<(), String> {
        self.msg.clear();
        if self.mode != 0 {
            match k {
                0xff1b => self.mode = 0,
                0xff08 => {
                    self.input.pop();
                }
                0xff0d => {
                    let mode = self.mode;
                    self.mode = 0;
                    if mode == 3 {
                        let p = self.current().ok_or("Sem seleção")?;
                        run("gio", &["trash", "--"], &[p])?;
                    } else {
                        let s = self.input.as_str();
                        if matches!(s, "" | "." | "..") || s.contains('/') {
                            return Err("Nome inválido".into());
                        }
                        let dest = self.dir.join(s);
                        if mode == 1 {
                            fs::create_dir(dest).map_err(|e| e.to_string())?
                        } else {
                            let src = CString::new(self.current().unwrap().as_os_str().as_bytes())
                                .unwrap();
                            let dst = CString::new(dest.as_os_str().as_bytes()).unwrap();
                            if unsafe {
                                libc::renameat2(
                                    -100,
                                    src.as_ptr(),
                                    -100,
                                    dst.as_ptr(),
                                    libc::RENAME_NOREPLACE,
                                )
                            } != 0
                            {
                                return Err(std::io::Error::last_os_error().to_string());
                            }
                        }
                    }
                    self.load(self.dir.clone())
                }
                _ => {
                    if self.mode != 3 && self.input.len() < 255 && !ch.chars().any(char::is_control)
                    {
                        self.input.push_str(ch)
                    }
                }
            }
            return Ok(());
        }
        match k {
            0xff52 => self.sel = self.sel.saturating_sub(1),
            0xff54 => self.sel += 1,
            0xff55 => self.sel = self.sel.saturating_sub(rows),
            0xff56 => self.sel += rows,
            0xff50 => self.sel = 0,
            0xff57 => self.sel = self.files.len(),
            0xff08 => {
                if let Some(p) = self.dir.parent() {
                    self.load(p.into())
                }
            }
            0xffc2 => self.load(self.dir.clone()),
            104 if ctrl => {
                self.hidden = !self.hidden;
                self.load(self.dir.clone())
            }
            110 if ctrl => {
                self.mode = 1;
                self.input.clear()
            }
            118 if ctrl => {
                let (p, cut) = self.clip.clone().ok_or("Copie ou recorte primeiro")?;
                let dest = self.dir.join(p.file_name().unwrap());
                if dest.symlink_metadata().is_ok() {
                    return Err("Nome já existe".into());
                }
                if cut {
                    run("mv", &["-T", "--update=none-fail", "--"], &[p, dest])?;
                    self.clip = None
                } else {
                    run("cp", &["-aT", "--update=none-fail", "--"], &[p, dest])?
                }
                self.load(self.dir.clone())
            }
            _ => {
                if let Some(p) = self.current() {
                    match k {
                        0xff0d => {
                            if p.is_dir() {
                                self.load(p)
                            } else {
                                Command::new("xdg-open")
                                    .arg(p)
                                    .spawn()
                                    .map_err(|e| e.to_string())?;
                            }
                        }
                        99 | 120 if ctrl => {
                            self.clip = Some((p, k == 120));
                            self.msg = if k == 120 { "Recortado" } else { "Copiado" }.into()
                        }
                        0xffbf => {
                            self.input = p
                                .file_name()
                                .unwrap()
                                .to_str()
                                .ok_or("Nome sem UTF-8")?
                                .into();
                            self.mode = 2
                        }
                        0xffff => self.mode = 3,
                        _ => (),
                    }
                }
            }
        }
        self.sel = self.sel.min(self.files.len().saturating_sub(1));
        Ok(())
    }
}
fn run(cmd: &str, args: &[&str], paths: &[PathBuf]) -> Result<(), String> {
    let status = Command::new(cmd)
        .args(args)
        .args(paths)
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "Falha em {cmd} - confira o terminal e atualize com F5"
        ))
    }
}
#[allow(non_upper_case_globals)]
fn main() {
    unsafe {
        let mut b = Browser::default();
        b.load(
            PathBuf::from(env::args_os().nth(1).unwrap_or_else(|| ".".into()))
                .canonicalize()
                .expect("Pasta inválida"),
        );
        if b.dir.as_os_str().is_empty() {
            eprintln!("{}", b.msg);
            return;
        }
        let x = Xlib::open().unwrap();
        let d = (x.XOpenDisplay)(ptr::null());
        if d.is_null() {
            eprintln!("Requer X11 ou XWayland");
            return;
        }
        let w = (x.XCreateSimpleWindow)(d, (x.XDefaultRootWindow)(d), 0, 0, 800, 510, 0, 0, BG);
        let g = (x.XCreateGC)(d, w, 0, ptr::null_mut());
        let font = (x.XLoadQueryFont)(d, c"9x15".as_ptr());
        if !font.is_null() {
            (x.XSetFont)(d, g, (*font).fid);
        }
        (x.XStoreName)(d, w, c"NitroFiles Ultra Lite".as_ptr());
        let mut close = (x.XInternAtom)(d, c"WM_DELETE_WINDOW".as_ptr(), 0);
        (x.XSetWMProtocols)(d, w, &mut close, 1);
        (x.XSelectInput)(
            d,
            w,
            ExposureMask | StructureNotifyMask | KeyPressMask | ButtonPressMask,
        );
        (x.XMapWindow)(d, w);
        let rect = |a, y, width: i32, h: i32, color| {
            if width > 0 && h > 0 {
                (x.XSetForeground)(d, g, color);
                (x.XFillRectangle)(d, w, g, a, y, width as _, h as _);
            }
        };
        let mut buf = Vec::with_capacity(160);
        let mut label = |a, y, s: &str, color, max: i32| {
            buf.clear();
            for c in s.chars() {
                if buf.len() >= max.max(0) as usize {
                    break;
                }
                if c as u32 > 255 || c.is_control() {
                    buf.extend_from_slice(format!("\\u{{{:x}}}", c as u32).as_bytes())
                } else {
                    buf.push(c as u8)
                }
            }
            (x.XSetForeground)(d, g, color);
            (x.XDrawString)(d, w, g, a, y, buf.as_ptr().cast(), buf.len() as _);
        };
        let (mut width, mut height) = (800, 510);
        let mut last = (0u64, 0usize);
        let mut rows = 14usize;
        'ui: loop {
            while libc::waitpid(-1, ptr::null_mut(), libc::WNOHANG) > 0 {}
            let old = (b.top, b.sel);
            let mut full = false;
            for _ in 0..64 {
                let mut ev: XEvent = std::mem::zeroed();
                (x.XNextEvent)(d, &mut ev);
                let mut key = 0;
                let mut ctrl = false;
                let mut chars = [0i8; 32];
                let mut n = 0;
                match ev.get_type() {
                    ClientMessage if ev.client_message.data.get_long(0) as u64 == close => {
                        break 'ui
                    }
                    Expose => full = true,
                    ConfigureNotify => {
                        width = ev.configure.width;
                        height = ev.configure.height;
                        rows = ((height - 108) / 28).max(1) as usize;
                        full = true
                    }
                    KeyPress => {
                        ctrl = ev.key.state & 4 != 0;
                        n = (x.XLookupString)(
                            &mut ev.key,
                            chars.as_mut_ptr(),
                            32,
                            &mut key,
                            ptr::null_mut(),
                        );
                        if key == 0xff1b && b.mode == 0 {
                            break 'ui;
                        }
                    }
                    ButtonPress if b.mode == 0 => {
                        let m = ev.button;
                        match m.button {
                            4 => b.sel = b.sel.saturating_sub(3),
                            5 => b.sel = (b.sel + 3).min(b.files.len().saturating_sub(1)),
                            1 if m.y < 44 && m.x < 70 => key = 0xff08,
                            1 if m.y >= 68 && m.y < 68 + rows as i32 * 28 => {
                                let i = b.top + ((m.y - 68) / 28) as usize;
                                if i < b.files.len() {
                                    b.sel = i;
                                    if last.1 == i && m.time.wrapping_sub(last.0) < 350 {
                                        key = 0xff0d;
                                        last = (0, 0)
                                    } else {
                                        last = (m.time, i)
                                    }
                                }
                            }
                            _ => (),
                        }
                    }
                    _ => (),
                }
                if key != 0 {
                    if !matches!(key, 0xff50..=0xff57) || b.mode != 0 {
                        full = true;
                        last = (0, 0)
                    }
                    let s = std::str::from_utf8(std::slice::from_raw_parts(
                        chars.as_ptr().cast(),
                        n as usize,
                    ))
                    .unwrap_or("");
                    if let Err(e) = b.command(key, ctrl, s, rows) {
                        b.msg = e
                    }
                }
                b.top = b.top.min(b.sel).max((b.sel + 1).saturating_sub(rows));
                if (x.XPending)(d) == 0 {
                    break;
                }
            }
            let cols = width / 9;
            if full {
                rect(0, 0, width, height, BG);
                rect(0, 0, width, 44, BAR);
                label(18, 27, "< Pai", GREEN, 5);
                label(82, 27, &b.dir.to_string_lossy(), FG, cols - 11);
                label(16, 61, "NITROFILES   /   ULTRA LITE", GREEN, 30);
                label(
                    width - 118,
                    61,
                    &format!("{} itens", b.files.len()),
                    DIM,
                    12,
                );
            }
            for i in b.top..(b.top + rows).min(b.files.len()) {
                if !full && old.0 == b.top && i != old.1 && i != b.sel {
                    continue;
                }
                let y = 68 + (i - b.top) as i32 * 28;
                let (file, name) = &b.files[i];
                rect(
                    0,
                    y,
                    width,
                    28,
                    if i == b.sel {
                        0x254653
                    } else if i % 2 == 0 {
                        BAR
                    } else {
                        BG
                    },
                );
                if i == b.sel {
                    rect(0, y, 3, 28, GREEN)
                }
                if !file {
                    rect(17, y + 7, 8, 4, GREEN);
                    rect(17, y + 10, 16, 11, GREEN)
                } else {
                    rect(19, y + 7, 11, 14, DIM);
                    rect(21, y + 11, 7, 2, BAR)
                }
                label(46, y + 19, &name.to_string_lossy(), FG, cols - 6);
            }
            rect(0, height - 40, width, 40, 0x1d303a);
            let status = match b.mode {
                1 => format!("Nova pasta > {}_", b.input),
                2 => format!("Renomear > {}_", b.input),
                3 => format!(
                    "Lixeira? Enter confirma / Esc cancela   {}",
                    b.files[b.sel].1.to_string_lossy()
                ),
                _ if !b.msg.is_empty() => b.msg.clone(),
                _ => {
                    "Enter Abrir   Ctrl+N Pasta   F2 Nome   Del Lixeira   Ctrl+C/X/V   Ctrl+H   F5"
                        .into()
                }
            };
            label(
                14,
                height - 15,
                &status,
                if b.mode == 0 { FG } else { 0xffc577 },
                cols - 2,
            );
            (x.XFlush)(d);
        }
        (x.XCloseDisplay)(d);
    }
}
#[test]
fn operations() {
    let dir = std::env::temp_dir().join(format!("nitro-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut b = Browser::default();
    b.load(dir.clone());
    macro_rules! key {
        ($k:expr) => {
            b.command($k, true, "", 10).unwrap()
        };
    }
    key!(110);
    b.input = "dest".into();
    key!(0xff0d);
    fs::write(dir.join("sample"), "ok").unwrap();
    key!(0xffc2);
    key!(0xff54);
    key!(99);
    key!(0xff52);
    key!(0xff0d);
    key!(118);
    assert_eq!(fs::read(b.current().unwrap()).unwrap(), b"ok");
    assert!(b.command(118, true, "", 10).is_err());
    key!(0xffbf);
    b.input = "renamed".into();
    key!(0xff0d);
    key!(0xffff);
    key!(0xff1b);
    assert!(dir.join("dest/renamed").exists());
    key!(120);
    key!(0xff08);
    key!(118);
    assert!(dir.join("renamed").exists());
    fs::remove_dir_all(dir).unwrap();
}
