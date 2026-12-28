//! How the service is used.

pub(crate) const SERVICE_USAGE: &str = "usage:
  homecamd service
      as Windows starts it: the home's programs, until the service stops. Settings in
      %ProgramData%\\Old Phone Home Cam\\homecam.env, what the programs say in logs next to it
  homecamd service run [folder]
      the same in a terminal, until it's closed (with the settings and logs of another folder)
  homecamd service set-up <folder>
      what the installer does as administrator: settings for a new home with its video in that
      folder (an old home keeps its own), who may read them, the way in through the firewall for
      this network only, and the service, started. Again after an update
  homecamd service take-down
      the service and the way in are gone; the settings and the video stay";
