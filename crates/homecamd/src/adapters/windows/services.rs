//! The home among Windows' services.

use std::time::{Duration, Instant};

use windows_service::service::{
    Service, ServiceAccess, ServiceAction, ServiceActionType, ServiceErrorControl, ServiceFailureActions,
    ServiceFailureResetPeriod, ServiceInfo, ServiceStartType, ServiceState, ServiceType,
};
use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};

use crate::adapters::programs::folder_of_programs;

/// Its name for Windows, and for people.
pub(crate) const NAME: &str = "OldPhoneHomeCam";
pub(crate) const TITLE: &str = "Old Phone Home Cam";

fn manager(access: ServiceManagerAccess) -> Result<ServiceManager, String> {
    ServiceManager::local_computer(None::<&str>, access)
        .map_err(|e| format!("Windows' services: {e} (it takes an administrator)"))
}

fn stop(s: &Service) {
    let _ = s.stop();
    let until = Instant::now() + Duration::from_secs(20);
    while s.query_status().is_ok_and(|q| q.current_state != ServiceState::Stopped) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// The service, new or changed to how it is now, and started.
pub(crate) fn install() -> Result<(), String> {
    let info = ServiceInfo {
        name: NAME.into(),
        display_name: TITLE.into(),
        service_type: ServiceType::OWN_PROCESS,
        start_type: ServiceStartType::AutoStart,
        error_control: ServiceErrorControl::Normal,
        executable_path: folder_of_programs().join("homecamd.exe"),
        launch_arguments: vec!["service".into()],
        dependencies: vec![],
        // an account that can do little on this computer
        account_name: Some("NT AUTHORITY\\LocalService".into()),
        account_password: None,
    };
    let access =
        ServiceAccess::CHANGE_CONFIG | ServiceAccess::START | ServiceAccess::STOP | ServiceAccess::QUERY_STATUS;
    let all = manager(ServiceManagerAccess::CONNECT | ServiceManagerAccess::CREATE_SERVICE)?;
    let s = match all.open_service(NAME, access) {
        Ok(s) => {
            stop(&s);
            s.change_config(&info).map_err(|e| format!("the service: {e}"))?;
            s
        }
        Err(_) => all
            .create_service(&info, access)
            .map_err(|e| format!("the service: {e}"))?,
    };
    let _ = s.set_description("Records your home's cameras and shows them on your Wi-Fi.");
    let again = ServiceAction {
        action_type: ServiceActionType::Restart,
        delay: Duration::from_secs(10),
    };
    let _ = s.update_failure_actions(ServiceFailureActions {
        reset_period: ServiceFailureResetPeriod::After(Duration::from_hours(24)),
        reboot_msg: None,
        command: None,
        actions: Some(vec![again.clone(), again.clone(), again]),
    });
    let _ = s.set_failure_actions_on_non_crash_failures(true);
    s.start::<&str>(&[])
        .map_err(|e| format!("the service didn't start: {e}"))
}

/// The service is gone.
pub(crate) fn remove() -> Result<(), String> {
    if let Ok(s) = manager(ServiceManagerAccess::CONNECT)?.open_service(
        NAME,
        ServiceAccess::STOP | ServiceAccess::QUERY_STATUS | ServiceAccess::DELETE,
    ) {
        stop(&s);
        s.delete().map_err(|e| format!("the service: {e}"))?;
    }
    Ok(())
}
