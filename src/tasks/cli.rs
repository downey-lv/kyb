use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;

use crate::tasks::import_new_data::{import_new_data, log_import_error};

pub async fn cli(args: Vec<String>, pool: Pool<SqliteConnectionManager>) {
    // CLI
    let first_arg = &args[1];
    if first_arg == "install" {
        // Exit non-zero on failure, so a script or provisioning step can tell a failed install apart.
        if let Err(e) = import_new_data(pool).await {
            log_import_error("install error", e.as_ref());
            std::process::exit(1);
        }
    } else {
        eprintln!("help: only working command is 'install'");
        std::process::exit(2);
    }
}
