//! The application home on each platform: `STUDYFROG_HOME`, else the platform's user data folder.
//! Pure: the caller passes the environment values and says whether the platform is Windows.

use std::path::PathBuf;

use crate::paths::app_home;

/// The application home. On Windows the user data folder is `%LOCALAPPDATA%\studyfrog`. Elsewhere
/// the XDG rule of [`app_home`] applies unchanged. `STUDYFROG_HOME` wins on every platform.
pub fn platform_app_home(
    windows: bool,
    studyfrog_home: Option<&str>,
    xdg_data_home: Option<&str>,
    home: Option<&str>,
    local_app_data: Option<&str>,
) -> Option<PathBuf> {
    if !windows {
        return app_home(studyfrog_home, xdg_data_home, home);
    }
    let non_empty = |v: Option<&str>| v.filter(|s| !s.is_empty()).map(PathBuf::from);
    non_empty(studyfrog_home).or_else(|| non_empty(local_app_data).map(|d| d.join("studyfrog")))
}

#[cfg(test)]
mod tests;
