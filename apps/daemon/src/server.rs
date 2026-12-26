//! Loopback HTTP listener driven by window messages instead of a thread.
use ocrd_core::{api, protocol::Command};
use std::collections::HashMap;
use windows::Win32::Foundation::{HANDLE, HANDLE_FLAG_INHERIT, HANDLE_FLAGS, HWND, LPARAM, SetHandleInformation, WPARAM};
use windows::Win32::Networking::WinSock::*;

pub struct Server {
    pub port: u16,
    listener: SOCKET,
    clients: HashMap<usize, Vec<u8>>,
    window: HWND,
    msg: u32,
}

/// Windows hands sockets on to every program that is started. A popup would then keep the port busy
/// when the daemon has ended without closing it.
fn keep(s: SOCKET) {
    let _ = unsafe { SetHandleInformation(HANDLE(s.0 as *mut _), HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0)) };
}

impl Server {
    pub fn start(port: u16, window: HWND, msg: u32) -> Option<Server> {
        unsafe {
            let mut d = WSADATA::default();
            if WSAStartup(0x0202, &mut d) != 0 {
                return None;
            }
            let s = socket(AF_INET.0 as i32, SOCK_STREAM, IPPROTO_TCP.0).ok()?;
            keep(s);
            let me = Server { port, listener: s, clients: HashMap::new(), window, msg };
            // Keeps other local programs from taking over the port while we own it.
            setsockopt(s, SOL_SOCKET, SO_EXCLUSIVEADDRUSE, Some(&1i32.to_le_bytes()));
            let addr = SOCKADDR_IN { sin_family: AF_INET, sin_port: port.to_be(), sin_addr: IN_ADDR { S_un: IN_ADDR_0 { S_addr: u32::from_le_bytes([127, 0, 0, 1]) } }, sin_zero: [0; 8] };
            if bind(s, &addr as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32) != 0 || listen(s, 8) != 0 {
                return None;
            }
            WSAAsyncSelect(s, window, msg, FD_ACCEPT as i32);
            Some(me)
        }
    }

    fn close(&mut self, s: usize) {
        self.clients.remove(&s);
        unsafe {
            closesocket(SOCKET(s));
        }
    }

    /// Handles one socket notification and returns the command it completed, if any.
    pub fn event(&mut self, w: WPARAM, l: LPARAM) -> Option<Command> {
        let (s, event, error) = (w.0, l.0 as u32 & 0xFFFF, l.0 as u32 >> 16);
        unsafe {
            if s == self.listener.0 {
                if let Ok(c) = accept(self.listener, None, None) {
                    keep(c);
                    // Programs that connected and never said anything must not block the others.
                    if self.clients.len() >= 16 {
                        for old in std::mem::take(&mut self.clients).into_keys() {
                            closesocket(SOCKET(old));
                        }
                    }
                    self.clients.insert(c.0, Vec::new());
                    WSAAsyncSelect(c, self.window, self.msg, (FD_READ | FD_CLOSE) as i32);
                }
                return None;
            }
            let buf = self.clients.get_mut(&s)?;
            let mut chunk = [0u8; 8192];
            let n = recv(SOCKET(s), &mut chunk, SEND_RECV_FLAGS(0));
            if n > 0 {
                buf.extend_from_slice(&chunk[..n as usize]);
            }
            if let Some(r) = api::handle(buf) {
                let bytes = r.to_bytes();
                send(SOCKET(s), &bytes, SEND_RECV_FLAGS(0));
                shutdown(SOCKET(s), SD_SEND);
                self.close(s);
                return r.command;
            }
            if n == 0 || error != 0 || event == FD_CLOSE {
                self.close(s);
            }
        }
        None
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        for s in self.clients.keys().copied().chain([self.listener.0]) {
            unsafe {
                closesocket(SOCKET(s));
            }
        }
    }
}
