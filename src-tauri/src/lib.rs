pub mod modules;

pub fn init() {
    let _ = (
        modules::drivr::module_status(),
        modules::apps::module_status(),
        modules::cleaner::module_status(),
        modules::startup::module_status(),
        modules::network::module_status(),
    );
}
