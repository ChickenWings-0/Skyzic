//! Lets Skyzic for Windows see that the show is open, and close it.

#[cfg(windows)]
mod link {
    use std::sync::OnceLock;
    use windows::{
        Win32::{
            Foundation::{HANDLE, WAIT_OBJECT_0},
            System::Threading::{CreateEventW, CreateMutexW, WaitForSingleObject},
        },
        core::w,
    };

    static CLOSE: OnceLock<usize> = OnceLock::new();

    /// Call once. Windows drops both names with the program.
    pub fn announce() {
        // The mutex comes last: whoever sees it can count on the event.
        if let Ok(close) = unsafe { CreateEventW(None, false, false, w!("Skyzic.Terminal.Close")) } {
            let _ = CLOSE.set(close.0 as usize);
        }
        let _ = unsafe { CreateMutexW(None, false, w!("Skyzic.Terminal")) };
    }

    pub fn asked_to_close() -> bool {
        CLOSE.get().is_some_and(|h| unsafe { WaitForSingleObject(HANDLE(*h as *mut _), 0) } == WAIT_OBJECT_0)
    }
}

#[cfg(not(windows))]
mod link {
    pub fn announce() {}

    pub fn asked_to_close() -> bool {
        false
    }
}

pub use link::{announce, asked_to_close};
