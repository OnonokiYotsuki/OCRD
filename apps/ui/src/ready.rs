//! Between two popups. Starting a process, loading the drawing libraries and above all connecting to
//! the servers takes longer than a translation itself, and one translation is often followed by
//! another. So the process of a popup stays for a while. It keeps only its connections, gives its
//! memory back and sleeps until a command or the end of the time wakes it.
use ocrd_core::protocol::Command;
use ocrd_win::{Wide, paths, process, work};
use std::cell::Cell;
use std::time::Duration;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GetProcessHeap, HEAP_FLAGS, HeapCompact};
use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Unused connections last for about one minute. What is known about the servers then still makes
/// new ones faster.
const MILLISECONDS: u32 = 120_000;

/// Usually it takes a millisecond or two. Nobody sees this: the popup is gone already.
const PATIENCE: Duration = Duration::from_millis(400);

thread_local!(static NEXT: Cell<Option<Command>> = const { Cell::new(None) });

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_COPYDATA => {
                // SAFETY: this is the message that `received` asks for.
                let Some(cmd) = process::received(lp) else { return LRESULT(0) };
                NEXT.set(Some(cmd));
                PostQuitMessage(0);
                LRESULT(1)
            }
            // The time is up, or the daemon ends.
            WM_TIMER | WM_CLOSE => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(h, msg, wp, lp),
        }
    }
}

/// Waits for the next command. `None` when the process should end.
pub fn wait() -> Option<Command> {
    // Only the daemon sends commands.
    if process::find(&process::daemon_class()).is_none() || process::find(&process::ready_class()).is_some() || !paths::load_config().popup.ready {
        return None;
    }
    // The popup has told everything that was still on its way to stop. What does not do so, such as
    // reading the selection of a program that hangs, ends with the process.
    crate::jobs::hang_up();
    if !work::settled(PATIENCE) {
        return None;
    }
    unsafe {
        let mut m = MSG::default();
        // The end of the last window is still in the queue.
        while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {}
        let instance = GetModuleHandleW(None).ok()?;
        let class = Wide::new(&process::ready_class());
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: instance.into(), lpszClassName: class.ptr(), ..Default::default() });
        let h = CreateWindowExW(WS_EX_TOOLWINDOW, class.ptr(), class.ptr(), WS_POPUP, 0, 0, 0, 0, None, None, Some(instance.into()), None).ok()?;
        SetTimer(Some(h), 1, MILLISECONDS, None);
        if let Ok(heap) = GetProcessHeap() {
            HeapCompact(heap, HEAP_FLAGS(0));
        }
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
        let _ = DestroyWindow(h);
    }
    NEXT.take()
}
