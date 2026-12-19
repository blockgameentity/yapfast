//! Android's entry: Rune's activity loads this library, calls
//! [`Java_dev_yapfast_YapfastActivity_initialize`] with what only Java has,
//! then runs [`start`] when its view is ready.

use std::path::PathBuf;

use jni::{
    JNIEnv,
    objects::{JObject, JString},
};

/// Rune calls this on the main thread once the window's view exists.
fn start() {
    yapfast_core::logging::init_to_stderr();
    let root = match yapfast_core::default_directory() {
        Ok(root) => root,
        Err(error) => {
            tracing::error!("{error:#}");
            return;
        }
    };
    if let Err(error) = crate::run(root) {
        tracing::error!("Yapfast stopped: {error:#}");
    }
}

rune::android_main!(start);

/// `YapfastActivity.initialize`, before Rune's own start: the data folder,
/// and the Java VM and the application's context for the audio and call
/// libraries, which can't ask Java for them later.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_yapfast_YapfastActivity_initialize<'local>(
    mut env: JNIEnv<'local>,
    _this: JObject<'local>,
    context: JObject<'local>,
    files: JString<'local>,
) {
    if let Ok(files) = env.get_string(&files) {
        // Only the first start's folder counts, and it's always the same.
        let _ = yapfast_core::set_default_directory(PathBuf::from(String::from(files)));
    }
    let (Ok(vm), Ok(context)) = (env.get_java_vm(), env.new_global_ref(&context)) else {
        return;
    };
    // Lives as long as the process: the libraries keep the pointers.
    let context = Box::leak(Box::new(context));
    // SAFETY: the VM and the global reference, which is never dropped, are
    // valid for as long as the process runs.
    unsafe {
        yapfast_core::initialize_android(
            vm.get_java_vm_pointer().cast(),
            context.as_obj().as_raw().cast(),
        );
    }
}
