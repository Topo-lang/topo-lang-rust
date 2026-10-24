pub mod app {
    pub struct Log;
    impl Log {
        pub fn write(&self) {
            self.hidden();
        }
        fn hidden(&self) {
            let _ = unsafe { std::ptr::read_volatile(&0) };
        }
    }
    pub struct Other;
    impl Other {
        pub fn hidden(&self) {
            let _ = unsafe { std::ptr::read_volatile(&0) };
        }
    }
}
