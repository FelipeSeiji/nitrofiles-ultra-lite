#![no_std]
#![no_main]
use core::{
    arch::{asm, global_asm},
    ffi::CStr,
    ptr::addr_of_mut,
};
global_asm!(
    r#"
.global _start
_start:
 mov rdi,rsp
 call start
 ud2
.global strlen
strlen:
 xor eax,eax
3: cmp byte ptr [rdi+rax],0
 je 4f
 inc rax
 jmp 3b
4: ret
.global memcpy
memcpy:
 mov rax,rdi
 mov rcx,rdx
 rep movsb
 ret
.global memset
memset:
 mov r8,rdi
 mov eax,esi
 mov rcx,rdx
 rep stosb
 mov rax,r8
 ret
.global memmove
memmove:
 cmp rdi,rsi
 jbe memcpy
 mov rax,rdi
 lea rdi,[rdi+rdx-1]
 lea rsi,[rsi+rdx-1]
 mov rcx,rdx
 std
 rep movsb
 cld
 ret
.global memcmp
.global bcmp
memcmp:
bcmp:
 xor eax,eax
 mov rcx,rdx
 test rcx,rcx
 je 2f
 repe cmpsb
 je 2f
 movzx eax,byte ptr [rdi-1]
 movzx ecx,byte ptr [rsi-1]
 sub eax,ecx
2: ret
"#
);
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    die(b"Falha interna\n")
}
fn quit(n: usize) -> ! {
    unsafe { asm!("syscall",in("rax")60usize,in("rdi")n,options(noreturn)) }
}
fn die(s: &[u8]) -> ! {
    sys(1, 2, p(s), s.len());
    quit(1)
}
fn p(s: &[u8]) -> usize {
    s.as_ptr() as usize
}
fn call(n: usize, a: usize, b: usize, c: usize, d: usize, e: usize) -> isize {
    let ret: isize;
    unsafe {
        asm!("syscall",inlateout("rax") n=>ret,in("rdi")a,in("rsi")b,in("rdx")c,in("r10")d,in("r8")e,lateout("rcx")_,lateout("r11")_,options(nostack))
    }
    ret
}
fn sys(n: usize, a: usize, b: usize, c: usize) -> isize {
    call(n, a, b, c, 0, 0)
}
fn read(fd: usize, b: &mut [u8]) -> isize {
    sys(0, fd, b.as_mut_ptr() as usize, b.len())
}
fn exact(fd: usize, mut b: &mut [u8]) {
    while !b.is_empty() {
        let n = read(fd, b);
        if n <= 0 {
            die(b"Conexao X11 encerrada\n")
        }
        b = &mut b[n as usize..]
    }
}
fn send(fd: usize, mut b: &[u8]) {
    while !b.is_empty() {
        let n = sys(1, fd, p(b), b.len());
        if n <= 0 {
            quit(1)
        }
        b = &b[n as usize..]
    }
}
fn word(b: &[u8], i: usize) -> usize {
    u16::from_le_bytes([b[i], b[i + 1]]) as usize
}
fn long(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(b[i..i + 4].try_into().unwrap())
}
fn pair(a: usize, b: usize) -> u32 {
    a as u16 as u32 | ((b as u32) << 16)
}
fn put(b: &mut [u8], a: &[u8]) {
    b[..a.len()].copy_from_slice(a);
    b[a.len()] = 0
}
fn z(b: &[u8]) -> &[u8] {
    &b[..b.iter().position(|&v| v == 0).unwrap_or(b.len())]
}
fn env(mut e: *const *const i8, name: &[u8]) -> &'static [u8] {
    unsafe {
        while !(*e).is_null() {
            let s = CStr::from_ptr(*e).to_bytes_with_nul();
            if s.starts_with(name) {
                return &s[name.len()..];
            }
            e = e.add(1)
        }
    }
    b"\0"
}
fn field<'a>(s: &mut &'a [u8]) -> Option<&'a [u8]> {
    let n = u16::from_be_bytes(s.get(..2)?.try_into().ok()?) as usize;
    let a = s.get(2..2 + n)?;
    *s = &s[n + 2..];
    Some(a)
}
fn auth(mut b: &[u8], num: &[u8]) -> Option<[u8; 16]> {
    while b.len() > 2 {
        let family = u16::from_be_bytes([b[0], b[1]]);
        b = &b[2..];
        let _ = field(&mut b)?;
        let display = field(&mut b)?;
        let name = field(&mut b)?;
        let data = field(&mut b)?;
        if matches!(family, 256 | 65535) && display == num && name == b"MIT-MAGIC-COOKIE-1" {
            return data.try_into().ok();
        }
    }
    None
}
struct X {
    fd: usize,
    w: u32,
    g: u32,
    buf: [u8; 1024],
    used: usize,
    keys: [[u32; 2]; 256],
}
impl X {
    fn request(&mut self, op: u32, args: &[u32], data: &[u8]) {
        let mut buf = [0u8; 512];
        let n = 1 + args.len() + data.len().div_ceil(4);
        buf[..4].copy_from_slice(&(op | ((n as u32) << 16)).to_le_bytes());
        for (i, a) in args.iter().enumerate() {
            buf[4 + i * 4..8 + i * 4].copy_from_slice(&a.to_le_bytes())
        }
        let off = 4 + args.len() * 4;
        buf[off..off + data.len()].copy_from_slice(data);
        if self.used + n * 4 > self.buf.len() {
            self.flush()
        }
        self.buf[self.used..self.used + n * 4].copy_from_slice(&buf[..n * 4]);
        self.used += n * 4;
    }
    fn flush(&mut self) {
        send(self.fd, &self.buf[..self.used]);
        self.used = 0;
    }
    fn connect(e: *const *const i8, scratch: &mut [u8]) -> Self {
        let display = z(env(e, b"DISPLAY="));
        let Some(tail) = display.strip_prefix(b":") else {
            die(b"Use DISPLAY=:N local\n")
        };
        let num = tail.split(|&a| a == 46).next().unwrap();
        if num.is_empty() || num.len() > 6 || !num.iter().all(u8::is_ascii_digit) {
            quit(1)
        }
        let mut addr = [0u8; 110];
        addr[0] = 1;
        put(&mut addr[2..], b"/tmp/.X11-unix/X");
        put(&mut addr[18..], num);
        let fd = sys(41, 1, 1 | 0x80000, 0) as usize;
        if sys(42, fd, p(&addr), 110) != 0 {
            die(b"Sem servidor X11 local\n")
        }
        let mut path = [0u8; 4096];
        let mut file = env(e, b"XAUTHORITY=");
        if file[0] == 0 {
            let home = z(env(e, b"HOME="));
            put(&mut path, home);
            put(&mut path[home.len()..], b"/.Xauthority");
            file = &path
        }
        let f = sys(2, p(file), 0, 0);
        let mut hello = [0u8; 48];
        hello[0] = 108;
        hello[2] = 11;
        let mut len = 12;
        if f >= 0 {
            let n = read(f as usize, scratch);
            sys(3, f as usize, 0, 0);
            if n > 0 {
                if let Some(cookie) = auth(&scratch[..n as usize], num) {
                    hello[6] = 18;
                    hello[8] = 16;
                    hello[12..30].copy_from_slice(b"MIT-MAGIC-COOKIE-1");
                    hello[32..].copy_from_slice(&cookie);
                    len = 48
                }
            }
        }
        send(fd, &hello[..len]);
        exact(fd, &mut scratch[..8]);
        if scratch[0] != 1 {
            die(b"X11 recusou a conexao\n")
        }
        let size = word(scratch, 6) * 4;
        exact(fd, &mut scratch[..32]);
        let w = long(scratch, 4);
        let root_at = word(scratch, 16).div_ceil(4) * 4 + scratch[21] as usize * 8;
        let first = scratch[26];
        let count = scratch[27] as usize + 1 - first as usize;
        exact(fd, &mut scratch[..root_at + 4]);
        let root = long(scratch, root_at);
        let mut rest = size - 36 - root_at;
        while rest > 0 {
            let n = rest.min(scratch.len());
            exact(fd, &mut scratch[..n]);
            rest -= n
        }
        let mut x = X {
            fd,
            w,
            g: w + 1,
            buf: [0; 1024],
            used: 0,
            keys: [[0; 2]; 256],
        };
        x.request(101, &[pair(first as usize + count * 256, 0)], &[]);
        x.flush();
        exact(fd, &mut scratch[..32]);
        let stride = scratch[1] as usize * 4;
        if scratch[0] != 1 || stride < 4 {
            quit(1)
        }
        for i in 0..count {
            exact(fd, &mut scratch[..stride]);
            x.keys[first as usize + i] = [
                long(scratch, 0),
                if stride >= 8 { long(scratch, 4) } else { 0 },
            ]
        }
        x.request(
            1,
            &[
                w,
                root,
                0,
                pair(800, 510),
                pair(0, 1),
                0,
                2 | 2048,
                BG,
                1 | 4 | 32768 | 131072,
            ],
            &[],
        );
        let name = b"NitroFiles Micro";
        x.request(18, &[w, 39, 31, 8, name.len() as u32], name);
        x.request(45, &[w + 2, 4], b"9x15");
        x.request(55, &[w + 1, w, 1 << 14, w + 2], &[]);
        x.request(8, &[w], &[]);
        x
    }
    fn color(&mut self, c: u32) {
        self.request(56, &[self.g, 4, c], &[])
    }
    fn rect(&mut self, a: usize, b: usize, w: usize, h: usize, c: u32) {
        self.color(c);
        self.request(70, &[self.w, self.g, pair(a, b), pair(w, h)], &[])
    }
    fn label(&mut self, a: usize, b: usize, s: &[u8], c: u32, max: usize) {
        let n = s.len().min(max).min(250);
        if n == 0 {
            return;
        }
        let mut text = [0u8; 252];
        text[0] = n as u8;
        for i in 0..n {
            text[i + 2] = if s[i].is_ascii_control() { b'?' } else { s[i] }
        }
        self.color(c);
        self.request(74, &[self.w, self.g, pair(a, b)], &text[..n + 2])
    }
}
const BG: u32 = 0x101920;
const BAR: u32 = 0x17252f;
const GREEN: u32 = 0x63e2bc;
const FG: u32 = 0xe8f0f4;
// Fixed virtual capacity. Linux backs only the pages touched by actual names.
struct Store {
    names: [u8; 2097152],
    index: [u32; 65536],
    scratch: [u8; 4096],
    path: [u8; 4096],
    clip: [u8; 4096],
}
static mut STORE: Store = Store {
    names: [0; 2097152],
    index: [0; 65536],
    scratch: [0; 4096],
    path: [0; 4096],
    clip: [0; 4096],
};
impl Store {
    fn load(&mut self, hidden: bool) -> Option<usize> {
        if sys(79, self.path.as_mut_ptr() as usize, 4096, 0) < 0 {
            return None;
        }
        let fd = sys(2, p(b".\0"), 65536, 0);
        if fd < 0 {
            return None;
        }
        let mut n = 0;
        let mut used = 0;
        let ok = 'outer: loop {
            let len = sys(
                217,
                fd as usize,
                self.scratch.as_mut_ptr() as usize,
                self.scratch.len(),
            );
            if len <= 0 {
                break len == 0;
            }
            let mut off = 0;
            while off < len as usize {
                let rec = &self.scratch[off..len as usize];
                off += word(rec, 16);
                let name = z(&rec[19..]);
                if name == b"." || name == b".." || (!hidden && name.starts_with(b".")) {
                    continue;
                }
                if n == self.index.len() || used + name.len() + 2 > self.names.len() {
                    break 'outer false;
                }
                self.index[n] = used as u32;
                self.names[used] = (rec[18] != 4) as u8;
                put(&mut self.names[used + 1..], name);
                used += name.len() + 2;
                n += 1
            }
        };
        sys(3, fd as usize, 0, 0);
        if !ok {
            return None;
        }
        let names = &self.names;
        self.index[..n].sort_unstable_by(|&a, &b| {
            let a = a as usize;
            let b = b as usize;
            names[a]
                .cmp(&names[b])
                .then_with(|| z(&names[a + 1..]).cmp(z(&names[b + 1..])))
        });
        Some(n)
    }
    fn name(&self, i: usize) -> &[u8] {
        z(&self.names[self.index[i] as usize + 1..])
    }
}
// Tool arguments go directly to execve. No shell or expansion.
fn run(e: *const *const i8, args: &[&[u8]], wait: bool) -> bool {
    let mut argv = [0usize; 9];
    for (i, arg) in args.iter().enumerate() {
        argv[i] = p(arg)
    }
    let pid = sys(57, 0, 0, 0);
    if pid == 0 {
        sys(59, argv[0], argv.as_ptr() as usize, e as usize);
        quit(127)
    }
    if pid < 0 {
        return false;
    }
    if !wait {
        return true;
    }
    let mut status = 0i32;
    sys(61, pid as usize, addr_of_mut!(status) as usize, 0) == pid && status == 0
}
fn number(mut n: usize, b: &mut [u8; 16]) -> &[u8] {
    let mut i = 16;
    loop {
        i -= 1;
        b[i] = 48 + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            return &b[i..];
        }
    }
}

struct Browser {
    envp: *const *const i8,
    hidden: bool,
    cut: bool,
    n: usize,
    sel: usize,
    top: usize,
    width: usize,
    height: usize,
    mode: u8,
    input: [u8; 256],
    msg: &'static [u8],
    last: (u32, usize),
    full: bool,
    old: usize,
    oldtop: usize,
}
impl Browser {
    fn draw(&mut self, x: &mut X, s: &Store) {
        let rows = self.rows();
        self.sel = self.sel.min(self.n.saturating_sub(1));
        self.top = self
            .top
            .min(self.sel)
            .max((self.sel + 1).saturating_sub(rows));
        let right = self.width.max(300);
        let bottom = self.height.max(110);
        if self.full {
            x.rect(0, 0, self.width, self.height, BG);
            x.rect(0, 0, self.width, 44, BAR);
            x.label(18, 27, b"< Pai", GREEN, 5);
            x.label(82, 27, z(&s.path), FG, self.width.saturating_sub(390) / 9);
            x.rect(right - 298, 7, 150, 30, GREEN);
            x.label(right - 286, 27, b"+ Novo arquivo", BG, 14);
            x.rect(right - 140, 7, 130, 30, GREEN);
            x.label(right - 129, 27, b"+ Nova pasta", BG, 12);
            x.label(16, 61, b"NITROFILES   /   MICRO", GREEN, 30);
            x.label(right - 120, 61, number(self.n, &mut [0; 16]), FG, 8);
        }
        for i in self.top..self.n.min(self.top + rows) {
            if !self.full && self.oldtop == self.top && i != self.old && i != self.sel {
                continue;
            }
            let y = 68 + (i - self.top) * 28;
            x.rect(
                0,
                y,
                self.width,
                28,
                if i == self.sel {
                    0x254653
                } else if i % 2 == 0 {
                    BAR
                } else {
                    BG
                },
            );
            if i == self.sel {
                x.rect(0, y, 3, 28, GREEN)
            }
            if s.names[s.index[i] as usize] == 0 {
                x.rect(17, y + 7, 8, 4, GREEN);
                x.rect(17, y + 10, 16, 11, GREEN)
            } else {
                x.rect(19, y + 7, 11, 14, FG)
            }
            x.label(46, y + 19, s.name(i), FG, self.width.saturating_sub(54) / 9)
        }
        x.rect(0, bottom - 40, self.width, 40, 0x1d303a);
        let status: &[u8] = match self.mode {
            1 => b"Nova pasta >",
            2 => b"Renomear >",
            3 => b"Lixeira? Enter confirma / Esc cancela",
            4 => b"Novo arquivo >",
            _ if !self.msg.is_empty() => self.msg,
            _ => b"Enter Abrir   Ctrl+N Pasta   F2 Nome   Del Lixeira   Ctrl+C/X/V   Ctrl+H   F5",
        };
        x.label(14, bottom - 15, status, FG, self.width / 9);
        if self.mode != 0 && self.mode != 3 {
            let t = z(&self.input);
            let start = t.len().saturating_sub(self.width.saturating_sub(266) / 9);
            x.label(154, bottom - 15, &t[start..], GREEN, 250);
            x.rect(right - 94, bottom - 35, 84, 30, GREEN);
            x.label(
                right - 75,
                bottom - 15,
                if self.mode == 2 { b"Salvar" } else { b"Criar" },
                BG,
                6,
            )
        }
        x.flush();
        self.old = self.sel;
        self.oldtop = self.top;
        self.full = false;
    }
    fn mouse(&mut self, s: &mut Store, ev: &[u8]) {
        let right = self.width.max(300);
        let bottom = self.height.max(110);
        let rows = self.rows();
        let mut key = 0;
        let a = word(ev, 24);
        let b = word(ev, 26);
        if self.mode != 0 {
            if self.mode != 3
                && ev[1] == 1
                && (right - 94..right - 10).contains(&a)
                && (bottom - 35..bottom - 5).contains(&b)
            {
                key = 0xff0d
            } else {
                return;
            }
        } else {
            match ev[1] {
                4 => self.sel = self.sel.saturating_sub(3),
                5 => self.sel = (self.sel + 3).min(self.n.saturating_sub(1)),
                1 if (7..37).contains(&b) && (right - 298..right - 148).contains(&a) => {
                    self.mode = 4;
                    self.input[0] = 0;
                    self.last.1 = usize::MAX;
                    return;
                }
                1 if (7..37).contains(&b) && (right - 140..right - 10).contains(&a) => {
                    self.mode = 1;
                    self.input[0] = 0;
                    self.last.1 = usize::MAX;
                    return;
                }
                1 if b < 44 && a < 70 => key = 0xff08,
                1 if b >= 68 && b < 68 + rows * 28 => {
                    let i = self.top + (b - 68) / 28;
                    if i < self.n {
                        self.sel = i;
                        let time = long(ev, 4);
                        if self.last.1 == i && time.wrapping_sub(self.last.0) < 350 {
                            key = 0xff0d
                        }
                        self.last = (time, i)
                    }
                }
                _ => (),
            }
        }

        self.key(s, key, false);
    }
    fn rows(&self) -> usize {
        (self.height.saturating_sub(108) / 28).max(1)
    }
    fn event(&mut self, x: &X, s: &mut Store, ev: &[u8]) {
        let mut key = 0;
        let mut ctrl = false;
        match ev[0] & 127 {
            0 => die(b"Erro do protocolo X11\n"),
            12 => self.full = true,
            22 => {
                self.width = word(ev, 20);
                self.height = word(ev, 22);
                self.full = true
            }
            2 => {
                let state = word(ev, 28);
                ctrl = state & 4 != 0;
                let k = x.keys[ev[1] as usize];
                key = if state & 1 != 0 && k[1] != 0 {
                    k[1]
                } else {
                    k[0]
                }
            }

            4 => self.mouse(s, ev),
            _ => return,
        }
        self.key(s, key, ctrl)
    }
    fn key(&mut self, s: &mut Store, key: u32, ctrl: bool) {
        if key == 0 {
            return;
        }
        self.last.1 = usize::MAX;
        self.msg = b"";
        if self.mode != 0 {
            self.edit(s, key)
        } else {
            self.command(s, key, ctrl)
        }
    }
    fn edit(&mut self, s: &mut Store, key: u32) {
        let l = z(&self.input).len();
        match key {
            0xff1b => {
                self.mode = 0;
                return;
            }
            0xff08 => {
                self.input[l.saturating_sub(1)] = 0;
                return;
            }
            0xff0d => (),
            32..=126 if self.mode != 3 && l < 255 => {
                self.input[l] = key as u8;
                self.input[l + 1] = 0;
                return;
            }
            _ => return,
        }
        let action = self.mode;
        self.mode = 0;
        let name = z(&self.input);
        if action != 3 && (name.is_empty() || name.contains(&47) || name == b"." || name == b"..") {
            self.msg = b"Nome invalido";
            return;
        }
        let ok = match action {
            1 => sys(83, p(&self.input), 0o777, 0) == 0,
            4 => {
                let fd = sys(2, p(&self.input), 193, 0o666);
                fd >= 0 && sys(3, fd as usize, 0, 0) == 0
            }
            2 => {
                call(
                    316,
                    (-100isize) as usize,
                    p(s.name(self.sel)),
                    (-100isize) as usize,
                    p(&self.input),
                    1,
                ) == 0
            }
            _ => run(
                self.envp,
                &[b"/usr/bin/gio\0", b"trash\0", b"--\0", s.name(self.sel)],
                true,
            ),
        };
        if !ok {
            self.msg = b"Falha: confira nome e permissoes";
            return;
        }

        self.reload(s)
    }
    fn command(&mut self, s: &mut Store, key: u32, ctrl: bool) {
        let rows = self.rows();
        match key {
            0xff1b => quit(0),
            0xff52 => {
                self.sel = self.sel.saturating_sub(1);
                return;
            }
            0xff54 => {
                self.sel = (self.sel + 1).min(self.n.saturating_sub(1));
                return;
            }
            0xff55 => {
                self.sel = self.sel.saturating_sub(rows);
                return;
            }
            0xff56 => {
                self.sel = (self.sel + rows).min(self.n.saturating_sub(1));
                return;
            }
            0xff50 => {
                self.sel = 0;
                return;
            }
            0xff57 => {
                self.sel = self.n.saturating_sub(1);
                return;
            }
            0xff08 => {
                if sys(80, p(b"..\0"), 0, 0) != 0 {
                    self.msg = b"Sem acesso";
                    return;
                }
            }
            0xffc2 => (),
            104 if ctrl => self.hidden = !self.hidden,
            110 if ctrl => {
                self.mode = 1;
                self.input[0] = 0;
                return;
            }
            0xffbf if self.n > 0 => {
                self.mode = 2;
                put(&mut self.input, s.name(self.sel));
                return;
            }
            0xffff if self.n > 0 => {
                self.mode = 3;
                return;
            }

            118 if ctrl && s.clip[0] != 0 => return self.paste(s),
            0xff0d | 99 | 120 if self.n > 0 && (key == 0xff0d || ctrl) => {
                return self.open_or_copy(s, key)
            }
            _ => return,
        }
        self.reload(s)
    }
    fn paste(&mut self, s: &mut Store) {
        let dest = z(&s.clip).rsplit(|&v| v == 47).next().unwrap();
        let args: &[&[u8]] = &[
            if self.cut {
                b"/usr/bin/mv\0"
            } else {
                b"/usr/bin/cp\0"
            },
            if self.cut { b"-T\0" } else { b"-aT\0" },
            b"--update=none-fail\0",
            b"--\0",
            &s.clip,
            dest,
        ];
        if !run(self.envp, args, true) {
            self.msg = b"Falha ao colar";
            return;
        }
        if self.cut {
            s.clip[0] = 0
        }

        self.reload(s)
    }
    fn open_or_copy(&mut self, s: &mut Store, key: u32) {
        let file = s.name(self.sel);
        if key == 0xff0d && sys(80, p(file), 0, 0) == 0 {
        } else {
            let dir = z(&s.path);
            if dir.len() + file.len() + 2 > 4096 {
                self.msg = b"Caminho longo";
                return;
            }
            let len = dir.len();
            let scratch = &mut s.scratch;
            let file = z(&s.names[s.index[self.sel] as usize + 1..]);
            put(scratch, dir);
            scratch[len] = 47;
            put(&mut scratch[len + 1..], file);
            if key == 0xff0d {
                run(self.envp, &[b"/usr/bin/xdg-open\0", scratch], false);
            } else {
                put(&mut s.clip, z(scratch));
                self.cut = key == 120;
                self.msg = if self.cut { b"Recortado" } else { b"Copiado" }
            }
            return;
        }

        self.reload(s)
    }
    fn reload(&mut self, s: &mut Store) {
        self.n = s.load(self.hidden).unwrap_or_else(|| {
            self.msg = b"Erro de leitura ou pasta grande demais";
            0
        });
        self.sel = 0;
        self.top = 0;

        self.full = true;
    }
}
#[no_mangle]
unsafe extern "C" fn start(stack: *const usize) -> ! {
    let argc = *stack;
    let envp = stack.add(argc + 2) as *const *const i8;
    if argc > 1 && sys(80, *stack.add(2), 0, 0) != 0 {
        die(b"Pasta invalida\n")
    }
    let s = &mut *addr_of_mut!(STORE);
    let mut x = X::connect(envp, &mut s.scratch);

    let mut app = Browser {
        envp,
        hidden: false,
        cut: false,
        n: 0,
        sel: 0,
        top: 0,
        width: 800,
        height: 510,
        mode: 0,
        input: [0; 256],
        msg: b"",
        last: (0, usize::MAX),
        full: true,
        old: 0,
        oldtop: 0,
    };
    app.reload(s);
    loop {
        app.draw(&mut x, s);
        while sys(61, usize::MAX, 0, 1) > 0 {}
        let mut events = [0u8; 2048];
        let size = read(x.fd, &mut events);
        if size <= 0 {
            quit(0)
        }
        let len = (size as usize).next_multiple_of(32);
        exact(x.fd, &mut events[size as usize..len]);
        for ev in events[..len].chunks_exact(32) {
            app.event(&x, s, ev);
        }
    }
}
