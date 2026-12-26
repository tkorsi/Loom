#[path = "../src/dispatcher.rs"]
mod dispatcher;

use gpui::{PlatformDispatcher, ThreadPriority};
use std::sync::mpsc;

mod activity {
    use jni::strings::JNIStr;
    use std::cell::Cell;

    thread_local! {
        pub static PRIORITY: Cell<Option<&'static JNIStr>> = const { Cell::new(None) };
    }

    pub fn set_thread_priority(field: &'static JNIStr) {
        PRIORITY.set(Some(field));
    }

    pub fn wake() {}
}

#[test]
fn dedicated_threads_start_with_the_requested_android_priority() {
    let (dispatcher, _tasks) = dispatcher::AndroidDispatcher::new();
    for (priority, expected) in [
        (ThreadPriority::High, "THREAD_PRIORITY_AUDIO"),
        (ThreadPriority::UserInteractive, "THREAD_PRIORITY_DISPLAY"),
        (ThreadPriority::Normal, "THREAD_PRIORITY_DEFAULT"),
        (ThreadPriority::Utility, "THREAD_PRIORITY_BACKGROUND"),
    ] {
        let (send, receive) = mpsc::channel();
        let body = Box::new(move || send.send(activity::PRIORITY.get()).unwrap());
        dispatcher.spawn_dedicated_thread("test".into(), priority, body).unwrap();
        let applied = receive.recv().unwrap();
        assert_eq!(applied.map(|field| field.to_str()).as_deref(), Some(expected));
        assert!(activity::PRIORITY.get().is_none());
    }
}
