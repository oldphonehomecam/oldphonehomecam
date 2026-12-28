//! homecamd-service: keeps the home's programs running on Windows, as a service that starts with the
//! computer (service/mod.rs). On Linux systemd does that.

use std::path::PathBuf;

use homecamd::common::cli::die;
use homecamd::service::{folder, keep};

const USAGE: &str = "usage:
  homecamd-service
      as Windows starts it: the home's programs, until the service stops. Settings in
      %ProgramData%\\Old Phone Home Cam\\homecam.env, what the programs say in logs next to it
  homecamd-service run [folder]
      the same in a terminal, until it's closed (with the settings and logs of another folder)
  homecamd-service set-up <folder>
      what the installer does as administrator: settings for a new home with its video in that
      folder (an old home keeps its own), who may read them, the way in through the firewall for
      this network only, and the service, started. Again after an update
  homecamd-service take-down
      the service and the way in are gone; the settings and the video stay";

/// Its name for Windows.
#[cfg(windows)]
const NAME: &str = "OldPhoneHomeCam";

fn programs() -> PathBuf {
    let me = std::env::current_exe().unwrap_or_else(|e| die(&e.to_string()));
    me.parent().map_or_default(PathBuf::from)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        #[cfg(windows)]
        [] => service::start().unwrap_or_else(|e| die(&format!("not started as a service ({e})\n\n{USAGE}"))),
        #[cfg(windows)]
        ["set-up", store] => set_up::set_up(&PathBuf::from(store)).unwrap_or_else(|e| die(&e)),
        #[cfg(windows)]
        ["take-down"] => set_up::take_down().unwrap_or_else(|e| die(&e)),
        ["run"] | ["run", _] => {
            let dir = args.get(1).map_or_else(folder, PathBuf::from);
            let (tell, told) = std::sync::mpsc::channel();
            platform::end_with_parent(move || drop(tell));
            keep(&programs(), &dir.join("homecam.env"), &dir.join("logs"), &told).unwrap_or_else(|e| die(&e));
        }
        _ => die(USAGE),
    }
}

#[cfg(windows)]
mod service {
    use std::ffi::OsString;
    use std::sync::mpsc;
    use std::time::Duration;

    use windows_service::service::{ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus, ServiceType};
    use windows_service::service_control_handler::{self, ServiceControlHandlerResult};
    use windows_service::{define_windows_service, service_dispatcher};

    use super::{folder, keep, programs, NAME};

    define_windows_service!(ffi_main, main);

    pub fn start() -> windows_service::Result<()> {
        service_dispatcher::start(NAME, ffi_main)
    }

    fn main(_: Vec<OsString>) {
        if let Err(e) = run() {
            eprintln!("homecamd-service: {e}");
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
        say(ServiceState::Running, ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN, 0, 0)?;
        let dir = folder();
        let r = keep(&programs(), &dir.join("homecam.env"), &dir.join("logs"), &told);
        if let Err(e) = &r {
            let _ = std::fs::write(dir.join("logs").join("service.log"), e);
        }
        // with an error, Windows starts it again (the installer asks it to)
        say(ServiceState::Stopped, ServiceControlAccept::empty(), u32::from(r.is_err()), 0)
    }
}

#[cfg(windows)]
mod set_up {
    use std::ffi::{OsStr, OsString};
    use std::path::Path;
    use std::process::Command;
    use std::time::{Duration, Instant};

    use homecamd::service::{new_settings, settings};
    use windows_service::service::{
        Service, ServiceAccess, ServiceAction, ServiceActionType, ServiceErrorControl, ServiceFailureActions, ServiceFailureResetRecording, ServiceInfo, ServiceStartType, ServiceState, ServiceType,
    };
    use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};

    use super::{folder, programs, NAME};

    const TITLE: &str = "Old Phone Home Cam";

    fn run(program: &str, args: &[&OsStr]) -> Result<(), String> {
        let out = Command::new(program).args(args).output().map_err(|e| format!("{program}: {e}"))?;
        if out.status.success() {
            return Ok(());
        }
        Err(format!("{program}: {} {}", String::from_utf8_lossy(&out.stdout).trim(), String::from_utf8_lossy(&out.stderr).trim()))
    }

    /// Only Windows, its administrators and the account the home runs as (by their fixed ids: the names
    /// are translated). A folder's files take that from it.
    fn only_the_home(dir: &Path) -> Result<(), String> {
        let grant = ["*S-1-5-18:(OI)(CI)F", "*S-1-5-32-544:(OI)(CI)F", "*S-1-5-19:(OI)(CI)F"].map(OsStr::new);
        let mut args = vec![dir.as_os_str(), OsStr::new("/inheritance:r"), OsStr::new("/grant:r")];
        args.extend(grant);
        run("icacls", &args)
    }

    /// Phones reach the page from this network, and from nowhere else.
    fn way_in(open: bool) -> Result<(), String> {
        let name = format!("name={TITLE}");
        let rule = ["advfirewall", "firewall"].map(OsStr::new);
        // none yet is fine
        let _ = run("netsh", &[&rule[..], &["delete", "rule", &name].map(OsStr::new)].concat());
        if !open {
            return Ok(());
        }
        let mut program = OsString::from("program=");
        program.push(programs().join("homecamd-computer.exe"));
        let mut args = [&rule[..], &["add", "rule", &name, "dir=in", "action=allow", "profile=any", "remoteip=localsubnet"].map(OsStr::new)].concat();
        args.push(&program);
        run("netsh", &args)
    }

    fn manager(access: ServiceManagerAccess) -> Result<ServiceManager, String> {
        ServiceManager::local_computer(None::<&str>, access).map_err(|e| format!("Windows' services: {e} (it takes an administrator)"))
    }

    fn stop(s: &Service) {
        let _ = s.stop();
        let until = Instant::now() + Duration::from_secs(20);
        while s.query_status().is_ok_and(|q| q.current_state != ServiceState::Stopped) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    pub fn set_up(store: &Path) -> Result<(), String> {
        let dir = folder();
        let file = dir.join("homecam.env");
        std::fs::create_dir_all(dir.join("logs")).map_err(|e| format!("{}: {e}", dir.display()))?;
        only_the_home(&dir)?;
        let new = !file.exists();
        if new {
            std::fs::write(&file, new_settings(store)).map_err(|e| format!("{}: {e}", file.display()))?;
        }
        let kept = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let store = settings(&kept).get("STORE_DIR").cloned().ok_or("the settings don't say where the video is")?;
        let store = Path::new(&store);
        let old = std::fs::read_dir(store).is_ok_and(|mut d| d.next().is_some());
        std::fs::create_dir_all(store).map_err(|e| format!("{}: {e}", store.display()))?;
        // a folder with something in it keeps its permissions: it's an old home's, or not ours
        if !old {
            only_the_home(store)?;
        } else if new && !store.join("homecam.json").exists() {
            let _ = std::fs::remove_file(&file);
            return Err(format!("{} has other things in it: choose an empty folder for the video", store.display()));
        }
        way_in(true)?;

        let info = ServiceInfo {
            name: NAME.into(),
            display_name: TITLE.into(),
            service_type: ServiceType::OWN_PROCESS,
            start_type: ServiceStartType::AutoStart,
            error_control: ServiceErrorControl::Normal,
            executable_path: programs().join("homecamd-service.exe"),
            launch_arguments: vec![],
            dependencies: vec![],
            // an account that can do little on this computer
            account_name: Some("NT AUTHORITY\\LocalService".into()),
            account_password: None,
        };
        let access = ServiceAccess::CHANGE_CONFIG | ServiceAccess::START | ServiceAccess::STOP | ServiceAccess::QUERY_STATUS;
        let all = manager(ServiceManagerAccess::CONNECT | ServiceManagerAccess::CREATE_SERVICE)?;
        let s = match all.open_service(NAME, access) {
            Ok(s) => {
                stop(&s);
                s.change_config(&info).map_err(|e| format!("the service: {e}"))?;
                s
            }
            Err(_) => all.create_service(&info, access).map_err(|e| format!("the service: {e}"))?,
        };
        let _ = s.set_description("Records your home's cameras and shows them on your Wi-Fi.");
        let again = ServiceAction { action_type: ServiceActionType::Restart, delay: Duration::from_secs(10) };
        let _ = s.update_failure_actions(ServiceFailureActions {
            reset_recording: ServiceFailureResetRecording::After(Duration::from_hours(24)),
            reboot_msg: None,
            command: None,
            actions: Some(vec![again.clone(), again.clone(), again]),
        });
        let _ = s.set_failure_actions_on_non_crash_failures(true);
        s.start::<&str>(&[]).map_err(|e| format!("the service didn't start: {e}"))
    }

    pub fn take_down() -> Result<(), String> {
        if let Ok(s) = manager(ServiceManagerAccess::CONNECT)?.open_service(NAME, ServiceAccess::STOP | ServiceAccess::QUERY_STATUS | ServiceAccess::DELETE) {
            stop(&s);
            s.delete().map_err(|e| format!("the service: {e}"))?;
        }
        way_in(false)
    }
}
