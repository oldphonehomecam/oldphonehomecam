//! The program as Windows starts it: a service, until Windows stops it.

use std::ffi::OsString;
use std::sync::mpsc;
use std::time::Duration;

use windows_service::service::{
    ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus, ServiceType,
};
use windows_service::service_control_handler::{self, ServiceControlHandlerResult};
use windows_service::{define_windows_service, service_dispatcher};

use crate::actions::service::keep_running::keep;
use crate::adapters::programs::folder_of_programs;
use crate::adapters::windows::services::NAME;
use crate::config::service::settings::folder;

define_windows_service!(ffi_main, main);

pub(crate) fn start() -> windows_service::Result<()> {
    service_dispatcher::start(NAME, ffi_main)
}

fn main(_: Vec<OsString>) {
    if let Err(e) = run() {
        eprintln!("homecamd service: {e}");
    }
}

fn run() -> windows_service::Result<()> {
    let (tell, told) = mpsc::channel();
    let handle = service_control_handler::register(NAME, move |c| match c {
        ServiceControl::Stop | ServiceControl::Shutdown => {
            let _ = tell.send(());
            ServiceControlHandlerResult::NoError
        }
        ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
        _ => ServiceControlHandlerResult::NotImplemented,
    })?;
    let say = |state, accepts, code, wait| {
        handle.set_service_status(ServiceStatus {
            service_type: ServiceType::OWN_PROCESS,
            current_state: state,
            controls_accepted: accepts,
            exit_code: ServiceExitCode::Win32(code),
            checkpoint: 0,
            wait_hint: Duration::from_secs(wait),
            process_id: None,
        })
    };
    say(
        ServiceState::Running,
        ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN,
        0,
        0,
    )?;
    let dir = folder();
    let r = keep(
        &folder_of_programs(),
        &dir.join("homecam.env"),
        &dir.join("logs"),
        &told,
    );
    if let Err(e) = &r {
        let _ = std::fs::write(dir.join("logs").join("service.log"), e);
    }
    // with an error, Windows starts it again (the installer asks it to)
    say(
        ServiceState::Stopped,
        ServiceControlAccept::empty(),
        u32::from(r.is_err()),
        0,
    )
}
