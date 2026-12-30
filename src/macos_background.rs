use std::ffi::{c_int, c_void};

#[link(name = "AppKit", kind = "framework")]
#[link(name = "Foundation", kind = "framework")]
unsafe extern "C" {
    fn glfwInitHint(hint: c_int, value: c_int);
    fn savanna_macos_begin_activity() -> *mut c_void;
    fn savanna_macos_end_activity(token: *mut c_void);
    fn savanna_macos_order_window_back(window: *mut c_void);
}

pub struct Activity(*mut c_void);

impl Activity {
    pub fn begin() -> Self {
        const GLFW_COCOA_MENUBAR: c_int = 0x0005_1002;
        // Set the hint before InitWindow so GLFW leaves app activation alone.
        unsafe {
            glfwInitHint(GLFW_COCOA_MENUBAR, 0);
            Self(savanna_macos_begin_activity())
        }
    }
}

impl Drop for Activity {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { savanna_macos_end_activity(self.0) };
        }
    }
}

pub fn order_window_back() {
    // On macOS, raylib returns GLFW's borrowed NSWindow on this thread.
    unsafe { savanna_macos_order_window_back(raylib_sys::GetWindowHandle()) };
}
